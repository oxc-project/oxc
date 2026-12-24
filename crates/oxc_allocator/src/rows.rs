//! Fixed-stride pages for indexed arena children.
//!
//! Pages never move. After a page fills only the allocator's append cursor
//! changes. Existing handles still resolve against the original page, even
//! when a transform grows the arena or moves a handle to another parent.

use std::{
    alloc::Layout,
    cell::{Cell, OnceCell},
    fmt,
    marker::PhantomData,
    num::NonZeroU32,
    ops::{Deref, DerefMut},
    ptr::NonNull,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicPtr, Ordering},
    },
};

use crate::{Allocator, Dummy, FromIn, GetAllocator, ReplaceWith};

// The upper 16 bits distinguish live segments, including handles moved
// between arenas. Implicit dereferences and foreign edges use the global fallback.
const SEGMENTS: usize = 1 << 16;
const PAGES: u32 = 1024;
static DIRECTORY: [AtomicPtr<Segment>; SEGMENTS] =
    [const { AtomicPtr::new(std::ptr::null_mut()) }; SEGMENTS];
static FREE: Mutex<Free> = Mutex::new(Free { head: 0, next: 1, links: [0; SEGMENTS] });

struct Free {
    head: u32,
    next: u32,
    links: [u16; SEGMENTS],
}

// The arena owns the first segment directly. Allocate a sparse local
// directory only when a program reaches a second segment. The high and
// low bytes of the lease select a leaf and entry. An arena may append
// segments while another thread reads a previously detached child, so
// publish new leaves once and their entries individually.
type Leaf = [AtomicPtr<Segment>; 256];
type Index = [OnceLock<Box<Leaf>>; 256];

struct Store {
    first: Segment,
    index: OnceLock<Box<Index>>,
}

impl Store {
    fn new() -> Box<Self> {
        Box::new(Self { first: Segment::new(), index: OnceLock::new() })
    }

    fn entry(&self, key: u32) -> &AtomicPtr<Segment> {
        let index = self.index.get_or_init(|| Box::new([const { OnceLock::new() }; 256]));
        let leaf = index[(key >> 8) as usize]
            .get_or_init(|| Box::new([const { AtomicPtr::new(std::ptr::null_mut()) }; 256]));
        &leaf[(key & 255) as usize]
    }

    #[inline]
    fn find(&self, key: u32) -> Option<&Segment> {
        if self.first.key.get() == key {
            return Some(&self.first);
        }
        let leaf = self.index.get()?[(key >> 8) as usize].get()?;
        let ptr = leaf[(key & 255) as usize].load(Ordering::Acquire);
        // SAFETY: a non-null entry belongs to this store. The arena can
        // only clear or drop it after the last borrow of this store ends.
        unsafe { ptr.as_ref() }
    }
}

// The allocator owns these stable directory segments. Node payloads are
// allocated exclusively in its bump arena. Keeping the directory separate
// means CloneIn can still size the arena from the cloned payloads alone.
struct Segment {
    bases: [Cell<Option<NonNull<u8>>>; PAGES as usize],
    strides: [Cell<u32>; PAGES as usize],
    next: OnceCell<Box<Self>>,
    key: Cell<u32>,
    owner: Cell<Option<NonNull<Store>>>,
}

// SAFETY: segments move only with an exclusively owned allocator. They
// contain only its own page addresses and do not grant access to nodes.
unsafe impl Send for Segment {}

impl Segment {
    fn new() -> Self {
        Self {
            bases: [const { Cell::new(None) }; PAGES as usize],
            strides: [const { Cell::new(0) }; PAGES as usize],
            next: OnceCell::new(),
            key: Cell::new(0),
            owner: Cell::new(None),
        }
    }

    #[inline]
    fn base(&self, page: u32) -> NonNull<u8> {
        self.bases[(page % PAGES) as usize].get().unwrap()
    }
}

impl Drop for Segment {
    fn drop(&mut self) {
        // Avoid recursive destruction even for very large programs.
        let mut next = self.next.take();
        while let Some(mut segment) = next {
            next = segment.next.take();
        }
    }
}

/// Borrowed directory for a program or subtree. The context alone cannot
/// access a row. Each lookup also requires its unique live owner.
#[derive(Clone, Copy, Default)]
pub struct RowContext<'a> {
    segment: Option<&'a Segment>,
    key: u32,
}

