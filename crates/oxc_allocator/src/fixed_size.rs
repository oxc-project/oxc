//! Fixed-size allocators.
//!
//! - [`Allocator::new_fixed_size`]
//! - [`Allocator::from_fixed_size_block`]
//! - [`Allocator::fixed_size_block_ptr`]
//! - [`Allocator::set_cursor_ptr`]
//! - [`Allocator::fixed_size_id`]
//! - [`Allocator::try_acquire_fixed_size_exclusive`]
//! - [`Allocator::acquire_fixed_size_shared`]
//! - [`Allocator::release_fixed_size`]
//! - [`RawTransferMetadata`]
//! - constants describing the layout of fixed-size allocators
//!
//! # Ownership
//!
//! A fixed-size block can have multiple owners at once. It's freed when its last owner releases its ownership.
//!
//! - [`Allocator::new_fixed_size`] creates a block with 1 owner - the returned [`Allocator`].
//! - Dropping an [`Allocator`] which owns a block releases its ownership.
//! - [`Allocator::try_acquire_fixed_size_exclusive`] acquires exclusive 2nd ownership (`1 -> 2`) when
//!   Rust mutates a block owned by a single JS `ArrayBuffer`, failing if another Rust caller is already using it.
//! - [`Allocator::acquire_fixed_size_shared`] acquires an additional shared ownership (`+1`, supporting > 2 owners)
//!   when sharing a read-only block across one or more JS isolates.
//! - [`Allocator::release_fixed_size`] releases an ownership which is held by something other than
//!   an [`Allocator`] (e.g. a JS buffer which wraps the block).
//!
//! An ownership can be transferred - e.g. from an [`Allocator`] to a JS buffer which wraps the block,
//! or to an [`Allocator`] created with [`Allocator::from_fixed_size_block`].
//!
//! The block's `owners_count` counter, stored in its `ChunkFooter`, records how many active owners currently
//! hold the block. Only that atomic counter is accessed when acquiring an ownership, or when releasing an
//! ownership before deciding whether to free the block. So ownerships can be acquired and released while
//! another thread is using an [`Allocator`] which owns the block.

use std::{ptr::NonNull, sync::atomic::Ordering};

use oxc_ast_macros::ast;

use crate::{
    Allocator,
    arena::{Arena, ChunkFooter, fixed_size::release_fixed_size_chunk},
    generated::fixed_size_constants,
};

pub use fixed_size_constants::{
    ACTIVE_SIZE, BLOCK_ALIGN, BLOCK_SIZE, BUFFER_SIZE, CHUNK_FOOTER_SIZE, CURSOR_MIN_ALIGN,
    RAW_METADATA_ALIGN, RAW_METADATA_SIZE, SOURCE_ALIGNMENT, SOURCE_PADDING,
};

pub use crate::arena::fixed_size::MIN_CHUNK_START_OFFSET;

impl Allocator {
    /// Construct a static-sized [`Allocator`] backed by memory obtained directly from the system.
    ///
    /// The returned [`Allocator`] uses a single block of `BLOCK_SIZE` bytes, aligned on `BLOCK_ALIGN`.
    /// It cannot grow beyond that size.
    ///
    /// It never allocates at the very start of the block. The block is aligned on 4 GiB, so the bottom 32 bits
    /// of a pointer to any allocation in the block are never 0. This also applies to an [`Allocator`] created
    /// with [`Allocator::from_fixed_size_block`] from the block.
    ///
    /// On Linux and Windows, memory is reserved up front, and committed lazily, as the [`Allocator`] needs it.
    /// On other platforms, memory is allocated via [`System`] allocator.
    ///
    /// Either way, allocation bypasses any registered alternative global allocator (e.g. Mimalloc in linter).
    /// Mimalloc complains that it cannot serve allocations with high alignment, and presumably it's pointless
    /// to try to obtain such large allocations from a thread-local heap, so better to go direct to the system
    /// anyway.
    ///
    /// `id` is stored in the memory backing the [`Allocator`], and can be retrieved with [`Allocator::fixed_size_id`].
    ///
    /// Returns `None` if the allocation fails.
    ///
    /// [`System`]: std::alloc::System
    pub fn new_fixed_size(id: u32) -> Option<Self> {
        let arena = Arena::new_fixed_size(id)?;
        Some(Self::from_arena(arena))
    }

