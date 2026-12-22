use std::{alloc::Layout, mem, ptr};

use napi::{Env, Task, Unknown, bindgen_prelude::AsyncTask};
use napi_derive::napi;

use oxc::{
    allocator::{Allocator, ArenaVec, CloneIn, FromIn},
    ast_visit::utf8_to_utf16::{Utf8ToUtf16, Utf8ToUtf16Converter},
    parser::Source,
    semantic::SemanticBuilder,
    syntax::module_record::VisitMutModuleRecord,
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

/// Create a buffer for raw transfer, and return it as an `ArrayBuffer`.
///
/// See [`raw_transfer::create_buffer`].
///
/// # Errors
///
/// Returns an error if allocating the buffer fails, or the JS runtime does not support
/// external `ArrayBuffer`s.
#[napi(skip_typescript)]
pub fn create_buffer(env: &Env) -> napi::Result<Unknown<'_>> {
    raw_transfer::create_buffer(env)
}

/// Commit memory in a raw transfer buffer, so JS can write to the buffer from `offset` to the end.
///
/// See [`raw_transfer::commit_buffer`].
///
/// # SAFETY
///
/// Caller must ensure the buffer was created by `createBuffer`.
///
/// # Panics
///
/// Panics if `offset` is after `ACTIVE_SIZE`, or is in the region at the start of the buffer
/// which the allocator never uses, or if committing memory fails.
#[napi(skip_typescript)]
pub unsafe fn commit_buffer(buffer: RawTransferBuffer, offset: u32) {
    // SAFETY: Caller guarantees the buffer was created by `createBuffer`
    unsafe { raw_transfer::commit_buffer(buffer, offset) };
}

/// Async task for [`parse_raw`].
pub struct ParseRawTask {
    /// File path.
    filename: String,
    /// Buffer containing the source text, which the AST is written into. `None` if `compute` has run.
    ///
    /// The buffer holds one of the block's 2 ownerships. The JS `ArrayBuffer` holds the other.
    /// So the block is not freed until the buffer's ownership is released, even if the `ArrayBuffer`
    /// is garbage collected.
    ///
    /// `compute` takes the buffer out of the task, and converts it into an `Allocator`, which takes over
    /// its ownership. The `Allocator` releases the ownership when it's dropped at the end of `compute`.
    /// If the task is dropped without `compute` running, dropping the buffer releases the ownership.
    buffer: Option<RawTransferBuffer>,
    /// Offset of start of source text within the buffer.
    source_start: u32,
    /// Length of source text, in UTF-8 bytes.
    source_len: u32,
    /// `true` if source text is all ASCII.
    source_is_ascii: bool,
    /// Options. `None` if no options provided, or if `compute` has run.
    options: Option<ParserOptions>,
}

#[napi]
impl Task for ParseRawTask {
    type JsValue = ();
    type Output = ();

    fn compute(&mut self) -> napi::Result<()> {
        // Move filename, buffer and options out of the task, so they're dropped here on worker thread
        let filename = mem::take(&mut self.filename);
        let buffer = self.buffer.take();
        let mut options = self.options.take();

        // `compute` is only called once, so `buffer` is always `Some`
        let Some(buffer) = buffer else { unreachable!() };

        // Create `Allocator` which uses the buffer's block.
        // `buffer`'s ownership of the block is transferred to the `Allocator`,
        // which releases it when it's dropped at the end of this function.
        //
        // SAFETY: No references to data in the block exist - the block contains only the source text
        // which JS has written into it, and no reference to it has been taken yet.
        let allocator = unsafe { buffer.into_allocator() };

        // SAFETY: Caller of `parse_raw` guarantees to uphold invariants of `parse_raw_impl`,
        // including not accessing the buffer until the `AsyncTask` resolves.
        // `allocator` was created with `RawTransferBuffer::into_allocator`.
        // It holds one of the block's ownerships, so the block is not freed while this function runs.
        // No references to data in the block exist (see above).
        unsafe {
            parse_raw_impl(
                &filename,
                &allocator,
                self.source_start,
                self.source_len,
                self.source_is_ascii,
                &mut options,
            );
        }
        Ok(())
    }

