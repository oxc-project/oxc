//! `Drop` implementation for `Arena`, and `reset` method.

use std::{
    alloc::{self, GlobalAlloc},
    ptr::NonNull,
};

use super::{Arena, ChunkFooter, utils::is_pointer_aligned_to};

impl<const MIN_ALIGN: usize> Arena<MIN_ALIGN> {
    /// Reset this arena.
    ///
    /// Performs mass deallocation on everything allocated in this arena by resetting the pointer into
    /// the underlying chunk of memory to the start of the chunk. Does not run any `Drop` implementations
    /// on deallocated objects. See [the top-level documentation] for details.
    ///
    /// If this arena has allocated multiple chunks to allocate into, they are kept for the next round.
    /// When the current chunk is full, that round takes the next kept chunk, in the same order, if the
    /// allocation fits in it. If not, a new chunk is created, and the kept chunk waits. Kept chunks which
    /// that round does not use are returned to the arena's parent allocator (the global allocator by
    /// default) by the following `reset`.
    ///
    /// # Example
    ///
    /// ```
    /// # use oxc_allocator::arena::Arena;
    ///
    /// let mut arena = Arena::new();
    ///
    /// // Allocate a bunch of things
    /// {
    ///     for i in 0..100 {
    ///         arena.alloc(i);
    ///     }
    /// }
    ///
    /// // Reset the arena
    /// arena.reset();
    ///
    /// // Allocate some new things in the space
    /// // previously occupied by the original things
    /// for j in 200..400 {
    ///     arena.alloc(j);
    /// }
    /// ```
    ///
    /// [the top-level documentation]: Arena
    pub fn reset(&mut self) {
        #[cfg(all(feature = "track_allocations", not(feature = "disable_track_allocations")))]
        self.stats.reset();

        // SAFETY: Takes `&mut self` so `self` must be unique, and there can't be any borrows active
        // that would get invalidated by resetting
        unsafe {
            let Some(mut current_footer_ptr) = self.current_chunk_footer_ptr.get() else {
                return;
            };

            // Deallocate spare chunks which the last round did not use.
            // `self.parent` never changes after the `Arena` is created, so all non-fixed-size chunks
            // were allocated from `self.parent`
            dealloc_chunk_list(self.spare_chunk_footer_ptr.take(), self.parent);

            // Keep the chunks which this round used. The oldest one becomes the current chunk, and the others
            // become spare chunks, oldest first, so the next round takes them in the order this round created them.
            // Fixed-size arenas only ever have 1 chunk, so they skip this, and their `start_ptr` is unchanged.
            if current_footer_ptr.as_ref().previous_chunk_footer_ptr.get().is_some() {
                // Walk from the newest chunk to the oldest, reversing the links
                let mut spare_footer_ptr = None;
                while let Some(previous_footer_ptr) =
                    current_footer_ptr.as_ref().previous_chunk_footer_ptr.get()
                {
                    current_footer_ptr.as_ref().previous_chunk_footer_ptr.set(spare_footer_ptr);
                    spare_footer_ptr = Some(current_footer_ptr);
                    current_footer_ptr = previous_footer_ptr;
                }
                self.spare_chunk_footer_ptr.set(spare_footer_ptr);

                // The oldest chunk is not fixed-size, so its allocatable region starts at `backing_alloc_ptr`
                let footer = current_footer_ptr.as_ref();
                footer.cursor_ptr.set(footer.backing_alloc_ptr);
                self.start_ptr.set(footer.backing_alloc_ptr);
                self.current_chunk_footer_ptr.set(Some(current_footer_ptr));
            }

            // Reset the bump cursor to the end of the chunk.
            // We don't need to update `cursor_ptr` in `ChunkFooter`. For the current chunk,
            // it holds start of the chunk's allocatable region, which is unchanged.
            debug_assert!(
                is_pointer_aligned_to(current_footer_ptr, MIN_ALIGN),
                "bump pointer {current_footer_ptr:#p} should be aligned to the minimum alignment of {MIN_ALIGN:#x}"
            );
            self.cursor_ptr.set(current_footer_ptr.cast::<u8>());

            debug_assert!(
                current_footer_ptr.as_ref().previous_chunk_footer_ptr.get().is_none(),
                "We should only have a single chunk"
            );
            debug_assert_eq!(
                self.cursor_ptr.get(),
                current_footer_ptr.cast::<u8>(),
                "Our chunk's bump cursor should be reset to the start of its allocation"
            );
        }
    }

    /// Reset this arena, and return all its chunks except the current one to the arena's parent allocator
    /// (the global allocator by default).
    ///
    /// Same as [`reset`], but the arena keeps no spare chunks for a next round.
    /// It keeps only the current chunk, whatever its size.
    ///
    /// [`reset`]: Arena::reset
    pub fn reset_and_shrink(&mut self) {
        // SAFETY: Takes `&mut self`, so no allocations are in use. `self.parent` never changes after
        // the `Arena` is created, so all non-fixed-size chunks were allocated from `self.parent`.
        unsafe {
            dealloc_chunk_list(self.spare_chunk_footer_ptr.take(), self.parent);
            if let Some(current_footer_ptr) = self.current_chunk_footer_ptr.get() {
                let prev_footer_ptr =
                    current_footer_ptr.as_ref().previous_chunk_footer_ptr.replace(None);
                dealloc_chunk_list(prev_footer_ptr, self.parent);
            }
        }
        // Only the current chunk is left, so this just rewinds the cursor
        self.reset();
    }
}