    /// Construct an [`Allocator`] which uses an existing fixed-size block, without altering the block.
    ///
    /// `block_ptr` is pointer to start of the block, which belongs to an [`Allocator`] created with
    /// [`Allocator::new_fixed_size`]. The block is aligned on [`BLOCK_ALIGN`].
    ///
    /// This method does not write a new `ChunkFooter`.
    /// It uses the block's existing `ChunkFooter`, which records the block's backing allocation,
    /// and the start of its allocatable region (which on Linux and Windows grows as more memory is committed).
    /// So the returned [`Allocator`] can grow, and release the block, the same as the original [`Allocator`] could.
    ///
    /// The returned [`Allocator`] is empty. Its cursor is at the end of the block's allocatable region.
    /// Use [`Allocator::set_cursor_ptr`] to preserve data at the end of the block.
    ///
    /// # SAFETY
    ///
    /// * `block_ptr` must point to start of a block belonging to an [`Allocator`] created with
    ///   [`Allocator::new_fixed_size`].
    /// * The block must not be freed while the returned [`Allocator`] exists.
    /// * Dropping the returned [`Allocator`] releases ownership of the block (see [`Allocator::release_fixed_size`]).
    ///   Caller must not allow that to happen (e.g. by wrapping it in [`ManuallyDrop`]),
    ///   unless caller holds one of the block's ownerships, and transfers it to the returned [`Allocator`].
    /// * While the returned [`Allocator`] exists, no other [`Allocator`] using the same block can be used
    ///   to allocate.
    /// * No live references to data in the block's allocatable region can exist.
    ///
    /// [`ManuallyDrop`]: std::mem::ManuallyDrop
    pub unsafe fn from_fixed_size_block(block_ptr: NonNull<u8>) -> Self {
        // SAFETY: Safety requirements of `Arena::from_fixed_size_block` are the same as for this method
        let arena = unsafe { Arena::from_fixed_size_block(block_ptr) };
        Self::from_arena(arena)
    }

    /// Get pointer to start of this fixed-size [`Allocator`]'s block.
    ///
    /// The block is `BLOCK_SIZE` bytes long, and aligned on [`BLOCK_ALIGN`].
    ///
    /// # SAFETY
    ///
    /// This [`Allocator`] must have been created with [`Allocator::new_fixed_size`]
    /// or [`Allocator::from_fixed_size_block`].
    pub unsafe fn fixed_size_block_ptr(&self) -> NonNull<u8> {
        // SAFETY: Safety requirements of `Arena::fixed_size_block_ptr` are the same as for this method
        unsafe { self.arena().fixed_size_block_ptr() }
    }

    /// Set cursor pointer for this [`Allocator`]'s current chunk.
    ///
    /// This is dangerous, and this method should not ordinarily be used.
    /// It is only here for manually resetting the allocator.
    ///
    /// # SAFETY
    ///
    /// * Allocator must have at least 1 allocated chunk.
    ///   It is UB to call this method on an `Allocator` which has not allocated
    ///   i.e. fresh from `Allocator::new`.
    /// * `ptr` must point to within the `Allocator`'s current chunk.
    /// * `ptr` must be equal to or after start pointer for this chunk.
    /// * `ptr` must be equal to or before the chunk's `ChunkFooter`.
    /// * `ptr` must be aligned to the inner `Arena`'s `MIN_ALIGN`.
    /// * `ptr` must have permission for writes.
    /// * No live references to data in the current chunk before `ptr` can exist.
    pub unsafe fn set_cursor_ptr(&self, ptr: NonNull<u8>) {
        // SAFETY: Caller guarantees `Allocator` has at least 1 allocated chunk, and `ptr` is valid
        unsafe { self.arena().set_cursor_ptr(ptr) };
    }

    /// Get ID of this fixed-size [`Allocator`].
    ///
    /// This is the `id` which was passed to [`Allocator::new_fixed_size`] when the block was created.
    ///
    /// # SAFETY
    ///
    /// This [`Allocator`] must have been created with [`Allocator::new_fixed_size`]
    /// or [`Allocator::from_fixed_size_block`].
    pub unsafe fn fixed_size_id(&self) -> u32 {
        // SAFETY: Safety requirements of `Arena::fixed_size_id` are the same as for this method
        unsafe { self.arena().fixed_size_id() }
    }

