use std::{
    ffi::c_void,
    io,
    ptr::{self, NonNull},
    sync::atomic::{AtomicU8, Ordering},
};

use libc::{
    _SC_PAGESIZE, MAP_ANONYMOUS, MAP_FAILED, MAP_PRIVATE, PROT_NONE, PROT_READ, PROT_WRITE,
    RLIM_INFINITY, RLIMIT_AS, getrlimit, mmap, mprotect, munmap, rlim_t, rlimit, sysconf,
};

/// Page size used by fixed-size allocators on Linux.
///
/// Memory is committed in multiples of `PAGE_SIZE`, at addresses aligned on `PAGE_SIZE`.
/// `mprotect` fails if the address it's given is not aligned on the system's actual page size
/// (unlike Windows, Linux does not round the address down). So `PAGE_SIZE` must be a multiple of
/// the system's page size.
///
/// The system's page size depends on architecture and configuration. It's always 4 KiB on x86_64,
/// but other architectures can be configured with larger page sizes (e.g. 16 KiB on LoongArch,
/// or 64 KiB on some AArch64 and PowerPC distributions).
///
/// 64 KiB is the largest page size on any 64-bit little-endian architecture which Linux supports,
/// and it's a multiple of all smaller page sizes. So we use 64 KiB.
///
/// 4 KiB would be sufficient on x86_64, because its page size is always 4 KiB.
/// But we use 64 KiB regardless because:
///
/// - x86_64 binaries can run under emulation on systems with larger pages.
/// - Using the same value on all architectures means tests on x86_64 (where most CI runs) exercise
///   the same configuration which is used on all other architectures.
///
/// Committing memory in larger chunks than necessary costs almost nothing. Linux only allocates
/// physical memory for a page when it's first accessed. Committing only makes the memory accessible.
/// Committed memory does count towards overcommit accounting, but rounding up to a multiple of
/// 64 KiB adds less than 64 KiB per commit, which is too small to matter.
///
/// [`VirtualMemory::reserve`] checks that the system's page size is not larger than `PAGE_SIZE`,
/// and fails if it is.
///
/// That check should be unnecessary, because no 64-bit little-endian architecture which Linux
/// supports has a page size larger than 64 KiB. We keep it as insurance against that changing
/// (e.g. a new architecture or page size config), or an emulator reporting a larger page size.
/// If the page size was larger, `mprotect` would fail at unpredictable points as an `Arena` grows,
/// causing out-of-memory panics which would be hard to diagnose. The check makes creating
/// the `Arena` fail up front instead.
pub(super) const PAGE_SIZE: usize = 64 * 1024;

/// Check that the system's page size is not larger than [`PAGE_SIZE`].
///
/// Page sizes are always powers of 2, so if the system's page size is not larger than `PAGE_SIZE`,
/// `PAGE_SIZE` is a multiple of it.
///
/// Returns `Err` if the system's page size is larger than `PAGE_SIZE`.
///
/// The result is cached in a static, so `sysconf` is only called the first time this function is called.
/// If multiple threads call this function for the first time simultaneously, they may each call `sysconf`.
/// That's harmless, because they all get the same result.
///
/// `sysconf(_SC_PAGESIZE)` is not a system call. The C library just returns the page size, which it
/// recorded at process startup, so it's cheap. But this cache reduces the cost even further.
#[cfg_attr(miri, expect(dead_code))]
fn check_system_page_size_is_supported() -> io::Result<()> {
    /// Page size has not been checked yet.
    const UNCHECKED: u8 = 0;
    /// System's page size is not larger than `PAGE_SIZE`.
    const SUPPORTED: u8 = 1;
    /// System's page size is larger than `PAGE_SIZE`.
    const UNSUPPORTED: u8 = 2;

    /// Cached result of the check.
    static RESULT: AtomicU8 = AtomicU8::new(UNCHECKED);

    /// Check the system's page size, and cache the result in `RESULT`.
    #[cold]
    #[inline(never)]
    fn check_and_cache() -> bool {
        // SAFETY: `sysconf` is always safe to call
        let system_page_size = unsafe { sysconf(_SC_PAGESIZE) };

        // `sysconf(_SC_PAGESIZE)` can't fail on Linux in practice.
        // But if it did, it'd return -1, which `usize::try_from` rejects.
        let is_supported =
            usize::try_from(system_page_size).is_ok_and(|page_size| page_size <= PAGE_SIZE);

        RESULT.store(if is_supported { SUPPORTED } else { UNSUPPORTED }, Ordering::Relaxed);
        is_supported
    }

    // `Relaxed` ordering is sufficient, because `RESULT` doesn't guard access to any other data
    let result = RESULT.load(Ordering::Relaxed);
    let is_supported = if result == UNCHECKED { check_and_cache() } else { result == SUPPORTED };

    if is_supported {
        Ok(())
    } else {
        Err(io::Error::other("System page size is larger than `PAGE_SIZE`"))
    }
}