    fn resolve(&mut self, _: napi::Env, _result: ()) -> napi::Result<()> {
        Ok(())
    }
}

/// Parse AST into provided `ArrayBuffer`, asynchronously on a separate thread.
///
/// Note: This function can be slower than `parseRawSync`,
/// due to the overhead of running on another thread.
///
/// Source text must be written into the buffer, starting at offset `source_start`,
/// and its length (in UTF-8 bytes) provided as `source_len`.
///
/// `source_is_ascii` must be `true` if source text is all ASCII, and `false` if it isn't.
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
/// * The buffer was created by `createBuffer`.
/// * The buffer's committed region starts at or before `source_start`.
///   On Linux and Windows, that may require calling `commitBuffer` first.
/// * Source text is written into buffer starting at offset `source_start`.
/// * `source_start` is a multiple of `SOURCE_ALIGNMENT`.
/// * `source_start` is not before `MIN_CHUNK_START_OFFSET`.
/// * Source text's UTF-8 byte length is `source_len`.
/// * The bytes comprising the source text form a valid UTF-8 string.
/// * The `SOURCE_PADDING` bytes after the source text are within the active region of the buffer
///   (before offset `ACTIVE_SIZE`), and unused. This function overwrites them with zeros.
/// * Buffer must not be accessed by caller until the `AsyncTask` returned by this function resolves.
///
/// If source text is originally a JS string on JS side, and converted to a buffer with
/// `Buffer.from(str)` or `new TextEncoder().encode(str)`, this guarantees it's valid UTF-8.
///
/// # Panics
///
/// Panics if source text is too long, `source_start` is not a multiple of `SOURCE_ALIGNMENT`
/// is before `MIN_CHUNK_START_OFFSET`, or AST takes more memory than is available in the buffer.
#[napi(skip_typescript)]
pub fn parse_raw(
    filename: String,
    buffer: RawTransferBuffer,
    source_start: u32,
    source_len: u32,
    source_is_ascii: bool,
    options: Option<ParserOptions>,
) -> AsyncTask<ParseRawTask> {
    // Store `buffer` in the task. `buffer` holds one of the block's 2 ownerships, and the JS `ArrayBuffer`
    // holds the other. The block is not freed until both have been released - the `ArrayBuffer`'s
    // when it's garbage collected, and `buffer`'s at the end of `compute` (or when the task is dropped,
    // if `compute` never runs). So the block is not freed while the task runs, even if the `ArrayBuffer`
    // is garbage collected in the meantime.
    // `compute` converts `buffer` into an `Allocator`, so that work is done on the worker thread.
    let buffer = Some(buffer);
    AsyncTask::new(ParseRawTask {
        filename,
        buffer,
        source_start,
        source_len,
        source_is_ascii,
        options,
    })
}

/// Parse AST into provided `ArrayBuffer`, synchronously on current thread.
///
/// Source text must be written into the buffer, starting at offset `source_start`,
/// and its length (in UTF-8 bytes) provided as `source_len`.
///
/// `source_is_ascii` must be `true` if source text is all ASCII, and `false` if it isn't.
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
/// * The buffer was created by `createBuffer`.
/// * The buffer's committed region starts at or before `source_start`.
///   On Linux and Windows, that may require calling `commitBuffer` first.
/// * Source text is written into buffer starting at offset `source_start`.
/// * `source_start` is a multiple of `SOURCE_ALIGNMENT`.
/// * `source_start` is not before `MIN_CHUNK_START_OFFSET`.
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
/// Panics if source text is too long, `source_start` is not a multiple of `SOURCE_ALIGNMENT`
/// is before `MIN_CHUNK_START_OFFSET`, or AST takes more memory than is available in the buffer.
#[napi(skip_typescript)]
#[allow(clippy::needless_pass_by_value, clippy::allow_attributes)]
pub unsafe fn parse_raw_sync(
    filename: String,
    buffer: RawTransferBuffer,
    source_start: u32,
    source_len: u32,
    source_is_ascii: bool,
    mut options: Option<ParserOptions>,
) {
    // Create `Allocator` which uses the buffer's block.
    // `buffer`'s ownership of the block is transferred to the `Allocator`,
    // which releases it when it's dropped at the end of this function.
    //
    // SAFETY: No references to data in the block exist - the block contains only the source text which JS
    // has written into it, and no reference to it has been taken yet
    let allocator = unsafe { buffer.into_allocator() };

    // SAFETY: Caller guarantees the other safety requirements of `parse_raw_impl`.
    // This function is called synchronously, so JS cannot access the buffer during this call,
    // and the buffer is kept alive by being an argument of this call.
    unsafe {
        parse_raw_impl(
            &filename,
            &allocator,
            source_start,
            source_len,
            source_is_ascii,
            &mut options,
        );
    }
}

