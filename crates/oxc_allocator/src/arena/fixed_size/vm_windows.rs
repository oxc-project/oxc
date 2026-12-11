use std::{
    ffi::c_void,
    io,
    ptr::{self, NonNull},
};

use windows_sys::Win32::System::Memory::{
    MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_NOACCESS, PAGE_READWRITE, VirtualAlloc, VirtualFree,
};

/// Page size on Windows. 4 KiB on every shipping Windows target (x86, x86_64, aarch64, etc).
///
/// Strictly the page size is queryable at runtime via `GetSystemInfo` / `SYSTEM_INFO::dwPageSize`
/// rather than statically guaranteed, but Microsoft has used 4 KiB on these architectures
/// for the entire history of Windows NT and changing it would break ABI for the existing software
/// ecosystem - so it's stable in practice.
///
/// Source: Raymond Chen, "What are the page sizes used by Windows on various processors?":
/// <https://devblogs.microsoft.com/oldnewthing/20210510-00/?p=105200>
///
/// # If `PAGE_SIZE` is wrong
///
/// Hardcoding 4 KiB does not introduce undefined behaviour even if the actual page size is larger
/// (e.g. 16 KiB or 64 KiB).
/// When `VirtualAlloc(MEM_COMMIT)` is called with an address or size that isn't aligned to the actual page,
/// Windows rounds the address down and the size up to the actual page boundary, so the range that gets committed
/// is always a *superset* of what we requested. Three properties keep this sound:
///
/// 1. The Container is aligned for any plausible page size.
///    `CONTAINER_ALIGN` (4 GiB) and `CONTAINER_SIZE` (2 GiB) are multiples of any page size up to 2 GiB,
///    so the rounded range never exits the Container at either end.
///
/// 2. We never write outside our tracked committed region (`start_ptr..container_end_ptr`).
///    The tracked region is always a subset of what the OS actually committed, so we never touch uncommitted memory.
///
/// 3. Subsequent grows may re-commit pages that an earlier rounding-up already committed.
///    Microsoft documents this as guaranteed success, not an error:
///
///    > An attempt to commit a page that is already committed does not cause the function to fail.
///    > This means that you can commit pages without first determining the current commitment state of each page.
///
///    > `VirtualAlloc` cannot reserve a reserved page. It can commit a page that is already committed.
///    > This means you can commit a range of pages, regardless of whether they have already been committed,
///    > and the function will not fail.
///
///    Source: <https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-virtualalloc>
///
/// The cost of being wrong: A few extra pages committed beyond what we track, and possibly some
/// redundant `VirtualAlloc(MEM_COMMIT)` calls. No UB.
pub(super) const PAGE_SIZE: usize = 4096;

