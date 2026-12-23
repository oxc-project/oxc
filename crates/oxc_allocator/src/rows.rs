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
    ops::{Deref, DerefMut},
    ptr::NonNull,
};

use crate::{Allocator, Dummy, FromIn, GetAllocator, ReplaceWith};

/// Typed byte index within a fixed-stride page. Only the owning handle can
/// resolve it. This index is independent of the program's semantic node IDs.
#[repr(transparent)]
pub struct RowId<T>(u32, PhantomData<fn() -> T>);

impl<T> RowId<T> {
    /// Offset in bytes from the page base.
    #[inline]
    pub const fn offset(self) -> u32 {
        self.0
    }
}

/// Unique owner of a row in an arena page. Moving the handle preserves node
/// identity. Borrowing it gives access to exactly one row, never its siblings.
///
/// Four-byte packing lets the handle fit alongside an enum discriminant in
/// 16 bytes on 64-bit platforms. The raw transfer readers use this layout.
#[repr(C, packed(4))]
pub struct ArenaRow<'a, T> {
    base: NonNull<u8>,
    index: RowId<T>,
    marker: PhantomData<(&'a (), T)>,
}

// SAFETY: an owner can only access its own initialized slot. It has no access
// to the allocator's append cursor or to any other slot on the same page.
unsafe impl<T: Send> Send for ArenaRow<'_, T> {}
// SAFETY: sharing a handle grants only shared access to its own T.
unsafe impl<T: Sync> Sync for ArenaRow<'_, T> {}

impl<'a, T> ArenaRow<'a, T> {
    /// Append a node to its layout class.
    #[inline]
    pub fn new_in(value: T, allocator: &impl GetAllocator<'a>) -> Self {
        const { assert!(!std::mem::needs_drop::<T>(), "Cannot allocate Drop type in arena") };
        let allocator = allocator.allocator();
        let (base, offset) = allocator.rows.insert(allocator, value);
        Self { base: base.cast(), index: RowId(offset, PhantomData), marker: PhantomData }
    }

    /// Obtain a page-local index. Offsets may repeat across pages.
    #[inline]
    pub fn row_id(row: &Self) -> RowId<T> {
        RowId(row.index.0, PhantomData)
    }

    #[inline]
    pub(crate) fn resolve(&self) -> NonNull<T> {
        // SAFETY: only insert constructs these pairs. A page cannot be
        // released or reused for the lifetime of the owning handle.
        unsafe { self.base.add(self.index.0 as usize).cast() }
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
        // SAFETY: this row was initialized before the handle was returned.
        unsafe { self.resolve().as_ref() }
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
    next: u32,
    end: u32,
}

// Only the allocator can append. A page cursor gives no access to initialized
// elements. Moving the allocator transfers ownership of the backing chunks.
// SAFETY: the pointer only addresses the allocator's own uninitialized storage.
unsafe impl Send for Page {}

#[derive(Default)]
pub struct Rows {
    extra: Cell<Option<Page>>,
    pages: [Cell<Option<Page>>; CLASSES],
}

impl Rows {
    pub(crate) fn clear(&self) {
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
                Page { base, next: 0, end }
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
        stride > 0 && stride <= CLASSES * 8 && stride.is_multiple_of(8) && layout.align() <= 8
    }

    #[inline]
    pub(crate) fn insert<T>(&self, allocator: &Allocator, value: T) -> (NonNull<T>, u32) {
        let stride = size_of::<T>();
        // Eight-byte classes cover the common AST layouts. Values whose
        // alignment cannot be served by this class get a single-row page.
        if !Self::uses_page(Layout::new::<T>()) {
            return (NonNull::from(allocator.alloc(value)), 0);
        }
        let cursor = &self.pages[stride / 8 - 1];
        let mut page = match cursor.get() {
            Some(page) if page.next < page.end => page,
            previous => Self::grow(allocator, stride, previous),
        };
        let offset = page.next;
        page.next += u32::try_from(stride).unwrap();
        cursor.set(Some(page));
        // SAFETY: the page is aligned to 8, every stride is a multiple of
        // 8, and next advances by exactly one stride within this allocation.
        // No earlier handle can reach this uninitialized slot.
        unsafe { page.base.add(offset as usize).cast::<T>().write(value) };
        (page.base.cast(), offset)
    }

    #[cold]
    fn grow(allocator: &Allocator, stride: usize, previous: Option<Page>) -> Page {
        // Avoid reserving a full page for a rarely encountered layout.
        let count = previous.map_or(2, |page| (page.end as usize / stride * 2).min(64));
        let bytes = count * stride;
        let base = allocator.alloc_layout(Layout::from_size_align(bytes, 8).unwrap());
        Page { base, next: 0, end: u32::try_from(bytes).unwrap() }
    }
}

#[cfg(test)]
mod tests {
    use super::{Allocator, ArenaRow, RowId};
    use crate::{CloneIn, GetAddress};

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
        let mut allocator = Allocator::default();
        for _ in 0..2 {
            allocator.reset();
            let mut first = ArenaRow::new_in(11_u64, &&allocator);
            let mut second = ArenaRow::new_in(22_u64, &&allocator);
            assert_eq!(ArenaRow::row_id(&first).offset(), 0);
            assert_eq!(ArenaRow::row_id(&second).offset(), 8);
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
