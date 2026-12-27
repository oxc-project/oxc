//! Raw transfer.
//!
//! Code shared by `napi/parser` and Oxlint, for parsing source text which is in a raw transfer buffer.

// For raw transfer, use a buffer 2 GiB in size, with 4 GiB alignment.
// This ensures that all 64-bit pointers have the same value in upper 32 bits,
// so JS only needs to read the lower 32 bits to get an offset into the buffer.
//
// Buffer size only 2 GiB so 32-bit offsets don't have the highest bit set.
// This is advantageous for 2 reasons:
//
// 1. V8 stores small integers ("SMI"s) inline, rather than on heap, which is more performant.
//    But 31 bits is the max positive integer considered an SMI.
//
// 2. JS bitwise operators work only on signed 32-bit integers, with 32nd bit as sign bit.
//    So avoiding the 32nd bit being set enables using `>>` bitshift operator,
//    which is cheaper than `>>>`, and does not risk offsets being interpreted as negative.

use std::{
    alloc::Layout,
    ffi::c_void,
    mem::ManuallyDrop,
    ptr::{self, NonNull},
    str,
    sync::{OnceLock, atomic::AtomicU8},
};

use napi::{
    Env, Unknown,
    bindgen_prelude::{FromNapiValue, ToNapiValue},
    check_status,
    sys::{
        Status, napi_create_external_arraybuffer, napi_env, napi_get_arraybuffer_info, napi_value,
    },
};

use oxc_allocator::{
    Allocator,
    fixed_size::{
        ACTIVE_SIZE, BLOCK_ALIGN, BLOCK_SIZE, BUFFER_SIZE, CHUNK_FOOTER_SIZE, CURSOR_MIN_ALIGN,
        MIN_CHUNK_START_OFFSET, RawTransferMetadata, SOURCE_ALIGNMENT, SOURCE_PADDING,
    },
};
use oxc_parser::Source;
use oxc_span::SourceType;

/// Offset within the buffer of the end of the allocatable region (start of `ChunkFooter`).
const DATA_END_OFFSET: usize = BLOCK_SIZE - CHUNK_FOOTER_SIZE;

/// Offset within the buffer where [`RawTransferMetadata`] is written.
///
/// It's at the end of the allocatable region. After it sits `ChunkFooter`,
/// in the last `CHUNK_FOOTER_SIZE` bytes of the block.
const RAW_METADATA_OFFSET: usize = ACTIVE_SIZE;

const _: () = {
    // Padding which JS side leaves after source text must be the size which `Source` requires
    assert!(SOURCE_PADDING == Source::PADDING);

    // Alignment which JS side aligns start of source text on must be what `Source` requires,
    // for `Source::from_raw_parts` not to require any bytes before the source text to be readable
    assert!(SOURCE_ALIGNMENT == Source::ALIGNMENT);
    // Offsets in the buffer which are multiples of `SOURCE_ALIGNMENT` are aligned on it
    assert!(BLOCK_ALIGN.is_multiple_of(SOURCE_ALIGNMENT));

    // `RawTransferMetadata` must end before `ChunkFooter`, which is after `BUFFER_SIZE`
    assert!(RAW_METADATA_OFFSET + size_of::<RawTransferMetadata>() <= BUFFER_SIZE);
    assert!(RAW_METADATA_OFFSET.is_multiple_of(align_of::<RawTransferMetadata>()));
};

