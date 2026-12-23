// All methods just delegate to `Arena`'s methods
#![expect(clippy::inline_always)]

use std::{
    alloc::{Layout, handle_alloc_error},
    ptr::NonNull,
};

use allocator_api2::alloc::Allocator;

use crate::arena::Arena;

/// Trait describing an allocator.
///
/// It's a simpler version of `allocator_api2`'s [`Allocator`] trait.
///
/// The difference between these methods and [`Allocator`]'s versions of them are:
///
/// * `shrink` and `grow` return a pointer and panic/abort if allocation fails,
///   instead of returning `Result::Err`.
/// * All methods return a `NonNull<u8>`, instead of `NonNull<[u8]>`.
pub trait Alloc {
    /// Allocate space for an object with the given [`Layout`].
    ///
    /// The returned pointer points at uninitialized memory, and should be initialized
    /// with [`std::ptr::write`].
    ///
    /// # Panics
    ///
    /// Panics if reserving space for `layout` fails.
    fn alloc(&self, layout: Layout) -> NonNull<u8>;

    /// Deallocate the memory referenced by `ptr`.
    ///
    /// # SAFETY
    ///
    /// * `ptr` must denote a block of memory currently allocated via this allocator.
    /// * `layout` must be the same [`Layout`] that block was originally allocated with.
    unsafe fn dealloc(&self, ptr: NonNull<u8>, layout: Layout);

    /// Grow an existing allocation to new [`Layout`].
    ///
    /// If the allocation cannot be grown in place, the data from the whole of the old allocation
    /// is copied to the start of the new allocation.
    ///
    /// If the allocation is grown in place, no memory copying will occur.
    ///
    /// Either way, the pointer returned points to the new allocation.
    ///
    /// Any access to the old `ptr` is Undefined Behavior, even if the allocation was grown in-place.
    /// The newly returned pointer is the only valid pointer for accessing this memory now.
    ///
    /// # SAFETY
    ///
    /// * `ptr` must denote a block of memory currently allocated via this allocator.
    /// * `old_layout` must be the same [`Layout`] that block was originally allocated with.
    /// * `new_layout.size()` must be greater than or equal to `old_layout.size()`.
    unsafe fn grow(&self, ptr: NonNull<u8>, old_layout: Layout, new_layout: Layout) -> NonNull<u8>;

    /// Shrink an existing allocation to new [`Layout`].
    ///
    /// If the allocation cannot be shrunk in place, `new_layout.size()` bytes of data
    /// from the old allocation are copied to the new allocation.
    ///
    /// If the allocation is shrunk in place, no memory copying will occur.
    ///
    /// Either way, the pointer returned points to the new allocation.
    ///
    /// Any access to the old `ptr` is Undefined Behavior, even if the allocation was shrunk in-place.
    /// The newly returned pointer is the only valid pointer for accessing this memory now.
    ///
    /// # SAFETY
    ///
    /// * `ptr` must denote a block of memory currently allocated via this allocator.
    /// * `old_layout` must be the same [`Layout`] that block was originally allocated with.
    /// * `new_layout.size()` must be smaller than or equal to `old_layout.size()`.
    unsafe fn shrink(
        &self,
        ptr: NonNull<u8>,
        old_layout: Layout,
        new_layout: Layout,
    ) -> NonNull<u8>;
}

/// Implement [`Alloc`] for [`Arena`].
///
/// All methods except `alloc` delegate to [`Arena`]'s impl of `allocator_api2`'s [`Allocator`] trait.
impl Alloc for Arena {
    /// Allocate space for an object with the given [`Layout`].
    ///
    /// The returned pointer points at uninitialized memory, and should be initialized
    /// with [`std::ptr::write`].
    ///
    /// # Panics
    ///
    /// Panics if reserving space for `layout` fails.
    #[inline(always)]
    fn alloc(&self, layout: Layout) -> NonNull<u8> {
        self.alloc_layout(layout)
    }

    /// Deallocate the memory referenced by `ptr`.
    ///
    /// # SAFETY
    ///
    /// * `ptr` must denote a block of memory currently allocated via this allocator.
    /// * `layout` must be the same [`Layout`] that block was originally allocated with.
    #[inline(always)]
    unsafe fn dealloc(&self, ptr: NonNull<u8>, layout: Layout) {
        // SAFETY: Safety requirements of `Allocator::deallocate` are the same as for this method
        unsafe { Allocator::deallocate(&self, ptr, layout) }
    }

