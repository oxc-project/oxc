//! [`Arena::new_fixed_size`], [`Arena::from_fixed_size_block`], [`Arena::fixed_size_block_ptr`],
//! and other methods for fixed-size [`Arena`]s.
//!
//! [`Arena::new_fixed_size`] constructs an [`Arena`] of fixed size, aligned on a high boundary,
//! backed by memory obtained directly from the system. Used by raw transfer.
//!
//! [`Arena::from_fixed_size_block`] constructs an [`Arena`] which uses an existing fixed-size block.
//! [`Arena::fixed_size_block_ptr`] gets pointer to the block of a fixed-size [`Arena`].
//! [`Arena::fixed_size_id`] and [`Arena::fixed_size_is_double_owned_flag`] access metadata stored
//! in the block's `ChunkFooter`.
//! They are the same on all platforms.
//!
//! Allocating directly from the system bypasses any registered alternative global allocator
//! (e.g. Mimalloc in linter). Mimalloc complains that it cannot serve allocations with high alignment,
//! and presumably it's pointless to try to obtain such large allocations from a thread-local heap,
//! so better to go direct to the system anyway.
//!
//! The implementation differs between platforms:
//!
//! * Mac OS: System allocator refuses allocations with 4 GiB alignment.
//!   See <https://github.com/rust-lang/rust/issues/30170>.
//!   We over-allocate `BLOCK_SIZE + TWO_GIB` (4 GiB - 16) bytes with 2 GiB alignment,
//!   then use whichever half of the allocation is aligned on `BLOCK_ALIGN`.
//!
//! * Linux: Linux MUSL accepts allocation requests with 4 GiB alignment, but then segfaults when the allocation
//!   is freed. So we use the same trick as on Mac OS - over-allocate with 2 GiB alignment.
//!
//! * Windows: Windows does not overcommit memory, so allocating the whole block up front would commit
//!   all of it, even though most of it is usually never used.
//!   Instead, we reserve 6 GiB of address space via `VirtualAlloc`, without committing it, and use the part of it
//!   which is aligned on `BLOCK_ALIGN` (4 GiB). Memory is committed lazily, as the `Arena` grows.
//!   See `windows.rs` for details.
//!
//! * Other: Same as Mac and Linux.
//!   Note: Fixed size arenas are only supported on 64-bit platforms, so WASM32 is not relevant here.
//!
//! [`System`]: std::alloc::System

use std::{ptr::NonNull, sync::atomic::AtomicBool};

use crate::fixed_size::{BLOCK_ALIGN, BLOCK_SIZE};

use super::{Arena, CHUNK_ALIGN, CHUNK_FOOTER_SIZE, ChunkFooter};

// `ChunkFooter` lives in the last `CHUNK_FOOTER_SIZE` bytes of the block and must be aligned on `CHUNK_ALIGN` (16).
// `BLOCK_SIZE` and `CHUNK_FOOTER_SIZE` are both multiples of `CHUNK_ALIGN`.
const _: () = {
    assert!(BLOCK_SIZE > 0);
    assert!(BLOCK_SIZE.is_multiple_of(CHUNK_ALIGN));
    assert!(BLOCK_SIZE >= CHUNK_FOOTER_SIZE);
    assert!(CHUNK_FOOTER_SIZE.is_multiple_of(CHUNK_ALIGN));
};

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
pub use windows::dealloc_fixed_size_arena_chunk;

#[cfg(not(target_os = "windows"))]
mod unix;
#[cfg(not(target_os = "windows"))]
pub use unix::dealloc_fixed_size_arena_chunk;

