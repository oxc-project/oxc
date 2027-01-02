//! [`Arena::new_fixed_size`], [`Arena::from_fixed_size_block`], [`Arena::fixed_size_block_ptr`],
//! and other methods for fixed-size [`Arena`]s.
//!
//! [`Arena::new_fixed_size`] constructs an [`Arena`] of fixed size, aligned on a high boundary,
//! backed by memory obtained directly from the system. Used by raw transfer.
//!
//! [`Arena::from_fixed_size_block`] constructs an [`Arena`] which uses an existing fixed-size block.
//! [`Arena::fixed_size_block_ptr`] gets pointer to the block of a fixed-size [`Arena`].
//! [`Arena::fixed_size_id`] accesses metadata stored in the block's `ChunkFooter`.
//! They are the same on all platforms.
//!
//! On all platforms, a fixed-size [`Arena`] never allocates at the very start of its block
//! (see `MIN_CHUNK_START_OFFSET`).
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
//!   See `system.rs`.
//!
//! * Windows: Windows does not overcommit memory, so allocating the whole block up front would commit
//!   all of it, even though most of it is usually never used.
//!   Instead, we reserve 6 GiB of address space via `VirtualAlloc`, without committing it, and use the part of it
//!   which is aligned on `BLOCK_ALIGN` (4 GiB). Memory is committed lazily, as the `Arena` grows.
//!   See `vm.rs` and `vm_windows.rs`.
//!
//!   This also avoids `std`'s workaround for high-alignment allocations on Windows, which over-allocates
//!   and stores the real allocation pointer in a hidden slot, committing an extra page just for that pointer.
//!   <https://github.com/rust-lang/rust/blob/556d20a834126d2d0ac20743b9792b8474d6d03c/library/std/src/sys/alloc/windows.rs#L120-L137>
//!
//! * Linux: Linux does not allocate physical memory for a page until it's accessed, but it does count
//!   writable mappings towards overcommit accounting when they're created.
//!   With `vm.overcommit_memory` set to 0 (the default), Linux refuses to create a single writable
//!   mapping larger than RAM + swap. With it set to 2, Linux refuses to create writable mappings
//!   once the commit limit is reached.
//!   So allocating the whole block up front can fail, especially on systems with little memory.
//!   Instead, we use the same approach as on Windows.
//!   We reserve address space with an inaccessible mapping, which overcommit accounting doesn't count,
//!   and commit memory lazily, as the `Arena` grows.
//!   See `vm.rs` and `vm_linux.rs`.
//!
//! * Android: The default system allocator (Scudo) refuses allocations aligned on more than 16 MiB,
//!   so we use the same approach as Linux.
//!
//! * Other: Same as Mac OS.
//!   Note: Fixed size arenas are only supported on 64-bit platforms, so WASM32 is not relevant here.

use std::{
    ptr::NonNull,
    sync::atomic::{AtomicBool, Ordering},
};

use crate::fixed_size::{BLOCK_ALIGN, BLOCK_SIZE};

use super::{Arena, CHUNK_ALIGN, CHUNK_FOOTER_SIZE, ChunkFooter};

// Linux, Windows and Android use virtual memory
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "android"))]
mod vm;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "android"))]
use vm::dealloc_fixed_size_arena_chunk;

#[cfg(target_os = "windows")]
mod vm_windows;
#[cfg(target_os = "windows")]
use vm_windows::PAGE_SIZE;
#[cfg(all(target_os = "windows", not(miri)))]
use vm_windows::VirtualMemory;

#[cfg(any(target_os = "linux", target_os = "android"))]
mod vm_linux;
#[cfg(any(target_os = "linux", target_os = "android"))]
use vm_linux::PAGE_SIZE;
#[cfg(all(any(target_os = "linux", target_os = "android"), not(miri)))]
use vm_linux::VirtualMemory;

#[cfg(all(miri, any(target_os = "linux", target_os = "windows", target_os = "android")))]
mod vm_miri;
#[cfg(all(miri, any(target_os = "linux", target_os = "windows", target_os = "android")))]
use vm_miri::VirtualMemory;

// Other platforms use system allocator
#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "android")))]
mod system;
#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "android")))]
use system::dealloc_fixed_size_arena_chunk;