    /// Try to acquire exclusive 2nd ownership of a JS-owned fixed-size block so Rust can mutate it.
    ///
    /// - If the block's `owners_count` is `1`, sets it to `2`, and returns `true`.
    ///   Caller now holds exclusive Rust-side ownership alongside the single JS `ArrayBuffer`, and must release
    ///   it with [`Allocator::release_fixed_size`] or transfer it to an [`Allocator`] which releases it when dropped.
    /// - If `owners_count` is already `>= 2`, returns `false`, and caller does not acquire an ownership.
    ///
    /// Only `owners_count` is accessed, so this method can be called while another thread
    /// is using an [`Allocator`] which owns the block.
    ///
    /// # SAFETY
    ///
    /// `block_ptr` must point to start of a block belonging to an [`Allocator`] created with
    /// [`Allocator::new_fixed_size`], and the block must not be freed while this method runs.
    ///
    /// [module docs]: crate::fixed_size
    pub unsafe fn try_acquire_fixed_size_exclusive(block_ptr: NonNull<u8>) -> bool {
        // `ChunkFooter` is in the last `CHUNK_FOOTER_SIZE` bytes of the block.
        // SAFETY: Caller guarantees `block_ptr` is start of a fixed-size block, which is `BLOCK_SIZE` bytes.
        let footer_ptr =
            unsafe { block_ptr.add(BLOCK_SIZE - CHUNK_FOOTER_SIZE) }.cast::<ChunkFooter>();

        // SAFETY: Caller guarantees `block_ptr` is start of a block created by `Allocator::new_fixed_size`,
        // so `footer_ptr` points to a valid `ChunkFooter`. Caller guarantees the block is not freed
        // while this method runs, and the reference does not outlive this method.
        let owners_count = unsafe { ChunkFooter::owners_count(footer_ptr) };

        // Same `Ordering` as `release_fixed_size_chunk` uses
        owners_count.compare_exchange(1, 2, Ordering::SeqCst, Ordering::SeqCst).is_ok()
    }

    /// Acquire an additional shared ownership of a fixed-size block (for example, when multiple JS worker
    /// isolates wrap the same raw transfer buffer).
    ///
    /// Each call increments the block's shared owner counter by 1, and must be paired with a matching call
    /// to [`Allocator::release_fixed_size`] (or dropping an [`Allocator`] that owns the block).
    ///
    /// Aborts the process if `owners_count` exceeds `i16::MAX as u16` (matching the half-range
    /// overflow guard in `std::sync::Arc::clone`).
    ///
    /// # SAFETY
    ///
    /// `block_ptr` must point to start of a block belonging to a live [`Allocator`] created with
    /// [`Allocator::new_fixed_size`], and the block must not be freed while this method runs.
    pub unsafe fn acquire_fixed_size_shared(block_ptr: NonNull<u8>) {
        // `ChunkFooter` is in the last `CHUNK_FOOTER_SIZE` bytes of the block.
        // SAFETY: Caller guarantees `block_ptr` is start of a fixed-size block, which is `BLOCK_SIZE` bytes.
        let footer_ptr =
            unsafe { block_ptr.add(BLOCK_SIZE - CHUNK_FOOTER_SIZE) }.cast::<ChunkFooter>();

        // SAFETY: Caller guarantees `block_ptr` is start of a block created by `Allocator::new_fixed_size`
        // that is not freed while this method runs, and the reference does not outlive this method.
        let owners_count = unsafe { ChunkFooter::owners_count(footer_ptr) };
        let prev = owners_count.fetch_add(1, Ordering::SeqCst);
        if prev == 0 || prev > i16::MAX as u16 {
            std::process::abort();
        }
    }

