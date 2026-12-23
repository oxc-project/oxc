//! Fixed-stride pages for indexed arena children.
//!
//! Pages never move. After a page fills only the allocator's append cursor
//! changes. Existing handles still resolve against the original page, even
//! when a transform grows the arena or moves a handle to another parent.

use std::{
    alloc::Layout,
    cell::Cell,
    fmt,
    marker::PhantomData,
    num::NonZeroU32,
    ops::{Deref, DerefMut},
    ptr::NonNull,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicPtr, AtomicU32, Ordering},
    },
};

use crate::{Allocator, Dummy, FromIn, GetAllocator, ReplaceWith};

// A page key and a six-bit index fit in one word. Page keys are leased
// to arenas, so handles can move between parents, outlive an allocator
// move and be borrowed concurrently without any ambient "current arena".
// The directory owns no AST data. Its leaves stay allocated at high water.
const LEAF: usize = 1024;
static DIRECTORY: [OnceLock<Box<[Entry]>>; 16384] = [const { OnceLock::new() }; 16384];
static FREE: Mutex<Free> = Mutex::new(Free { head: 0, next: 1 });

struct Free {
    head: u32,
    next: u32,
}

#[derive(Default)]
struct Entry {
    base: AtomicPtr<u8>,
    previous: AtomicU32,
    stride: AtomicU32,
}

#[inline]
fn entry(key: u32) -> &'static Entry {
    let i = key as usize;
    &DIRECTORY[i / LEAF].get().unwrap()[i % LEAF]
}

/// Typed storage identity, valid only while its owner is live. Reset or
/// dropping an arena may recycle page keys. Semantic IDs are independent.
#[repr(transparent)]
pub struct RowId<T>(NonZeroU32, PhantomData<fn() -> T>);

impl<T> RowId<T> {
    /// Index of a slot within the borrowed page.
    #[inline]
    pub const fn slot(&self) -> u32 {
        self.0.get() & 63
    }

    /// Directory key for this page.
    #[inline]
    pub const fn page(&self) -> u32 {
        self.0.get() >> 6
    }
}

/// Borrowed view of a single initialized slot. The page context is acquired
/// only during access and is never stored in an edge or a child list.
pub struct RowView<'r, T> {
    base: NonNull<u8>,
    index: usize,
    borrow: PhantomData<&'r T>,
}

impl<'r, T> RowView<'r, T> {
    #[inline]
    fn pointer(self) -> NonNull<T> {
        // SAFETY: only a live owner can construct a view. Insert initialized
        // this slot in a page of T-sized strides with sufficient alignment.
        unsafe { self.base.cast::<T>().add(self.index) }
    }

    /// Borrow the row for as long as its handle is borrowed.
    #[inline]
    pub fn get(self) -> &'r T {
        // SAFETY: the borrow of the owner prevents mutation or removal.
        unsafe { self.pointer().as_ref() }
    }
}

/// Sole owner of a typed slot. No page or allocator pointer is stored here.
#[repr(transparent)]
pub struct ArenaRow<'a, T> {
    index: RowId<T>,
    marker: PhantomData<(&'a (), T)>,
}

impl<'a, T> ArenaRow<'a, T> {
    /// Append a node to its layout class.
    #[inline]
    pub fn new_in(value: T, allocator: &impl GetAllocator<'a>) -> Self {
        const { assert!(!std::mem::needs_drop::<T>(), "Cannot allocate Drop type in arena") };
        let allocator = allocator.allocator();
        let index = allocator.rows.insert(allocator, value);
        Self { index, marker: PhantomData }
    }

    /// Inspect the ID without duplicating ownership.
    #[inline]
    pub fn row_id(row: &Self) -> &RowId<T> {
        &row.index
    }

