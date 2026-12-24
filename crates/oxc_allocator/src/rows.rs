//! Word-addressed storage for indexed arena children.
//!
//! Pages never move. After a page fills only the allocator's append cursor
//! changes. Existing handles still resolve against the original page, even
//! when a transform grows the arena or moves a handle to another parent.

use std::{
    alloc::Layout,
    cell::{Cell, OnceCell, RefCell},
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

// A lease names a stable slab, and the low half of the ID is a word
// offset in that slab. A zero lease is reserved for Option's niche.
// Standalone owners and cross-arena moves require a way to recover the
// directory without a program. Ordinary reads only need the local store.
const KEYS: usize = 1 << 16;
const WORD: usize = 4;
const MAX_BYTES: usize = KEYS * WORD;
static BASES: [AtomicPtr<u8>; KEYS] = [const { AtomicPtr::new(std::ptr::null_mut()) }; KEYS];
static OWNERS: [AtomicPtr<Store>; KEYS] = [const { AtomicPtr::new(std::ptr::null_mut()) }; KEYS];
static FREE: Mutex<Free> = Mutex::new(Free { head: 0, next: 1, links: [0; KEYS] });

struct Free {
    head: u16,
    next: u32,
    links: [u16; KEYS],
}

// A detached edge can be read on another thread while the allocator
// appends a different slab. Publish each slot once per lease. The common
// prefix indexes the embedded leaf directly. The rest use a sparse radix
// index, so large or interleaved programs don't need the global registry.
type Leaf = [AtomicPtr<u8>; 256];
type Index = [OnceLock<Box<Leaf>>; 256];

struct Store {
    local: Leaf,
    prefix: Cell<u32>,
    extra: OnceLock<Box<Index>>,
}

impl Store {
    fn new() -> Box<Self> {
        Box::new(Self {
            local: [const { AtomicPtr::new(std::ptr::null_mut()) }; 256],
            prefix: Cell::new(0),
            extra: OnceLock::new(),
        })
    }

    fn entry(&self, key: u32) -> &AtomicPtr<u8> {
        let prefix = key >> 8;
        let leaf = if prefix == self.prefix.get() {
            &self.local
        } else {
            let index = self.extra.get_or_init(|| Box::new([const { OnceLock::new() }; 256]));
            index[prefix as usize]
                .get_or_init(|| Box::new([const { AtomicPtr::new(std::ptr::null_mut()) }; 256]))
        };
        &leaf[(key & 255) as usize]
    }

    #[inline]
    fn find(&self, key: u32) -> Option<NonNull<u8>> {
        let prefix = key >> 8;
        let leaf = if prefix == self.prefix.get() {
            &self.local
        } else {
            self.extra.get()?[prefix as usize].get()?
        };
        NonNull::new(leaf[(key & 255) as usize].load(Ordering::Acquire))
    }
}

/// Borrowed directory for a program or subtree. The context alone cannot
/// access a row. Each lookup also requires its unique live owner.
#[derive(Clone, Copy, Default)]
pub struct RowContext<'a> {
    store: Option<&'a Store>,
}

impl RowContext<'_> {
    #[inline]
    fn base<T>(self, row: &ArenaRow<'_, T>) -> NonNull<u8> {
        if let Some(store) = self.store
            && let Some(base) = store.find(row.index.page())
        {
            return base;
        }
        ArenaRow::detached_base(row)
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
        unsafe { self.base(row).add(row.index.slot() as usize * WORD).cast::<T>().as_mut() }
    }
}

impl Allocator {
    /// Borrow the current directory without looking up individual row IDs.
    #[inline]
    pub fn row_context(&self) -> RowContext<'_> {
        let store = self.rows.store.get_or_init(Store::new);
        RowContext { store: Some(store) }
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

    /// Word offset within the borrowed page.
    #[inline]
    pub const fn slot(&self) -> u32 {
        self.0.get() & 0xffff
    }

    /// Directory key for this page.
    #[inline]
    pub const fn page(&self) -> u32 {
        self.0.get() >> 16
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
        // SAFETY: only a live owner can construct a view. The offset is measured in
        // words from the stable base used when inserting this exact T.
        unsafe { self.base.add(self.index * WORD).cast::<T>() }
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
    fn detached_base(row: &Self) -> NonNull<u8> {
        let ptr = BASES[row.index.page() as usize].load(Ordering::Acquire);
        // SAFETY: the non-forgeable owner keeps this published lease alive.
        unsafe { NonNull::new_unchecked(ptr) }
    }

    /// Borrow the owning context even if this child was moved.
    #[inline]
    pub fn context(row: &Self) -> RowContext<'a> {
        let ptr = OWNERS[row.index.page() as usize].load(Ordering::Acquire);
        // SAFETY: the boxed store is stable and lives as long as the lease.
        // The owning allocator cannot reset while a handle is borrowed.
        RowContext { store: Some(unsafe { &*ptr }) }
    }