/// Raw transfer buffer, holding one of the ownerships of the buffer's block.
///
/// # Usage
///
/// ## Receiving a buffer from JS
///
/// Use [`RawTransferBuffer`] as the type of the buffer parameter of a `#[napi]` function,
/// and pass it to [`commit_buffer`], or convert it to an [`Allocator`] with [`RawTransferBuffer::into_allocator`]
/// and pass that to [`parse_into_buffer`].
/// JS passes the `ArrayBuffer` created by [`create_buffer`].
///
/// Give the parameter a `ts_arg_type`, so it's typed as `ArrayBuffer` in the TypeScript definitions.
///
/// ## Sending a buffer to JS
///
/// Create a [`RawTransferBuffer`] for the block of a fixed-size [`Allocator`] with [`RawTransferBuffer::acquire`],
/// and use it as an argument of a `ThreadsafeFunction`.
///
/// NAPI-RS converts the arguments of a `ThreadsafeFunction` call to JS values on the JS thread, when the call runs.
/// Creating a JS value requires a `napi_env`, which is only available then.
/// So [`RawTransferBuffer`] holds only a pointer to the block until then, and [`to_napi_value`]
/// creates an `ArrayBuffer`.
///
/// The `ArrayBuffer` covers the whole block, the same as `ArrayBuffer`s created by [`create_buffer`].
/// JS creates views covering only the first [`BUFFER_SIZE`] bytes - everything before the `ChunkFooter`,
/// including the allocatable region and [`RawTransferMetadata`] - so it cannot accidentally overwrite
/// the `ChunkFooter` at the end of the block.
///
/// # Invariants
///
/// The buffer is the block of an [`Allocator`] created with [`Allocator::new_fixed_size`],
/// so it's [`BLOCK_SIZE`] bytes long, and aligned on [`BLOCK_ALIGN`].
///
/// [`from_napi_value`] and [`RawTransferBuffer::acquire`] are the only ways to create a [`RawTransferBuffer`].
/// [`RawTransferBuffer::acquire`] requires a fixed-size [`Allocator`].
///
/// JS must only pass an `ArrayBuffer` created by [`create_buffer`]. [`from_napi_value`] checks the buffer's
/// length and alignment, but cannot check that it was created by [`create_buffer`], and passing any other
/// `ArrayBuffer` would likely cause UB.
/// Functions with a [`RawTransferBuffer`] parameter should make this a safety requirement for their caller.
///
/// # Ownership
///
/// A buffer's block can have 2 owners at once (see docs on [ownership of fixed-size blocks]).
/// A [`RawTransferBuffer`] is always one of them.
///
/// - [`from_napi_value`] acquires an ownership of the block. The `ArrayBuffer` created by [`create_buffer`]
///   is the other owner. It returns an error if the block already has 2 owners - i.e. the buffer is already
///   being used on Rust side (e.g. by an async task which is parsing into it).
/// - [`RawTransferBuffer::acquire`] acquires an ownership of an [`Allocator`]'s block. The [`Allocator`]
///   is the other owner. It returns `None` if the block already has 2 owners - e.g. the buffer has already
///   been sent to JS, and JS still holds it.
/// - Dropping a [`RawTransferBuffer`] releases its ownership.
/// - [`RawTransferBuffer::into_allocator`] transfers the ownership to an [`Allocator`],
///   which releases it when it's dropped.
/// - [`to_napi_value`] transfers the ownership to a JS `ArrayBuffer`,
///   which releases it when it's garbage collected.
///
/// So the block is not freed while a [`RawTransferBuffer`], or an [`Allocator`] created from one, exists,
/// even if the `ArrayBuffer` is garbage collected in the meantime. A function which returns an `AsyncTask`
/// can store the [`RawTransferBuffer`] in the task, and the block stays alive until the task is dropped.
///
/// For a buffer received from JS, the other owner is the JS `ArrayBuffer`, which never allocates in the block.
/// So the ownership also ensures that only one [`RawTransferBuffer`] or [`Allocator`] uses the block at a time.
///
/// # Why not NAPI-RS's `ArrayBuffer` or `Uint8Array`?
///
/// [`RawTransferBuffer`] holds only a pointer to the start of the buffer.
/// It differs from NAPI-RS's types in 3 ways:
///
/// - It does not create a `&[u8]` or `&mut [u8]` covering the buffer. NAPI-RS's `ArrayBuffer` creates
///   a `&[u8]` when it's received, and `Uint8Array` only provides access to its data via a `&[u8]`
///   or `&mut [u8]`. A reference asserts that all the memory it covers is initialized and accessible,
///   which may not be true of a raw transfer buffer.
/// - It's cheaper to receive than NAPI-RS's `Uint8Array`, which creates a reference to the JS object,
///   and deletes it again when it's dropped. `RawTransferBuffer` makes a single N-API call,
///   and acquiring and releasing its ownership of the block are a single atomic operation each.
/// - When sending a buffer to JS, NAPI-RS's `ArrayBuffer` requires a `napi_env` to create it.
///   NAPI-RS's `Uint8Array::with_external_data` does not, but if the JS runtime does not support external
///   `ArrayBuffer`s, it falls back to copying the data into a new `ArrayBuffer`. That would copy 2 GiB
///   of memory, and on Linux or Windows it would read memory which is not committed, which crashes.
///   [`to_napi_value`] returns an error instead.
///
/// [`from_napi_value`]: Self::from_napi_value
/// [`to_napi_value`]: Self::to_napi_value
/// [ownership of fixed-size blocks]: oxc_allocator::fixed_size
#[repr(transparent)]
pub struct RawTransferBuffer {
    /// Pointer to start of the buffer
    ptr: NonNull<u8>,
}

impl RawTransferBuffer {
    /// Acquire an ownership of the block of a fixed-size [`Allocator`], to send the block to JS.
    ///
    /// Returns `None` if the block already has 2 owners (e.g. the block has already been sent to JS,
    /// and JS still holds it).
    ///
    /// # SAFETY
    ///
    /// - `allocator` must have been created with [`Allocator::new_fixed_size`]
    ///   or [`Allocator::from_fixed_size_block`].
    /// - The returned [`RawTransferBuffer`] must not be converted into an [`Allocator`]
    ///   with [`RawTransferBuffer::into_allocator`]. The block's other owner is `allocator`,
    ///   and 2 [`Allocator`]s must not use the same block at once.
    pub unsafe fn acquire(allocator: &Allocator) -> Option<Self> {
        // SAFETY: Caller guarantees `allocator` was created with `Allocator::new_fixed_size`
        // or `Allocator::from_fixed_size_block`
        let ptr = unsafe { allocator.fixed_size_block_ptr() };

        // SAFETY: `ptr` is start of the block of an `Allocator` created with `Allocator::new_fixed_size`
        // (`Allocator::from_fixed_size_block` also requires its block to be created that way).
        // The block is not freed while `allocator` exists, and `allocator` is borrowed for this whole call.
        let acquired = unsafe { Allocator::acquire_fixed_size(ptr) };

        // Use `then`, not `then_some`, so the `RawTransferBuffer` is only created if the ownership was acquired.
        // Otherwise it'd be dropped, and release an ownership which it does not hold.
        acquired.then(|| Self { ptr })
    }