impl<const MIN_ALIGN: usize> Arena<MIN_ALIGN> {
    /// Construct an [`Arena`] which uses an existing fixed-size block, without altering the block.
    ///
    /// `block_ptr` is pointer to start of the block, which belongs to an [`Arena`] created with
    /// [`Arena::new_fixed_size`].
    ///
    /// Unlike [`Arena::from_raw_parts`], this method does not write a new `ChunkFooter`.
    /// It uses the block's existing `ChunkFooter`, which records the block's backing allocation,
    /// and the start of its allocatable region (which on Windows grows as more memory is committed).
    /// So the returned [`Arena`] can grow, and free the block, the same as the original [`Arena`] could.
    ///
    /// The returned [`Arena`] is empty. Its cursor is at the end of the block's allocatable region.
    ///
    /// # SAFETY
    ///
    /// * `block_ptr` must point to start of a block belonging to an [`Arena`] created with
    ///   [`Arena::new_fixed_size`].
    /// * The block must not be freed while the returned [`Arena`] exists.
    /// * Dropping the returned [`Arena`] frees the block. Caller must not allow that to happen
    ///   (e.g. by wrapping it in [`ManuallyDrop`]), unless no other code will free the block.
    /// * While the returned [`Arena`] exists, no other [`Arena`] using the same block can be used to allocate.
    /// * No live references to data in the block's allocatable region can exist.
    ///
    /// [`ManuallyDrop`]: std::mem::ManuallyDrop
    pub unsafe fn from_fixed_size_block(block_ptr: NonNull<u8>) -> Self {
        debug_assert!(block_ptr.addr().get().is_multiple_of(BLOCK_ALIGN));

        // `ChunkFooter` is in the last `CHUNK_FOOTER_SIZE` bytes of the block.
        // SAFETY: Caller guarantees `block_ptr` is start of a fixed-size block, which is `BLOCK_SIZE` bytes.
        let footer_ptr =
            unsafe { block_ptr.add(BLOCK_SIZE - CHUNK_FOOTER_SIZE) }.cast::<ChunkFooter>();
        // SAFETY: Caller guarantees block is a live fixed-size block, so it contains a valid `ChunkFooter`
        let footer = unsafe { footer_ptr.as_ref() };
        debug_assert!(footer.is_fixed_size);

        // `ChunkFooter::cursor_ptr` of the current chunk holds start of the chunk's allocatable region.
        // Cursor starts at the footer (end of the allocatable region), so the `Arena` is empty.
        // Parent allocator is `None`. Fixed-size `Arena`s never allocate chunks from a parent allocator.
        let start_ptr = footer.cursor_ptr.get();
        let cursor_ptr = footer_ptr.cast::<u8>();
        Self::new_impl(start_ptr, cursor_ptr, Some(footer_ptr), None)
    }

    /// Get pointer to start of this fixed-size [`Arena`]'s block.
    ///
    /// # SAFETY
    ///
    /// This [`Arena`] must have been created with [`Arena::new_fixed_size`] or [`Arena::from_fixed_size_block`].
    pub unsafe fn fixed_size_block_ptr(&self) -> NonNull<u8> {
        // `ChunkFooter` is in the last `CHUNK_FOOTER_SIZE` bytes of the block.
        // SAFETY: Caller guarantees this is a fixed-size `Arena`, so it has a current chunk.
        // That chunk's `ChunkFooter` is `BLOCK_SIZE - CHUNK_FOOTER_SIZE` bytes after the start of the block.
        unsafe {
            let footer_ptr = self.current_chunk_footer_ptr.get().unwrap_unchecked();
            footer_ptr.cast::<u8>().sub(BLOCK_SIZE - CHUNK_FOOTER_SIZE)
        }
    }

    /// Get ID of this fixed-size [`Arena`].
    ///
    /// This is the `id` which was passed to [`Arena::new_fixed_size`] when the block was created.
    ///
    /// # SAFETY
    ///
    /// This [`Arena`] must have been created with [`Arena::new_fixed_size`] or [`Arena::from_fixed_size_block`].
    pub unsafe fn fixed_size_id(&self) -> u32 {
        // SAFETY: Caller guarantees this is a fixed-size `Arena`, so it has a current chunk,
        // with a valid `ChunkFooter`
        let footer = unsafe { self.current_chunk_footer_ptr.get().unwrap_unchecked().as_ref() };
        footer.id
    }

    /// Get reference to `is_double_owned` flag of this fixed-size [`Arena`].
    ///
    /// # SAFETY
    ///
    /// This [`Arena`] must have been created with [`Arena::new_fixed_size`] or [`Arena::from_fixed_size_block`].
    pub unsafe fn fixed_size_is_double_owned_flag(&self) -> &AtomicBool {
        // SAFETY: Caller guarantees this is a fixed-size `Arena`, so it has a current chunk,
        // with a valid `ChunkFooter`. The `ChunkFooter` lives as long as the `Arena`,
        // so the returned `&AtomicBool` lives as long as the borrow of `&self`.
        unsafe {
            let footer_ptr = self.current_chunk_footer_ptr.get().unwrap_unchecked();
            ChunkFooter::is_double_owned_flag(footer_ptr)
        }
    }
}

impl ChunkFooter {
    /// Get reference to `is_double_owned` field of the `ChunkFooter` at `footer_ptr`.
    ///
    /// Does not create a reference to the whole `ChunkFooter`, so can be used while another thread
    /// is using the `Arena` which owns the chunk (and may be writing to other fields of the `ChunkFooter`).
    ///
    /// # SAFETY
    ///
    /// `footer_ptr` must point to a valid `ChunkFooter`, which remains valid for the lifetime `'a`.
    //
    // This method could probably take `&self` instead. Other threads only write to `Cell` fields
    // of the `ChunkFooter` (`cursor_ptr`), and a shared reference makes no claims about the contents
    // of a `Cell`. So a `&ChunkFooter` held on this thread would not conflict with those writes,
    // as long as this thread does not read those fields.
    // But `ChunkFooter` is `!Sync`, so that would rely on reasoning which the type system does not check.
    // `AtomicBool` is `Sync`, so sharing a `&AtomicBool` between threads is unambiguously sound.
    // We err on the side of caution, and only create a reference to the `AtomicBool` field alone.
    pub unsafe fn is_double_owned_flag<'a>(footer_ptr: NonNull<Self>) -> &'a AtomicBool {
        // SAFETY: Caller guarantees `footer_ptr` points to a valid `ChunkFooter`, which lives for `'a`.
        // Borrowing the field through the raw pointer creates a reference to only that field,
        // not to the whole `ChunkFooter`.
        unsafe { &(*footer_ptr.as_ptr()).is_double_owned }
    }
}