    /// Resolve an ID for the duration of a borrow.
    #[inline]
    pub fn view(row: &Self) -> RowView<'_, T> {
        let base = Self::detached_base(row);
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

// Keep spans apart from four-aligned tag/ID pairs. Separate the
// four-byte strides that would misalign an eight-byte payload.
const CLASSES: usize = 3;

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

#[derive(Default)]
pub struct Rows {
    store: OnceCell<Box<Store>>,
    // Only allocation, raw transfer and reset access this list.
    leases: RefCell<Vec<u16>>,
    extra: Cell<Option<ListPage>>,
    pages: [Cell<Option<RowCursor>>; CLASSES],
    first_size: [Cell<usize>; CLASSES],
}

impl Drop for Rows {
    fn drop(&mut self) {
        self.clear();
    }
}

impl Rows {
    #[cold]
    fn register(&self, base: NonNull<u8>) -> u32 {
        let store = self.store.get_or_init(Store::new);
        let mut leases = self.leases.borrow_mut();
        let mut free = FREE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let key = if free.head == 0 {
            let key = u16::try_from(free.next).expect("arena row slab limit exceeded");
            free.next += 1;
            key
        } else {
            let key = free.head;
            free.head = free.links[key as usize];
            key
        };
        drop(free);
        let page = u32::from(key);
        if leases.is_empty() {
            // Immutable until all handles and borrowed contexts expire.
            store.prefix.set(page >> 8);
        }
        leases.push(key);
        store.entry(page).store(base.as_ptr(), Ordering::Release);
        OWNERS[key as usize].store(std::ptr::from_ref(&**store).cast_mut(), Ordering::Release);
        BASES[key as usize].store(base.as_ptr(), Ordering::Release);
        page
    }

    // Export just the slab keys and buffer-relative bases. No row conversion.
    #[cfg(all(feature = "fixed_size", target_pointer_width = "64", target_endian = "little"))]
    pub(crate) fn export(&self, allocator: &Allocator) -> u32 {
        let leases = self.leases.borrow();
        let ptr = allocator
            .alloc_layout(Layout::array::<u32>(1 + leases.len() * 2).unwrap())
            .cast::<u32>();
        // SAFETY: one length and two words per lease. Allocating this table
        // cannot append a slab. Raw transfer uses a 4 GiB aligned buffer.
        unsafe {
            ptr.write(u32::try_from(leases.len()).unwrap());
            for (i, &key) in leases.iter().enumerate() {
                let key = u32::from(key);
                let base = self.store.get().unwrap().find(key).unwrap();
                ptr.add(1 + i * 2).write(key);
                ptr.add(2 + i * 2).write(base.as_ptr() as u32);
            }
        }
        ptr.as_ptr() as u32
    }

    pub(crate) fn clear(&self) {
        let mut leases = self.leases.borrow_mut();
        if !leases.is_empty() {
            let store = self.store.get().unwrap();
            let mut free = FREE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            for key in leases.drain(..).rev() {
                store.entry(u32::from(key)).store(std::ptr::null_mut(), Ordering::Relaxed);
                BASES[key as usize].store(std::ptr::null_mut(), Ordering::Release);
                OWNERS[key as usize].store(std::ptr::null_mut(), Ordering::Release);
                free.links[key as usize] = free.head;
                free.head = key;
            }
        }
        self.extra.set(None);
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
        layout.size() > 0 && layout.size() <= MAX_BYTES && layout.align() <= 8
    }

    #[inline]
    pub(crate) fn insert<T>(&self, allocator: &Allocator, value: T) -> RowId<T> {
        if !Self::uses_page(Layout::new::<T>()) {
            let key = self.register(NonNull::from(allocator.alloc(value)).cast());
            return RowId(NonZeroU32::new(key << 16).unwrap(), PhantomData);
        }
        let stride = size_of::<T>().next_multiple_of(WORD);
        let class = if stride == 8 && align_of::<T>() == 8 {
            2
        } else {
            usize::from(!stride.is_multiple_of(8))
        };
        let cursor = &self.pages[class];
        let mut page = match cursor.get() {
            Some(page) if page.remaining >= u32::try_from(stride).unwrap() => page,
            previous => self.grow(allocator, class, stride, previous),
        };
        let base = page.ptr;
        let id = page.id;
        // SAFETY: every advance is within this allocation or one past it.
        // All rows in this class preserve their required alignment.
        page.ptr = unsafe { base.add(stride) };
        page.id = id.wrapping_add(u32::try_from(stride / WORD).unwrap());
        page.remaining -= u32::try_from(stride).unwrap();
        cursor.set(Some(page));
        // SAFETY: this aligned interval is uniquely reserved for value.
        unsafe { base.cast::<T>().write(value) };
        RowId(NonZeroU32::new(id).unwrap(), PhantomData)
    }

