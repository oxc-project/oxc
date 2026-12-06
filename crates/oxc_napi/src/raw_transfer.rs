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
    mem::ManuallyDrop,
    ptr::{self, NonNull},
    str,
};

use napi::{
    bindgen_prelude::FromNapiValue,
    check_status,
    sys::{TypedarrayType, napi_env, napi_get_typedarray_info, napi_value},
};

use oxc_allocator::{
    Allocator,
    fixed_size::{
        ACTIVE_SIZE, BLOCK_ALIGN, BLOCK_SIZE, BUFFER_SIZE, CURSOR_MIN_ALIGN, RawTransferMetadata,
        SOURCE_PADDING,
    },
};
use oxc_parser::Source;
use oxc_span::SourceType;

/// Layout describing the JS-owned buffer (`BLOCK_SIZE` bytes, aligned on `BLOCK_ALIGN`).
const BLOCK_LAYOUT: Layout = match Layout::from_size_align(BLOCK_SIZE, BLOCK_ALIGN) {
    Ok(layout) => layout,
    Err(_) => unreachable!(),
};

/// Offset within the buffer where [`RawTransferMetadata`] is written.
///
/// It's at the end of the allocatable region. After it sits a slot reserved for
/// `FixedSizeAllocatorMetadata` (left unused here), and finally `ChunkFooter`
/// in the last `CHUNK_FOOTER_SIZE` bytes of the buffer.
const RAW_METADATA_OFFSET: usize = ACTIVE_SIZE;

const _: () = {
    assert!(BLOCK_SIZE.is_multiple_of(Allocator::RAW_MIN_ALIGN));
    assert!(BLOCK_SIZE >= Allocator::RAW_MIN_SIZE);
    assert!(BLOCK_ALIGN.is_multiple_of(Allocator::RAW_MIN_ALIGN));

    // Padding which JS side leaves after source text must be the size which `Source` requires
    assert!(SOURCE_PADDING == Source::PADDING);

    // `RawTransferMetadata` must end before `FixedSizeAllocatorMetadata` and `ChunkFooter`,
    // which are after `BUFFER_SIZE`
    assert!(RAW_METADATA_OFFSET + size_of::<RawTransferMetadata>() <= BUFFER_SIZE);
    assert!(RAW_METADATA_OFFSET.is_multiple_of(align_of::<RawTransferMetadata>()));
};

/// Raw transfer buffer received from JS.
///
/// # Usage
///
/// Use [`RawTransferBuffer`] as the type of the buffer parameter of a `#[napi]` function,
/// and pass it to [`parse_into_buffer`]. JS passes a `Uint8Array`.
///
/// Give the parameter a `ts_arg_type`, so it's typed as `Uint8Array` in the TypeScript definitions.
///
/// # Invariants
///
/// The buffer is [`BLOCK_SIZE`] bytes long, and aligned on [`BLOCK_ALIGN`].
/// [`from_napi_value`] checks this, and it's the only way to create a [`RawTransferBuffer`].
///
/// # Why not NAPI-RS's `Uint8Array`?
///
/// [`RawTransferBuffer`] holds only a pointer to the start of the buffer.
/// It differs from NAPI-RS's `Uint8Array` in 2 ways:
///
/// - It's cheaper to receive. `Uint8Array` creates a reference to the JS object, and deletes it again
///   when it's dropped. `RawTransferBuffer` makes a single N-API call, and has no `Drop` impl.
/// - It does not create a `&mut [u8]` covering the buffer. A `&mut [u8]` asserts that all the memory
///   it covers is initialized and accessible, and that nothing else accesses it.
///
/// # Lifetime
///
/// `RawTransferBuffer` does not keep the buffer alive. JS must keep the buffer alive for as long
/// as Rust uses it. During a synchronous call, it's alive, because it's an argument of the call.
/// A function which returns an `AsyncTask` must require JS to keep the buffer alive
/// until the task's promise resolves.
///
/// [`from_napi_value`]: Self::from_napi_value
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct RawTransferBuffer {
    /// Pointer to start of the buffer
    ptr: NonNull<u8>,
}

// SAFETY: `RawTransferBuffer` is only a pointer. It doesn't access the buffer itself.
// Code which accesses the buffer via the pointer must ensure the buffer is not accessed
// from multiple threads at once.
unsafe impl Send for RawTransferBuffer {}