/// Check that the process has sufficient virtual address space (`RLIMIT_AS`) for fixed-size allocators.
///
/// Each fixed-size allocator reserves `CONTAINER_SIZE + CONTAINER_ALIGN` (6 GiB) of address space
/// before trimming to 2 GiB. A host process (e.g. a JS runtime with V8 isolates, worker threads,
/// and bundler/allocator mappings) typically already uses several GiB of virtual address space,
/// so a finite `RLIMIT_AS` below 16 GiB risks either failing reservation or starving subsequent
/// virtual memory allocations.
///
/// Normal hosts and containers that limit only physical memory (e.g. cgroup `MemoryMax`) have
/// `RLIM_INFINITY`, which passes this check. If `getrlimit` fails (e.g. blocked by a sandbox),
/// conservatively return `true`.
#[cfg_attr(miri, expect(dead_code))]
pub(super) fn has_sufficient_address_space() -> bool {
    const MIN_ADDRESS_SPACE_LIMIT: rlim_t = 16 * 1024 * 1024 * 1024;

    let mut limit = rlimit { rlim_cur: 0, rlim_max: 0 };
    // SAFETY: `limit` is a valid mutable `libc::rlimit`, and `RLIMIT_AS` is a valid resource.
    let res = unsafe { getrlimit(RLIMIT_AS, &raw mut limit) };
    if res != 0 {
        return true;
    }
    limit.rlim_cur == RLIM_INFINITY || limit.rlim_cur >= MIN_ADDRESS_SPACE_LIMIT
}

/// Linux-specific allocator wrapper around `mmap`, `mprotect`, and `munmap`. Also used on Android.
///
/// Stateless namespace - all operations are associated functions, not methods.
/// The OS owns the bookkeeping, we just pass pointers into the reservation back in for each operation.
///
/// - [`reserve`] maps a region of address space with `PROT_NONE`, so it's inaccessible.
///   Linux doesn't count inaccessible private mappings towards overcommit accounting,
///   so reserving succeeds whatever `vm.overcommit_memory` is set to, and however little memory
///   the system has. It only fails if the process runs out of address space
///   (e.g. if address space is limited with `ulimit -v`).
/// - [`commit`] makes part of the reservation readable and writable with `mprotect`.
///   Only committed memory counts towards overcommit accounting.
/// - [`trim`] unmaps the parts of the reservation which aren't needed.
///   Unlike Windows, Linux can unmap part of a mapping.
/// - [`free`] unmaps what remains of the reservation.
///
/// Usage, and pointer provenance, are the same as on Windows. See `VirtualMemory` in `vm_windows.rs`.
/// After [`trim`], pointers into the remaining part of the reservation retain the provenance
/// of the pointer returned by [`reserve`].
///
/// # `libc` crate
///
/// `VirtualMemory` uses the [`libc`] crate for `mmap`, `mprotect`, `munmap`, and `sysconf`.
///
/// Documentation for the underlying APIs, and overcommit accounting:
/// <https://man7.org/linux/man-pages/man2/mmap.2.html>
/// <https://man7.org/linux/man-pages/man2/mprotect.2.html>
/// <https://docs.kernel.org/mm/overcommit-accounting.html>
///
/// [`reserve`]: Self::reserve
/// [`commit`]: Self::commit
/// [`trim`]: Self::trim
/// [`free`]: Self::free
/// [`libc`]: https://crates.io/crates/libc
#[cfg_attr(miri, expect(dead_code))]
pub(super) struct VirtualMemory;