    /// Resolve an ID for the duration of a borrow.
    #[inline]
    ///
    /// # Panics
    /// Panics if a page was released while still borrowed, which safe code prevents.
    pub fn view(row: &Self) -> RowView<'_, T> {
        let page = entry(row.index.page());
        let base = NonNull::new(page.base.load(Ordering::Acquire)).unwrap();
        RowView { base, index: row.index.slot() as usize, borrow: PhantomData }
    }

    #[inline]
    pub(crate) fn resolve(&self) -> NonNull<T> {
        Self::view(self).pointer()
    }

    /// Move the node out, consuming the sole handle to its slot.
    #[inline]
    pub fn unbox(self) -> T {
        // SAFETY: no other handle can reach the same slot.
        unsafe { self.resolve().read() }
    }
}

impl<T> Deref for ArenaRow<'_, T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T {
        Self::view(self).get()
    }
}

impl<T> DerefMut for ArenaRow<'_, T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: the unique handle is mutably borrowed.
        unsafe { self.resolve().as_mut() }
    }
}

impl<T> AsRef<T> for ArenaRow<'_, T> {
    fn as_ref(&self) -> &T {
        self
    }
}

impl<T> AsMut<T> for ArenaRow<'_, T> {
    fn as_mut(&mut self) -> &mut T {
        self
    }
}

impl<T: fmt::Display> fmt::Display for ArenaRow<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.deref().fmt(f)
    }
}

impl<T: std::hash::Hash> std::hash::Hash for ArenaRow<'_, T> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.deref().hash(state);
    }
}

#[cfg(feature = "serialize")]
impl<T: serde::Serialize> serde::Serialize for ArenaRow<'_, T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.deref().serialize(serializer)
    }
}

impl<T: fmt::Debug> fmt::Debug for ArenaRow<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.deref().fmt(f)
    }
}

#[cfg(feature = "serialize")]
impl<T: oxc_estree::ESTree> oxc_estree::ESTree for ArenaRow<'_, T> {
    fn serialize<S: oxc_estree::Serializer>(&self, serializer: S) {
        self.deref().serialize(serializer);
    }
}

impl<'a, T: Dummy<'a>> Dummy<'a> for ArenaRow<'a, T> {
    fn dummy(allocator: &'a Allocator) -> Self {
        Self::new_in(T::dummy(allocator), &allocator)
    }
}

impl<'a, T: Dummy<'a>> ReplaceWith<'a> for ArenaRow<'a, T> {}

impl<'a, T> FromIn<'a, T> for ArenaRow<'a, T> {
    fn from_in(value: T, allocator: &'a Allocator) -> Self {
        Self::new_in(value, &allocator)
    }
}

impl<'a, T> FromIn<'a, Option<T>> for Option<ArenaRow<'a, T>> {
    fn from_in(value: Option<T>, allocator: &'a Allocator) -> Self {
        let value = value?;
        Some(ArenaRow::new_in(value, &allocator))
    }
}

const CLASSES: usize = 32;

#[derive(Clone, Copy)]
struct Page {
    base: NonNull<u8>,
    key: u32,
    next: u32,
    end: u32,
}

// Only the allocator can append. A page cursor gives no access to initialized
// elements. Moving the allocator transfers ownership of the backing chunks.
// SAFETY: the pointer only addresses the allocator's own uninitialized storage.
unsafe impl Send for Page {}

#[derive(Default)]
pub struct Rows {
    head: Cell<u32>,
    count: Cell<usize>,
    extra: Cell<Option<Page>>,
    ranges: Cell<Option<Page>>,
    pages: [Cell<Option<Page>>; CLASSES],
}

impl Drop for Rows {
    fn drop(&mut self) {
        self.clear();
    }
}

impl Rows {
    fn register(&self, base: NonNull<u8>, stride: usize) -> u32 {
        let mut free = FREE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let key = if free.head == 0 {
            let key = free.next;
            let leaf = &DIRECTORY[key as usize / LEAF];
            leaf.get_or_init(|| std::iter::repeat_with(Entry::default).take(LEAF).collect());
            free.next += 1;
            key
        } else {
            let key = free.head;
            free.head = entry(key).previous.load(Ordering::Relaxed);
            key
        };
        drop(free);
        let page = entry(key);
        page.previous.store(self.head.replace(key), Ordering::Relaxed);
        page.stride.store(u32::try_from(stride).unwrap_or(0), Ordering::Relaxed);
        page.base.store(base.as_ptr(), Ordering::Release);
        self.count.set(self.count.get() + 1);
        key
    }

