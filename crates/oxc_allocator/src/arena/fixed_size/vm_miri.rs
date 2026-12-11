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

    pub unsafe fn free(reservation_ptr: NonNull<u8>, size: usize) -> io::Result<()> {
        let layout = Layout::from_size_align(size, PAGE_SIZE)
            .map_err(|_| io::Error::other("invalid layout"))?;
        // SAFETY: Caller guarantees `reservation_ptr` was returned by `reserve` with the same `size`,
        // so `layout` matches the original allocation
        unsafe { std::alloc::dealloc(reservation_ptr.as_ptr(), layout) };
        Ok(())
    }
}