#[cfg_attr(miri, expect(dead_code))]
impl VirtualMemory {
    /// Reserve `size` bytes of address space, without committing any memory.
    ///
    /// Returns `Ok` with the pointer to the start of the reserved region,
    /// or `Err` if the system's page size is larger than [`PAGE_SIZE`], or `mmap` fails.
    ///
    /// `size` should be a multiple of [`PAGE_SIZE`].
    /// `mmap` rounds up internally if not, but passing a page-aligned value avoids depending on that behaviour.
    pub fn reserve(size: usize) -> io::Result<NonNull<u8>> {
        // `commit` and `trim` pass addresses aligned on `PAGE_SIZE` to `mprotect` and `munmap`,
        // which require addresses aligned on the system's page size.
        // So `PAGE_SIZE` must be a multiple of the system's page size.
        check_system_page_size_is_supported()?;

        // Map `size` bytes of address space. Arguments:
        //
        // - `ptr::null_mut()`: No address hint. The OS chooses where to place the mapping.
        // - `size`: Length of the mapping.
        // - `PROT_NONE`: The memory is inaccessible. Any access to it faults.
        //   `commit` makes parts of it readable and writable later.
        // - `MAP_PRIVATE | MAP_ANONYMOUS`: The mapping is private to this process, and not backed by a file.
        //   Its pages are filled with zeros when first accessed.
        // - `-1`: File descriptor. There's no file. Linux ignores this argument with `MAP_ANONYMOUS`,
        //   but the man page says portable code should pass -1.
        // - `0`: Offset within the file. It should be 0 with `MAP_ANONYMOUS`.
        //
        // Returns `MAP_FAILED` on failure.
        //
        // SAFETY: Without `MAP_FIXED`, `mmap` creates a new mapping at an address which isn't already in use,
        // so it doesn't affect any existing memory. So this call is always safe.
        let reservation_ptr =
            unsafe { mmap(ptr::null_mut(), size, PROT_NONE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0) };
        if reservation_ptr == MAP_FAILED {
            return Err(io::Error::last_os_error());
        }

        // Linux does not map anything at address 0 unless `MAP_FIXED` is used, which we don't.
        // If it somehow did, return an error. The mapping is leaked, but it consumes no memory.
        NonNull::new(reservation_ptr.cast::<u8>())
            .ok_or_else(|| io::Error::other("`mmap` returned a null pointer"))
    }

    /// Free the parts of a reservation made via [`reserve`] which are outside the region
    /// `keep_ptr..keep_ptr + keep_size`.
    ///
    /// Unmaps the parts before and after the region, so only the region remains reserved.
    /// On success, returns `keep_ptr` and `keep_size`, which is no larger than `reservation_size`.
    /// Pass them to [`free`] to free the reservation.
    ///
    /// If trimming fails, frees the whole reservation, and returns `Err`.
    /// The reservation must not be used after that, and must not be passed to [`free`].
    ///
    /// Unmapping can fail if the process has reached the limit on number of mappings (`vm.max_map_count`).
    /// Linux merges adjacent mappings with the same properties, so the reservation may be part of a larger
    /// mapping, and unmapping part of it may require splitting that mapping, which creates a new one.
    ///
    /// # Panics
    ///
    /// Panics if trimming fails, and then freeing the whole reservation fails too.
    /// There's nothing we can do to recover, and ignoring the error would leak address space.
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
    pub unsafe fn trim(
        reservation_ptr: NonNull<u8>,
        reservation_size: usize,
        keep_ptr: NonNull<u8>,
        keep_size: usize,
    ) -> io::Result<(NonNull<u8>, usize)> {
        /// # SAFETY
        /// `ptr..ptr + size` must be all that remains of the reservation.
        #[cold]
        #[inline(never)]
        unsafe fn free_after_failure(ptr: NonNull<u8>, size: usize) {
            // SAFETY: Caller guarantees `ptr..ptr + size` is all that remains of the reservation,
            // so it lies within the reservation, and no part of it has been unmapped already.
            // `trim`'s caller must not access the reservation after `trim` returns `Err`.
            unsafe { VirtualMemory::unmap(ptr, size) }.unwrap_or_else(|err| {
                panic!("Freeing virtual memory reservation failed during cleanup: {err}");
            });
        }

        // SAFETY: Caller guarantees `keep_ptr` is derived from `reservation_ptr`, and the region
        // lies within the reservation. So `reservation_ptr..keep_ptr` is within the reservation,
        // and `keep_ptr >= reservation_ptr`.
        let head_size = unsafe { keep_ptr.offset_from_unsigned(reservation_ptr) };
        // Caller guarantees the region lies within the reservation, so this subtraction cannot underflow
        let tail_size = reservation_size - head_size - keep_size;

        if head_size > 0 {
            // `reservation_ptr` was returned by `mmap`, so it's aligned on the system's page size,
            // as `munmap` requires.
            //
            // SAFETY: `reservation_ptr..keep_ptr` is the part of the reservation before the region,
            // and has not been unmapped already. Caller guarantees it's not accessed again.
            let result = unsafe { Self::unmap(reservation_ptr, head_size) };
            if let Err(err) = result {
                // SAFETY: Nothing has been unmapped yet (a failed `unmap` unmaps nothing),
                // so the whole reservation remains
                unsafe { free_after_failure(reservation_ptr, reservation_size) };
                return Err(err);
            }
        }

        if tail_size > 0 {
            // SAFETY: Caller guarantees the region lies within the reservation, so its end is in bounds
            let tail_ptr = unsafe { keep_ptr.add(keep_size) };

            // Caller guarantees `keep_ptr` is aligned on `PAGE_SIZE`, and `keep_size` is a multiple of it,
            // so `tail_ptr` is aligned on `PAGE_SIZE`. `reserve` checked that `PAGE_SIZE` is a multiple of
            // the system's page size, so `tail_ptr` is aligned on the system's page size, as `munmap` requires.
            //
            // SAFETY: `tail_ptr..tail_ptr + tail_size` is the part of the reservation after the region,
            // and has not been unmapped already. Caller guarantees it's not accessed again.
            let result = unsafe { Self::unmap(tail_ptr, tail_size) };
            if let Err(err) = result {
                // Free what remains of the reservation - from start of the region to end of the reservation.
                // If the part before the region was unmapped above, we must not unmap it again.
                // Its addresses may already have been reused for another mapping (e.g. by another thread).
                //
                // SAFETY: The part before the region has been unmapped (or was empty), and the failed `unmap`
                // of the part after it unmapped nothing. So `keep_ptr..keep_ptr + keep_size + tail_size`
                // is all that remains of the reservation.
                unsafe { free_after_failure(keep_ptr, keep_size + tail_size) };
                return Err(err);
            }
        }

        Ok((keep_ptr, keep_size))
    }

