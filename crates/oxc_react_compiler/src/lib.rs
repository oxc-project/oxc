mod diagnostics;
mod options;
mod scope;

mod react_compiler;
mod react_compiler_hir;
mod react_compiler_inference;
mod react_compiler_lowering;
mod react_compiler_optimization;
mod react_compiler_reactive_scopes;
mod react_compiler_ssa;
mod react_compiler_typeinference;
mod react_compiler_utils;
mod react_compiler_validation;

use oxc_allocator::Allocator;
use oxc_ast::ast::Program;
use oxc_semantic::Semantic;

use crate::{
    diagnostics::{DiagnosticAction, FileDiagnostic},
    react_compiler::entrypoint::{
        compile_result::ProgramResult,
        imports::{
            get_react_compiler_runtime_module, has_memo_cache_function_import,
            validate_restricted_imports,
        },
        program::compile_program,
    },
};

pub use crate::{
    diagnostics::{ErrorCategory, LintDiagnostic},
    react_compiler::entrypoint::{
        compile_result::{
            CompileResult, FunctionCompilationOutcome, FunctionCompilationOutcomeKind,
        },
        program::{CompileOutput, react_wrapper_callee_name, source_may_contain_hook_call},
    },
};

// Re-exported so integrations needn't depend on the upstream `react_compiler` crates.
pub use crate::{
    options::{
        CompilationMode, CompilerOutputMode, CompilerTarget, DiagnosticPolicy, DynamicGatingConfig,
        GatingConfig, PanicThreshold, PluginOptions,
    },
    react_compiler_hir::{
        Effect,
        environment_config::{
            EnvironmentConfig, ExhaustiveEffectDepsMode, ExternalFunctionConfig, HookConfig,
            InstrumentationConfig,
        },
        type_config::{
            AliasingEffectConfig, AliasingSignatureConfig, ApplyArgConfig, BuiltInTypeRef,
            FunctionTypeConfig, HookTypeConfig, ObjectTypeConfig, TypeConfig, TypeReferenceConfig,
            ValueKind, ValueReason,
        },
    },
    react_compiler_utils::FxIndexMap,
};

pub struct LintResult {
    /// Errors and warnings produced by the compile, paired with their
    /// [`ErrorCategory`] for routing to category-specific lint rules.
    pub diagnostics: Vec<LintDiagnostic>,
    /// Whether compilation was aborted.
    pub fatal: bool,
}

/// Run the React Compiler on a pre-parsed program.
///
/// Returns [`CompileResult::Success`] when compilation completed, even if one or
/// more functions bailed out with diagnostics. Returns
/// [`CompileResult::Fatal`] on invalid configuration or when [`PluginOptions::panic_threshold`]
/// aborts compilation. Diagnostic severity and fatality are
/// intentionally separate.
///
/// Must run **first**, on the pristine AST, before any other transform. The
/// borrowed `semantic` must have been built from that same pristine AST with
/// `SemanticBuilder::with_build_nodes(true)`. Rewrite the program by applying
/// the output with [`CompileOutput::transform`] once `semantic` is dropped:
///
/// ```ignore
/// let result = {
///     let semantic = SemanticBuilder::new().with_build_nodes(true).build(&program).semantic;
///     compile(&program, &semantic, &allocator, options)
/// }; // `semantic`'s borrow of `program` ends here
/// match result {
///     CompileResult::Success { output: Some(output), .. } => output.transform(&mut program),
///     CompileResult::Success { output: None, .. } => {}
///     Err(diagnostics) => report(diagnostics),
/// }
/// ```
pub fn compile<'a>(
    program: &Program<'a>,
    semantic: &Semantic<'_>,
    allocator: &'a Allocator,
    options: PluginOptions,
) -> CompileResult<'a> {
    run_compiler::<true>(program, semantic, allocator, options, None).into()
}

/// Compile and append an outcome for each original function that was considered.
pub fn compile_with_outcomes<'a>(
    program: &Program<'a>,
    semantic: &Semantic<'_>,
    allocator: &'a Allocator,
    options: PluginOptions,
    outcomes: &mut Vec<FunctionCompilationOutcome>,
) -> CompileResult<'a> {
    let start = outcomes.len();
    let result = run_compiler::<true>(program, semantic, allocator, options, Some(outcomes));
    if result.is_err() {
        for outcome in &mut outcomes[start..] {
            if outcome.kind == FunctionCompilationOutcomeKind::Compiled {
                outcome.kind = FunctionCompilationOutcomeKind::Skipped;
                outcome.reason = Some("File compilation aborted".to_owned());
                outcome.memo_slots = None;
            }
        }
    }
    result.into()
}

fn run_compiler<'a, const EMIT: bool>(
    program: &Program<'a>,
    semantic: &Semantic<'_>,
    allocator: &'a Allocator,
    options: PluginOptions,
    outcomes: Option<&mut Vec<FunctionCompilationOutcome>>,
) -> ProgramResult<'a> {
    let options = match options.resolve() {
        Ok(options) => options,
        Err(mut error) => {
            diagnostics::append_impact(&mut error.note, diagnostics::FILE_ABORT_NOTE);
            return Err(vec![FileDiagnostic::React(error, DiagnosticAction::AbortFile)]);
        }
    };

    // Check for existing runtime imports (file already compiled).
    if has_memo_cache_function_import(program, &get_react_compiler_runtime_module(&options.target))
    {
        return Ok((None, Vec::new()));
    }

    // Blocklisted imports bail out the whole file.
    if let Some(diagnostics) =
        validate_restricted_imports(program, &options.environment.validate_blocklisted_imports)
    {
        let mut file_diagnostics = Vec::with_capacity(diagnostics.len());
        let action = diagnostics::process_diagnostics(
            diagnostics,
            &mut file_diagnostics,
            &options,
            None,
            false,
            "React Compiler skipped optimizing this file",
        );
        return if action == Some(DiagnosticAction::AbortFile) {
            Err(file_diagnostics)
        } else {
            Ok((None, file_diagnostics))
        };
    }

    compile_program::<EMIT>(allocator, semantic, program, options, outcomes)
}

/// Lint a pre-parsed program — like [`compile`] but read-only: it collects
/// diagnostics without producing a rewrite.
///
/// The borrowed `semantic` must have been built from `program` with
/// `SemanticBuilder::with_build_nodes(true)`.
pub fn lint<'a>(
    program: &Program<'a>,
    semantic: &Semantic<'_>,
    allocator: &'a Allocator,
    options: PluginOptions,
) -> LintResult {
    let mut options = options;
    options.no_emit = true;

    let (diagnostics, fatal) =
        match run_compiler::<false>(program, semantic, allocator, options, None) {
            Ok((_, diagnostics)) => (diagnostics, false),
            Err(diagnostics) => (diagnostics, true),
        };
    let diagnostics = diagnostics.into_iter().map(FileDiagnostic::into_lint).collect();
    LintResult { diagnostics, fatal }
}