    /// Convert this [`RawTransferBuffer`] into an [`Allocator`] which uses the buffer's block.
    ///
    /// The [`RawTransferBuffer`]'s ownership of the block is transferred to the returned [`Allocator`],
    /// which releases it when it's dropped.
    ///
    /// The returned [`Allocator`] is empty. Its cursor is at the end of the block's allocatable region.
    /// See [`Allocator::from_fixed_size_block`].
    ///
    /// # SAFETY
    ///
    /// No live references to data in the block's allocatable region can exist.
    pub unsafe fn into_allocator(self) -> Allocator {
        // The ownership of the block is transferred to the `Allocator`.
        // So `self` must not be dropped, as that would release the ownership.
        let buffer = ManuallyDrop::new(self);

        // SAFETY: The buffer is the block of an `Allocator` created with `Allocator::new_fixed_size`
        // (see "Invariants" above).
        // `buffer` holds one of the block's ownerships, which is transferred to the `Allocator`.
        // So the block is not freed while the `Allocator` exists, and the `Allocator` releases the ownership
        // when it's dropped.
        // A `RawTransferBuffer` created by `acquire` is never converted into an `Allocator` (see its safety
        // requirements), so this one was created by `from_napi_value`. So the block's only other owner is
        // the JS `ArrayBuffer` created by `create_buffer`, which does not allocate in the block.
        // So no other `Allocator` using the block can be used to allocate while the `Allocator` exists.
        // Caller guarantees no live references to data in the block's allocatable region exist.
        unsafe { Allocator::from_fixed_size_block(buffer.ptr) }
    }
}

impl Drop for RawTransferBuffer {
    /// Release [`RawTransferBuffer`]'s ownership of the block.
    fn drop(&mut self) {
        // SAFETY: The buffer is the block of an `Allocator` created with `Allocator::new_fixed_size`
        // (see "Invariants" above).
        // `from_napi_value` or `acquire` acquired one of the block's ownerships for this `RawTransferBuffer`.
        // It's not been transferred to an `Allocator` or a JS `ArrayBuffer`, because `into_allocator`
        // and `to_napi_value` do not drop the `RawTransferBuffer`. It does not use the block again.
        unsafe { Allocator::release_fixed_size(self.ptr) };
    }
}

// SAFETY: `RawTransferBuffer` holds only a pointer to the block, and one of the block's ownerships.
// It doesn't access the block itself, except to release its ownership, which can be done from any thread
// (see `Allocator::release_fixed_size`).
unsafe impl Send for RawTransferBuffer {}

impl FromNapiValue for RawTransferBuffer {
    /// Create a [`RawTransferBuffer`] from a JS value, which should be an `ArrayBuffer`,
    /// and acquire an ownership of the buffer's block.
    ///
    /// # Errors
    ///
    /// Returns [`napi::Error`] if `napi_val` is not an `ArrayBuffer` which is [`BLOCK_SIZE`] bytes long,
    /// and aligned on [`BLOCK_ALIGN`], or if the buffer is already being used on Rust side
    /// (its block already has 2 owners).
    ///
    /// # SAFETY
    ///
    /// - `env` must be a valid `napi_env`.
    /// - `napi_val` must be a valid `napi_value`, belonging to `env`.
    /// - Must be called on the thread which `env` belongs to.
    unsafe fn from_napi_value(env: napi_env, napi_val: napi_value) -> napi::Result<Self> {
        let mut data_ptr = ptr::null_mut();
        let mut len = 0;
        // SAFETY: Caller guarantees `env` and `napi_val` are valid.
        // N-API returns an error status if the value is not an `ArrayBuffer`.
        let status =
            unsafe { napi_get_arraybuffer_info(env, napi_val, &raw mut data_ptr, &raw mut len) };
        check_status!(status, "Buffer must be an `ArrayBuffer`")?;

        if len != BLOCK_SIZE {
            return Err(napi::Error::from_reason("Buffer has incorrect length"));
        }

        if !data_ptr.addr().is_multiple_of(BLOCK_ALIGN) {
            return Err(napi::Error::from_reason("Buffer is not correctly aligned"));
        }

        // SAFETY: N-API only allows data pointer to be null if the `ArrayBuffer` is empty.
        // We checked above that its length is `BLOCK_SIZE`, so it isn't empty.
        let ptr = unsafe { NonNull::new_unchecked(data_ptr) }.cast::<u8>();

        // Acquire an ownership of the block.
        // If the block already has 2 owners, the buffer is already being used on Rust side.
        // SAFETY: JS is required to pass a buffer created by `create_buffer` (see "Invariants" above),
        // so it's the block of an `Allocator` created with `Allocator::new_fixed_size`.
        // The `ArrayBuffer` owns the block, and it's alive while this function runs,
        // so the block is not freed while this function runs.
        let acquired = unsafe { Allocator::acquire_fixed_size(ptr) };
        if !acquired {
            return Err(napi::Error::from_reason(
                "Buffer is already being used by another raw transfer call",
            ));
        }

        Ok(Self { ptr })
    }
}