/// Check that the process has sufficient virtual address space for fixed-size allocators.
///
/// On Linux and Android, checks `RLIMIT_AS` (`ulimit -v`) and returns `false` if the soft limit
/// is finite and below 16 GiB. Returns `true` when `RLIMIT_AS` is `RLIM_INFINITY` (e.g. normal
/// hosts and containers limiting only physical memory), on other platforms, or under Miri.
pub fn has_sufficient_address_space() -> bool {
    cfg_select! {
        all(any(target_os = "linux", target_os = "android"), not(miri)) => {
            vm_linux::has_sufficient_address_space()
        }
        _ => {
            true
        }
    }
}

/// Offset within a fixed-size block of the lowest address that the `Arena`'s chunk can start at.
///
/// The `Arena` never allocates in the first `MIN_CHUNK_START_OFFSET` bytes of its block.
/// So no allocation is at the very start of the block. The block is aligned on `BLOCK_ALIGN` (4 GiB),
/// so the bottom 32 bits of a pointer to any allocation in the block are never 0.
///
/// `CHUNK_ALIGN` is the smallest offset which keeps the start of the chunk aligned on `CHUNK_ALIGN`.
///
/// On Linux and Windows, the chunk grows downwards as more memory is committed. Once the whole block is committed,
/// the chunk starts `MIN_CHUNK_START_OFFSET` bytes into the block (see `vm.rs`).
pub const MIN_CHUNK_START_OFFSET: usize = CHUNK_ALIGN;

// `ChunkFooter` lives in the last `CHUNK_FOOTER_SIZE` bytes of the block and must be aligned on `CHUNK_ALIGN` (16).
// `BLOCK_SIZE` and `CHUNK_FOOTER_SIZE` are both multiples of `CHUNK_ALIGN`.
//
// Chunk starts at least `MIN_CHUNK_START_OFFSET` bytes into the block. `MIN_CHUNK_START_OFFSET`
// must be a multiple of `CHUNK_ALIGN`, so start of the chunk is aligned on `CHUNK_ALIGN`,
// and must leave room for the `ChunkFooter`.
const _: () = {
    assert!(BLOCK_SIZE > 0);
    assert!(BLOCK_SIZE.is_multiple_of(CHUNK_ALIGN));
    assert!(BLOCK_SIZE >= CHUNK_FOOTER_SIZE);
    assert!(CHUNK_FOOTER_SIZE.is_multiple_of(CHUNK_ALIGN));
    assert!(MIN_CHUNK_START_OFFSET > 0);
    assert!(MIN_CHUNK_START_OFFSET.is_multiple_of(CHUNK_ALIGN));
    assert!(BLOCK_SIZE - CHUNK_FOOTER_SIZE >= MIN_CHUNK_START_OFFSET);
};

