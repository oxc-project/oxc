use std::{alloc::Layout, ptr};

use napi::{Env, Unknown};
use napi_derive::napi;

use oxc_allocator::{Allocator, fixed_size::RawTransferMetadata};
use oxc_ast::ast::{Comment, CommentContent, CommentKind};
use oxc_ast_visit::utf8_to_utf16::Utf8ToUtf16;
use oxc_estree_tokens::update_tokens_as_js;
use oxc_napi::{
    get_source_type,
    raw_transfer::{self, RawTransferBuffer},
};
use oxc_parser::{ParseOptions, ParserReturn, Source, config::RuntimeParserConfig};
use oxc_semantic::SemanticBuilder;

/// Sentinel value for program offset to indicate parsing failed.
///
/// 0 cannot be a valid offset as it's the start of the buffer, which contains the source text.
/// Allocator bumps downwards, so if source text was empty, the program would be somewhere at end of the buffer.
const PARSE_FAIL_SENTINEL: u32 = 0;

// Parser options
#[napi(object)]
#[derive(Default)]
pub struct ParserOptions {
    /// Treat the source text as `js`, `jsx`, `ts`, `tsx` or `dts`.
    #[napi(ts_type = "'js' | 'jsx' | 'ts' | 'tsx' | 'dts'")]
    pub lang: Option<String>,

    /// Treat the source text as `script` or `module` code.
    #[napi(ts_type = "'script' | 'module' | 'commonjs' | 'unambiguous' | undefined")]
    pub source_type: Option<String>,

    /// Ignore non-fatal parsing errors
    pub ignore_non_fatal_errors: Option<bool>,
}

/// Create a buffer for raw transfer, and return it as an `ArrayBuffer`.
///
/// See [`raw_transfer::create_buffer`].
///
/// # Errors
///
/// Returns an error if allocating the buffer fails, or the JS runtime does not support
/// external `ArrayBuffer`s.
#[napi(ts_return_type = "ArrayBuffer")]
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
#[napi]
pub unsafe fn commit_buffer(
    #[napi(ts_arg_type = "ArrayBuffer")] buffer: RawTransferBuffer,
    offset: u32,
) {
    // SAFETY: Caller guarantees the buffer was created by `createBuffer`
    unsafe { raw_transfer::commit_buffer(buffer, offset) };
}

/// Parse AST into provided `ArrayBuffer`, synchronously.
///
/// Source text must be written into somewhere towards end of the buffer.
/// - `source_start` is position of first byte of source text in buffer
/// - `source_len` is length of source text (in UTF-8 bytes)
/// - `source_is_ascii` is `true` if source text is all ASCII, and `false` if it isn't.
///
/// This function will parse the source, and write the AST into the buffer, starting at the end (before the source text).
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
/// * Source text is written into the buffer.
/// * Start of source text is at `source_start` bytes from the start of the buffer.
/// * `source_start` is a multiple of `SOURCE_ALIGNMENT`.
/// * `source_start` is not before `MIN_CHUNK_START_OFFSET`.
/// * Source text's UTF-8 byte length is `source_len`.
/// * This section of bytes in the buffer comprises a valid UTF-8 string.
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
#[napi]
#[allow(clippy::needless_pass_by_value, clippy::allow_attributes)]
pub unsafe fn parse_raw_sync(
    filename: String,
    #[napi(ts_arg_type = "ArrayBuffer")] buffer: RawTransferBuffer,
    source_start: u32,
    source_len: u32,
    source_is_ascii: bool,
    options: Option<ParserOptions>,
) {
    // Create `Allocator` which uses the buffer's block.
    // `buffer`'s ownership of the block is transferred to the `Allocator`,
    // which releases it when it's dropped at the end of this function.
    //
    // SAFETY: No references to data in the block exist - the block contains only the source text
    // which JS has written into it, and no reference to it has been taken yet.
    let allocator = unsafe { buffer.into_allocator() };

    // SAFETY: Caller guarantees the other safety requirements of `parse_raw_impl`.
    // This function is called synchronously, so JS cannot access the buffer during this call,
    // and the buffer is kept alive by being an argument of this call.
    unsafe {
        parse_raw_impl(&filename, &allocator, source_start, source_len, source_is_ascii, options);
    }
}