impl FromNapiValue for RawTransferBuffer {
    /// Create a [`RawTransferBuffer`] from a JS value, which should be a `Uint8Array`.
    ///
    /// # Errors
    ///
    /// Returns [`napi::Error`] if `napi_val` is not a `Uint8Array` which is [`BLOCK_SIZE`] bytes long,
    /// and aligned on [`BLOCK_ALIGN`].
    ///
    /// # SAFETY
    ///
    /// - `env` must be a valid `napi_env`.
    /// - `napi_val` must be a valid `napi_value`, belonging to `env`.
    /// - Must be called on the thread which `env` belongs to.
    unsafe fn from_napi_value(env: napi_env, napi_val: napi_value) -> napi::Result<Self> {
        let mut typed_array_type = 0;
        let mut len = 0;
        let mut data_ptr = ptr::null_mut();
        // We don't need `array_buffer` or `byte_offset`. Node allows passing null for out parameters
        // which aren't needed, but other runtimes may not, so pass pointers anyway.
        // Getting them costs nothing extra in Node, once it's getting `data_ptr`.
        let mut array_buffer = ptr::null_mut();
        let mut byte_offset = 0;
        // SAFETY: Caller guarantees `env` and `napi_val` are valid.
        // N-API returns an error status if the value is not a `TypedArray`.
        let status = unsafe {
            napi_get_typedarray_info(
                env,
                napi_val,
                &raw mut typed_array_type,
                &raw mut len,
                &raw mut data_ptr,
                &raw mut array_buffer,
                &raw mut byte_offset,
            )
        };
        check_status!(status, "Buffer must be a `Uint8Array`")?;

        if typed_array_type != TypedarrayType::uint8_array {
            return Err(napi::Error::from_reason("Buffer must be a `Uint8Array`"));
        }

        if len != BLOCK_SIZE {
            return Err(napi::Error::from_reason("Buffer has incorrect length"));
        }

        if !data_ptr.addr().is_multiple_of(BLOCK_ALIGN) {
            return Err(napi::Error::from_reason("Buffer is not correctly aligned"));
        }

        // SAFETY: N-API only allows data pointer to be null if the `Uint8Array` is empty.
        // We checked above that its length is `BLOCK_SIZE`, so it isn't empty.
        let ptr = unsafe { NonNull::new_unchecked(data_ptr) }.cast::<u8>();

        Ok(Self { ptr })
    }
}

/// Get offset within `buffer` which is aligned on `BLOCK_ALIGN`.
///
/// Does not check that the offset is within bounds of `buffer`.
/// To ensure it always is, provide a buffer of at least `BLOCK_SIZE + BLOCK_ALIGN` bytes.
pub fn get_buffer_offset(buffer: &[u8]) -> u32 {
    // The final `% BLOCK_ALIGN` is to handle where `buffer` is already aligned on `BLOCK_ALIGN`.
    // In that case, `buffer.as_ptr().addr() % BLOCK_ALIGN == 0`, so without the final `% BLOCK_ALIGN`,
    // `offset` would be `BLOCK_ALIGN`. The final `% BLOCK_ALIGN` reduces it to `0`.
    let offset = (BLOCK_ALIGN - (buffer.as_ptr().addr() % BLOCK_ALIGN)) % BLOCK_ALIGN;
    #[expect(clippy::cast_possible_truncation)]
    return offset as u32;
}