impl<const MIN_ALIGN: usize> Arena<MIN_ALIGN> {
    /// Construct an [`Arena`] which uses an existing fixed-size block, without altering the block.
    ///
    /// `block_ptr` is pointer to start of the block, which belongs to an [`Arena`] created with
    /// [`Arena::new_fixed_size`].
    ///
    /// Unlike [`Arena::from_raw_parts`], this method does not write a new `ChunkFooter`.
    /// It uses the block's existing `ChunkFooter`, which records the block's backing allocation,
    /// and the start of its allocatable region (which on Linux and Windows grows as more memory is committed).
    /// So the returned [`Arena`] can grow, and release the block, the same as the original [`Arena`] could.
    ///
    /// The returned [`Arena`] is empty. Its cursor is at the end of the block's allocatable region.
    ///
    /// # SAFETY
    ///
    /// * `block_ptr` must point to start of a block belonging to an [`Arena`] created with
    ///   [`Arena::new_fixed_size`].
    /// * The block must not be freed while the returned [`Arena`] exists.
    /// * Dropping the returned [`Arena`] releases ownership of the block (see `release_fixed_size_chunk`).
    ///   Caller must not allow that to happen (e.g. by wrapping it in [`ManuallyDrop`]),
    ///   unless caller holds one of the block's ownerships, and transfers it to the returned [`Arena`].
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

/// Release one owner's ownership of the fixed-size chunk whose footer is pointed to by `footer_ptr`.
///
/// A fixed-size chunk can have 2 owners at once (see [`ChunkFooter::is_double_owned`]).
///
/// * If the chunk's [`is_double_owned`] flag is `true`, set it to `false`, and do not deallocate the chunk.
///   The other owner still holds the chunk, and it will be deallocated when the other owner releases it.
/// * If the flag is `false`, this is the last owner, so deallocate the chunk.
///
/// `dealloc_chunk` in [`drop`] module calls this function when a fixed-size [`Arena`] is dropped.
/// [`Allocator::release_fixed_size`] also calls it.
///
/// Only the [`is_double_owned`] flag is accessed before deciding whether to deallocate the chunk,
/// so this function can be called while another thread is using an [`Arena`] which owns the chunk.
///
/// # SAFETY
///
/// * `footer_ptr` must point to a valid [`ChunkFooter`] of a chunk created via [`Arena::new_fixed_size`].
/// * Caller must hold one of the chunk's ownerships, and must not use the chunk after calling this function.
///
/// [`is_double_owned`]: ChunkFooter::is_double_owned
/// [`drop`]: super::drop
/// [`Allocator::release_fixed_size`]: crate::Allocator::release_fixed_size
pub unsafe fn release_fixed_size_chunk(footer_ptr: NonNull<ChunkFooter>) {
    // Swap `is_double_owned` flag in a block, so the `&AtomicBool` reference is not live
    // during the deallocation below (the `ChunkFooter` lives in the memory we're about to free)
    {
        // SAFETY: Caller guarantees `footer_ptr` points to a valid `ChunkFooter`.
        // The reference does not outlive this block.
        let is_double_owned_flag = unsafe { ChunkFooter::is_double_owned_flag(footer_ptr) };

        // * If `is_double_owned` is `true`, set it to `false` and exit.
        //   The other owner still holds the chunk. It will be deallocated when the other owner releases it.
        //
        // * If `is_double_owned` is already `false`, then either the chunk only ever had 1 owner,
        //   or the other owner has already released it. We can deallocate the chunk.
        //
        // Maybe a more relaxed `Ordering` would be OK, but I (@overlookmotel) am not sure,
        // so going with `Ordering::SeqCst` to be on safe side.
        // Releasing a chunk is rare, so it shouldn't matter much.
        // TODO: Figure out if can use `Ordering::Relaxed`.
        if is_double_owned_flag.swap(false, Ordering::SeqCst) {
            return;
        }
    }

    // SAFETY: Caller guarantees `footer_ptr` points to a valid `ChunkFooter` for a fixed-size chunk.
    // `is_double_owned` was `false`, so no other owner remains.
    unsafe { dealloc_fixed_size_arena_chunk(footer_ptr) };
}

#[cfg(test)]
mod tests {
    use std::{alloc::Layout, mem::ManuallyDrop};

    use super::*;

    #[test]
    // `Arena::new_fixed_size` on Mac OS and other platforms which use `system.rs` requests 2 GiB alignment,
    // which Miri does not support. On Linux and Windows, the Miri stub for `VirtualMemory` only requests
    // page alignment, so this test can run under Miri there.
    #[cfg_attr(
        all(miri, not(any(target_os = "linux", target_os = "windows", target_os = "android"))),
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

        // Allocate more than initial committed region on Linux and Windows, so `arena` grows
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