    #[cold]
    fn grow(
        &self,
        allocator: &Allocator,
        class: usize,
        stride: usize,
        previous: Option<RowCursor>,
    ) -> RowCursor {
        // Charge each slab twice the bytes appended since its predecessor's
        // first row, including the new row. This bounds all reserved space
        // by twice the sum of strides, even with varying sizes. Subtract one
        // before masking to recover the end of a completely full slab.
        let prior = previous.map_or(0, |page| {
            let used = ((page.id.wrapping_sub(1) as usize & 0xffff) + 1) * WORD;
            used - self.first_size[class].get()
        });
        self.first_size[class].set(stride);
        let bytes = (2 * (prior + stride)).min(MAX_BYTES);
        let base = allocator.alloc_layout(Layout::from_size_align(bytes, 8).unwrap());
        RowCursor {
            ptr: base,
            id: self.register(base) << 16,
            remaining: u32::try_from(bytes).unwrap(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Allocator, ArenaRow, RowId};
    use crate::{CloneIn, GetAddress};

    #[test]
    fn sparse_index_distinguishes_identical_low_bytes() {
        let store = super::Store::new();
        let mut values = [0_u8, 1];
        let [a, b] = values.each_mut().map(std::ptr::NonNull::from);
        store.entry(7).store(a.as_ptr(), super::Ordering::Release);
        store.entry(0x1207).store(b.as_ptr(), super::Ordering::Release);
        assert_eq!(store.find(7), Some(a));
        assert_eq!(store.find(0x1207), Some(b));
        assert_eq!(store.find(0x3407), None);
    }

    #[test]
    fn mixed_strides_preserve_alignment_and_word_offsets() {
        let arena = Allocator::default();
        let rows = arena.row_context();
        let a = ArenaRow::new_in([1_u64; 5], &&arena);
        let mut b = ArenaRow::new_in([2_u64; 3], &&arena);
        let c = ArenaRow::new_in([3_u32; 4], &&arena);
        assert_eq!(ArenaRow::row_id(&a).page(), ArenaRow::row_id(&c).page());
        assert_eq!(ArenaRow::row_id(&b).slot(), 10);
        assert_eq!(ArenaRow::row_id(&c).slot(), 16);
        rows.write(&mut b)[2] = 9;
        let d = ArenaRow::new_in([4_u64; 3], &&arena);
        assert_ne!(ArenaRow::row_id(&d).page(), ArenaRow::row_id(&c).page());
        assert_eq!(*rows.read(&a), [1; 5]);
        assert_eq!(*b, [2, 2, 9]);
        assert_eq!(*rows.read(&c), [3; 4]);
        assert_eq!(*d, [4; 3]);
    }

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
            let _ = ArenaRow::new_in(1_u8, &&left);
            let mut extra = ArenaRow::new_in(21_u8, &&left);
            let extra_context = ArenaRow::context(&extra);
            let key = ArenaRow::row_id(&extra).page();
            assert!(context.store.unwrap().find(key).is_some());
            assert!(extra_context.store.unwrap().find(ArenaRow::row_id(&b).page()).is_some());
            assert!(context.store.unwrap().find(ArenaRow::row_id(&a).page()).is_none());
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
            let _ = ArenaRow::new_in(0_u8, &&arena);
            let mut middle = ArenaRow::new_in(0_u8, &&arena);
            let second = ArenaRow::context(&middle);
            assert!(early.store.unwrap().find(ArenaRow::row_id(&middle).page()).is_some());
            *early.write(&mut middle) = 17;
            let last = std::thread::scope(|scope| {
                scope.spawn(|| {
                    let detached = ArenaRow::context(&middle);
                    assert_eq!(*detached.read(&first), 42);
                });
                for _ in 1..4 {
                    let _ = ArenaRow::new_in(0_u8, &&arena);
                }
                ArenaRow::new_in(31_u8, &&arena)
            });
            let third = ArenaRow::context(&last);
            assert!(second.store.unwrap().find(ArenaRow::row_id(&last).page()).is_some());
            assert!(third.store.unwrap().find(ArenaRow::row_id(&middle).page()).is_some());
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
            for count in [2, 4, 8, 16, 32, 64, 128] {
                for slot in 0..count {
                    let row = ArenaRow::new_in([slot; 3], &&allocator);
                    assert_eq!(ArenaRow::row_id(&row).slot(), slot * 3);
                    rows.push(row);
                }
            }
            for row in rows {
                assert_eq!(*row, [ArenaRow::row_id(&row).slot() / 3; 3]);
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
            assert_eq!(ArenaRow::row_id(&second).slot(), 2);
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
