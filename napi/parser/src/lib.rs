use std::mem;

use napi::{Env, Task, bindgen_prelude::AsyncTask};
use napi_derive::napi;

use oxc::{
    parser::{ParseOptions, ParserReturn, Source},
    semantic::SemanticBuilder,
    span::SourceType,
};
use oxc_napi::{Comment, NapiSource, OxcError, convert_utf8_to_utf16, get_source_type};

#[cfg(not(feature = "tokens"))]
use oxc::parser::config::NoTokensParserConfig;
#[cfg(feature = "tokens")]
use oxc::parser::config::RuntimeParserConfig;

mod convert;
mod types;
pub use types::*;

// Raw transfer is only supported on 64-bit little-endian systems.
// Don't include raw transfer code on other platforms (notably WASM32).
// `raw_transfer_types` still needs to be compiled, as `assert_layouts` refers to those types,
// but it's all dead code on unsupported platforms, and will be excluded from binary.
#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
mod raw_transfer;
mod raw_transfer_types;
#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
pub use raw_transfer::{commit_buffer, create_buffer, parse_raw, parse_raw_sync};

mod generated {
    // Note: We intentionally don't import `generated/derive_estree.rs`. It's not needed.
    #[cfg(debug_assertions)]
    mod assert_layouts;
}

#[cfg(all(
    feature = "allocator",
    not(any(
        target_arch = "arm",
        target_os = "android",
        target_os = "freebsd",
        target_os = "windows",
        target_family = "wasm"
    ))
))]
#[global_allocator]
static ALLOC: mimalloc_safe::MiMalloc = mimalloc_safe::MiMalloc;

#[derive(Clone, Copy, PartialEq, Eq)]
enum AstType {
    JavaScript,
    TypeScript,
}

fn get_ast_type(source_type: SourceType, options: &ParserOptions) -> AstType {
    match options.ast_type.as_deref() {
        Some("js") => AstType::JavaScript,
        Some("ts") => AstType::TypeScript,
        _ => {
            if source_type.is_javascript() {
                AstType::JavaScript
            } else {
                AstType::TypeScript
            }
        }
    }
}

/// Check if raw transfer is supported on this platform.
///
/// @returns `true` if raw transfer is supported, otherwise `false`.
#[napi]
pub fn raw_transfer_supported(env: Env) -> bool {
    oxc_napi::raw_transfer_supported(env)
}

/// Async task for [`parse`].
pub struct ParseTask {
    /// File path.
    filename: String,
    /// Source text. `None` if `compute` has run.
    source: Option<NapiSource>,
    /// Options. `None` if no options provided, or if `compute` has run.
    options: Option<ParserOptions>,
}

#[napi]
impl Task for ParseTask {
    type JsValue = ParseResult;
    type Output = ParseResult;

    fn compute(&mut self) -> napi::Result<ParseResult> {
        // Move all data out of the task, so it's dropped here on worker thread
        let filename = mem::take(&mut self.filename);
        let mut napi_source = self.source.take().expect("`compute` called more than once");
        let mut options = self.options.take();
        Ok(parse_with_return(&filename, &mut napi_source, &mut options))
    }

    fn resolve(&mut self, _: napi::Env, result: ParseResult) -> napi::Result<ParseResult> {
        Ok(result)
    }
}

/// Parse JS/TS source, asynchronously on a separate thread.
///
/// Note that not all of the workload can happen on a separate thread.
/// Parsing on Rust side does happen in a separate thread, but deserialization of the AST to JS objects
/// has to happen on current thread. This synchronous deserialization work typically outweighs
/// the asynchronous parsing by a factor of between 3 and 20.
///
/// i.e. the majority of the workload cannot be parallelized by using this method.
///
/// Generally `parseSync` is preferable to use,
/// as it does not have the overhead of running on another thread.
/// If you need to parallelize parsing multiple files, it is recommended to use worker threads.
///
/// @param filename - Name of the file being parsed.
/// @param sourceText - Source code
/// @param options - Parsing options. See {@link ParserOptions}.
/// @returns A `Promise` that resolves to an object containing the AST, module information,
///   comments, and any errors that occurred during parsing.
#[napi]
pub fn parse(
    filename: String,
    #[napi(ts_arg_type = "string")] source_text: NapiSource,
    options: Option<ParserOptions>,
) -> AsyncTask<ParseTask> {
    AsyncTask::new(ParseTask { filename, source: Some(source_text), options })
}