impl<'a> RowContext<'a> {
    #[inline]
    fn base<T>(self, row: &ArenaRow<'_, T>) -> NonNull<u8> {
        let page = row.index.page();
        let key = page / PAGES;
        if self.key == key
            && let Some(segment) = self.segment
        {
            return segment.base(page);
        }
        self.other(key).unwrap_or_else(|| ArenaRow::segment(row)).base(page)
    }

    fn other(self, key: u32) -> Option<&'a Segment> {
        let ptr = self.segment?.owner.get()?;
        // SAFETY: the segment and store are stable for the same lease.
        // The owner pointer is initialized before publishing the segment.
        unsafe { ptr.as_ref() }.find(key)
    }

    /// Resolve a shared view with the lifetime of the edge borrow.
    #[inline]
    pub fn read<'r, T>(self, row: &'r ArenaRow<'_, T>) -> &'r T {
        RowView { base: self.base(row), index: row.index.slot() as usize, borrow: PhantomData }
            .get()
    }

    /// Resolve an exclusive view. The context carries no permission to
    /// mutate another slot and can be reused for disjoint children.
    #[inline]
    pub fn write<'r, T>(self, row: &'r mut ArenaRow<'_, T>) -> &'r mut T {
        // SAFETY: the ID belongs to a live owner borrowed exclusively.
        unsafe { self.base(row).cast::<T>().add(row.index.slot() as usize).as_mut() }
    }
}

impl Allocator {
    /// Borrow the current directory without looking up individual row IDs.
    #[inline]
    pub fn row_context(&self) -> RowContext<'_> {
        let store = self.rows.store.get_or_init(Store::new);
        RowContext { segment: Some(&store.first), key: store.first.key.get() }
    }
}

/// Typed storage identity, valid only while its owner is live. Reset or
/// dropping an arena may recycle page keys. Semantic IDs are independent.
#[repr(transparent)]
pub struct RowId<T>(NonZeroU32, PhantomData<fn() -> T>);

impl<T> RowId<T> {
    /// Compare storage identity across typed variants without resolving their payloads.
    /// The key does not grant access to a row and may be reused after arena reset.
    #[inline]
    pub const fn key(&self) -> NonZeroU32 {
        self.0
    }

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

    #[inline]
    fn segment(row: &Self) -> &'a Segment {
        let key = row.index.page() / PAGES;
        // SAFETY: the arena lifetime on this non-forgeable owner keeps
        // its lease alive. Slots are immutable after publication, even
        // when another thread appends to a different slot in this segment.
        unsafe { &*DIRECTORY[key as usize].load(Ordering::Acquire) }
    }

    /// Borrow the owning context even if this child was moved.
    #[inline]
    pub fn context(row: &Self) -> RowContext<'a> {
        RowContext { segment: Some(Self::segment(row)), key: row.index.page() / PAGES }
    }

    /// Resolve an ID for the duration of a borrow.
    #[inline]
    pub fn view(row: &Self) -> RowView<'_, T> {
        let base = Self::segment(row).base(row.index.page());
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
struct RowCursor {
    ptr: NonNull<u8>,
    id: u32,
    remaining: u32,
}

#[derive(Clone, Copy)]
struct ListPage {
    base: NonNull<u8>,
    next: u32,
    end: u32,
}

// Only the allocator can append. A page cursor gives no access to initialized
// elements. Moving the allocator transfers ownership of the backing chunks.
// SAFETY: the pointer only addresses the allocator's own uninitialized storage.
unsafe impl Send for RowCursor {}
// SAFETY: like a row cursor, a list page moves only with its allocator.
unsafe impl Send for ListPage {}

#[derive(Clone, Copy)]
struct Tail(NonNull<Segment>);

// SAFETY: this cursor moves only with its owner. A boxed store stays put.
unsafe impl Send for Tail {}

#[derive(Default)]
pub struct Rows {
    store: OnceCell<Box<Store>>,
    tail: Cell<Option<Tail>>,
    count: Cell<usize>,
    extra: Cell<Option<ListPage>>,
    ranges: Cell<Option<RowCursor>>,
    pages: [Cell<Option<RowCursor>>; CLASSES],
}