/// `Drop` implementation for `Arena`.
impl<const MIN_ALIGN: usize> Drop for Arena<MIN_ALIGN> {
    fn drop(&mut self) {
        // SAFETY: `current_chunk_footer_ptr` is either `None` or points to a valid `ChunkFooter`,
        // which is the start of the linked list of all chunks owned by this `Arena`.
        // `self.parent` never changes after the `Arena` is created, so all non-fixed-size chunks
        // in the list were allocated from `self.parent`.
        unsafe {
            dealloc_chunk_list(self.current_chunk_footer_ptr.get(), self.parent);
            dealloc_chunk_list(self.spare_chunk_footer_ptr.get(), self.parent);
        }
    }
}

/// Deallocate all chunks in linked list, starting with the chunk whose footer is pointed to by `footer_ptr`.
///
/// # SAFETY
///
/// * `footer_ptr` must be `None` or point to a valid `ChunkFooter`.
/// * Every chunk in the list which is not fixed-size must have been allocated from `parent`
///   (or from the global allocator if `parent` is `None`).
#[inline]
unsafe fn dealloc_chunk_list(
    footer_ptr: Option<NonNull<ChunkFooter>>,
    parent: Option<&'static (dyn GlobalAlloc + Sync)>,
) {
    let mut next_footer_ptr = footer_ptr;

    while let Some(footer_ptr) = next_footer_ptr {
        // Create `&ChunkFooter` reference within a block, to ensure the reference is not live
        // when we deallocate the chunk's memory (which includes the `ChunkFooter`)
        {
            // SAFETY: `footer_ptr` always points to a valid `ChunkFooter`
            next_footer_ptr = unsafe { footer_ptr.as_ref() }.previous_chunk_footer_ptr.get();
        }

        // SAFETY: `footer_ptr` always points to a valid `ChunkFooter`.
        // Caller guarantees that the chunk was allocated from `parent`, if it is not fixed-size.
        unsafe { dealloc_chunk(footer_ptr, parent) };
    }
}

/// Deallocate the chunk whose footer is pointed to by `footer_ptr`.
///
/// # SAFETY
/// * `footer_ptr` must point to a valid `ChunkFooter`.
/// * If the chunk is not fixed-size, it must have been allocated from `parent`
///   (or from the global allocator if `parent` is `None`).
unsafe fn dealloc_chunk(
    footer_ptr: NonNull<ChunkFooter>,
    parent: Option<&'static (dyn GlobalAlloc + Sync)>,
) {
    // Create `&ChunkFooter` reference within a block, to ensure the reference is not live
    // when we deallocate the chunk's memory (which includes the `ChunkFooter`)
    let (backing_alloc_ptr, layout, is_fixed_size) = {
        // SAFETY: Caller guarantees that `footer_ptr` points to a valid `ChunkFooter`
        let footer = unsafe { footer_ptr.as_ref() };
        (footer.backing_alloc_ptr.as_ptr(), footer.layout, footer.is_fixed_size)
    };

    // If is a fixed-size allocator, delegate to `release_fixed_size_chunk`.
    // It deallocates the chunk, unless the chunk has another owner.
    if is_fixed_size {
        #[cfg(all(feature = "fixed_size", target_pointer_width = "64", target_endian = "little"))]
        {
            // SAFETY: Caller guarantees that `footer_ptr` points to a valid `ChunkFooter`,
            // and `is_fixed_size` indicates that the chunk is fixed-size.
            // Fixed-size `Arena`s only ever have 1 chunk, so this is only reached when the `Arena` is dropped
            // (`reset` and `reset_and_shrink` never deallocate an `Arena`'s only chunk).
            // The `Arena` holds one of the chunk's ownerships
            // (`Arena::from_fixed_size_block` requires that an `Arena` which doesn't own the chunk is not dropped),
            // and it does not use the chunk again.
            unsafe { super::fixed_size::release_fixed_size_chunk(footer_ptr) };
            return;
        }

        // Note: `Arena`s with `is_fixed_size: true` can only be created via `Arena::new_fixed_size`
        // and `Arena::from_fixed_size_block`, which require `fixed_size` feature.
        // So this code is unreachable.
        //
        // Using `debug_assert!` not `panic!` here means this whole `if is_fixed_size { ... }` block
        // is dead code in release builds where `fixed_size` feature is not enabled.
        #[cfg(not(all(
            feature = "fixed_size",
            target_pointer_width = "64",
            target_endian = "little"
        )))]
        {
            debug_assert!(
                false,
                "`is_fixed_size` should be `false` when `fixed_size` feature is disabled"
            );
        }
    }

    if let Some(parent) = parent {
        // No call to `tracking::start_chunk_operation` here. A parent allocator does not
        // necessarily call the global allocator, so if the "chunk operation pending"
        // flag was set, nothing would unset it again.
        //
        // SAFETY: Each `ChunkFooter`'s `backing_alloc_ptr` and `layout` describe its backing allocation.
        // `is_fixed_size` is `false`, so caller guarantees that backing allocation was made via `parent`.
        unsafe { parent.dealloc(backing_alloc_ptr, layout) };
    } else {
        // Mark the upcoming deallocation as a chunk operation, so the allocation-tracking
        // task can exclude it from its heap metrics. Must be set immediately before the
        // `dealloc` call, with no allocations in between.
        #[cfg(all(feature = "track_allocations", not(feature = "disable_track_allocations")))]
        crate::tracking::start_chunk_operation();

        // SAFETY: Each `ChunkFooter`'s `backing_alloc_ptr` and `layout` describe its backing allocation.
        // `is_fixed_size` is `false`, and `parent` is `None`, so caller guarantees that backing allocation
        // was made via global allocator.
        unsafe { alloc::dealloc(backing_alloc_ptr, layout) };
    }
}
