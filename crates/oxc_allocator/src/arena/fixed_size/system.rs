use std::{
    alloc::{GlobalAlloc, Layout, System},
    ptr::NonNull,
};

use crate::fixed_size::{BLOCK_ALIGN, BLOCK_SIZE};

use super::super::{Arena, CHUNK_ALIGN, CHUNK_FOOTER_SIZE, ChunkFooter};

use super::MIN_CHUNK_START_OFFSET;

// System allocator on Mac OS refuses allocations with 4 GiB alignment, so we over-allocate
// `BLOCK_SIZE + TWO_GIB` (4 GiB - 16) bytes with 2 GiB alignment, and then use either the 1st or 2nd half
// of the allocation, one of which is guaranteed to be on a 4 GiB boundary.
// <https://github.com/rust-lang/rust/blob/556d20a834126d2d0ac20743b9792b8474d6d03c/library/std/src/sys/alloc/unix.rs#L16-L27>
// <https://github.com/rust-lang/rust/issues/30170>
//
// Other platforms which use this implementation (all except Linux, Android, and Windows) use the same strategy.
// Some allocators don't handle allocations with 4 GiB alignment correctly, so this is the safest option.
// e.g. Linux MUSL accepts them, but then segfaults when the allocation is freed.
// <https://github.com/oxc-project/oxc/issues/22339>
// <https://www.openwall.com/lists/musl/2026/05/12/>

const TWO_GIB: usize = 1 << 31;
const FOUR_GIB: usize = 1 << 32;

const ALLOC_SIZE: usize = BLOCK_SIZE + TWO_GIB;
const ALLOC_ALIGN: usize = TWO_GIB;

/// Size of the `Arena`'s chunk.
/// The whole block, except for the first `MIN_CHUNK_START_OFFSET` bytes, which are never used.
const CHUNK_SIZE: usize = BLOCK_SIZE - MIN_CHUNK_START_OFFSET;

const _: () = {
    // The over-alloc trick relies on the block fitting in either half of the allocation
    assert!(BLOCK_SIZE <= TWO_GIB);
    assert!(BLOCK_ALIGN == FOUR_GIB);
    // `from_raw_parts` requires `size >= CHUNK_FOOTER_SIZE` and `size` to be a multiple of `CHUNK_ALIGN` (16)
    assert!(CHUNK_SIZE >= CHUNK_FOOTER_SIZE);
    assert!(CHUNK_SIZE.is_multiple_of(CHUNK_ALIGN));
};

/// Layout of backing allocations.
const ALLOC_LAYOUT: Layout = match Layout::from_size_align(ALLOC_SIZE, ALLOC_ALIGN) {
    Ok(layout) => layout,
    Err(_) => unreachable!(),
};

const _: () = assert!(ALLOC_LAYOUT.size() > 0);

impl<const MIN_ALIGN: usize> Arena<MIN_ALIGN> {
    /// Construct a static-sized [`Arena`] backed by an allocation made via the [`System`] allocator.
    ///
    /// The returned [`Arena`] uses a single block of `BLOCK_SIZE` bytes, aligned on `BLOCK_ALIGN`.
    /// Its chunk is the whole block, except for the first `MIN_CHUNK_START_OFFSET` bytes.
    /// It cannot grow.
    ///
    /// `id` is stored in the `ChunkFooter`, and can be retrieved with [`Arena::fixed_size_id`].
    ///
    /// Returns `None` if the allocation fails.
    ///
    /// See module-level docs for the rationale and platform-specific allocation strategy.
    pub fn new_fixed_size(id: u32) -> Option<Self> {
        // Allocate block of memory.
        // SAFETY: `ALLOC_LAYOUT` does not have zero size.
        let alloc_ptr = unsafe { System.alloc(ALLOC_LAYOUT) };
        let alloc_ptr = NonNull::new(alloc_ptr)?;

        // Get pointer to use for block, aligned to 4 GiB.
        // `alloc_ptr` is aligned on 2 GiB, so `alloc_ptr % FOUR_GIB` is either 0 or `TWO_GIB`.
        //
        // * If allocation is already aligned on 4 GiB, `offset == 0`.
        //   Block occupies 1st half of the allocation.
        // * If allocation is not aligned on 4 GiB, `offset == TWO_GIB`.
        //   Adding `offset` to `alloc_ptr` brings it up to 4 GiB alignment.
        //   Block occupies 2nd half of the allocation.
        //
        // Either way, `block_ptr` is aligned on 4 GiB.
        let offset = alloc_ptr.addr().get() % FOUR_GIB;
        // SAFETY: We allocated 4 GiB of memory, so adding `offset` to `alloc_ptr` is in bounds
        let block_ptr = unsafe { alloc_ptr.add(offset) };

        debug_assert!(block_ptr.addr().get().is_multiple_of(BLOCK_ALIGN));

        // Chunk starts `MIN_CHUNK_START_OFFSET` bytes into the block, so nothing is allocated at start of the block.
        // SAFETY: `MIN_CHUNK_START_OFFSET < BLOCK_SIZE` (checked in `mod.rs`), and the block is within the allocation
        // we just made, so `chunk_ptr` is in bounds.
        let chunk_ptr = unsafe { block_ptr.add(MIN_CHUNK_START_OFFSET) };

        // SAFETY:
        // * Region starting at `chunk_ptr` with `CHUNK_SIZE` bytes is the block minus its first
        //   `MIN_CHUNK_START_OFFSET` bytes, so is within the allocation we just made.
        // * `block_ptr` has high alignment (4 GiB), and `MIN_CHUNK_START_OFFSET` is a multiple of 16,
        //   so `chunk_ptr` is aligned on 16.
        // * `CHUNK_SIZE` is at least `CHUNK_FOOTER_SIZE`, and a multiple of 16 (checked above).
        // * `chunk_ptr` and `alloc_ptr` have permission for writes.
        let arena =
            unsafe { Self::from_raw_parts(chunk_ptr, CHUNK_SIZE, alloc_ptr, ALLOC_LAYOUT, id) };

        Some(arena)
    }

