use std::{
    alloc::Layout,
    mem::{self, ManuallyDrop},
    ptr::{self, NonNull},
    str,
};

use napi::{
    Task,
    bindgen_prelude::{AsyncTask, Uint8Array},
};
use napi_derive::napi;

use oxc::{
    allocator::{Allocator, ArenaVec, FromIn},
    ast_visit::utf8_to_utf16::Utf8ToUtf16,
    diagnostics::OxcDiagnostic,
    parser::Source,
    semantic::SemanticBuilder,
};
use oxc_napi::get_source_type;

#[cfg(feature = "tokens")]
use oxc_estree_tokens::{ESTreeTokenOptions, update_tokens};

use crate::{
    AstType, ParserOptions, get_ast_type, parse_impl,
    raw_transfer_constants::{
        ACTIVE_SIZE, BLOCK_ALIGN, BLOCK_SIZE, CURSOR_MIN_ALIGN, SOURCE_PADDING,
    },
    raw_transfer_types::{EcmaScriptModule, Error, RawTransferData, RawTransferMetadata},
};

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

/// Layout describing the JS-owned buffer (`BLOCK_SIZE` bytes, aligned on `BLOCK_ALIGN`).
const BLOCK_LAYOUT: Layout = match Layout::from_size_align(BLOCK_SIZE, BLOCK_ALIGN) {
    Ok(layout) => layout,
    Err(_) => unreachable!(),
};

/// Get offset within a `Uint8Array` which is aligned on `BLOCK_ALIGN`.
///
/// Does not check that the offset is within bounds of `buffer`.
/// To ensure it always is, provide a `Uint8Array` of at least `BLOCK_SIZE + BLOCK_ALIGN` bytes.
#[napi(skip_typescript)]
#[allow(clippy::needless_pass_by_value, clippy::allow_attributes)]
pub fn get_buffer_offset(buffer: Uint8Array) -> u32 {
    let buffer = &*buffer;
    // The final `% BLOCK_ALIGN` is to handle where `buffer` is already aligned on `BLOCK_ALIGN`.
    // In that case, `buffer.as_ptr().addr() % BLOCK_ALIGN == 0`, so without the final `% BLOCK_ALIGN`,
    // `offset` would be `BLOCK_ALIGN`. The final `% BLOCK_ALIGN` reduces it to `0`.
    let offset = (BLOCK_ALIGN - (buffer.as_ptr().addr() % BLOCK_ALIGN)) % BLOCK_ALIGN;
    #[expect(clippy::cast_possible_truncation)]
    return offset as u32;
}

/// Async task for [`parse_raw`].
pub struct ParseRawTask {
    /// File path.
    filename: String,
    /// Buffer containing the source text, which the AST is written into.
    buffer: Uint8Array,
    /// Offset of start of source text within the buffer.
    source_start: u32,
    /// Length of source text, in UTF-8 bytes.
    source_len: u32,
    /// Options. `None` if no options provided, or if `compute` has run.
    options: Option<ParserOptions>,
}

#[napi]
impl Task for ParseRawTask {
    type JsValue = ();
    type Output = ();

    fn compute(&mut self) -> napi::Result<()> {
        // Move filename and options out of the task, so they're dropped here on worker thread.
        // `buffer` stays in the task. It holds a reference to a JS object,
        // which has to be released on main thread.
        let filename = mem::take(&mut self.filename);
        let mut options = self.options.take();

        // SAFETY: Caller of `parse_async` guarantees not to mutate the contents of buffer
        // between calling `parse_async` and the `AsyncTask` it returns resolving.
        // Therefore, this is a valid exclusive `&mut [u8]`.
        let buffer = unsafe { self.buffer.as_mut() };
        // SAFETY: Caller of `parse_async` guarantees to uphold invariants of `parse_raw_impl`
        unsafe {
            parse_raw_impl(&filename, buffer, self.source_start, self.source_len, &mut options);
        }
        Ok(())
    }

    fn resolve(&mut self, _: napi::Env, _result: ()) -> napi::Result<()> {
        Ok(())
    }
}

/// Parse AST into provided `Uint8Array` buffer, asynchronously on a separate thread.
///
/// Note: This function can be slower than `parseRawSync`,
/// due to the overhead of running on another thread.
///
/// Source text must be written into the buffer, starting at offset `source_start`,
/// and its length (in UTF-8 bytes) provided as `source_len`.
///
/// This function will parse the source, and write the AST into the buffer, starting at the end.
///
/// It also writes to the very end of the buffer the offset of `Program` within the buffer.
///
/// Caller can deserialize data from the buffer on JS side.
///
/// # SAFETY
///
/// Caller must ensure:
/// * Source text is written into buffer starting at offset `source_start`.
/// * Source text's UTF-8 byte length is `source_len`.
/// * The bytes comprising the source text form a valid UTF-8 string.
/// * The `SOURCE_PADDING` bytes after the source text are within the active region of the buffer
///   (before offset `ACTIVE_SIZE`), and unused. This function overwrites them with zeros.
/// * Contents of buffer must not be mutated by caller until the `AsyncTask` returned by this
///   function resolves.
///
/// If source text is originally a JS string on JS side, and converted to a buffer with
/// `Buffer.from(str)` or `new TextEncoder().encode(str)`, this guarantees it's valid UTF-8.
///
/// # Panics
///
/// Panics if source text is too long, or AST takes more memory than is available in the buffer.
#[napi(skip_typescript)]
pub fn parse_raw(
    filename: String,
    buffer: Uint8Array,
    source_start: u32,
    source_len: u32,
    options: Option<ParserOptions>,
) -> AsyncTask<ParseRawTask> {
    AsyncTask::new(ParseRawTask { filename, buffer, source_start, source_len, options })
}

