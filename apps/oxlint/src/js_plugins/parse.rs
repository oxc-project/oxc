use std::ptr;

use napi::bindgen_prelude::Uint8Array;
use napi_derive::napi;

use oxc_allocator::fixed_size::RawTransferMetadata;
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

/// Get offset within a `Uint8Array` which is aligned on `BLOCK_ALIGN`.
///
/// Does not check that the offset is within bounds of `buffer`.
/// To ensure it always is, provide a `Uint8Array` of at least `BLOCK_SIZE + BLOCK_ALIGN` bytes.
#[napi]
#[allow(clippy::needless_pass_by_value, clippy::allow_attributes)]
pub fn get_buffer_offset(buffer: Uint8Array) -> u32 {
    raw_transfer::get_buffer_offset(&buffer)
}

/// Parse AST into provided `Uint8Array` buffer, synchronously.
///
/// Source text must be written into somewhere towards end of the buffer.
/// - `source_start` is position of first byte of source text in buffer
/// - `source_len` is length of source text (in UTF-8 bytes)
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
/// * Source text is written into the buffer.
/// * Start of source text is at `source_start` bytes from the start of the buffer.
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
/// Panics if source text is too long, or AST takes more memory than is available in the buffer.
#[napi]
#[allow(clippy::needless_pass_by_value, clippy::allow_attributes)]
pub unsafe fn parse_raw_sync(
    filename: String,
    #[napi(ts_arg_type = "Uint8Array")] buffer: RawTransferBuffer,
    source_start: u32,
    source_len: u32,
    options: Option<ParserOptions>,
) {
    // SAFETY: Caller guarantees the other safety requirements of `parse_raw_impl`.
    // This function is called synchronously, so JS cannot access the buffer during this call,
    // and the buffer is kept alive by being an argument of this call.
    unsafe { parse_raw_impl(&filename, buffer, source_start, source_len, options) };
}

/// Parse AST into buffer.
///
/// # SAFETY
///
/// Caller must ensure:
/// * The buffer is not freed, and is not accessed by anything other than this function,
///   until this function returns.
/// * Source text is written into the buffer.
/// * Start of source text is at `source_start` bytes from the start of the buffer.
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
    buffer: RawTransferBuffer,
    source_start: u32,
    source_len: u32,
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
        raw_transfer::parse_into_buffer(buffer, source_start, source_len, source_type, |source| {
            parse_source(source, &options)
        });
    }
}

/// Parse source, and write AST into buffer.
///
/// Returns metadata, to be written into end of buffer.
fn parse_source(source: Source<'_>, options: &ParserOptions) -> RawTransferMetadata {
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

        // Create span converter.
        // If source starts with BOM, create converter which ignores the BOM.
        let span_converter = if has_bom {
            #[expect(clippy::cast_possible_truncation)]
            Utf8ToUtf16::new_with_offset(source_text, BOM_LEN as u32)
        } else {
            Utf8ToUtf16::new(source_text)
        };

        // Convert token spans to UTF-16 and update token kinds
        update_tokens_as_js(&mut tokens, program, &span_converter);

        // Convert AST spans to UTF-16
        span_converter.convert_program(program);

        // Convert comment spans to UTF-16.
        // Also set the `content` field of each comment to `None` (0).
        // JS side uses this byte as a "deserialized" flag for tracking lazy deserialization.
        if let Some(mut converter) = span_converter.converter() {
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
        is_ts: source_type.is_typescript(),
        is_jsx: source_type.is_jsx(),
        has_bom,
    }
}