/// Parse source text which is in `buffer`, writing the AST into `buffer`.
///
/// 1. Creates an [`Allocator`] which uses `buffer` as its memory, with its cursor before the source text.
/// 2. Creates a [`Source`] from the source text in `buffer`, without copying it.
///    Writes `SOURCE_PADDING` zero bytes after the source text.
/// 3. Calls `parse` with the `Source`. `parse` parses it, writes the AST etc into the `Source`'s
///    `Allocator`, and returns [`RawTransferMetadata`].
/// 4. Writes the `RawTransferMetadata` into `buffer`, at offset `ACTIVE_SIZE`.
///
/// # SAFETY
///
/// Caller must ensure:
/// * The buffer is not freed, and is not accessed by anything other than this function,
///   until this function returns.
/// * Source text is written into buffer starting at offset `source_start`.
/// * Source text's UTF-8 byte length is `source_len`.
/// * The bytes comprising the source text form a valid UTF-8 string.
/// * The `SOURCE_PADDING` bytes after the source text are within the active region of the buffer
///   (before offset `ACTIVE_SIZE`), and unused. This function overwrites them with zeros.
/// * `parse` does not access `buffer`, except via the `Source` it's passed.
///
/// If source text is originally a JS string on JS side, and converted to a buffer with
/// `Buffer.from(str)` or `new TextEncoder().encode(str)`, this guarantees it's valid UTF-8.
///
/// # Panics
///
/// Panics if source text and the `SOURCE_PADDING` bytes after it are not within the active region
/// of the buffer.
pub unsafe fn parse_into_buffer(
    buffer: RawTransferBuffer,
    source_start: u32,
    source_len: u32,
    source_type: SourceType,
    parse: impl FnOnce(Source<'_>) -> RawTransferMetadata,
) {
    // `RawTransferBuffer` guarantees buffer is `BLOCK_SIZE` bytes long, and aligned on `BLOCK_ALIGN`
    let buffer_ptr = buffer.ptr;

    // Create `Allocator`.
    //
    // Wrap in `ManuallyDrop` so the allocation doesn't get freed at end of function, or if panic.
    // The buffer is owned by JS, so Rust must not free it - hence `ManuallyDrop`.
    // The `backing_alloc_ptr` and `layout` we pass to `from_raw_parts` aren't used (the `Allocator` is never dropped),
    // but the safety contract requires the chunk region to lie within them, so we describe the buffer itself.
    //
    // SAFETY: `buffer_ptr` and `BLOCK_SIZE` outline the entirety of `buffer`.
    // `buffer_ptr` and `BLOCK_SIZE` are multiples of `ARENA_ALIGN`.
    // `BLOCK_SIZE` is `>= Allocator::RAW_MIN_SIZE`.
    // `buffer_ptr` is the data pointer of a JS `Uint8Array`, so has permission for writes.
    let allocator =
        unsafe { Allocator::from_raw_parts(buffer_ptr, BLOCK_SIZE, buffer_ptr, BLOCK_LAYOUT) };
    let allocator = ManuallyDrop::new(allocator);
    let allocator = &*allocator;

    // Check source text, and the `SOURCE_PADDING` bytes after it,
    // are in bounds of active data region of buffer.
    // Metadata is written at `ACTIVE_SIZE` onwards, so the padding must not reach it.
    // Caller guarantees this, but as this is critical to avoid reading/writing out of bounds,
    // we add this defensive runtime check.
    let source_start = source_start as usize;
    let source_len = source_len as usize;
    let source_end = source_start + source_len;
    assert!(source_end <= ACTIVE_SIZE - SOURCE_PADDING);

    // Set cursor to before start of source text. AST will be written into the buffer before the source text.
    // Round down the pointer, so it's aligned on `CURSOR_MIN_ALIGN`.
    // SAFETY: Caller guarantees that source text starts at `source_start` bytes from start of buffer.
    unsafe {
        let cursor_pos = source_start & !(CURSOR_MIN_ALIGN - 1);
        debug_assert!(cursor_pos <= ACTIVE_SIZE);
        let cursor_ptr = buffer_ptr.add(cursor_pos);
        allocator.set_cursor_ptr(cursor_ptr);
    }

    // Create `Source` from source text in buffer, without copying it.
    // `Source::from_raw_parts` writes `SOURCE_PADDING` zero bytes after the source text.
    // SAFETY: The assert above ensures `source_start < ACTIVE_SIZE`,
    // and `ACTIVE_SIZE < BLOCK_SIZE`, which is the length of `buffer`.
    // So `source_ptr` is in bounds of `buffer`.
    let source_ptr = unsafe { buffer_ptr.add(source_start) };
    // SAFETY:
    // - `source_ptr` points to the `source_len + SOURCE_PADDING` bytes starting at offset
    //   `source_start` in `buffer` (the region), and `SOURCE_PADDING == Source::PADDING`.
    //   The assert above ensures the region ends at or before `ACTIVE_SIZE`, which is before
    //   the `ChunkFooter`. `buffer` is the chunk of `allocator`'s arena, so the region is
    //   within the arena.
    // - `source_ptr` is derived from `buffer_ptr`, the data pointer of a JS `Uint8Array`,
    //   so has permission for reads and writes. Caller guarantees the buffer is not freed
    //   until this function returns. So it's valid for reads and writes of the region
    //   for the whole of this function.
    //   `allocator` borrows a local, so `'a` ends before this function returns.
    // - Caller guarantees the source text is written into the first `source_len` bytes
    //   of the region, so they're initialized.
    // - `RawTransferBuffer` holds a pointer, not a reference, and this function does not create
    //   a reference to the region. So no reference to the region exists.
    // - Caller guarantees nothing outside this function accesses the buffer
    //   while this function runs. Within this function:
    //   - `allocator`'s cursor was set to at or before `source_start`, and it bumps downwards,
    //     so it never allocates in the region.
    //   - Metadata is written at `ACTIVE_SIZE` onwards, which is after the region.
    //   - After this, the source text is only accessed by `parse`, which caller guarantees
    //     only accesses it via `source`.
    // - Caller guarantees the source text is valid UTF-8.
    let source =
        unsafe { Source::from_raw_parts(source_ptr, source_len, true, source_type, allocator) };

    debug_assert!(str::from_utf8(source.as_bytes()).is_ok(), "Source text is not valid UTF-8");

    // Parse source.
    // `parse` cannot return any references to within `Allocator`, because `Source`'s lifetime
    // is not part of its return type.
    let metadata = parse(source);

    // Write metadata into end of buffer.
    // SAFETY: `RAW_METADATA_OFFSET + size_of::<RawTransferMetadata>()` is less than length of `buffer`.
    // `buffer_ptr` is aligned on `BLOCK_ALIGN`, and `RAW_METADATA_OFFSET` is a multiple of
    // `RawTransferMetadata`'s alignment, so `buffer_ptr + RAW_METADATA_OFFSET` is aligned for it.
    unsafe {
        buffer_ptr.add(RAW_METADATA_OFFSET).cast::<RawTransferMetadata>().write(metadata);
    }
}