    // Export the directory alone. Rows and list entries retain their Rust IDs.
    #[cfg(all(feature = "fixed_size", target_pointer_width = "64", target_endian = "little"))]
    pub(crate) fn export(&self, allocator: &Allocator) -> u32 {
        let len = self.count.get();
        let ptr = allocator.alloc_layout(Layout::array::<u32>(1 + len * 3).unwrap()).cast::<u32>();
        let mut key = self.head.get();
        // SAFETY: the allocation holds a length and exactly three words for
        // each page. No row allocation or reset occurs during this loop.
        unsafe {
            ptr.write(u32::try_from(len).unwrap());
            for i in 0..len {
                let page = entry(key);
                let record = ptr.add(1 + i * 3);
                record.write(key);
                record.add(1).write(page.base.load(Ordering::Acquire) as u32);
                record.add(2).write(page.stride.load(Ordering::Relaxed));
                key = page.previous.load(Ordering::Relaxed);
            }
        }
        ptr.as_ptr() as u32
    }

    pub(crate) fn clear(&self) {
        let mut key = self.head.replace(0);
        if key != 0 {
            let mut free = FREE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            while key != 0 {
                let page = entry(key);
                page.base.store(std::ptr::null_mut(), Ordering::Release);
                let previous = page.previous.swap(free.head, Ordering::Relaxed);
                free.head = key;
                key = previous;
            }
            self.count.set(0);
        }
        self.extra.set(None);
        self.ranges.set(None);
        for page in &self.pages {
            page.set(None);
        }
    }

    // Small lists share a word buffer. Each list owns a disjoint interval.
    // Keep the resolved pointer in RawVec so slices and mutable iterators
    // never have to borrow the allocator while traversing a list.
    pub(crate) fn list(&self, allocator: &Allocator, layout: Layout) -> NonNull<u8> {
        assert!(layout.align() <= 8 && (16..=512).contains(&layout.size()));
        let size = u32::try_from(layout.size()).unwrap().next_multiple_of(8);
        let mut page = match self.extra.get() {
            Some(page) if page.end - page.next >= size => page,
            previous => {
                let end = previous.map_or(256, |page| (page.end * 2).min(4096)).max(size);
                let base =
                    allocator.alloc_layout(Layout::from_size_align(end as usize, 8).unwrap());
                Page { base, key: 0, next: 0, end }
            }
        };
        let start = page.next;
        page.next += size;
        self.extra.set(Some(page));
        // SAFETY: start is eight-byte aligned and the entire interval is
        // reserved in the page. The cursor advances before the caller writes.
        unsafe { page.base.add(start as usize) }
    }

    #[inline]
    pub(crate) const fn uses_page(layout: Layout) -> bool {
        let stride = layout.size();
        stride > 0 && stride <= CLASSES * 4 && stride.is_multiple_of(4) && layout.align() <= 8
    }

    #[inline]
    pub(crate) fn insert<T>(&self, allocator: &Allocator, value: T) -> RowId<T> {
        let stride = size_of::<T>();
        // Four-byte classes cover the common AST layouts. Values whose
        // alignment cannot be served by this class get a single-row page.
        if !Self::uses_page(Layout::new::<T>()) {
            let key = self.register(NonNull::from(allocator.alloc(value)).cast(), stride);
            return RowId(NonZeroU32::new(key << 6).unwrap(), PhantomData);
        }
        // Keep eight-aligned range pairs apart from equally sized,
        // four-aligned tagged child IDs, including during cross-arena clones.
        let cursor = if stride == 8 && align_of::<T>() == 8 {
            &self.ranges
        } else {
            &self.pages[stride / 4 - 1]
        };
        let mut page = match cursor.get() {
            Some(page) if page.next < page.end => page,
            previous => Self::grow(allocator, stride, previous),
        };
        let offset = page.next;
        page.next += u32::try_from(stride).unwrap();
        cursor.set(Some(page));
        // SAFETY: the page is aligned to 8, a stride is a multiple of T’s
        // alignment, and next advances by exactly one stride within this allocation.
        // No earlier handle can reach this uninitialized slot.
        unsafe { page.base.add(offset as usize).cast::<T>().write(value) };
        RowId(
            NonZeroU32::new((page.key << 6) | u32::try_from(offset as usize / stride).unwrap())
                .unwrap(),
            PhantomData,
        )
    }