/// Parse AST into provided `Uint8Array` buffer, synchronously on current thread.
///
/// Source text must be written into the buffer, starting at offset `source_start`,
/// and its length (in UTF-8 bytes) provided as `source_len`.
///
/// This function will parse the source, and write the AST into the buffer, starting at the end.
///
/// It also writes to the very end of the buffer the offset of `Program` within the buffer.
///
/// Caller can deserialize data from the buffer on JS side.
///
/// # SAFETY
///
/// Caller must ensure:
/// * Source text is written into buffer starting at offset `source_start`.
/// * Source text's UTF-8 byte length is `source_len`.
/// * The bytes comprising the source text form a valid UTF-8 string.
/// * The `SOURCE_PADDING` bytes after the source text are within the active region of the buffer
///   (before offset `ACTIVE_SIZE`), and unused. This function overwrites them with zeros.
///
/// If source text is originally a JS string on JS side, and converted to a buffer with
/// `Buffer.from(str)` or `new TextEncoder().encode(str)`, this guarantees it's valid UTF-8.
///
/// # Panics
///
/// Panics if source text is too long, or AST takes more memory than is available in the buffer.
#[napi(skip_typescript)]
#[allow(clippy::needless_pass_by_value, clippy::allow_attributes)]
pub unsafe fn parse_raw_sync(
    filename: String,
    mut buffer: Uint8Array,
    source_start: u32,
    source_len: u32,
    mut options: Option<ParserOptions>,
) {
    // SAFETY: This function is called synchronously, so buffer cannot be mutated outside this function
    // during the time this `&mut [u8]` exists
    let buffer = unsafe { buffer.as_mut() };

    // SAFETY: `parse_raw_impl` has same safety requirements as this function
    unsafe { parse_raw_impl(&filename, buffer, source_start, source_len, &mut options) };
}