impl ToNapiValue for RawTransferBuffer {
    /// Create an `ArrayBuffer` covering the block, and transfer [`RawTransferBuffer`]'s ownership
    /// of the block to it.
    ///
    /// For sending a buffer created with [`RawTransferBuffer::acquire`] to JS.
    /// Converting a buffer which was received from JS back to a JS value would create a 2nd `ArrayBuffer`
    /// covering the same memory.
    ///
    /// # Errors
    ///
    /// Returns [`napi::Error`] if creating the `ArrayBuffer` fails, or the JS runtime does not support
    /// external `ArrayBuffer`s.
    ///
    /// # SAFETY
    ///
    /// - `env` must be a valid `napi_env`.
    /// - Must be called on the thread which `env` belongs to.
    unsafe fn to_napi_value(env: napi_env, val: Self) -> napi::Result<napi_value> {
        // Ownership of the block is transferred to `create_external_array_buffer`.
        // So `val` must not be dropped, as that would release the ownership - hence `ManuallyDrop`.
        let val = ManuallyDrop::new(val);

        // SAFETY: Caller guarantees `env` is a valid `napi_env`, and this function is called on its thread.
        // The buffer is the block of an `Allocator` created with `Allocator::new_fixed_size`
        // (see "Invariants" above), and `val` holds one of the block's ownerships.
        // That ownership is transferred to `create_external_array_buffer`.
        unsafe { create_external_array_buffer(env, val.ptr) }
    }
}

/// Check if raw transfer is supported in this JS runtime and this process.
///
/// This module is only compiled on 64-bit little-endian platforms, so this function only checks
/// requirements of the JS runtime and the process.
/// [`crate::raw_transfer_supported`] checks the platform.
///
/// Checks that the process's maximum address space (`RLIMIT_AS` on Unix) leaves room for
/// [`create_buffer`]'s reservation (see `rlimit_as_is_sufficient`), and that the JS runtime
/// supports external `ArrayBuffer`s (see `external_array_buffers_supported`).
///
/// The checks are only performed once per process, and the result is cached.
/// What's checked depends on how the JS runtime was built, so the result is the same for all
/// JS environments (e.g. worker threads) in the process.
pub fn raw_transfer_supported(env: Env) -> bool {
    /// Result of the checks. Set on first call.
    static SUPPORTED: OnceLock<bool> = OnceLock::new();

    // If multiple threads call this function at the same time, only one performs the checks,
    // and the others wait for it to complete
    *SUPPORTED.get_or_init(|| rlimit_as_is_sufficient() && external_array_buffers_supported(env))
}

/// Minimum finite `RLIMIT_AS` (maximum address space) for which raw transfer is supported.
///
/// [`create_buffer`] reserves 6 GiB of address space: a 2 GiB buffer, aligned on 4 GiB
/// (see [`oxc_allocator::fixed_size::BLOCK_SIZE`] and [`BLOCK_ALIGN`]).
/// The JS runtime and the rest of the process need address space as well, on top of that.
///
/// `RLIMIT_AS` counts all of the process's mappings, including untouched reservations,
/// so with a finite limit smaller than all of that combined, [`create_buffer`] will fail.
///
/// 16 GiB leaves ample headroom above the 6 GiB reservation for the rest of the process.
/// It only affects processes with a finite `RLIMIT_AS` (`ulimit -v`), which are rare,
/// and in those, falling back to parsing without raw transfer is better than failing.
#[cfg(unix)]
const MIN_RLIMIT_AS: u64 = 16 * 1024 * 1024 * 1024;

/// Check that the process's `RLIMIT_AS` (maximum address space) is compatible with raw transfer.
///
/// If `RLIMIT_AS` is unlimited (the default on Linux), or large enough for [`create_buffer`]'s
/// reservation with headroom for the rest of the process, returns `true`.
/// Otherwise returns `false`, so [`raw_transfer_supported`] reports raw transfer as unsupported,
/// and callers fall back to parsing without it, instead of getting an error from
/// [`create_buffer`] later.
///
/// On non-Unix platforms there is no equivalent limit, so always returns `true`.
#[cfg(unix)]
fn rlimit_as_is_sufficient() -> bool {
    let mut limit = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
    // SAFETY: `limit` is a valid pointer to a `libc::rlimit`.
    // `getrlimit` does not allocate, lock, or block.
    if unsafe { libc::getrlimit(libc::RLIMIT_AS, &raw mut limit) } != 0 {
        // Cannot read the limit - assume it does not constrain raw transfer.
        return true;
    }

    limit.rlim_cur == libc::RLIM_INFINITY || limit.rlim_cur >= MIN_RLIMIT_AS
}

#[cfg(not(unix))]
fn rlimit_as_is_sufficient() -> bool {
    // `RLIMIT_AS` is a Unix concept, and there is no cheap equivalent on other platforms.
    true
}