    /// Commit `size` bytes of memory at `ptr`, mapped read+write.
    ///
    /// Committing memory which is already committed succeeds.
    ///
    /// Returns `Err` carrying the OS error if `mprotect` fails.
    /// That happens if overcommit accounting refuses to commit the memory
    /// (e.g. if `vm.overcommit_memory` is set to 2, and the commit limit has been reached).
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
        // `reserve` mapped the pages as `PROT_NONE` (inaccessible).
        // `PROT_READ | PROT_WRITE` makes them readable and writable.
        // Pages still consume no physical memory until they're first written to.
        //
        // SAFETY: Caller guarantees the range lies within an existing reservation, so this only changes
        // protection of memory which we own. `reserve` checked that `PAGE_SIZE` is a multiple of
        // the system's page size, so `ptr` is aligned on the system's page size, as `mprotect` requires.
        let result =
            unsafe { mprotect(ptr.as_ptr().cast::<c_void>(), size, PROT_READ | PROT_WRITE) };
        // `mprotect` returns 0 on success
        if result == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
    }

    /// Free a reservation made via [`reserve`].
    ///
    /// Frees both committed and uncommitted pages within the reserved region in a single call.
    ///
    /// Returns `Err` carrying the OS error if `munmap` fails.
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
        // SAFETY: Caller guarantees `reservation_ptr..reservation_ptr + size` is what `trim` returned
        // for a reservation which has not been freed already, so it lies within the reservation,
        // and none of it has been unmapped. Caller guarantees it's not accessed after this call.
        unsafe { Self::unmap(reservation_ptr, size) }
    }

    /// Unmap `size` bytes of memory at `ptr`, which is all or part of a reservation.
    ///
    /// Returns `Err` carrying the OS error if `munmap` fails.
    /// That happens if `ptr` is not aligned on the system's page size,
    /// or if the process has reached the limit on number of mappings (see [`trim`]).
    ///
    /// If `munmap` fails, nothing has been unmapped. Linux performs every step which can fail
    /// (including splitting mappings) before it unmaps anything. A failed call may leave a mapping
    /// split in two, but all of its addresses remain mapped.
    ///
    /// # SAFETY
    ///
    /// * `ptr..ptr + size` must lie within a reservation made by [`reserve`].
    /// * No part of `ptr..ptr + size` may have been unmapped already.
    ///   Its addresses may have been reused for another mapping since.
    /// * Memory in `ptr..ptr + size` must not be accessed after this call.
    ///
    /// [`trim`]: Self::trim
    /// [`reserve`]: Self::reserve
    unsafe fn unmap(ptr: NonNull<u8>, size: usize) -> io::Result<()> {
        // SAFETY: Caller guarantees `ptr..ptr + size` is part of a reservation which hasn't
        // been unmapped, so we own it, and that it's not accessed after this call
        let result = unsafe { munmap(ptr.as_ptr().cast::<c_void>(), size) };
        // `munmap` returns 0 on success
        if result == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
    }
}