impl Drop for Rows {
    fn drop(&mut self) {
        self.clear();
    }
}

impl Rows {
    #[cold]
    fn lease(&self) -> &Segment {
        let store = self.store.get_or_init(Store::new);
        let segment = if let Some(tail) = self.tail.get() {
            // SAFETY: the cursor points into the owned chain until clear.
            let tail = unsafe { tail.0.as_ref() };
            &**tail.next.get_or_init(|| Box::new(Segment::new()))
        } else {
            &store.first
        };
        let mut free = FREE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let key = if free.head == 0 {
            let key = free.next;
            assert!((key as usize) < SEGMENTS, "arena row segment limit exceeded");
            free.next += 1;
            key
        } else {
            let key = free.head;
            free.head = u32::from(free.links[key as usize]);
            key
        };
        drop(free);
        segment.owner.set(Some(NonNull::from(&**store)));
        segment.key.set(key);
        let ptr = NonNull::from(segment);
        if self.tail.replace(Some(Tail(ptr))).is_some() {
            store.entry(key).store(ptr.as_ptr(), Ordering::Release);
        }
        DIRECTORY[key as usize].store(ptr.as_ptr(), Ordering::Release);
        segment
    }

    fn register(&self, base: NonNull<u8>, stride: usize) -> u32 {
        let n = self.count.get();
        let page = u32::try_from(n % PAGES as usize).unwrap();
        let segment = if page == 0 {
            self.lease()
        } else {
            // SAFETY: registration always starts a segment at page zero.
            unsafe { self.tail.get().unwrap().0.as_ref() }
        };
        let key = segment.key.get();
        segment.bases[page as usize].set(Some(base));
        segment.strides[page as usize].set(u32::try_from(stride).unwrap_or(0));
        self.count.set(n + 1);
        key * PAGES + page
    }

    // Export the directory alone. Rows and list entries retain their Rust IDs.
    #[cfg(all(feature = "fixed_size", target_pointer_width = "64", target_endian = "little"))]
    pub(crate) fn export(&self, allocator: &Allocator) -> u32 {
        let len = self.count.get();
        let ptr = allocator.alloc_layout(Layout::array::<u32>(1 + len * 3).unwrap()).cast::<u32>();
        let mut next = self.store.get().map(|store| &store.first);
        // SAFETY: the allocation holds a length and exactly three words for
        // each page. No row allocation or reset occurs during this loop.
        unsafe {
            ptr.write(u32::try_from(len).unwrap());
            for start in (0..len).step_by(PAGES as usize) {
                let segment = next.unwrap();
                let key = segment.key.get();
                for i in start..len.min(start + PAGES as usize) {
                    let page = u32::try_from(i - start).unwrap();
                    let record = ptr.add(1 + i * 3);
                    record.write(key * PAGES + page);
                    record.add(1).write(segment.base(page).as_ptr() as u32);
                    record.add(2).write(segment.strides[page as usize].get());
                }
                next = segment.next.get().map(AsRef::as_ref);
            }
        }
        ptr.as_ptr() as u32
    }

    pub(crate) fn clear(&self) {
        if self.tail.take().is_some() {
            let store = self.store.get().unwrap();
            let mut free = FREE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let mut segment = &store.first;
            for i in (0..self.count.replace(0)).step_by(PAGES as usize) {
                if i != 0 {
                    segment = segment.next.get().unwrap();
                }
                let key = segment.key.replace(0);
                if i != 0 {
                    store.entry(key).store(std::ptr::null_mut(), Ordering::Relaxed);
                }
                DIRECTORY[key as usize].store(std::ptr::null_mut(), Ordering::Release);
                free.links[key as usize] = u16::try_from(free.head).unwrap();
                free.head = key;
            }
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
                ListPage { base, next: 0, end }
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
            Some(page) if page.remaining != 0 => page,
            previous => Self::grow(allocator, stride, previous),
        };
        let base = page.ptr;
        let id = page.id;
        // SAFETY: grow reserves an aligned allocation for the whole page. Every
        // successful advance consumes one previously uninitialized slot and
        // moves the cursor at most one past the last byte of the allocation.
        page.ptr = unsafe { base.add(stride) };
        page.id = id.wrapping_add(1);
        page.remaining -= 1;
        cursor.set(Some(page));
        // SAFETY: the reserved slot is unique and its page has a nonzero key.
        unsafe { base.cast::<T>().write(value) };
        RowId(NonZeroU32::new(id).unwrap(), PhantomData)
    }

