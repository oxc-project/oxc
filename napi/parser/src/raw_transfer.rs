use std::{mem, ptr};

use napi::{
    Task,
    bindgen_prelude::{AsyncTask, Uint8Array},
};
use napi_derive::napi;

use oxc::{
    allocator::{ArenaVec, FromIn},
    ast_visit::utf8_to_utf16::Utf8ToUtf16,
    parser::Source,
    semantic::SemanticBuilder,
};
use oxc_allocator::fixed_size::RawTransferMetadata;
use oxc_napi::{
    get_source_type,
    raw_transfer::{self, RawTransferBuffer},
};

#[cfg(feature = "tokens")]
use oxc_estree_tokens::{ESTreeTokenOptions, update_tokens};

use crate::{
    AstType, ParserOptions, get_ast_type, parse_impl,
    raw_transfer_types::{EcmaScriptModule, Error, RawTransferData},
};

/// Get offset within a `Uint8Array` which is aligned on `BLOCK_ALIGN`.
///
/// Does not check that the offset is within bounds of `buffer`.
/// To ensure it always is, provide a `Uint8Array` of at least `BLOCK_SIZE + BLOCK_ALIGN` bytes.
#[napi(skip_typescript)]
#[allow(clippy::needless_pass_by_value, clippy::allow_attributes)]
pub fn get_buffer_offset(buffer: Uint8Array) -> u32 {
    raw_transfer::get_buffer_offset(&buffer)
}

/// Async task for [`parse_raw`].
pub struct ParseRawTask {
    /// File path.
    filename: String,
    /// Buffer containing the source text, which the AST is written into.
    buffer: RawTransferBuffer,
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
        // Move filename and options out of the task, so they're dropped here on worker thread
        let filename = mem::take(&mut self.filename);
        let mut options = self.options.take();

        // SAFETY: Caller of `parse_raw` guarantees to uphold invariants of `parse_raw_impl`,
        // including keeping the buffer alive, and not accessing it, until the `AsyncTask` resolves
        unsafe {
            parse_raw_impl(
                &filename,
                self.buffer,
                self.source_start,
                self.source_len,
                &mut options,
            );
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
/// * Buffer must be kept alive, and must not be accessed by caller, until the `AsyncTask` returned
///   by this function resolves. Holding a reference to the buffer on JS side until then ensures
///   it's not garbage collected.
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
    buffer: RawTransferBuffer,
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
    buffer: RawTransferBuffer,
    source_start: u32,
    source_len: u32,
    mut options: Option<ParserOptions>,
) {
    // SAFETY: Caller guarantees the other safety requirements of `parse_raw_impl`.
    // This function is called synchronously, so JS cannot access the buffer during this call,
    // and the buffer is kept alive by being an argument of this call.
    unsafe { parse_raw_impl(&filename, buffer, source_start, source_len, &mut options) };
}

/// Parse AST into buffer.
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
///
/// If source text is originally a JS string on JS side, and converted to a buffer with
/// `Buffer.from(str)` or `new TextEncoder().encode(str)`, this guarantees it's valid UTF-8.
unsafe fn parse_raw_impl(
    filename: &str,
    buffer: RawTransferBuffer,
    source_start: u32,
    source_len: u32,
    options: &mut Option<ParserOptions>,
) {
    let options = &*options.get_or_insert_default();
    let source_type =
        get_source_type(filename, options.lang.as_deref(), options.source_type.as_deref());

    // Parse source, and write AST into buffer.
    // SAFETY: Caller guarantees the same requirements as `parse_into_buffer` has.
    // `parse` only accesses the buffer via the `Source` it's passed.
    unsafe {
        raw_transfer::parse_into_buffer(buffer, source_start, source_len, source_type, |source| {
            parse_source(source, filename, options)
        });
    }
}

/// Parse source, and write AST into buffer.
///
/// Returns metadata, to be written into end of buffer.
fn parse_source(
    source: Source<'_>,
    filename: &str,
    options: &ParserOptions,
) -> RawTransferMetadata {
    let is_ts = get_ast_type(source.source_type(), options) == AstType::TypeScript;
    let allocator = source.allocator();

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
    let mut errors = if options.show_semantic_errors == Some(true) {
        let semantic_ret = SemanticBuilder::new_compiler().build(&program);

        if !ret.diagnostics.is_empty() || !semantic_ret.diagnostics.is_empty() {
            Error::from_diagnostics_in(
                ret.diagnostics.into_iter().chain(semantic_ret.diagnostics),
                source_text,
                filename,
                allocator,
            )
        } else {
            ArenaVec::new_in(&allocator)
        }
    } else if !ret.diagnostics.is_empty() {
        Error::from_diagnostics_in(ret.diagnostics, source_text, filename, allocator)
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

    // Return metadata, to be written into end of buffer.
    // `is_jsx` and `has_bom` are only used by Oxlint, so they're always `false` here.
    RawTransferMetadata {
        data_offset,
        tokens_offset,
        tokens_len,
        is_ts,
        is_jsx: false,
        has_bom: false,
    }
}