/// Parse AST into buffer.
///
/// `source_is_ascii` must be `true` if source text is all ASCII, and `false` if it isn't.
///
/// # SAFETY
///
/// Caller must ensure:
/// * `allocator` was created with `RawTransferBuffer::into_allocator`, from a buffer created by `createBuffer`.
/// * The buffer's committed region starts at or before `source_start`.
///   On Linux and Windows, that may require calling `commitBuffer` first.
/// * The buffer is not freed, and is not accessed by anything other than this function,
///   until this function returns.
/// * No references to data in the buffer exist.
/// * Source text is written into buffer starting at offset `source_start`.
/// * `source_start` is a multiple of `SOURCE_ALIGNMENT`.
/// * `source_start` is not before `MIN_CHUNK_START_OFFSET`.
/// * Source text's UTF-8 byte length is `source_len`.
/// * The bytes comprising the source text form a valid UTF-8 string.
/// * The `SOURCE_PADDING` bytes after the source text are within the active region of the buffer
///   (before offset `ACTIVE_SIZE`), and unused. This function overwrites them with zeros.
///
/// If source text is originally a JS string on JS side, and converted to a buffer with
/// `Buffer.from(str)` or `new TextEncoder().encode(str)`, this guarantees it's valid UTF-8.
unsafe fn parse_raw_impl(
    filename: &str,
    allocator: &Allocator,
    source_start: u32,
    source_len: u32,
    source_is_ascii: bool,
    options: &mut Option<ParserOptions>,
) {
    let options = &*options.get_or_insert_default();
    let source_type =
        get_source_type(filename, options.lang.as_deref(), options.source_type.as_deref());

    // Parse source, and write AST into buffer.
    // SAFETY: Caller guarantees the same requirements as `parse_into_buffer` has.
    // `parse` only accesses the buffer via the `Source` it's passed.
    unsafe {
        raw_transfer::parse_into_buffer(
            allocator,
            source_start,
            source_len,
            source_type,
            |source| parse_source(source, filename, source_is_ascii, options),
        );
    }
}

