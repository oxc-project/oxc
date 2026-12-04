#![expect(clippy::needless_pass_by_value)]

use std::{mem, path::Path};

use napi::{Task, bindgen_prelude::AsyncTask};
use napi_derive::napi;

use oxc::{
    ast_visit::utf8_to_utf16::Utf8ToUtf16,
    codegen::{Codegen, CodegenOptions},
    diagnostics::Diagnostics,
    semantic::{SemanticBuilder, SemanticBuilderReturn},
    transformer::Transformer,
};
use oxc_napi::{NapiSource, OxcError, get_source_type};
use oxc_react_compiler::{
    CompileResult, FunctionCompilationOutcome, FunctionCompilationOutcomeKind,
    compile as react_compiler_compile, compile_with_outcomes,
};
use oxc_sourcemap::napi::SourceMap;

mod options;
pub use options::*;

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

/// Result returned by the React Compiler transform.
#[derive(Default)]
#[napi(object)]
pub struct TransformResult {
    /// Whether the transform was aborted without emitting code.
    pub fatal: bool,

    /// Transformed JavaScript code.
    ///
    /// This is empty when parsing, semantic analysis, option validation, or the
    /// React Compiler reports a fatal error.
    pub code: String,

    /// Source map, populated when `sourcemap` is `true`.
    pub map: Option<SourceMap>,

    /// Parse, semantic, downstream transform, and fatal React Compiler diagnostics.
    ///
    /// Recoverable React Compiler diagnostics are included when
    /// `reactCompiler.reportDiagnostics` is `true`.
    pub errors: Vec<OxcError>,

    /// Per-function outcomes when `reactCompiler.reportCompilationOutcomes` is enabled
    /// and the source reached React Compiler.
    pub compilation_outcomes: Option<Vec<CompilationOutcome>>,
}

#[napi(object, use_nullable = true)]
pub struct CompilationOutcome {
    /// Start offset of the original function, in UTF-16 code units.
    pub start: u32,
    /// End offset of the original function, in UTF-16 code units.
    pub end: u32,
    #[napi(ts_type = "'compiled' | 'bailout' | 'skipped' | 'optedOut' | 'analyzed'")]
    pub kind: String,
    /// Optional reason for the outcome.
    pub reason: Option<String>,
    /// Memo slots used by a compiled function, including zero.
    pub memo_slots: Option<u32>,
}

fn into_compilation_outcomes(
    outcomes: Option<Vec<FunctionCompilationOutcome>>,
    source_text: &str,
) -> Option<Vec<CompilationOutcome>> {
    let outcomes = outcomes?;
    let fallback = Utf8ToUtf16::new(source_text);
    let mut converter = fallback.converter();
    Some(
        outcomes
            .into_iter()
            .map(|mut outcome| {
                if let Some(converter) = &mut converter {
                    converter.convert_span(&mut outcome.span);
                }
                let kind = match outcome.kind {
                    FunctionCompilationOutcomeKind::Compiled => "compiled",
                    FunctionCompilationOutcomeKind::Bailout => "bailout",
                    FunctionCompilationOutcomeKind::Skipped => "skipped",
                    FunctionCompilationOutcomeKind::OptedOut => "optedOut",
                    FunctionCompilationOutcomeKind::Analyzed => "analyzed",
                };
                CompilationOutcome {
                    start: outcome.span.start,
                    end: outcome.span.end,
                    kind: kind.to_owned(),
                    reason: outcome.reason,
                    memo_slots: outcome.memo_slots,
                }
            })
            .collect(),
    )
}

/// Async task for [`transform`].
pub struct TransformTask {
    /// File path.
    filename: String,
    /// Source text. `None` if `compute` has run.
    source: Option<NapiSource>,
    /// Options. `None` if no options provided, or if `compute` has run.
    options: Option<TransformOptions>,
}

#[napi]
impl Task for TransformTask {
    type JsValue = TransformResult;
    type Output = TransformResult;

    fn compute(&mut self) -> napi::Result<TransformResult> {
        // Move all data out of the task, so it's dropped here on worker thread
        let filename = mem::take(&mut self.filename);
        let mut napi_source = self.source.take().expect("`compute` called more than once");
        let options = self.options.take();
        Ok(transform_impl(&filename, &mut napi_source, options))
    }

    fn resolve(&mut self, _: napi::Env, result: TransformResult) -> napi::Result<TransformResult> {
        Ok(result)
    }
}

/// Compile a JavaScript or TypeScript React module, asynchronously on a separate thread.
///
/// Note: This function can be slower than `transformSync`,
/// due to the overhead of running on another thread.
///
/// @param filename - Name of the file being transformed.
/// @param sourceText - Source code
/// @param options - Transformation options. See {@link TransformOptions}.
/// @returns A `Promise` that resolves to an object containing the transformed code, source map,
///   and any errors that occurred during parsing or transformation.
#[napi]
pub fn transform(
    filename: String,
    #[napi(ts_arg_type = "string")] source_text: NapiSource,
    options: Option<TransformOptions>,
) -> AsyncTask<TransformTask> {
    AsyncTask::new(TransformTask { filename, source: Some(source_text), options })
}