/// Check if the JS runtime supports external `ArrayBuffer`s.
///
/// [`create_buffer`] creates an external `ArrayBuffer`. Some JS runtimes do not allow that
/// (e.g. Electron, which enables V8's sandbox). Checks by creating a 1-byte external `ArrayBuffer`.
/// It's never returned to JS, so it becomes garbage when this function returns.
///
/// The `ArrayBuffer` is 1 byte, not 0 bytes, because a JS runtime may handle empty `ArrayBuffer`s
/// as a special case (e.g. create a normal empty `ArrayBuffer`, without checking whether external
/// `ArrayBuffer`s are supported). Then the check would not exercise the same path as `create_buffer`.
///
/// Must only be called once per process, so only one `ArrayBuffer` is ever created using `PROBE_DATA`.
/// [`raw_transfer_supported`] ensures this.
fn external_array_buffers_supported(env: Env) -> bool {
    /// Memory for the `ArrayBuffer`.
    ///
    /// It's static, so it never needs to be freed, and no finalizer is required.
    /// It's an `AtomicU8`, so it's mutable memory, and a `*mut u8` pointer to it is valid for writes.
    /// `AtomicU8` is only used as a `Sync` cell with interior mutability. It's never accessed atomically.
    ///
    /// Node.js 14 and 16 (at least) abort the process if 2 external `ArrayBuffer`s with the same address
    /// exist at the same time, because V8 tracked all `ArrayBuffer` memory in a global registry keyed by address
    /// (<https://github.com/nodejs/node/issues/32463>). Newer versions of V8 only do that for WASM memory.
    ///
    /// This function is only called once, so only one `ArrayBuffer` is ever created using this memory.
    static PROBE_DATA: AtomicU8 = AtomicU8::new(0);

    let mut array_buffer = ptr::null_mut();

    // SAFETY: `env` is a valid `napi_env`.
    // `PROBE_DATA` is 1 byte, and lives for the whole life of the process, so it outlives the `ArrayBuffer`.
    // It's static, so doesn't need to be freed, and no finalizer is required.
    // The pointer from `AtomicU8::as_ptr` is valid for reads and writes.
    let status = unsafe {
        napi_create_external_arraybuffer(
            env.raw(),
            PROBE_DATA.as_ptr().cast::<c_void>(),
            1,
            None,
            ptr::null_mut(),
            &raw mut array_buffer,
        )
    };

    // `napi_no_external_buffers_allowed` means external `ArrayBuffer`s are not supported.
    // Treat any other error as not supported too.
    // Whatever the result, there's nothing to free, because `PROBE_DATA` is static.
    status == Status::napi_ok
}

/// Create a raw transfer buffer, and return it to JS as an `ArrayBuffer`.
///
/// The buffer is the block of a fixed-size [`Allocator`]: [`BLOCK_SIZE`] bytes, aligned on [`BLOCK_ALIGN`].
/// The `ArrayBuffer` owns the block. The block is freed when the `ArrayBuffer` is garbage collected,
/// or, if Rust side also owns the block at that time, once Rust side releases its ownership too.
///
/// On Linux and Windows, memory in the buffer is committed lazily. Initially only the end of the buffer is committed.
/// JS must not read or write memory in the buffer before the start of the committed region.
/// JS can read the start of the committed region from the buffer (see `COMMITTED_START_POINTER_POS`),
/// and call [`commit_buffer`] to commit more memory.
///
/// # Errors
///
/// Returns [`napi::Error`] if allocating the buffer fails, or the JS runtime does not support
/// external `ArrayBuffer`s.
pub fn create_buffer(env: &Env) -> napi::Result<Unknown<'_>> {
    // ID is not used for raw transfer buffers, so use 0
    let Some(allocator) = Allocator::new_fixed_size(0) else {
        return Err(napi::Error::from_reason("Failed to allocate raw transfer buffer"));
    };
    // The `ArrayBuffer` takes ownership of the block, and its finalizer frees it.
    // So `allocator` must not free the block - hence `ManuallyDrop`.
    let allocator = ManuallyDrop::new(allocator);
    // SAFETY: `allocator` was created with `Allocator::new_fixed_size`
    let block_ptr = unsafe { allocator.fixed_size_block_ptr() };

    // Create an external `ArrayBuffer` covering the whole block.
    // SAFETY: `env` is a valid `napi_env`, and this function is called on its thread.
    // `block_ptr` is start of the block of an `Allocator` created with `Allocator::new_fixed_size`.
    // `allocator` holds the block's only ownership, and it's transferred to `create_external_array_buffer`.
    let array_buffer = unsafe { create_external_array_buffer(env.raw(), block_ptr) }?;

    // Return `Unknown`, not NAPI-RS's `ArrayBuffer`. Every way of creating an `ArrayBuffer` creates
    // a `&[u8]` covering the whole buffer, which would be UB. On Linux and Windows, most of the buffer's
    // memory is not committed, and on other platforms it's uninitialized.
    // `Unknown` just wraps the `napi_value`, without touching the buffer's memory.
    //
    // SAFETY: `array_buffer` is a valid `napi_value` belonging to `env`.
    Ok(unsafe { Unknown::from_raw_unchecked(env.raw(), array_buffer) })
}