    #[cold]
    fn grow(allocator: &Allocator, stride: usize, previous: Option<Page>) -> Page {
        // Avoid reserving a full page for a rarely encountered layout.
        let count = previous.map_or(2, |page| (page.end as usize / stride * 2).min(64));
        let bytes = count * stride;
        let base = allocator.alloc_layout(Layout::from_size_align(bytes, 8).unwrap());
        Page {
            base,
            key: allocator.rows.register(base, stride),
            next: 0,
            end: u32::try_from(bytes).unwrap(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Allocator, ArenaRow, RowId};
    use crate::{CloneIn, GetAddress};

    #[test]
    fn separate_arenas_and_concurrent_borrows() {
        let left = Allocator::default();
        let right = Allocator::default();
        let mut a = ArenaRow::new_in(10_u64, &&left);
        let mut b = ArenaRow::new_in(20_u64, &&right);
        assert_ne!(ArenaRow::row_id(&a).page(), ArenaRow::row_id(&b).page());
        std::mem::swap(&mut a, &mut b);
        std::thread::scope(|scope| {
            scope.spawn(|| {
                let mut temp = Allocator::default();
                for i in 0..8_u64 {
                    let mut row = ArenaRow::new_in(i, &&temp);
                    *row += *a;
                    assert_eq!(row.unbox(), 20 + i);
                    temp.reset();
                }
            });
            assert_eq!(*ArenaRow::view(&b).get(), 10);
        });
    }

    #[test]
    fn lists_share_pages_and_grow_independently() {
        let mut allocator = Allocator::default();
        for _ in 0..2 {
            allocator.reset();
            let mut left = crate::Vec::with_capacity_in(4, &&allocator);
            let mut right = crate::Vec::with_capacity_in(4, &&allocator);
            left.extend(0..4_u32);
            right.extend(4..8_u32);
            assert_eq!(right.as_ptr().addr(), left.as_ptr().addr() + 16);
            left.extend(4..1024);
            assert!(left.iter().copied().eq(0..1024));
            assert_eq!(right.as_slice(), &[4, 5, 6, 7]);
        }
    }

    #[test]
    fn handles_survive_growth_moves_and_reset() {
        assert_eq!(size_of::<RowId<u64>>(), 4);
        assert_eq!(size_of::<ArenaRow<u64>>(), 4);
        assert_eq!(size_of::<Option<ArenaRow<u64>>>(), 4);
        let mut allocator = Allocator::default();
        for _ in 0..2 {
            allocator.reset();
            let mut first = ArenaRow::new_in(11_u64, &&allocator);
            let mut second = ArenaRow::new_in(22_u64, &&allocator);
            assert_eq!(ArenaRow::row_id(&first).slot(), 0);
            assert_eq!(ArenaRow::row_id(&second).slot(), 1);
            assert_ne!(first.address(), second.address());
            let address = first.address();
            let borrowed = first.as_mut();
            for i in 0..256_u64 {
                assert_eq!(ArenaRow::new_in(i, &&allocator).unbox(), i);
            }
            *borrowed += 1;
            std::mem::swap(&mut first, &mut second);
            assert_eq!(second.address(), address);
            assert_eq!(first.unbox(), 22);
            let other = Allocator::default();
            let cloned = second.clone_in(&other);
            assert_ne!(cloned.address(), second.address());
            assert_eq!(cloned.unbox(), 12);
            assert_eq!(second.unbox(), 12);
        }
    }
}