#[cfg(test)]
mod tests {
    use std::{alloc::Layout, mem::ManuallyDrop};

    use super::*;

    #[test]
    // `Arena::new_fixed_size` on Unix requests 2 GiB alignment, which Miri does not support.
    // Windows implementation only requests page alignment, so this test can run under Miri on Windows.
    #[cfg_attr(
        all(miri, not(target_os = "windows")),
        ignore = "Miri does not support allocations aligned on 2 GiB"
    )]
    fn from_fixed_size_block() {
        let arena: Arena = Arena::new_fixed_size(0).unwrap();
        let footer_ptr = arena.current_chunk_footer_ptr.get().unwrap();
        // SAFETY: `arena` was created with `Arena::new_fixed_size`
        let block_ptr = unsafe { arena.fixed_size_block_ptr() };
        assert!(block_ptr.addr().get().is_multiple_of(BLOCK_ALIGN));
        assert_eq!(
            block_ptr.addr().get() + BLOCK_SIZE - CHUNK_FOOTER_SIZE,
            footer_ptr.addr().get()
        );

        // SAFETY: `footer_ptr` points to a valid `ChunkFooter`
        let footer = unsafe { footer_ptr.as_ref() };
        let backing_alloc_ptr = footer.backing_alloc_ptr;
        let layout = footer.layout;

        // Allocate more than initial committed region on Windows (16 KiB), so `arena` grows
        arena.alloc_layout(Layout::from_size_align(64 * 1024, 1).unwrap());

        {
            // SAFETY: `block_ptr` is start of `arena`'s block. `arena` is not used to allocate while `view` exists.
            // `view` is not dropped, because it's wrapped in `ManuallyDrop`.
            // There are no references to data in the block.
            let view: Arena = unsafe { Arena::from_fixed_size_block(block_ptr) };
            let view = ManuallyDrop::new(view);

            // `view` uses same chunk as `arena`, and is empty
            assert_eq!(view.current_chunk_footer_ptr.get(), Some(footer_ptr));
            assert_eq!(view.start_ptr.get(), arena.start_ptr.get());
            assert_eq!(view.cursor_ptr.get(), footer_ptr.cast::<u8>());

            // Allocate via `view`. On Windows, `view` grows.
            // `ChunkFooter` records new start of allocatable region, but backing allocation is unchanged.
            let size = 256 * 1024;
            let ptr = view.alloc_layout(Layout::from_size_align(size, 1).unwrap());
            assert!(ptr >= view.start_ptr.get());
            assert!(ptr.addr().get() + size <= footer_ptr.addr().get());
            assert_eq!(footer.cursor_ptr.get(), view.start_ptr.get());
            assert_eq!(footer.backing_alloc_ptr, backing_alloc_ptr);
            assert_eq!(footer.layout, layout);

            // `view` is not dropped, so does not free the block
        }

        // Dropping `arena` frees the block
        drop(arena);
    }

    /// Dropping an [`Arena`] created with [`Arena::from_fixed_size_block`] frees the block.
    ///
    /// Under Miri, this checks that the block is freed with the same pointer and layout
    /// it was allocated with, and is not leaked.
    #[test]
    // See comment on `from_fixed_size_block` test above
    #[cfg_attr(
        all(miri, not(target_os = "windows")),
        ignore = "Miri does not support allocations aligned on 2 GiB"
    )]
    fn drop_from_fixed_size_block_frees_block() {
        let arena: Arena = Arena::new_fixed_size(0).unwrap();
        // SAFETY: `arena` was created with `Arena::new_fixed_size`
        let block_ptr = unsafe { arena.fixed_size_block_ptr() };

        // Allocate more than initial committed region on Windows (16 KiB), so `arena` grows
        arena.alloc_layout(Layout::from_size_align(64 * 1024, 1).unwrap());

        // Don't drop `arena`, so it doesn't free the block
        let _arena = ManuallyDrop::new(arena);

        // SAFETY: `block_ptr` is start of the block of an `Arena` created with `Arena::new_fixed_size`.
        // That `Arena` is not used again, and does not free the block.
        // There are no references to data in the block.
        let view: Arena = unsafe { Arena::from_fixed_size_block(block_ptr) };

        // Allocate via `view`. On Windows, `view` grows.
        view.alloc_layout(Layout::from_size_align(256 * 1024, 1).unwrap());

        // Dropping `view` frees the block
        drop(view);
    }
}