/// Parse JS/TS source, synchronously on current thread.
///
/// This is generally preferable over `parse` (async) as it does not have the overhead
/// of running on another thread, and the majority of the workload cannot be parallelized anyway
/// (see `parse` documentation for details).
///
/// If you need to parallelize parsing multiple files, it is recommended to use worker threads
/// with `parseSync` rather than using `parse`.
///
/// @param filename - Name of the file being parsed.
/// @param sourceText - Source code
/// @param options - Parsing options. See {@link ParserOptions}.
/// @returns An object containing the AST, module information, comments,
///   and any errors that occurred during parsing.
#[napi]
#[allow(clippy::needless_pass_by_value, clippy::allow_attributes)]
pub fn parse_sync(
    filename: String,
    #[napi(ts_arg_type = "string")] mut source_text: NapiSource,
    mut options: Option<ParserOptions>,
) -> ParseResult {
    parse_with_return(&filename, &mut source_text, &mut options)
}

/// Parse the source in `napi_source`, and convert the AST, module record, comments and errors
/// to a [`ParseResult`].
///
/// The [`SourceType`] to parse as is determined from `filename` and `options`.
///
/// `options` are the options as passed in from JS.
/// If `None`, default options are used, and are written into `options` in place.
///
/// `options` is `&mut Option<ParserOptions>`, not an owned `Option<ParserOptions>`, to avoid
/// copying the options. This function has 2 callers, so it's unlikely to be inlined into them,
/// and passing the options by value would mean copying them on the stack.
/// It's `&mut` so that the default options have somewhere to be written to.
fn parse_with_return(
    filename: &str,
    napi_source: &mut NapiSource,
    options: &mut Option<ParserOptions>,
) -> ParseResult {
    let options = &*options.get_or_insert_default();
    let source_type =
        get_source_type(filename, options.lang.as_deref(), options.source_type.as_deref());
    let ast_type = get_ast_type(source_type, options);
    let ranges = options.range.unwrap_or(false);

    let source = napi_source.source(source_type);
    let ret = parse_impl(source, options);

    let mut program = ret.program;
    let source_text = program.source_text;
    let mut module_record = ret.module_record.unwrap();
    let mut diagnostics = ret.diagnostics;

    if options.show_semantic_errors == Some(true) {
        let semantic_ret = SemanticBuilder::new_compiler().build(&program);
        diagnostics.extend(semantic_ret.diagnostics);
    }

    let mut errors = OxcError::from_diagnostics(filename, source_text, diagnostics);

    let mut comments =
        convert_utf8_to_utf16(source_text, &mut program, &mut module_record, &mut errors);

    if ast_type == AstType::JavaScript {
        // Add hashbang to start of comments.
        // Note: `@typescript-eslint/parser` ignores hashbangs, despite appearances to the contrary in AST explorers.
        // So we ignore them too for TS.
        // See: https://github.com/typescript-eslint/typescript-eslint/issues/6500
        if let Some(hashbang) = &program.hashbang {
            comments.insert(
                0,
                Comment {
                    r#type: "Line".to_string(),
                    value: hashbang.value.to_string(),
                    start: hashbang.span.start,
                    end: hashbang.span.end,
                },
            );
        }
    }

    let include_ts_fields = ast_type == AstType::TypeScript;
    let comment_metadata = (options.experimental_comments == Some(true)).then(|| {
        // Matching layout in the generated raw deserializer. Hashbangs aren't AST comments.
        program
            .comments
            .iter()
            .flat_map(|comment| {
                [
                    comment.node_id.get().map_or(u32::MAX, |id| id.raw().get()),
                    comment.placement as u32,
                    u32::from(comment.newlines.bits()),
                    comment.content as u32,
                ]
            })
            .collect()
    });
    let program_and_fixes = if comment_metadata.is_some() {
        oxc_estree::CompactFixesSerializer::with_capacity(
            source_text.len() * 16,
            include_ts_fields,
            ranges,
        )
        .with_node_ids()
        .serialize_with_fixes(&program)
    } else {
        program.to_estree_json_with_fixes(include_ts_fields, ranges)
    };

    let module = EcmaScriptModule::from(&module_record);

    ParseResult { program_and_fixes, module, comments, comment_metadata, errors }
}

/// Parse `source`, with parse options and parser config set according to `options`.
fn parse_impl<'a>(source: Source<'a>, options: &ParserOptions) -> ParserReturn<'a> {
    let parse_options = ParseOptions {
        preserve_parens: options.preserve_parens.unwrap_or(true),
        // Ident hashes are only consumed by semantic analysis, which this crate runs solely when
        // semantic errors are requested. Skip hashing otherwise to speed up parse-and-serialize.
        enable_ident_hashes: options.show_semantic_errors == Some(true),
        build_module_record: true,
        ..ParseOptions::default()
    };

    // When `tokens` feature is disabled, parser uses the default `NoTokensParserConfig`,
    // which avoids the runtime branch on whether to collect tokens, and so is faster.
    // The `experimentalTokens` option in `ParserOptions` is silently ignored in that case.
    let config = cfg_select! {
        feature = "tokens" => RuntimeParserConfig::new(options.tokens.unwrap_or(false)),
        _ => NoTokensParserConfig,
    };

    source.parse_with_config(parse_options, config)
}
