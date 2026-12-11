use std::{alloc::Layout, io, ptr::NonNull};

use super::PAGE_SIZE;

/// Miri stub for `VirtualMemory`.
/// Replaces the real implementation in `vm_linux.rs` or `vm_windows.rs` under Miri.
///
/// Models the reservation as a single `std::alloc::alloc` allocation and `commit` as a no-op
/// (under Miri, the whole region is already accessible from `alloc`).
///
/// This lets `cargo miri test` exercise the bump allocator and grow logic in `vm.rs` under Miri's
/// pointer-aliasing checker, even though Miri doesn't yet support `VirtualAlloc` directly
/// (see <https://github.com/rust-lang/miri/issues/4187>), or `mmap` and `mprotect` with `PROT_NONE`.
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

    /// Free the parts of a reservation made via [`reserve`] which are outside the region
    /// `keep_ptr..keep_ptr + keep_size`, if the platform allows it.
    ///
    /// On success, returns pointer to start of the reservation and its size, after trimming.
    /// The size is no larger than `reservation_size`. Pass them to [`free`] to free the reservation.
    ///
    /// If trimming fails, frees the whole reservation, and returns `Err`.
    /// The reservation must not be used after that, and must not be passed to [`free`].
    ///
    /// The reservation is a single `std::alloc::alloc` allocation, which can only be freed as a whole.
    /// So this does nothing, and always returns `Ok` with `reservation_ptr` and `reservation_size` unchanged.
    ///
    /// # Panics
    ///
    /// Panics if trimming fails, and then freeing the whole reservation fails too.
    /// This stub never fails, so never panics.
    ///
    /// # SAFETY
    ///
    /// The same requirements as the real implementation. This stub doesn't rely on them itself.
    ///
    /// * `reservation_ptr` must be the start of a reservation made by [`reserve`],
    ///   and `reservation_size` must be the value passed to [`reserve`].
    /// * `keep_ptr` must be derived from `reservation_ptr`.
    /// * `keep_ptr..keep_ptr + keep_size` must lie within the reservation.
    /// * `keep_ptr` must be aligned on [`PAGE_SIZE`].
    /// * `keep_size` must be a multiple of [`PAGE_SIZE`].
    /// * Memory outside the region must not be accessed after this call.
    ///
    /// [`reserve`]: Self::reserve
    /// [`free`]: Self::free
    pub unsafe fn trim(
        reservation_ptr: NonNull<u8>,
        reservation_size: usize,
        keep_ptr: NonNull<u8>,
        keep_size: usize,
    ) -> io::Result<(NonNull<u8>, usize)> {
        let _ = (keep_ptr, keep_size);
        Ok((reservation_ptr, reservation_size))
    }

    /// Commit `size` bytes of memory at `ptr`.
    ///
    /// No-op, which always returns `Ok`.
    ///
    /// # SAFETY
    ///
    /// The same requirements as the real implementation. This stub doesn't rely on them itself.
    ///
    /// * `ptr..ptr + size` must lie within an existing reservation made via [`reserve`]
    ///   (and within the part of it returned by [`trim`], if it has been trimmed).
    /// * `ptr` must be aligned on [`PAGE_SIZE`].
    /// * `size` must be greater than 0.
    ///
    /// [`reserve`]: Self::reserve
    /// [`trim`]: Self::trim
    pub unsafe fn commit(ptr: NonNull<u8>, size: usize) -> io::Result<()> {
        let _ = (ptr, size);

        // No-op. The whole region is already accessible memory from `alloc`.
        //
        // Note: `wasmtime` models this operation as zero-filling the region, but we don't want to do that.
        // 1. It would make tests under Miri slower.
        // 2. We want Miri to catch if we write to uninitialized memory.
        //    Actually, the OS zero-fills committed pages (`VirtualAlloc(MEM_COMMIT)` on Windows,
        //    and new anonymous pages on Linux), so committed pages aren't uninitialized,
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
    /// * `reservation_ptr` and `size` must be the pointer and size returned by [`trim`] for a reservation
    ///   made by [`reserve`]. `reservation_ptr` can be the original pointer, or one derived from it,
    ///   with the same address.
    /// * This reservation must not have been already freed.
    /// * Memory in the reservation must not be accessed after this call.
    ///
    /// [`reserve`]: Self::reserve
    /// [`trim`]: Self::trim
    pub unsafe fn free(reservation_ptr: NonNull<u8>, size: usize) -> io::Result<()> {
        let layout = Layout::from_size_align(size, PAGE_SIZE)
            .map_err(|_| io::Error::other("invalid layout"))?;
        // SAFETY: Caller guarantees `reservation_ptr` and `size` were returned by `trim` for a reservation
        // made by `reserve`, which has not already been freed. `trim` returns the pointer returned by `reserve`,
        // and the size passed to it, unchanged. `reserve` allocated it with `std::alloc::alloc`,
        // with this same `layout`.
        unsafe { std::alloc::dealloc(reservation_ptr.as_ptr(), layout) };
        Ok(())
    }
}