/// Compile a JavaScript or TypeScript React module, synchronously on current thread.
///
/// The React Compiler runs first on the pristine AST. TypeScript syntax is
/// removed and configured JSX transforms run afterwards.
///
/// @param filename - Name of the file being transformed.
/// @param sourceText - Source code
/// @param options - Transformation options. See {@link TransformOptions}.
/// @returns An object containing the transformed code, source map,
///   and any errors that occurred during parsing or transformation.
#[napi]
pub fn transform_sync(
    filename: String,
    #[napi(ts_arg_type = "string")] mut source_text: NapiSource,
    options: Option<TransformOptions>,
) -> TransformResult {
    transform_impl(&filename, &mut source_text, options)
}

/// Parse the source in `napi_source`, compile and transform it, and return
/// the generated code, source map and errors.
fn transform_impl(
    filename: &str,
    napi_source: &mut NapiSource,
    options: Option<TransformOptions>,
) -> TransformResult {
    let source_type = get_source_type(
        filename,
        options.as_ref().and_then(|options| options.lang.as_deref()),
        options.as_ref().and_then(|options| options.source_type.as_deref()),
    );
    let sourcemap = oxc_napi::Sourcemap::resolve(
        options.as_ref().and_then(|options| options.sourcemap.as_ref()),
    );

    let options = options.unwrap_or_default();
    let report_diagnostics = options.report_react_compiler_diagnostics();
    let mut outcomes = options.report_compilation_outcomes().then(Vec::new);
    let (react_compiler_options, transform_options) = match options.resolve(filename) {
        Ok(options) => options,
        Err(error) => {
            // Options error is not an error in the source text, so don't produce a codeframe
            return TransformResult {
                fatal: true,
                errors: vec![OxcError::from(&error)],
                ..TransformResult::default()
            };
        }
    };

    let source = napi_source.source(source_type);
    let allocator = source.allocator();
    let parser_return = source.parse();
    let parser_has_errors = parser_return.diagnostics.has_errors();
    let mut diagnostics = parser_return.diagnostics;
    let mut program = parser_return.program;
    let source_text = program.source_text;
    if parser_has_errors {
        return error_result(filename, source_text, diagnostics);
    }

    let SemanticBuilderReturn { semantic, diagnostics: semantic_diagnostics } =
        SemanticBuilder::new_compiler()
            .with_excess_capacity(2.0)
            .with_enum_eval(true)
            .with_build_nodes(react_compiler_options.is_some())
            .build(&program);
    if !semantic_diagnostics.is_empty() {
        diagnostics.extend(semantic_diagnostics);
        return error_result(filename, source_text, diagnostics);
    }

    let react_output = match react_compiler_options {
        None => None,
        Some(options) => {
            let result = if let Some(outcomes) = &mut outcomes {
                compile_with_outcomes(&program, &semantic, allocator, options, outcomes)
            } else {
                react_compiler_compile(&program, &semantic, allocator, options)
            };
            match result {
                CompileResult::Success { output, diagnostics: react_diagnostics } => {
                    if report_diagnostics {
                        diagnostics.extend(react_diagnostics);
                    }
                    output
                }
                CompileResult::Fatal { diagnostics: react_diagnostics } => {
                    diagnostics.extend(react_diagnostics);
                    let mut result = error_result(filename, source_text, diagnostics);
                    result.compilation_outcomes = into_compilation_outcomes(outcomes, source_text);
                    return result;
                }
            }
        }
    };

    let mut scoping = semantic.into_scoping();
    if let Some(output) = react_output {
        output.transform(&mut program);
        scoping =
            SemanticBuilder::new().with_enum_eval(true).build(&program).semantic.into_scoping();
    }

    let transformer_return = Transformer::new(allocator, Path::new(filename), &transform_options)
        .build_with_scoping(scoping, &mut program);
    let transform_has_errors = transformer_return.diagnostics.has_errors();
    diagnostics.extend(transformer_return.diagnostics);
    let compilation_outcomes = into_compilation_outcomes(outcomes, source_text);
    if transform_has_errors {
        let mut result = error_result(filename, source_text, diagnostics);
        result.compilation_outcomes = compilation_outcomes;
        return result;
    }

    let codegen_return = Codegen::new()
        .with_options(CodegenOptions {
            source_map_path: sourcemap.enabled.then(|| Path::new(filename).to_path_buf()),
            source_map_scopes: sourcemap.scopes,
            ..CodegenOptions::default()
        })
        .build(&program);
    TransformResult {
        fatal: false,
        code: codegen_return.code,
        map: codegen_return.map.map(SourceMap::from),
        errors: OxcError::from_diagnostics(filename, source_text, diagnostics),
        compilation_outcomes,
    }
}

fn error_result(filename: &str, source_text: &str, diagnostics: Diagnostics) -> TransformResult {
    TransformResult {
        fatal: true,
        errors: OxcError::from_diagnostics(filename, source_text, diagnostics),
        ..TransformResult::default()
    }
}