            // Allocate via `view`. On Linux and Windows, `view` grows.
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
        all(miri, not(any(target_os = "linux", target_os = "windows", target_os = "android"))),
        ignore = "Miri does not support allocations aligned on 2 GiB"
    )]
    fn drop_from_fixed_size_block_frees_block() {
        let arena: Arena = Arena::new_fixed_size(0).unwrap();
        // SAFETY: `arena` was created with `Arena::new_fixed_size`
        let block_ptr = unsafe { arena.fixed_size_block_ptr() };

        // Allocate more than initial committed region on Linux and Windows, so `arena` grows
        arena.alloc_layout(Layout::from_size_align(64 * 1024, 1).unwrap());

        // Don't drop `arena`, so it doesn't free the block
        let _arena = ManuallyDrop::new(arena);

        // SAFETY: `block_ptr` is start of the block of an `Arena` created with `Arena::new_fixed_size`.
        // That `Arena` is not used again, and does not free the block.
        // There are no references to data in the block.
        let view: Arena = unsafe { Arena::from_fixed_size_block(block_ptr) };

        // Allocate via `view`. On Linux and Windows, `view` grows.
        view.alloc_layout(Layout::from_size_align(256 * 1024, 1).unwrap());

        // Dropping `view` frees the block
        drop(view);
    }

    /// When a block has 2 owners, the block is not freed until both have released it.
    ///
    /// Here, the 2nd owner (e.g. a JS buffer's finalizer) releases the block first, via [`release_fixed_size_chunk`],
    /// and then the [`Arena`] is dropped.
    ///
    /// If the block was freed too early, writing to it would fault, because the block is returned to the OS
    /// when it's freed. Under Miri, this test also checks that the block is freed exactly once, and not leaked.
    #[test]
    // See comment on `from_fixed_size_block` test above
    #[cfg_attr(
        all(miri, not(any(target_os = "linux", target_os = "windows", target_os = "android"))),
        ignore = "Miri does not support allocations aligned on 2 GiB"
    )]
    fn double_owned_block_released_by_other_owner_first() {
        let arena = Arena::new_fixed_size(0).unwrap();
        let footer_ptr = arena.current_chunk_footer_ptr.get().unwrap();

        // Add a 2nd owner of the block.
        // SAFETY: `footer_ptr` points to `arena`'s `ChunkFooter`,
        // and the reference is not used after `arena` is dropped.
        let is_double_owned_flag = unsafe { ChunkFooter::is_double_owned_flag(footer_ptr) };
        let was_double_owned = is_double_owned_flag.swap(true, Ordering::SeqCst);
        assert!(!was_double_owned);

        // 2nd owner releases the block. Block is not freed, because `arena` still owns it.
        // SAFETY: `footer_ptr` points to the `ChunkFooter` of `arena`'s chunk, created via `Arena::new_fixed_size`.
        // The 2nd owner holds one of the block's ownerships, and does not use the block after this.
        unsafe { release_fixed_size_chunk(footer_ptr) };
        assert!(!is_double_owned_flag.load(Ordering::SeqCst));

        // Block is still usable via `arena`
        write_to_arena(&arena);

        // Dropping `arena` frees the block
        drop(arena);
    }

    /// When a block has 2 owners, the block is not freed until both have released it.
    ///
    /// Here, the [`Arena`] is dropped first, and then the 2nd owner releases the block.
    /// The 2nd owner is an [`Arena`] created with [`Arena::from_fixed_size_block`].
    ///
    /// See [`double_owned_block_released_by_other_owner_first`] for how this test detects errors.
    #[test]
    // See comment on `from_fixed_size_block` test above
    #[cfg_attr(
        all(miri, not(any(target_os = "linux", target_os = "windows", target_os = "android"))),
        ignore = "Miri does not support allocations aligned on 2 GiB"
    )]
    fn double_owned_block_released_by_arena_first() {
        let arena = Arena::new_fixed_size(0).unwrap();
        // SAFETY: `arena` was created with `Arena::new_fixed_size`
        let block_ptr = unsafe { arena.fixed_size_block_ptr() };
        let footer_ptr = arena.current_chunk_footer_ptr.get().unwrap();

        // Add a 2nd owner of the block.
        // SAFETY: `footer_ptr` points to the block's `ChunkFooter`, which is not freed until both owners
        // have released the block, and the reference is not used after that.
        let is_double_owned_flag = unsafe { ChunkFooter::is_double_owned_flag(footer_ptr) };
        let was_double_owned = is_double_owned_flag.swap(true, Ordering::SeqCst);
        assert!(!was_double_owned);

        write_to_arena(&arena);

        // Drop `arena`. Block is not freed, because the 2nd owner still owns it.
        drop(arena);

        // 2nd owner uses the block.
        // SAFETY: `block_ptr` is start of the block of an `Arena` created with `Arena::new_fixed_size`.
        // The 2nd owner holds one of the block's ownerships, and transfers it to `owner`.
        // No other `Arena` using the block exists. No references to data in the block exist.
        let owner: Arena = unsafe { Arena::from_fixed_size_block(block_ptr) };
        assert!(!is_double_owned_flag.load(Ordering::SeqCst));
        write_to_arena(&owner);

        // Dropping `owner` frees the block
        drop(owner);
    }

    /// Allocate space for a `u64` in `arena`, and write to it.
    ///
    /// The allocation is small, so it's within the region which is committed initially on Linux and Windows,
    /// and `arena` does not grow. So no memory is committed, and if the block has been freed,
    /// the write faults.
    fn write_to_arena(arena: &Arena) {
        let ptr = arena.alloc_layout(Layout::new::<u64>()).cast::<u64>();
        // SAFETY: `ptr` points to an allocation of a `u64`, and is aligned for `u64`.
        // Write is volatile, so compiler cannot remove it.
        unsafe { ptr.write_volatile(0x0123_4567_89AB_CDEF) };
    }
}