/// Parse source, and write AST into buffer.
///
/// `source_is_ascii` must be `true` if source text is all ASCII, and `false` if it isn't.
///
/// Returns metadata, to be written into end of buffer.
fn parse_source(
    source: Source<'_>,
    filename: &str,
    source_is_ascii: bool,
    options: &ParserOptions,
) -> RawTransferMetadata {
    let is_ts = get_ast_type(source.source_type(), options) == AstType::TypeScript;
    let allocator = source.allocator();

    // Parse
    let ret = parse_impl(source, options);
    let mut program = ret.program;
    let module_record = ret.module_record.unwrap();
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

    // Create span converter, only if source text is not all ASCII.
    // If it's all ASCII, UTF-8 and UTF-16 offsets are the same, so spans need no conversion.
    // JS side tells us which, so we don't need to scan the source text to find out.
    debug_assert_eq!(source_is_ascii, source_text.is_ascii());

    let span_converter = if source_is_ascii { None } else { Some(Utf8ToUtf16::new(source_text)) };

    // Convert tokens.
    // `experimentalTokens` option is only honored when `tokens` Cargo feature is enabled.
    // Otherwise, parser doesn't collect tokens, and `tokens_offset` / `tokens_len` are 0.
    #[cfg(feature = "tokens")]
    let (tokens_offset, tokens_len) = if options.tokens == Some(true) {
        let mut tokens = ret.tokens;
        update_tokens(
            &mut tokens,
            &program,
            span_converter.as_ref(),
            ESTreeTokenOptions::new(is_ts),
        );

        let tokens_offset = tokens.as_ptr() as u32;
        #[expect(clippy::cast_possible_truncation)]
        let tokens_len = tokens.len() as u32;
        (tokens_offset, tokens_len)
    } else {
        (0, 0)
    };
    #[cfg(not(feature = "tokens"))]
    let (tokens_offset, tokens_len) = (0, 0);

    // Convert module record
    let mut module = EcmaScriptModule::from_in(module_record, allocator);

    // Get position of arena's cursor (bottom 32 bits of pointer).
    // The arena allocates downwards, so strings in source text which the converter copies,
    // because they contain non-ASCII characters, are allocated below this position,
    // and all other strings are at or above it.
    // JS-side deserializer uses this to identify the copies, so nothing else must allocate
    // strings in the arena after this.
    // A zero-size allocation doesn't move the cursor, and returns its position.
    let non_ascii_strs_end_offset = allocator.alloc_layout(Layout::new::<()>()).as_ptr() as u32;

    // Convert spans to UTF-16.
    // Also copy strings in source text which contain non-ASCII characters to earlier in arena,
    // so all strings pointing into source text are ASCII. JS-side deserializer relies on this.
    if let Some(span_converter) = &span_converter
        && let Some(mut converter) = span_converter.raw_transfer_converter(allocator)
    {
        converter.convert_program(&mut program);

        converter.reset();
        for comment in &mut program.comments {
            converter.convert_span(&mut comment.span);
        }

        converter.reset();
        convert_module(&mut module, &mut converter, allocator);

        converter.reset();
        for error in &mut errors {
            for label in &mut error.labels {
                converter.convert_span(&mut label.span);
            }
        }
    }

    let comments = mem::replace(&mut program.comments, ArenaVec::new_in(&allocator));

    // Write `RawTransferData` to arena, and return pointer to it
    let data = RawTransferData { program, comments, module, errors };
    let data = allocator.alloc(data);
    let data_offset = ptr::from_ref(data).cast::<u8>() as u32;

    // Return metadata, to be written into end of buffer.
    // `is_jsx`, `has_bom` and `source_is_ascii` are only used by Oxlint,
    // so they're always `false` here.
    RawTransferMetadata {
        data_offset,
        tokens_offset,
        tokens_len,
        non_ascii_strs_end_offset,
        is_ts,
        is_jsx: false,
        has_bom: false,
        source_is_ascii: false,
    }
}

/// Convert spans in [`EcmaScriptModule`] to UTF-16.
/// Also copy strings in source text which contain non-ASCII characters into arena.
///
/// This converts the module after it's built from the `ModuleRecord`, rather than converting
/// the `ModuleRecord` itself, because `StaticImport`'s `module_request` takes its name from a key
/// of `ModuleRecord::requested_modules`, and keys of a hash map cannot be mutated.
fn convert_module<'a>(
    module: &mut EcmaScriptModule<'a>,
    converter: &mut Utf8ToUtf16Converter<'_, 'a>,
    allocator: &'a Allocator,
) {
    for import in &mut module.static_imports {
        converter.visit_span(&mut import.span);

        // `module_request.name` is a key of `ModuleRecord::requested_modules` - the string from
        // the first statement which requests this module, which may be earlier in source text
        // than this import. So it may not be in the converter's current range,
        // and `visit_name_span` can't convert it. Copy it into arena if it contains non-ASCII
        // characters instead.
        let module_request = &mut import.module_request;
        converter.visit_span(&mut module_request.span);
        if !module_request.name.as_str().is_ascii() {
            module_request.name = module_request.name.clone_in(allocator);
        }

        for entry in &mut import.entries {
            converter.visit_import_entry(entry);
        }
    }

    for export in &mut module.static_exports {
        converter.visit_span(&mut export.span);
        for entry in &mut export.entries {
            converter.visit_export_entry(entry);
        }
    }

    for dynamic_import in &mut module.dynamic_imports {
        converter.visit_dynamic_import(dynamic_import);
    }

    for span in &mut module.import_metas {
        converter.visit_span(span);
    }
}
