//! Fixed-size allocators.
//!
//! - [`Allocator::new_fixed_size`]
//! - [`Allocator::from_fixed_size_block`]
//! - [`Allocator::fixed_size_block_ptr`]
//! - [`Allocator::set_cursor_ptr`]
//! - [`Allocator::fixed_size_id`]
//! - [`Allocator::fixed_size_is_double_owned_flag`]
//! - [`RawTransferMetadata`]
//! - constants describing the layout of fixed-size allocators

use std::{ptr::NonNull, sync::atomic::AtomicBool};

use oxc_ast_macros::ast;

use crate::{Allocator, arena::Arena, generated::fixed_size_constants};

pub use fixed_size_constants::{
    ACTIVE_SIZE, BLOCK_ALIGN, BLOCK_SIZE, BUFFER_SIZE, CHUNK_FOOTER_SIZE, CURSOR_MIN_ALIGN,
    RAW_METADATA_ALIGN, RAW_METADATA_SIZE, SOURCE_PADDING,
};

impl Allocator {
    /// Construct a static-sized [`Allocator`] backed by memory obtained directly from the system.
    ///
    /// The returned [`Allocator`] uses a single block of `BLOCK_SIZE` bytes, aligned on `BLOCK_ALIGN`.
    /// It cannot grow beyond that size.
    ///
    /// On Windows, memory is reserved via `VirtualAlloc`, and committed lazily, as the [`Allocator`] needs it.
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
    /// and the start of its allocatable region (which on Windows grows as more memory is committed).
    /// So the returned [`Allocator`] can grow, and free the block, the same as the original [`Allocator`] could.
    ///
    /// The returned [`Allocator`] is empty. Its cursor is at the end of the block's allocatable region.
    /// Use [`Allocator::set_cursor_ptr`] to preserve data at the end of the block.
    ///
    /// # SAFETY
    ///
    /// * `block_ptr` must point to start of a block belonging to an [`Allocator`] created with
    ///   [`Allocator::new_fixed_size`].
    /// * The block must not be freed while the returned [`Allocator`] exists.
    /// * Dropping the returned [`Allocator`] frees the block. Caller must not allow that to happen
    ///   (e.g. by wrapping it in [`ManuallyDrop`]), unless no other code will free the block.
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

    /// Get reference to `is_double_owned` flag of this fixed-size [`Allocator`].
    ///
    /// The flag is stored in the memory backing the [`Allocator`].
    /// It's `true` if both Rust and JS currently hold references to the [`Allocator`]'s block.
    ///
    /// - `false` initially.
    /// - Set to `true` when buffer is shared with JS.
    /// - When JS garbage collector collects the buffer, set back to `false` again.
    ///   Memory will be freed when the `FixedSizeAllocator` is dropped on Rust side.
    /// - Also set to `false` if `FixedSizeAllocator` is dropped on Rust side.
    ///   Memory will be freed in finalizer when JS garbage collector collects the buffer.
    ///
    /// # SAFETY
    ///
    /// This [`Allocator`] must have been created with [`Allocator::new_fixed_size`]
    /// or [`Allocator::from_fixed_size_block`].
    pub unsafe fn fixed_size_is_double_owned_flag(&self) -> &AtomicBool {
        // SAFETY: Safety requirements of `Arena::fixed_size_is_double_owned_flag`
        // are the same as for this method
        unsafe { self.arena().fixed_size_is_double_owned_flag() }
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
    /// `true` if AST is TypeScript.
    pub is_ts: bool,
    /// `true` if AST is JSX. Only used by Oxlint. Always `false` in `napi/parser`.
    pub is_jsx: bool,
    /// `true` if source text has a BOM. Only used by Oxlint. Always `false` in `napi/parser`.
    pub has_bom: bool,
}