    #[cold]
    fn grow(allocator: &Allocator, stride: usize, previous: Option<RowCursor>) -> RowCursor {
        // Avoid reserving a full page for a rarely encountered layout.
        // Only exhausted cursors arrive here. The last ID's low six bits
        // give the last slot even when advancing past u32::MAX wrapped.
        let count = previous.map_or(2, |page| {
            let last_slot = page.id.wrapping_sub(1) as usize % 64;
            ((last_slot + 1) * 2).min(64)
        });
        let bytes = count * stride;
        let base = allocator.alloc_layout(Layout::from_size_align(bytes, 8).unwrap());
        RowCursor {
            ptr: base,
            id: allocator.rows.register(base, stride) << 6,
            remaining: u32::try_from(count).unwrap(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Allocator, ArenaRow, RowId};
    use crate::{CloneIn, GetAddress};

    #[test]
    fn views_follow_owners_across_segments_and_arenas() {
        let mut left = Allocator::default();
        let right = Allocator::default();
        for _ in 0..2 {
            let mut a = ArenaRow::new_in(12_u8, &&left);
            let mut b = ArenaRow::new_in(17_u8, &&right);
            let context = left.row_context();
            assert_eq!(*context.read(&a), 12);
            *context.write(&mut a) = 13;
            std::mem::swap(&mut a, &mut b);
            assert_eq!(*context.read(&b), 13);
            *context.write(&mut a) = 18;
            assert_eq!(*right.row_context().read(&a), 18);
            // Single-byte values each occupy their own page.
            for _ in 1..super::PAGES {
                let _ = ArenaRow::new_in(1_u8, &&left);
            }
            let mut extra = ArenaRow::new_in(21_u8, &&left);
            let extra_context = ArenaRow::context(&extra);
            assert_ne!(context.key, extra_context.key);
            assert!(context.other(extra_context.key).is_some());
            assert!(extra_context.other(context.key).is_some());
            assert!(context.other(right.row_context().key).is_none());
            *context.write(&mut extra) += 1;
            assert_eq!(*left.row_context().read(&extra), 22);
            assert_eq!(*context.read(&b), 13);
            left.reset();
        }
    }

    #[test]
    fn early_views_and_detached_edges_reach_the_whole_store() {
        let mut arena = Allocator::default();
        for _ in 0..2 {
            let early = arena.row_context();
            let first = ArenaRow::new_in(42_u8, &&arena);
            let mut middle = ArenaRow::new_in(0_u8, &&arena);
            for _ in 2..=super::PAGES {
                middle = ArenaRow::new_in(0_u8, &&arena);
            }
            let second = ArenaRow::context(&middle);
            assert!(early.other(second.key).is_some());
            *early.write(&mut middle) = 17;
            let last = std::thread::scope(|scope| {
                scope.spawn(|| {
                    let detached = ArenaRow::context(&middle);
                    assert_eq!(*detached.read(&first), 42);
                });
                for _ in 1..super::PAGES {
                    let _ = ArenaRow::new_in(0_u8, &&arena);
                }
                ArenaRow::new_in(31_u8, &&arena)
            });
            let third = ArenaRow::context(&last);
            assert!(second.other(third.key).is_some());
            assert!(third.other(second.key).is_some());
            assert_eq!(*second.read(&last), 31);
            assert_eq!(*third.read(&middle), 17);
            arena.reset();
        }
    }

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
    fn packed_ids_follow_non_power_of_two_strides() {
        let mut allocator = Allocator::default();
        for _ in 0..2 {
            allocator.reset();
            let mut rows = std::vec::Vec::new();
            for count in [2, 4, 8, 16, 32, 64, 64] {
                for slot in 0..count {
                    let row = ArenaRow::new_in([slot; 3], &&allocator);
                    assert_eq!(ArenaRow::row_id(&row).slot(), slot);
                    rows.push(row);
                }
            }
            for row in rows {
                assert_eq!(*row, [ArenaRow::row_id(&row).slot(); 3]);
            }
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