/// Create an external `ArrayBuffer` covering a fixed-size block.
///
/// Caller transfers one of the block's ownerships to this function:
///
/// - If the `ArrayBuffer` is created, it takes the ownership. Its finalizer ([`finalize_buffer`])
///   releases the ownership when the `ArrayBuffer` is garbage collected.
/// - If the JS runtime does not support external `ArrayBuffer`s (e.g. Electron), the ownership is released.
/// - If any other error occurs, the JS runtime may have taken the ownership, and may call the finalizer.
///   So the ownership is not released, to avoid releasing it twice. If the JS runtime did not take it,
///   the block is leaked.
///
/// Don't use NAPI-RS's `ArrayBuffer::from_external` or `Uint8Array::with_external_data` instead.
/// If the JS runtime doesn't support external buffers, they fall back to copying the data into a new
/// `ArrayBuffer`. That would read all of the block, including uncommitted memory on Linux or Windows.
/// `ArrayBuffer::from_external` also creates a `&[u8]` covering the whole block.
///
/// # Errors
///
/// Returns [`napi::Error`] if creating the `ArrayBuffer` fails, or the JS runtime does not support
/// external `ArrayBuffer`s.
///
/// # SAFETY
///
/// - `env` must be a valid `napi_env`.
/// - Must be called on the thread which `env` belongs to.
/// - `block_ptr` must point to start of a block belonging to an [`Allocator`] created with
///   [`Allocator::new_fixed_size`].
/// - Caller must hold one of the block's ownerships, and transfers it to this function.
unsafe fn create_external_array_buffer(
    env: napi_env,
    block_ptr: NonNull<u8>,
) -> napi::Result<napi_value> {
    let mut array_buffer = ptr::null_mut();
    // SAFETY: Caller guarantees `env` is a valid `napi_env`, and this function is called on its thread.
    // Caller guarantees `block_ptr` points to the start of a block, which is `BLOCK_SIZE` bytes long.
    // The block stays valid until all its owners have released their ownerships,
    // and the `ArrayBuffer` holds one of them until its finalizer releases it.
    let status = unsafe {
        napi_create_external_arraybuffer(
            env,
            block_ptr.as_ptr().cast::<c_void>(),
            BLOCK_SIZE,
            Some(finalize_buffer),
            ptr::null_mut(),
            &raw mut array_buffer,
        )
    };

    if status == Status::napi_no_external_buffers_allowed {
        // JS runtime refused to create the `ArrayBuffer` (e.g. Electron), so it hasn't taken ownership
        // of the block. Release the ownership.
        // SAFETY: Caller guarantees `block_ptr` is start of the block of an `Allocator` created with
        // `Allocator::new_fixed_size`, and that they've transferred one of the block's ownerships
        // to this function. It's not used again.
        unsafe { Allocator::release_fixed_size(block_ptr) };
        return Err(napi::Error::from_reason(
            "Raw transfer is not supported in this JS runtime, as it does not support external `ArrayBuffer`s",
        ));
    }

    // If any other error occurs, the JS runtime may have taken ownership of the block,
    // and may call the finalizer, which releases it. So leak the ownership, rather than risk releasing it twice.
    check_status!(status, "Failed to create raw transfer buffer")?;

    Ok(array_buffer)
}

/// Finalizer for `ArrayBuffer`s created by [`create_external_array_buffer`].
///
/// Called when the `ArrayBuffer` is garbage collected. Releases the `ArrayBuffer`'s ownership of the block.
/// This frees the block, unless another owner still holds it (e.g. an async task in `napi/parser`,
/// or the `Allocator` on Rust side in Oxlint).
///
/// # SAFETY
///
/// `data` must be the pointer to start of the block passed to `napi_create_external_arraybuffer`
/// in [`create_external_array_buffer`].
unsafe extern "C" fn finalize_buffer(_env: napi_env, data: *mut c_void, _hint: *mut c_void) {
    // SAFETY: Caller guarantees `data` is pointer to start of a block, so it's not null
    let block_ptr = unsafe { NonNull::new_unchecked(data.cast::<u8>()) };

    // Release the `ArrayBuffer`'s ownership of the block. This frees the block, unless it has another owner.
    // Don't create an `Allocator` for the block and drop it. That would read the block's `ChunkFooter`,
    // which another owner might be writing to on another thread.
    // SAFETY: Caller guarantees `block_ptr` is start of a block belonging to an `Allocator` created with
    // `Allocator::new_fixed_size`. The `ArrayBuffer` owns the block, and it has been garbage collected,
    // so it does not use the block again.
    unsafe { Allocator::release_fixed_size(block_ptr) };
}