/// Parse AST into buffer.
///
/// # SAFETY
///
/// Caller must ensure:
/// * Source text is written into buffer starting at offset `source_start`.
/// * Source text's UTF-8 byte length is `source_len`.
/// * The bytes comprising the source text form a valid UTF-8 string.
/// * The `SOURCE_PADDING` bytes after the source text are within the active region of the buffer
///   (before offset `ACTIVE_SIZE`), and unused. This function overwrites them with zeros.
///
/// If source text is originally a JS string on JS side, and converted to a buffer with
/// `Buffer.from(str)` or `new TextEncoder().encode(str)`, this guarantees it's valid UTF-8.
#[allow(clippy::items_after_statements, clippy::allow_attributes)]
unsafe fn parse_raw_impl(
    filename: &str,
    buffer: &mut [u8],
    source_start: u32,
    source_len: u32,
    options: &mut Option<ParserOptions>,
) {
    // Check buffer has expected size and alignment
    assert_eq!(buffer.len(), BLOCK_SIZE);
    let buffer_ptr = NonNull::from_mut(buffer).cast::<u8>();
    assert!(buffer_ptr.addr().get().is_multiple_of(BLOCK_ALIGN));

    const _: () = {
        assert!(BLOCK_SIZE.is_multiple_of(Allocator::RAW_MIN_ALIGN));
        assert!(BLOCK_SIZE >= Allocator::RAW_MIN_SIZE);
        assert!(BLOCK_ALIGN.is_multiple_of(Allocator::RAW_MIN_ALIGN));
    };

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
    // `buffer_ptr` is derived from a `&mut [u8]` slice, so has permission for writes.
    let allocator =
        unsafe { Allocator::from_raw_parts(buffer_ptr, BLOCK_SIZE, buffer_ptr, BLOCK_LAYOUT) };
    let allocator = ManuallyDrop::new(allocator);
    let allocator = &*allocator;

    // Padding which JS side leaves after source text must be the size which `Source` requires
    const _: () = assert!(SOURCE_PADDING == Source::PADDING);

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

    // Parse source.
    // Enclose parsing logic in a scope to make 100% sure no references to within `Allocator`
    // exist after this.
    let options = &*options.get_or_insert_default();
    let (source_type, unknown_extension) =
        get_source_type(filename, options.lang.as_deref(), options.source_type.as_deref());
    let is_ts = get_ast_type(source_type, options) == AstType::TypeScript;

    let (data_offset, tokens_offset, tokens_len) = {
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
        // - `source_ptr` is derived from `buffer_ptr`, which is derived from `buffer`,
        //   a `&mut [u8]` covering the whole buffer. So it's valid for reads and writes
        //   of the region for the whole of this function.
        //   `allocator` borrows a local, so `'a` ends before this function returns.
        // - `buffer` is a `&mut [u8]`, so all its bytes are initialized.
        // - The only reference to the region is `buffer`. It's not used again after `buffer_ptr`
        //   was derived from it.
        // - `buffer` is a `&mut [u8]`, so nothing outside this function accesses the buffer
        //   while this function runs. Within this function:
        //   - `allocator`'s cursor was set to at or before `source_start`, and it bumps downwards,
        //     so it never allocates in the region.
        //   - Metadata is written at `ACTIVE_SIZE` onwards, which is after the region.
        //   - After this, the source text is only read via `program.source_text`,
        //     which comes from `source`.
        // - Caller guarantees the source text is valid UTF-8.
        let source =
            unsafe { Source::from_raw_parts(source_ptr, source_len, true, source_type, allocator) };

        debug_assert!(str::from_utf8(source.as_bytes()).is_ok(), "Source text is not valid UTF-8");

        // Parse
        let ret = parse_impl(source, options);
        let mut program = ret.program;
        let mut module_record = ret.module_record;
        // Same bytes in the buffer which `source` was created from
        let source_text = program.source_text;

        // Convert errors.
        // Run `SemanticBuilder` if requested.
        //
        // Note: Avoid calling `Error::from_diagnostics_in` unless there are some errors,
        // because it's fairly expensive (it copies whole of source text into a `String`).
        // Report error if the source type could not be determined from the file extension
        // of `filename`, when `lang` option is not provided.
        let unknown_extension = unknown_extension.map(|err| OxcDiagnostic::error(err.to_string()));
        let mut errors = if options.show_semantic_errors == Some(true) {
            let semantic_ret = SemanticBuilder::new_compiler().build(&program);

            if !ret.diagnostics.is_empty()
                || !semantic_ret.diagnostics.is_empty()
                || unknown_extension.is_some()
            {
                Error::from_diagnostics_in(
                    unknown_extension
                        .into_iter()
                        .chain(ret.diagnostics)
                        .chain(semantic_ret.diagnostics),
                    source_text,
                    filename,
                    allocator,
                )
            } else {
                ArenaVec::new_in(&allocator)
            }
        } else if !ret.diagnostics.is_empty() || unknown_extension.is_some() {
            Error::from_diagnostics_in(
                unknown_extension.into_iter().chain(ret.diagnostics),
                source_text,
                filename,
                allocator,
            )
        } else {
            ArenaVec::new_in(&allocator)
        };

        let span_converter = Utf8ToUtf16::new(source_text);

        // Convert tokens.
        // `experimentalTokens` option is only honored when `tokens` Cargo feature is enabled.
        // Otherwise, parser doesn't collect tokens, and `tokens_offset` / `tokens_len` are 0.
        #[cfg(feature = "tokens")]
        let (tokens_offset, tokens_len) = if options.tokens == Some(true) {
            let mut tokens = ret.tokens;
            update_tokens(&mut tokens, &program, &span_converter, ESTreeTokenOptions::new(is_ts));

            let tokens_offset = tokens.as_ptr() as u32;
            #[expect(clippy::cast_possible_truncation)]
            let tokens_len = tokens.len() as u32;
            (tokens_offset, tokens_len)
        } else {
            (0, 0)
        };
        #[cfg(not(feature = "tokens"))]
        let (tokens_offset, tokens_len) = (0, 0);

        // Convert spans to UTF-16
        span_converter.convert_program_and_comments(&mut program);
        span_converter.convert_module_record(&mut module_record);
        if let Some(mut converter) = span_converter.converter() {
            for error in &mut errors {
                for label in &mut error.labels {
                    converter.convert_span(&mut label.span);
                }
            }
        }

        let comments = mem::replace(&mut program.comments, ArenaVec::new_in(&allocator));

        // Convert module record
        let module = EcmaScriptModule::from_in(module_record, allocator);

        // Write `RawTransferData` to arena, and return pointer to it
        let data = RawTransferData { program, comments, module, errors };
        let data = allocator.alloc(data);
        let data_offset = ptr::from_ref(data).cast::<u8>() as u32;

        (data_offset, tokens_offset, tokens_len)
    };

    // Write metadata into end of buffer
    let metadata = RawTransferMetadata::new(data_offset, is_ts, tokens_offset, tokens_len);
    const RAW_METADATA_OFFSET: usize = ACTIVE_SIZE;
    // SAFETY: `RAW_METADATA_OFFSET` is less than length of `buffer`, and aligned for `RawTransferMetadata`
    unsafe {
        let metadata_ptr = buffer_ptr.add(RAW_METADATA_OFFSET).cast::<RawTransferMetadata>();
        debug_assert!(metadata_ptr.addr().get().is_multiple_of(align_of::<RawTransferMetadata>()));
        metadata_ptr.write(metadata);
    }
}