    /// Grow an existing allocation to new [`Layout`].
    ///
    /// If the allocation cannot be grown in place, the data from the whole of the old allocation
    /// is copied to the start of the new allocation.
    ///
    /// If the allocation is grown in place, no memory copying will occur.
    ///
    /// Either way, the pointer returned points to the new allocation.
    ///
    /// Any access to the old `ptr` is Undefined Behavior, even if the allocation was grown in-place.
    /// The newly returned pointer is the only valid pointer for accessing this memory now.
    ///
    /// # SAFETY
    ///
    /// * `ptr` must denote a block of memory currently allocated via this allocator.
    /// * `old_layout` must be the same [`Layout`] that block was originally allocated with.
    /// * `new_layout.size()` must be greater than or equal to `old_layout.size()`.
    ///
    /// # Panics
    ///
    /// Panics / aborts if reserving space for `new_layout` fails.
    #[inline(always)]
    unsafe fn grow(&self, ptr: NonNull<u8>, old_layout: Layout, new_layout: Layout) -> NonNull<u8> {
        // SAFETY: Safety requirements of `Allocator::grow` are the same as for this method
        let res = unsafe { Allocator::grow(&self, ptr, old_layout, new_layout) };
        match res {
            Ok(new_ptr) => new_ptr.cast::<u8>(),
            Err(_) => handle_alloc_error(new_layout), // panic/abort
        }
    }

    /// Shrink an existing allocation to new [`Layout`].
    ///
    /// If the allocation cannot be shrunk in place, the `layout.new()` bytes of data
    /// from the old allocation are copied to the new allocation.
    ///
    /// If the allocation is shrunk in place, no memory copying will occur.
    ///
    /// Either way, the pointer returned points to the new allocation.
    ///
    /// Any access to the old `ptr` is Undefined Behavior, even if the allocation was shrunk in-place.
    /// The newly returned pointer is the only valid pointer for accessing this memory now.
    ///
    /// # SAFETY
    ///
    /// * `ptr` must denote a block of memory currently allocated via this allocator.
    /// * `old_layout` must be the same [`Layout`] that block was originally allocated with.
    /// * `new_layout.size()` must be smaller than or equal to `old_layout.size()`.
    ///
    /// # Panics
    ///
    /// Panics / aborts if reserving space for `new_layout` fails.
    #[inline(always)]
    unsafe fn shrink(
        &self,
        ptr: NonNull<u8>,
        old_layout: Layout,
        new_layout: Layout,
    ) -> NonNull<u8> {
        // SAFETY: Safety requirements of `Allocator::shrink` are the same as for this method
        let res = unsafe { Allocator::shrink(&self, ptr, old_layout, new_layout) };
        match res {
            Ok(new_ptr) => new_ptr.cast::<u8>(),
            Err(_) => handle_alloc_error(new_layout), // panic/abort
        }
    }
}

// Small list buffers live in shared pages. A page interval cannot be
// deallocated or grown by the underlying bump allocator independently.
fn shared_list(layout: Layout) -> bool {
    (16..=512).contains(&layout.size()) && layout.align() <= 8
}

impl Alloc for crate::Allocator {
    #[inline]
    fn alloc(&self, layout: Layout) -> NonNull<u8> {
        if shared_list(layout) { self.rows.list(self, layout) } else { self.alloc_layout(layout) }
    }

    #[inline]
    unsafe fn dealloc(&self, ptr: NonNull<u8>, layout: Layout) {
        if !shared_list(layout) {
            // SAFETY: non-shared buffers are allocated directly by the arena.
            unsafe { self.arena().dealloc(ptr, layout) };
        }
    }

    #[inline]
    unsafe fn grow(&self, ptr: NonNull<u8>, old: Layout, new: Layout) -> NonNull<u8> {
        if !shared_list(old) {
            // SAFETY: a buffer with this layout is a standalone allocation.
            return unsafe { self.arena().grow(ptr, old, new) };
        }
        let dst = Alloc::alloc(self, new);
        // SAFETY: the caller owns old.size() bytes and the fresh disjoint
        // interval has at least that capacity. Spare capacity may be uninitialized.
        unsafe { dst.copy_from_nonoverlapping(ptr, old.size()) };
        dst
    }

    #[inline]
    unsafe fn shrink(&self, ptr: NonNull<u8>, old: Layout, new: Layout) -> NonNull<u8> {
        if !shared_list(old) {
            // SAFETY: same preconditions as the caller guarantees.
            return unsafe { self.arena().shrink(ptr, old, new) };
        }
        let dst = Alloc::alloc(self, new);
        // SAFETY: the destination is disjoint, and new.size() <= old.size().
        unsafe { dst.copy_from_nonoverlapping(ptr, new.size()) };
        dst
    }
}