/// Commit memory in a raw transfer buffer, so JS can write to the buffer from `offset` to the end.
///
/// On Linux and Windows, memory in the buffer is committed lazily (see [`create_buffer`]).
/// JS must call this function before writing to memory before the start of the committed region.
///
/// On other platforms, the OS commits memory on demand, and this function does nothing.
///
/// # SAFETY
///
/// Caller must ensure the buffer was created by [`create_buffer`].
///
/// # Panics
///
/// Panics if `offset` is after `ACTIVE_SIZE`, or is in the region at the start of the buffer
/// which the allocator never uses, or if committing memory fails.
pub unsafe fn commit_buffer(buffer: RawTransferBuffer, offset: u32) {
    let offset = offset as usize;
    assert!(offset <= ACTIVE_SIZE);

    // Create `Allocator` which uses the buffer's block.
    // `buffer`'s ownership of the block is transferred to it, and it releases the ownership when it's dropped.
    //
    // SAFETY: No references to data in the block exist. Rust code only takes references to data in the block
    // while parsing into it, and `buffer`'s ownership ensures nothing else on Rust side is using the block.
    let allocator = unsafe { buffer.into_allocator() };

    // Allocate from `offset` to end of the allocatable region. This commits memory, if required.
    // `allocator` is empty, so the allocation starts at `offset`.
    // We don't use the allocation. `allocator` is dropped at end of this function.
    //
    // SAFETY: Alignment 1 is a power of 2. The assert above ensures `offset <= ACTIVE_SIZE`,
    // so `DATA_END_OFFSET - offset` cannot underflow, and is at most `DATA_END_OFFSET`,
    // which is less than `isize::MAX`.
    let layout = unsafe { Layout::from_size_align_unchecked(DATA_END_OFFSET - offset, 1) };
    allocator.alloc_layout(layout);
}