/// Windows-specific allocator wrapper around `VirtualAlloc` and `VirtualFree`.
///
/// Stateless namespace - all operations are associated functions, not methods.
/// The OS owns the bookkeeping, we just pass the reservation pointer back in for each operation.
///
/// # Usage flow
///
/// ```ignore
/// const RESERVED_SIZE: usize = 1 << 32; // 4 GiB
/// let start_ptr = VirtualMemory::reserve(RESERVED_SIZE).unwrap();
///
/// // Free the parts of the reservation outside the region to keep (does nothing on Windows).
/// // Here we keep the whole reservation.
/// let (backing_ptr, backing_size) = unsafe {
///     VirtualMemory::trim(start_ptr, RESERVED_SIZE, start_ptr, RESERVED_SIZE)
/// }
/// .unwrap();
///
/// // Offset pointers to anywhere within reservation using `add` and `sub`
/// // (not `wrapping_add` / `wrapping_sub`), even though this memory is not committed yet
/// let end_ptr = unsafe { start_ptr.add(RESERVED_SIZE) };
/// let mid_ptr = unsafe { end_ptr.sub(RESERVED_SIZE / 2) };
/// let start_ptr2 = unsafe { mid_ptr.sub(RESERVED_SIZE / 2) };
/// assert_eq!(start_ptr, start_ptr2);
///
/// // Commit a range of memory in the middle
/// const COMMIT_SIZE: usize = 4 * 1024; // 4 KiB
/// unsafe { VirtualMemory::commit(mid_ptr, COMMIT_SIZE) }.unwrap();
///
/// // Write data to the committed region
/// unsafe { mid_ptr.write(123_u8) };
///
/// // Get reference to data, and/or read data back via a different pointer
/// // derived from original reservation pointer
/// let value = {
///     let value_ref: &u8 = unsafe { start_ptr.add(RESERVED_SIZE / 2).as_ref() };
///     *value_ref
/// };
/// assert_eq!(value, 123);
///
/// // Get distance between any two pointers pointing anywhere within reservation,
/// // both derived from the pointer returned by `VirtualMemory::reserve`,
/// // even though this crosses through committed and uncommitted regions
/// let size = unsafe { end_ptr.offset_from_unsigned(start_ptr) };
/// assert_eq!(size, RESERVED_SIZE);
///
/// // Free the whole reservation, including both committed and uncommitted regions.
/// // Pass the pointer and size which `trim` returned.
/// unsafe { VirtualMemory::free(backing_ptr, backing_size) }.unwrap();
/// ```
///
/// # Pointer provenance
///
/// The pointer returned by [`reserve`] has provenance covering the entire reservation,
/// including pages that have not yet been committed. The whole reservation is considered a single
/// "allocation" in Rust's memory model. Any pointers derived from it via `.add()` / `.sub()`
/// inherit that provenance and remain valid for reading and writing once
/// [`commit`] has made the relevant pages accessible.
///
/// We do not need to use the pointer returned from `VirtualAlloc(MEM_COMMIT)` for that, and
/// in fact must not, because doing so would split the chunk across multiple provenances and
/// break pointer arithmetic that crosses commit boundaries (it would be UB).
///
/// ## Evidence for this interpretation
///
/// `MEM_COMMIT` is a page-state change within an existing reservation, not the creation of a
/// new Rust allocation. Ralf Jung (who maintains Rust's memory model) has explicitly endorsed
/// treating an `mmap` or `VirtualAlloc` reservation as a single Rust allocation:
/// <https://github.com/rust-lang/unsafe-code-guidelines/issues/430#issuecomment-1697423817>
/// <https://github.com/rust-lang/miri/issues/4187>
///
/// `wasmtime` and `mmap-rs` rely on the same pattern in production code.
/// Microsoft's own documentation describes `MEM_COMMIT` as "changing the state of a region of pages",
/// rather than allocating, and the canonical MS example code accesses committed pages
/// via the original `VirtualAlloc(MEM_RESERVE)` pointer.
///
/// The pattern here almost exactly matches the code in `wasmtime`:
/// <https://github.com/bytecodealliance/wasmtime/blob/386a3280dee61f5c4120ce7cde621c1039e383d5/crates/wasmtime/src/runtime/vm/sys/windows/mmap.rs>
///
/// # `windows-sys` crate
///
/// `VirtualMemory` uses the battle-tested [`windows-sys`] crate for `VirtualAlloc` and `VirtualFree`.
///
/// Documentation for the underlying APIs:
/// <https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-virtualalloc>
/// <https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-virtualfree>
///
/// [`reserve`]: Self::reserve
/// [`commit`]: Self::commit
/// [`windows-sys`]: https://crates.io/crates/windows-sys
#[cfg_attr(miri, expect(dead_code))]
pub(super) struct VirtualMemory;