/// Parse AST into buffer.
///
/// `source_is_ascii` must be `true` if source text is all ASCII, and `false` if it isn't.
///
/// # SAFETY
///
/// Caller must ensure:
/// * `allocator` was created with `RawTransferBuffer::into_allocator`,
///   from a buffer created by `createBuffer`.
/// * The buffer's committed region starts at or before `source_start`.
///   On Linux and Windows, that may require calling `commitBuffer` first.
/// * The buffer is not freed, and is not accessed by anything other than this function,
///   until this function returns.
/// * No references to data in the buffer exist.
/// * Source text is written into the buffer.
/// * Start of source text is at `source_start` bytes from the start of the buffer.
/// * `source_start` is a multiple of `SOURCE_ALIGNMENT`.
/// * `source_start` is not before `MIN_CHUNK_START_OFFSET`.
/// * End of source text is not after `ACTIVE_SIZE` bytes from the start of the buffer.
/// * Source text's UTF-8 byte length is `source_len`.
/// * This section of bytes in the buffer comprises a valid UTF-8 string.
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
    options: Option<ParserOptions>,
) {
    // Get source type
    let options = options.unwrap_or_default();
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
            |source| parse_source(source, source_is_ascii, &options),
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
    mut source_is_ascii: bool,
    options: &ParserOptions,
) -> RawTransferMetadata {
    let ignore_non_fatal_errors = options.ignore_non_fatal_errors.unwrap_or(false);

    let source_type = source.source_type();
    let allocator = source.allocator();

    // Parse with same options as linter.
    // We use `RuntimeParserConfig` even though we always pass `true` here, to avoid compiling the parser twice.
    // The linter itself uses `RuntimeParserConfig`.
    let parser_ret = source.parse_with_config(
        ParseOptions {
            parse_regular_expression: true,
            allow_return_outside_function: true,
            // Semantic analysis is skipped when non-fatal errors are ignored.
            enable_ident_hashes: !ignore_non_fatal_errors,
            ..ParseOptions::default()
        },
        RuntimeParserConfig::new(true),
    );
    let ParserReturn { program: parsed_program, diagnostics, mut tokens, fatal_error, .. } =
        parser_ret;
    let program = allocator.alloc(parsed_program);

    let mut parsing_failed = fatal_error || (!diagnostics.is_empty() && !ignore_non_fatal_errors);

    // Check for semantic errors.
    // If `ignore_non_fatal_errors` is `true`, skip running semantic, as any errors will be ignored anyway.
    if !parsing_failed && !ignore_non_fatal_errors {
        let semantic_ret = SemanticBuilder::new_compiler().build(program);
        parsing_failed = !semantic_ret.diagnostics.is_empty();
    }

    // Offset of end of region of buffer which contains copies of strings from source text
    // which contain non-ASCII characters (see below). 0 if parsing failed.
    let mut non_ascii_strs_end_offset = 0;

    let (program_offset, has_bom, tokens_offset, tokens_len) = if parsing_failed {
        // Use sentinel value for program offset to indicate that parsing failed
        (PARSE_FAIL_SENTINEL, false, 0, 0)
    } else {
        // If has BOM, remove it
        const BOM: &str = "\u{feff}";
        const BOM_LEN: usize = BOM.len();

        let original_source_text = program.source_text;
        let mut source_text = original_source_text;
        let has_bom = source_text.starts_with(BOM);
        if has_bom {
            source_text = &source_text[BOM_LEN..];
            program.source_text = source_text;
        }

        // If file has a hashbang, add it to comments.
        // It will be converted to a `Shebang` comment on JS side.
        if let Some(hashbang) = &program.hashbang {
            program
                .comments
                .insert(0, Comment::new(hashbang.span.start, hashbang.span.end, CommentKind::Line));
        }

        // Create span converter, only if source text is not all ASCII.
        // If it's all ASCII, UTF-8 and UTF-16 offsets are the same, so spans need no conversion.
        // JS side tells us which, so we don't need to scan the source text to find out.
        // If source starts with BOM, create converter which ignores the BOM.
        // A BOM is not ASCII, so if there is one, `source_is_ascii` is `false`.
        debug_assert_eq!(source_is_ascii, original_source_text.is_ascii());

        let span_converter = if source_is_ascii {
            None
        } else if has_bom {
            #[expect(clippy::cast_possible_truncation)]
            let converter = Utf8ToUtf16::new_with_offset(source_text, BOM_LEN as u32);
            // Check if rest of source without the BOM is ASCII
            source_is_ascii = converter.source_is_ascii();
            Some(converter)
        } else {
            Some(Utf8ToUtf16::new(source_text))
        };

        // Convert token spans to UTF-16 and update token kinds
        update_tokens_as_js(&mut tokens, program, span_converter.as_ref());

        // Get position of arena's cursor (bottom 32 bits of pointer).
        // The arena allocates downwards, so strings in source text which the converter copies,
        // because they contain non-ASCII characters, are allocated below this position,
        // and all other strings are at or above it.
        // JS-side deserializer uses this to identify the copies, so nothing else must allocate
        // strings in the arena after this.
        // A zero-size allocation doesn't move the cursor, and returns its position.
        non_ascii_strs_end_offset = allocator.alloc_layout(Layout::new::<()>()).as_ptr() as u32;

        // Convert AST spans to UTF-16.
        // Also copy strings in source text which contain non-ASCII characters into arena,
        // so all strings in source text are ASCII. JS-side deserializer relies on this.
        if let Some(span_converter) = &span_converter {
            span_converter.convert_program_for_raw_transfer(program, allocator);
        }

        // Convert comment spans to UTF-16.
        // Also set the `content` field of each comment to `None` (0).
        // JS side uses this byte as a "deserialized" flag for tracking lazy deserialization.
        if let Some(mut converter) = span_converter.as_ref().and_then(Utf8ToUtf16::converter) {
            for comment in &mut program.comments {
                converter.convert_span(&mut comment.span);
                comment.content = CommentContent::None;
            }
        } else {
            for comment in &mut program.comments {
                comment.content = CommentContent::None;
            }
        }

        let tokens_offset = tokens.as_ptr() as u32;
        #[expect(clippy::cast_possible_truncation)]
        let tokens_len = tokens.len() as u32;

        // Return offset of `Program` within buffer (bottom 32 bits of pointer)
        let program_offset = ptr::from_ref(program) as u32;

        (program_offset, has_bom, tokens_offset, tokens_len)
    };

    // Return metadata, to be written into end of buffer
    RawTransferMetadata {
        data_offset: program_offset,
        tokens_offset,
        tokens_len,
        non_ascii_strs_end_offset,
        is_ts: source_type.is_typescript(),
        is_jsx: source_type.is_jsx(),
        has_bom,
        source_is_ascii,
    }
}