    /// Attempt to grow the [`Arena`]'s current chunk in place to accommodate an allocation of `Layout`.
    ///
    /// If the chunk can be grown in place to accommodate the request:
    /// * Returns `Some(new_ptr)`, where `new_ptr` is the pointer to write the layout at.
    /// * Updates `start_ptr`.
    /// * Does NOT update `cursor_ptr` - that is left to the caller.
    ///
    /// If the chunk could not be grown in place to accommodate the request, returns `None`.
    ///
    /// On platforms which use this implementation (Mac OS and others), fixed size chunks cannot
    /// currently be grown in place, so always returns `None`.
    ///
    /// # SAFETY
    ///
    /// * `Arena` must be fixed-size (created via `Arena::new_fixed_size`, or via `Arena::from_fixed_size_block`).
    /// * Arena must not be able to accommodate an allocation of `layout` within current chunk, prior to growing it.
    #[inline(always)] // Because it's a no-op
    pub(in super::super) unsafe fn grow_fixed_size_chunk(
        &self,
        layout: Layout,
    ) -> Option<NonNull<u8>> {
        let _ = (self, layout);

        #[cfg(debug_assertions)]
        {
            let footer_ptr = self.current_chunk_footer_ptr.get().expect("Arena has no chunks");
            // SAFETY: `footer_ptr` always points to a valid `ChunkFooter`
            let footer = unsafe { footer_ptr.as_ref() };
            assert!(
                footer.is_fixed_size,
                "Only fixed-size allocators should be passed to `Arena::grow_fixed_size_chunk`"
            );
        }

        None
    }
}

/// Deallocate the chunk whose footer is pointed to by `footer_ptr`, when the chunk is fixed size
/// (created via `Arena::from_raw_parts` or `Arena::new_fixed_size`).
///
/// `release_fixed_size_chunk` calls this function when the last owner of the chunk releases it.
///
/// # SAFETY
///
/// * `footer_ptr` must point to a valid `ChunkFooter`.
/// * `ChunkFooter` must be for a fixed size chunk (created via `Arena::from_raw_parts` or `Arena::new_fixed_size`).
pub unsafe fn dealloc_fixed_size_arena_chunk(footer_ptr: NonNull<ChunkFooter>) {
    // Create `&ChunkFooter` reference within a block, to ensure the reference is not live
    // when we deallocate the chunk's memory (which includes the `ChunkFooter`)
    let (backing_alloc_ptr, layout, is_fixed_size) = {
        // SAFETY: Caller guarantees that `footer_ptr` points to a valid `ChunkFooter`
        let footer = unsafe { footer_ptr.as_ref() };
        (footer.backing_alloc_ptr, footer.layout, footer.is_fixed_size)
    };

    debug_assert!(
        is_fixed_size,
        "Only fixed-size allocators should be passed to `dealloc_fixed_size_arena_chunk` to deallocate"
    );

    // SAFETY: Each `ChunkFooter`'s `backing_alloc_ptr` and `layout` describe its backing allocation.
    // Caller guarantees `is_fixed_size` is `true`, so backing allocation was made via `System` allocator.
    unsafe { System.dealloc(backing_alloc_ptr.as_ptr(), layout) };
}

#[cfg(test)]
mod tests {
    use std::alloc::Layout;

    use super::*;

    /// Maximum single allocation that can fit. Chunk size minus the `ChunkFooter`.
    const MAX_ALLOCATION: usize = CHUNK_SIZE - CHUNK_FOOTER_SIZE;

    /// Filling the `Arena` completely puts the last allocation `MIN_CHUNK_START_OFFSET` bytes after start of the block,
    /// not at the very start of the block.
    #[test]
    #[cfg_attr(miri, ignore = "Miri does not support allocations aligned on 2 GiB")]
    fn alloc_max_capacity_succeeds() {
        let arena: Arena = Arena::new_fixed_size(0).unwrap();
        let ptr = arena.alloc_layout(Layout::from_size_align(MAX_ALLOCATION, 1).unwrap());
        // SAFETY: `arena` was created with `Arena::new_fixed_size`
        let block_ptr = unsafe { arena.fixed_size_block_ptr() };
        assert_eq!(ptr.addr().get() - block_ptr.addr().get(), MIN_CHUNK_START_OFFSET);
    }

    #[test]
    #[cfg_attr(miri, ignore = "Miri does not support allocations aligned on 2 GiB")]
    #[should_panic(expected = "out of memory")]
    fn alloc_one_byte_beyond_max_capacity_panics() {
        let arena: Arena = Arena::new_fixed_size(0).unwrap();
        arena.alloc_layout(Layout::from_size_align(MAX_ALLOCATION + 1, 1).unwrap());
    }
}
