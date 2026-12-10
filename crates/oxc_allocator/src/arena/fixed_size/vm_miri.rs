use std::{alloc::Layout, io, ptr::NonNull};

use super::PAGE_SIZE;

/// Miri stub for `VirtualMemory`. Replaces the real implementation in `vm_windows.rs` under Miri.
/// Models the reservation as a single `std::alloc::alloc` allocation and `commit` as a no-op
/// (under Miri, the whole region is already accessible from `alloc`).
///
/// This lets `cargo miri test` exercise the bump allocator and grow logic in `vm.rs` under Miri's
/// pointer-aliasing checker, even though Miri doesn't yet support `VirtualAlloc` directly
/// (see <https://github.com/rust-lang/miri/issues/4187>).
/// Modeled on `wasmtime`'s approach of swapping in a pure-Rust stub for OS-specific syscalls under Miri.
pub(super) struct VirtualMemory;

impl VirtualMemory {
    /// Reserve `size` bytes of address space.
    ///
    /// Allocates `size` bytes with `std::alloc::alloc`, aligned on `PAGE_SIZE`.
    /// The whole allocation is accessible immediately.
    ///
    /// Returns `Ok` with the pointer to the start of the reserved region,
    /// or `Err` if `size` is 0, or the allocation fails.
    pub fn reserve(size: usize) -> io::Result<NonNull<u8>> {
        if size == 0 {
            return Err(io::Error::other("cannot reserve zero bytes"));
        }
        let layout = Layout::from_size_align(size, PAGE_SIZE)
            .map_err(|_| io::Error::other("invalid layout"))?;
        // SAFETY: Checked above that `size` is non-zero
        let ptr = unsafe { std::alloc::alloc(layout) };
        NonNull::new(ptr).ok_or_else(|| io::Error::other("alloc failed"))
    }

    /// Commit `size` bytes of memory at `ptr`.
    ///
    /// No-op, which always returns `Ok`.
    ///
    /// # SAFETY
    ///
    /// The same requirements as the real implementation. This stub doesn't rely on them itself.
    ///
    /// * `ptr..ptr + size` must lie within an existing reservation made via [`reserve`].
    /// * `ptr` must be aligned on [`PAGE_SIZE`].
    /// * `size` must be greater than 0.
    ///
    /// [`reserve`]: Self::reserve
    pub unsafe fn commit(ptr: NonNull<u8>, size: usize) -> io::Result<()> {
        let _ = (ptr, size);

        // No-op. The whole region is already accessible memory from `alloc`.
        //
        // Note: `wasmtime` models this operation as zero-filling the region, but we don't want to do that.
        // 1. It would make tests under Miri slower.
        // 2. We want Miri to catch if we write to uninitialized memory.
        //    Actually, `VirtualAlloc(MEM_COMMIT)` zero-fills pages, so committed pages aren't uninitialized,
        //    but we don't want to rely on that.
        Ok(())
    }

    /// Free a reservation made via [`reserve`].
    ///
    /// Deallocates the allocation which [`reserve`] made, with `std::alloc::dealloc`.
    ///
    /// Returns `Err` if `size` and `PAGE_SIZE` don't form a valid `Layout`.
    /// That can't happen if the safety requirements below are met.
    ///
    /// # SAFETY
    ///
    /// * `reservation_ptr` must be the start of a reservation made by [`reserve`]
    ///   (either the original pointer, or one derived from it, with the same address).
    /// * `size` must be the same value passed to [`reserve`].
    /// * This reservation must not have been already freed.
    /// * Memory in the reservation must not be accessed after this call.
    ///
    /// [`reserve`]: Self::reserve
    pub unsafe fn free(reservation_ptr: NonNull<u8>, size: usize) -> io::Result<()> {
        let layout = Layout::from_size_align(size, PAGE_SIZE)
            .map_err(|_| io::Error::other("invalid layout"))?;
        // SAFETY: Caller guarantees `reservation_ptr` is the start of a reservation made by `reserve`,
        // which has not already been freed, and `size` is the value passed to `reserve`.
        // `reserve` allocated it with `std::alloc::alloc`, with this same `layout`.
        unsafe { std::alloc::dealloc(reservation_ptr.as_ptr(), layout) };
        Ok(())
    }
}