    /// Release ownership of a fixed-size block, given a pointer to the start of the block.
    ///
    /// This does the same as dropping an [`Allocator`] which owns the block, without creating an [`Allocator`].
    /// Use it where the owner of the block is not an [`Allocator`] - e.g. in the finalizer of a JS buffer
    /// which wraps the block.
    ///
    /// * Decrements the block's `owners_count` by 1.
    /// * If other owners still hold the block, does not free it; it will be freed when the last owner releases it.
    /// * If this was the last owner, frees the block.
    ///
    /// Only `owners_count` is accessed before deciding whether to free the block,
    /// so this method can be called while another thread is using an [`Allocator`] which owns the block.
    ///
    /// # SAFETY
    ///
    /// * `block_ptr` must point to start of a block belonging to an [`Allocator`] created with
    ///   [`Allocator::new_fixed_size`].
    /// * Caller must hold one of the block's ownerships, and must not use the block after calling this method.
    ///
    /// [module docs]: crate::fixed_size
    pub unsafe fn release_fixed_size(block_ptr: NonNull<u8>) {
        // `ChunkFooter` is in the last `CHUNK_FOOTER_SIZE` bytes of the block.
        // SAFETY: Caller guarantees `block_ptr` is start of a fixed-size block, which is `BLOCK_SIZE` bytes
        let footer_ptr =
            unsafe { block_ptr.add(BLOCK_SIZE - CHUNK_FOOTER_SIZE) }.cast::<ChunkFooter>();

        // SAFETY: Caller guarantees `block_ptr` is start of a block created by `Allocator::new_fixed_size`,
        // so `footer_ptr` points to a valid `ChunkFooter` of a chunk created via `Arena::new_fixed_size`.
        // Caller guarantees they hold one of the block's ownerships, and don't use the block afterwards.
        unsafe { release_fixed_size_chunk(footer_ptr) };
    }
}

/// Metadata written to end of raw transfer buffer, at offset `ACTIVE_SIZE`.
///
/// Written by `napi/parser`, and by Oxlint for JS plugins and `RuleTester`. Read on JS side.
#[ast]
pub struct RawTransferMetadata {
    /// Offset of the data within buffer.
    /// In `napi/parser`, it's offset of `RawTransferData`. In Oxlint, it's offset of `Program`.
    pub data_offset: u32,
    /// Offset of lexer `Token`s within buffer.
    pub tokens_offset: u32,
    /// Number of lexer `Token`s.
    pub tokens_len: u32,
    /// Offset of first non-ASCII byte in source text, relative to start of source text.
    /// Length of source text if it's all ASCII.
    pub first_non_ascii_offset: u32,
    /// Offset of end of last non-ASCII character in source text, relative to start of source text.
    /// 0 if source text is all ASCII.
    pub last_non_ascii_char_end_offset: u32,
    /// `true` if AST is TypeScript.
    pub is_ts: bool,
    /// `true` if AST is JSX. Only used by Oxlint. Always `false` in `napi/parser`.
    pub is_jsx: bool,
    /// `true` if source text has a BOM. Only used by Oxlint. Always `false` in `napi/parser`.
    pub has_bom: bool,
}

#[cfg(test)]
mod tests {
    use std::alloc::Layout;

    use super::*;