#[cfg_attr(miri, expect(dead_code))]
impl VirtualMemory {
    /// Reserve `size` bytes of address space, without committing any memory.
    ///
    /// Returns `Ok` with the pointer to the start of the reserved region,
    /// or `Err` carrying the OS error if `VirtualAlloc(MEM_RESERVE)` fails.
    ///
    /// `size` should be a multiple of [`PAGE_SIZE`].
    /// Windows rounds up internally if not, but passing a page-aligned value avoids depending on that behaviour.
    pub fn reserve(size: usize) -> io::Result<NonNull<u8>> {
        // SAFETY: `VirtualAlloc(null, _, MEM_RESERVE, _)` is always safe to call.
        // We're asking the OS to pick the address.
        let reservation_ptr =
            unsafe { VirtualAlloc(ptr::null(), size, MEM_RESERVE, PAGE_NOACCESS) };
        // `VirtualAlloc` returns null on failure
        NonNull::new(reservation_ptr.cast::<u8>()).ok_or_else(io::Error::last_os_error)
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
    /// Windows can only free a reservation as a whole, so this does nothing, and always returns `Ok`
    /// with `reservation_ptr` and `reservation_size` unchanged.
    /// The parts outside the region consume address space, but no memory.
    ///
    /// # Panics
    ///
    /// Panics if trimming fails, and then freeing the whole reservation fails too.
    /// This implementation never fails, so never panics.
    ///
    /// # SAFETY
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
    #[expect(clippy::inline_always, clippy::unnecessary_wraps)]
    #[inline(always)] // Because it's a no-op
    pub unsafe fn trim(
        reservation_ptr: NonNull<u8>,
        reservation_size: usize,
        keep_ptr: NonNull<u8>,
        keep_size: usize,
    ) -> io::Result<(NonNull<u8>, usize)> {
        let _ = (keep_ptr, keep_size);
        Ok((reservation_ptr, reservation_size))
    }

    /// Commit `size` bytes of memory at `ptr`, mapped read+write.
    ///
    /// Committing memory which is already committed succeeds.
    ///
    /// Returns `Err` carrying the OS error if `VirtualAlloc(MEM_COMMIT)` fails.
    ///
    /// # SAFETY
    ///
    /// * `ptr..ptr + size` must lie within an existing reservation made via [`reserve`]
    ///   (and within the part of it returned by [`trim`], if it has been trimmed).
    /// * `ptr` must be aligned on [`PAGE_SIZE`].
    /// * `size` must be greater than 0.
    ///
    /// [`reserve`]: Self::reserve
    /// [`trim`]: Self::trim
    pub unsafe fn commit(ptr: NonNull<u8>, size: usize) -> io::Result<()> {
        // SAFETY: Caller guarantees the range lies within an existing reservation.
        // On success, returns a non-null pointer to the start of the committed page range.
        // This equals `ptr` only when `ptr` is aligned to the OS page size. If not, it's rounded down.
        // We discard the pointer either way - see `VirtualMemory` type-level doc comment for why.
        // Returns null on failure.
        let result = unsafe {
            VirtualAlloc(ptr.as_ptr().cast::<c_void>(), size, MEM_COMMIT, PAGE_READWRITE)
        };
        if result.is_null() { Err(io::Error::last_os_error()) } else { Ok(()) }
    }

    /// Free a reservation made via [`reserve`].
    ///
    /// Frees both committed and uncommitted pages within the reserved region in a single call.
    ///
    /// Returns `Err` carrying the OS error if `VirtualFree(MEM_RELEASE)` fails.
    ///
    /// `size` is unused here (`VirtualFree(MEM_RELEASE)` doesn't need it) but is part of the API
    /// so the `#[cfg(miri)]` stub can pass it to `std::alloc::dealloc`. In release builds,
    /// after inlining, the unused load of `layout.size()` at the call site will be optimized out.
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
        let _ = size;

        // `MEM_RELEASE` requires `size = 0`. Docs state:
        // > If the `dwFreeType` parameter is `MEM_RELEASE`, this parameter must be 0 (zero).
        //
        // This frees both committed and uncommitted regions. Docs state:
        // > The function does not fail if you attempt to release pages that are in different states,
        // > some reserved and some committed. This means that you can release a range of pages
        // > without first determining the current commitment state.
        //
        // Returns non-zero on success. Docs state:
        // > If the function succeeds, the return value is nonzero.
        //
        // SAFETY: Caller guarantees `reservation_ptr` was returned by `trim` for a reservation which
        // has not been freed already. `trim` returns the pointer returned by `reserve` unchanged,
        // so `reservation_ptr` is the start of a live reservation.
        let result =
            unsafe { VirtualFree(reservation_ptr.as_ptr().cast::<c_void>(), 0, MEM_RELEASE) };
        if result == 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
    }
}