/// Parse source text which is in the buffer which `allocator` uses, writing the AST into the buffer.
///
/// 1. Sets `allocator`'s cursor to before the source text.
/// 2. Creates a [`Source`] from the source text in the buffer, without copying it.
///    Writes `SOURCE_PADDING` zero bytes after the source text.
/// 3. Calls `parse` with the `Source`. `parse` parses it, writes the AST etc into the `Source`'s
///    `Allocator` (`allocator`), and returns [`RawTransferMetadata`].
/// 4. Writes the `RawTransferMetadata` into the buffer, at offset `ACTIVE_SIZE`.
///
/// # SAFETY
///
/// Caller must ensure:
/// * `allocator` was created with [`RawTransferBuffer::into_allocator`],
///   from a buffer created by [`create_buffer`].
/// * The buffer is not freed, and is not accessed by anything other than this function,
///   until this function returns.
/// * No references to data in the buffer exist.
/// * The buffer's committed region starts at or before offset `source_start`.
///   On Linux and Windows, that may require calling [`commit_buffer`] first (see [`create_buffer`]).
/// * Source text is written into buffer starting at offset `source_start`.
/// * `source_start` is a multiple of `SOURCE_ALIGNMENT`.
/// * `source_start` is not before `MIN_CHUNK_START_OFFSET`.
/// * Source text's UTF-8 byte length is `source_len`.
/// * The bytes comprising the source text form a valid UTF-8 string.
/// * The `SOURCE_PADDING` bytes after the source text are within the active region of the buffer
///   (before offset `ACTIVE_SIZE`), and unused. This function overwrites them with zeros.
/// * `parse` does not access the buffer, except via the `Source` it's passed.
///
/// If source text is originally a JS string on JS side, and converted to a buffer with
/// `Buffer.from(str)` or `new TextEncoder().encode(str)`, this guarantees it's valid UTF-8.
///
/// # Panics
///
/// Panics if:
/// * Source text and the `SOURCE_PADDING` bytes after it are not within the active region of the buffer.
/// * `source_start` is not a multiple of `SOURCE_ALIGNMENT`.
/// * `source_start` is before `MIN_CHUNK_START_OFFSET`.
/// * The AST takes more memory than is available in the buffer, or committing memory for it fails
///   (Linux and Windows only).
pub unsafe fn parse_into_buffer(
    allocator: &Allocator,
    source_start: u32,
    source_len: u32,
    source_type: SourceType,
    parse: impl FnOnce(Source<'_>) -> RawTransferMetadata,
) {
    // Get pointer to start of the buffer.
    // The buffer is `allocator`'s block, so it's `BLOCK_SIZE` bytes long, and aligned on `BLOCK_ALIGN`.
    // SAFETY: Caller guarantees `allocator` was created with `RawTransferBuffer::into_allocator`,
    // which creates it with `Allocator::from_fixed_size_block`
    let buffer_ptr = unsafe { allocator.fixed_size_block_ptr() };

    // Check source text, and the `SOURCE_PADDING` bytes after it,
    // are in bounds of active data region of buffer.
    // Metadata is written at `ACTIVE_SIZE` onwards, so the padding must not reach it.
    // Caller guarantees this, but as this is critical to avoid reading/writing out of bounds,
    // we add this defensive runtime check.
    let source_start = source_start as usize;
    let source_len = source_len as usize;
    let source_end = source_start + source_len;
    assert!(source_end <= ACTIVE_SIZE - SOURCE_PADDING);

    // Check start of source text is aligned on `SOURCE_ALIGNMENT`.
    // Caller guarantees this, but `Source::from_raw_parts` requires it (see below),
    // so we add this defensive runtime check too.
    assert!(source_start.is_multiple_of(SOURCE_ALIGNMENT));

    // Check source text does not start in the region at start of the buffer which `allocator` never uses.
    // Caller guarantees this, but `set_cursor_ptr` requires it (see below),
    // so we add this defensive runtime check too.
    assert!(source_start >= MIN_CHUNK_START_OFFSET);

    // Set cursor to before start of source text. AST will be written into the buffer before the source text.
    // Round down the pointer, so it's aligned on `CURSOR_MIN_ALIGN`.
    //
    // SAFETY: `allocator`'s chunk is the buffer's allocatable region.
    // The assert above ensures `cursor_pos` is before `ACTIVE_SIZE`, so before the `ChunkFooter`.
    // Caller guarantees the buffer's committed region starts at or before `source_start`,
    // and that `source_start >= MIN_CHUNK_START_OFFSET` (the assert above checks it too).
    // The chunk starts at start of the committed region, or at `MIN_CHUNK_START_OFFSET`, whichever is later.
    // So it starts at or before `source_start`.
    // Start of the chunk is aligned on at least `CURSOR_MIN_ALIGN`, so rounding down doesn't take `cursor_pos`
    // before it. So `cursor_ptr` is within the chunk, and writable.
    // `cursor_ptr` is aligned on `CURSOR_MIN_ALIGN`, which is `allocator`'s `MIN_ALIGN`.
    // Caller guarantees no references to data in the buffer exist.
    unsafe {
        let cursor_pos = source_start & !(CURSOR_MIN_ALIGN - 1);
        debug_assert!(cursor_pos <= ACTIVE_SIZE);
        let cursor_ptr = buffer_ptr.add(cursor_pos);
        allocator.set_cursor_ptr(cursor_ptr);
    }

    // Create `Source` from source text in buffer, without copying it.
    // `Source::from_raw_parts` writes `SOURCE_PADDING` zero bytes after the source text.
    // SAFETY: The assert above ensures `source_start < ACTIVE_SIZE`,
    // and `ACTIVE_SIZE < BLOCK_SIZE`, which is the length of the buffer.
    // So `source_ptr` is in bounds of the buffer.
    let source_ptr = unsafe { buffer_ptr.add(source_start) };
    // SAFETY:
    // - `source_ptr` points to the `source_len + SOURCE_PADDING` bytes starting at offset
    //   `source_start` in the buffer (the region), and `SOURCE_PADDING == Source::PADDING`.
    //   The assert above ensures the region ends at or before `ACTIVE_SIZE`, which is before
    //   the `ChunkFooter`. `allocator`'s chunk starts at or before `source_start` (see above).
    //   So the region is within `allocator`'s arena.
    // - `source_ptr` is derived from `buffer_ptr`, which is derived from the pointer to `allocator`'s block,
    //   so has permission for reads and writes. Caller guarantees the region is committed,
    //   and the buffer is not freed until this function returns. So it's valid for reads and writes
    //   of the region for the whole of this function.
    //   `source` is only used in this function (`parse` consumes it, and cannot return anything
    //   which borrows from it), so `'a` ends before this function returns.
    // - Caller guarantees the source text is written into the first `source_len` bytes
    //   of the region, so they're initialized.
    // - Caller guarantees no references to data in the buffer exist, and this function does not
    //   create a reference to the region. So no reference to the region exists.
    // - Caller guarantees nothing outside this function accesses the buffer
    //   while this function runs. Within this function:
    //   - `allocator`'s cursor was set to at or before `source_start`, and it bumps downwards,
    //     so it never allocates in the region.
    //   - Metadata is written at `ACTIVE_SIZE` onwards, which is after the region.
    //   - After this, the source text is only accessed by `parse`, which caller guarantees
    //     only accesses it via `source`.
    // - Caller guarantees the source text is valid UTF-8.
    // - `buffer_ptr` is aligned on `BLOCK_ALIGN`, which is a multiple of `SOURCE_ALIGNMENT`
    //   (checked at top of this file), and the assert above ensures `source_start` is a multiple
    //   of `SOURCE_ALIGNMENT`.
    //   So `source_ptr` is aligned on `SOURCE_ALIGNMENT`, which equals `Source::ALIGNMENT`,
    //   and there are no bytes before it which must be readable.
    let source =
        unsafe { Source::from_raw_parts(source_ptr, source_len, true, source_type, allocator) };

    debug_assert!(str::from_utf8(source.as_bytes()).is_ok(), "Source text is not valid UTF-8");

    // Parse source.
    // `parse` cannot return any references to within `Allocator`, because `Source`'s lifetime
    // is not part of its return type.
    let metadata = parse(source);

    // Write metadata into end of buffer.
    // SAFETY: `RAW_METADATA_OFFSET + size_of::<RawTransferMetadata>()` is less than length of the buffer.
    // `buffer_ptr` is aligned on `BLOCK_ALIGN`, and `RAW_METADATA_OFFSET` is a multiple of
    // `RawTransferMetadata`'s alignment, so `buffer_ptr + RAW_METADATA_OFFSET` is aligned for it.
    // The metadata is after `source_start`, so caller guarantees it's committed.
    unsafe {
        buffer_ptr.add(RAW_METADATA_OFFSET).cast::<RawTransferMetadata>().write(metadata);
    }
}