    /// Exclusive 2nd ownership (`1 -> 2`) fails if the block already has `>= 2` owners,
    /// and succeeds again once the 2nd ownership is released.
    #[test]
    #[cfg_attr(
        all(miri, not(any(target_os = "linux", target_os = "windows", target_os = "android"))),
        ignore = "Miri does not support allocations aligned on 2 GiB"
    )]
    fn try_acquire_fixed_size_exclusive() {
        let allocator = Allocator::new_fixed_size(0).unwrap();
        // SAFETY: `allocator` was created with `Allocator::new_fixed_size`
        let block_ptr = unsafe { allocator.fixed_size_block_ptr() };

        // `allocator` is the only owner, so exclusive 2nd ownership can be acquired.
        // SAFETY: `block_ptr` is start of the block of `allocator`, which keeps the block alive.
        assert!(unsafe { Allocator::try_acquire_fixed_size_exclusive(block_ptr) });

        // Block already has 2 owners, so exclusive 2nd ownership cannot be acquired again.
        // SAFETY: As above.
        assert!(!unsafe { Allocator::try_acquire_fixed_size_exclusive(block_ptr) });

        // Release the 2nd ownership. Block is not freed, because `allocator` still owns it.
        // SAFETY: `block_ptr` is start of the block of `allocator`, which was created with `Allocator::new_fixed_size`.
        // We hold the 2nd ownership, and don't use the block via it after this.
        unsafe { Allocator::release_fixed_size(block_ptr) };
        write_to_allocator(&allocator);

        // Exclusive 2nd ownership can be acquired again, and released again.
        // SAFETY: As above.
        unsafe {
            assert!(Allocator::try_acquire_fixed_size_exclusive(block_ptr));
            Allocator::release_fixed_size(block_ptr);
        }
        write_to_allocator(&allocator);

        // Dropping `allocator` frees the block
        drop(allocator);
    }

    #[test]
    #[cfg_attr(
        all(miri, not(any(target_os = "linux", target_os = "windows", target_os = "android"))),
        ignore = "Miri does not support allocations aligned on 2 GiB"
    )]
    fn acquire_fixed_size_shared_multi_thread_release() {
        const WORKERS: usize = 8;

        #[derive(Clone, Copy)]
        struct SharedPtrs {
            block_ptr: NonNull<u8>,
            val_ptr: NonNull<u64>,
        }
        // SAFETY: `SharedPtrs` carries pointers to an already-initialized fixed-size block whose
        // payload is read-only across threads and whose deallocation is synchronized via `owners_count`.
        unsafe impl Send for SharedPtrs {}

        let allocator = Allocator::new_fixed_size(0).unwrap();
        let val_ptr = allocator.alloc_layout(Layout::new::<u64>()).cast::<u64>();
        // SAFETY: `val_ptr` is a valid aligned `u64` allocation in `allocator`.
        unsafe { val_ptr.write_volatile(0xCAFE_BABE_1234_5678) };

        // SAFETY: `allocator` was created with `Allocator::new_fixed_size`.
        let block_ptr = unsafe { allocator.fixed_size_block_ptr() };

        for _ in 0..WORKERS {
            // SAFETY: `block_ptr` belongs to `allocator`, which is alive here.
            unsafe { Allocator::acquire_fixed_size_shared(block_ptr) };
        }

        // Drop the original `Allocator` first while 8 shared owners still hold the block!
        drop(allocator);

        // Data in the block must remain readable until the very last shared owner releases it.
        // SAFETY: 8 shared ownerships still keep the block alive.
        assert_eq!(unsafe { val_ptr.read_volatile() }, 0xCAFE_BABE_1234_5678);

        let shared = SharedPtrs { block_ptr, val_ptr };
        std::thread::scope(|s| {
            for _ in 0..(WORKERS - 1) {
                s.spawn(move || {
                    let ptrs = shared;
                    // SAFETY: At least 1 remaining owner (on main thread) keeps the block alive during all 7 worker reads.
                    assert_eq!(unsafe { ptrs.val_ptr.read_volatile() }, 0xCAFE_BABE_1234_5678);
                    // SAFETY: Each thread releases its own acquired shared ownership and does not access the block afterwards.
                    unsafe { Allocator::release_fixed_size(ptrs.block_ptr) };
                });
            }
        });

        // 1 shared owner still remains on this thread; block is still alive!
        // SAFETY: Final shared ownership is still held on this thread.
        assert_eq!(unsafe { val_ptr.read_volatile() }, 0xCAFE_BABE_1234_5678);

        // Final release frees the block.
        // SAFETY: Releases the 8th and last shared ownership.
        unsafe { Allocator::release_fixed_size(block_ptr) };
    }

    /// Allocate space for a `u64` in `allocator`, and write to it.
    ///
    /// The allocation is small, so it's within the region which is committed initially on Linux and Windows,
    /// and `allocator` does not grow. So no memory is committed, and if the block has been freed,
    /// the write faults.
    fn write_to_allocator(allocator: &Allocator) {
        let ptr = allocator.alloc_layout(Layout::new::<u64>()).cast::<u64>();
        // SAFETY: `ptr` points to an allocation of a `u64`, and is aligned for `u64`.
        // Write is volatile, so compiler cannot remove it.
        unsafe { ptr.write_volatile(0x0123_4567_89AB_CDEF) };
    }
}
