use std::borrow::Cow;

use lazy_regex::Regex;
use oxc_ast::{
    AstKind, AstType,
    ast::{
        BindingPattern, Declaration, ExportDefaultDeclarationKind, Expression, FunctionType,
        Statement,
    },
};
use oxc_diagnostics::{OxcCode, OxcDiagnostic};
use oxc_react_compiler::{
    CompilerOutputMode, EnvironmentConfig, ErrorCategory, ExhaustiveEffectDepsMode, PluginOptions,
    react_wrapper_callee_name, source_may_contain_hook_call,
};
use oxc_semantic::{AstTypesBitset, Semantic};

use crate::{
    RuleConfig,
    context::{ContextHost, LintContext},
    loader::LINT_PARTIAL_LOADER_EXTENSIONS,
    rules::RuleEnum,
};

const JSX_NODE_TYPES: AstTypesBitset =
    AstTypesBitset::from_types(&[AstType::JSXElement, AstType::JSXFragment]);

/// Cap the raw-source hook-call prefilter at 64 KiB. Larger non-JSX files fall
/// through to `oxc_react_compiler::lint`, whose semantic discovery bails out
/// faster than scanning megabytes of source text.
const HOOK_TEXT_SCAN_MAX_BYTES: usize = 64 * 1024;

const ERROR_CATEGORY_COUNT: usize = 24;

const fn error_category_index(category: ErrorCategory) -> usize {
    match category {
        ErrorCategory::Hooks => 0,
        ErrorCategory::CapitalizedCalls => 1,
        ErrorCategory::StaticComponents => 2,
        ErrorCategory::UseMemo => 3,
        ErrorCategory::VoidUseMemo => 4,
        ErrorCategory::PreserveManualMemo => 5,
        ErrorCategory::MemoDependencies => 6,
        ErrorCategory::IncompatibleLibrary => 7,
        ErrorCategory::Immutability => 8,
        ErrorCategory::Globals => 9,
        ErrorCategory::Refs => 10,
        ErrorCategory::EffectExhaustiveDependencies => 11,
        ErrorCategory::EffectSetState => 12,
        ErrorCategory::EffectDerivationsOfState => 13,
        ErrorCategory::ErrorBoundaries => 14,
        ErrorCategory::Purity => 15,
        ErrorCategory::RenderSetState => 16,
        ErrorCategory::Invariant => 17,
        ErrorCategory::Todo => 18,
        ErrorCategory::Syntax => 19,
        ErrorCategory::UnsupportedSyntax => 20,
        ErrorCategory::Config => 21,
        ErrorCategory::Gating => 22,
        ErrorCategory::Suppression => 23,
    }
}

/// Environment additions to the shared React Compiler run that come from rule
/// configuration, extracted once per resolved config in [`crate::ConfigStore`]
/// (from the `react/capitalized-calls` and
/// `react/exhaustive-effect-dependencies` rules' options and whether
/// `react/todo` or `react/invariant` is enabled). Config-derived rather than
/// per-run rule state, so the single shared run stays valid for any
/// combination of enabled rules.
#[derive(Debug, Default, Clone)]
pub struct ReactCompilerEnvOptions {
    /// Extra allowed names for `validateNoCapitalizedCalls`.
    pub capitalized_calls_allow: Vec<String>,
    /// Allowed-name pattern for `validateNoCapitalizedCalls`.
    pub capitalized_calls_allow_pattern: Option<Regex>,
    /// Whether `react/todo` or `react/invariant` is enabled. Otherwise lint skips
    /// the compiler passes that only report those categories.
    pub report_todo_and_invariant: bool,
    /// Mode for the shared `validateExhaustiveEffectDependencies` validation,
    /// from the `react/exhaustive-effect-dependencies` rule's `mode` option.
    /// `None` keeps the historical `All` behavior when the rule is absent or
    /// unconfigured, mirroring upstream's `COMPILER_OPTIONS` default of `All`
    /// for enabled lint runs.
    pub effect_deps_mode: Option<ExhaustiveEffectDepsMode>,
}

impl ReactCompilerEnvOptions {
    /// Extract the shared React Compiler environment additions once from a
    /// resolved rule set.
    pub(crate) fn from_rules(rules: &[(RuleEnum, RuleConfig)]) -> Self {
        let mut env_options = Self::default();
        for (rule, _) in rules {
            match rule {
                RuleEnum::ReactCapitalizedCalls(rule) => {
                    let opts = rule.react_compiler_env_options();
                    env_options.capitalized_calls_allow = opts.capitalized_calls_allow;
                    env_options.capitalized_calls_allow_pattern =
                        opts.capitalized_calls_allow_pattern;
                }
                RuleEnum::ReactTodo(_) | RuleEnum::ReactInvariant(_) => {
                    env_options.report_todo_and_invariant = true;
                }
                RuleEnum::ReactExhaustiveEffectDependencies(rule) => {
                    env_options.effect_deps_mode =
                        rule.react_compiler_env_options().effect_deps_mode;
                }
                _ => {}
            }
        }
        env_options
    }
}

/// The compiler options the React Compiler family of rules lints with — `lint`
/// output mode plus validations that are off by default in the compiler.
/// Mirrors `COMPILER_OPTIONS` in `eslint-plugin-react-hooks`'s
/// `src/shared/RunReactCompiler.ts`.
///
/// The options are a superset shared by every rule in the family: which rules
/// are enabled only routes categories to reporters, and the only per-config
/// variation is [`ReactCompilerEnvOptions`]. That keeps the single shared run
/// valid for any combination of enabled rules.
fn react_compiler_plugin_options(env_options: &ReactCompilerEnvOptions) -> PluginOptions {
    PluginOptions {
        output_mode: Some(CompilerOutputMode::Lint),
        // Oxlint does not parse Flow files.
        flow_suppressions: false,
        environment: EnvironmentConfig {
            validate_ref_access_during_render: true,
            validate_no_set_state_in_render: true,
            validate_no_set_state_in_effects: true,
            validate_no_jsx_in_try_statements: true,
            validate_no_impure_functions_in_render: true,
            validate_static_components: true,
            validate_no_freezing_known_mutable_functions: true,
            validate_no_void_use_memo: true,
            validate_no_capitalized_calls: Some(env_options.capitalized_calls_allow.clone()),
            validate_no_capitalized_calls_pattern: env_options
                .capitalized_calls_allow_pattern
                .clone(),
            validate_hooks_usage: true,
            validate_no_derived_computations_in_effects: true,
            validate_exhaustive_memoization_dependencies: true,
            validate_exhaustive_effect_dependencies: env_options
                .effect_deps_mode
                .unwrap_or(ExhaustiveEffectDepsMode::All),
            // Oxlint reports upstream syntax bailouts even where Oxc can lower the syntax.
            report_upstream_syntax_todos: env_options.report_todo_and_invariant,
            // The Babel plugin enables this when it detects `react-native-reanimated`, which
            // Oxlint cannot do without a plugin list or resolver. The type model only applies
            // to values imported from `react-native-reanimated`, so enabling it is safe.
            enable_custom_type_definition_for_reanimated: true,
            ..EnvironmentConfig::default()
        },
        lint_skip_reactive_scope_passes: !env_options.report_todo_and_invariant,
        ..PluginOptions::default()
    }
}

/// Shared per-file output of the React Compiler, computed at most once per
/// file and reused by every enabled rule in the family — the counterpart of
/// the shared compile cache in `eslint-plugin-react-hooks`.
/// `--timing` note: the whole compile is attributed to whichever family rule
/// happens to run first on a file, same as the upstream ESLint plugin.
///
/// Diagnostics are pre-formatted and bucketed by [`ErrorCategory`] without
/// draining on read so debug-mode double execution (`Linter::run`) observes
/// identical results across passes.
#[derive(Debug, Default)]
pub struct ReactCompilerResults {
    by_category: Option<Box<[Vec<OxcDiagnostic>; ERROR_CATEGORY_COUNT]>>,
}

impl ReactCompilerResults {
    /// Findings for one category, in the order the compiler reported them.
    #[inline]
    fn diagnostics_for(&self, category: ErrorCategory) -> &[OxcDiagnostic] {
        self.by_category
            .as_deref()
            .map_or(&[], |buckets| buckets[error_category_index(category)].as_slice())
    }
}

/// `LintResult::fatal` is deliberately ignored: Oxlint uses fixed compiler
/// options, and category routing reports diagnostics independently of transform
/// fatality.
pub fn build_react_compiler_results(host: &ContextHost) -> ReactCompilerResults {
    let semantic = host.semantic();
    let program = semantic.nodes().program();
    let result = oxc_react_compiler::lint(
        program,
        semantic,
        host.allocator(),
        react_compiler_plugin_options(host.react_compiler_env_options()),
    );

    if result.diagnostics.is_empty() {
        return ReactCompilerResults::default();
    }

    let mut buckets: Box<[Vec<OxcDiagnostic>; ERROR_CATEGORY_COUNT]> =
        Box::new([const { Vec::new() }; ERROR_CATEGORY_COUNT]);
    for finding in result.diagnostics {
        let mut diagnostic = finding.diagnostic;

        // `LintContext` supplies the per-category Oxlint rule code and primary
        // rule URL. Keep the compiler's category-specific URL as extra context.
        if let Some(guidance_url) = diagnostic.url.take() {
            let guidance = format!("Additional guidance: {guidance_url}");
            diagnostic.note = Some(Cow::Owned(match diagnostic.note.take() {
                Some(note) => format!("{note}. {guidance}"),
                None => guidance,
            }));
        }
        diagnostic.code = OxcCode::default();
        buckets[error_category_index(finding.category)].push(diagnostic);
    }

    ReactCompilerResults { by_category: Some(buckets) }
}

/// Shared `should_run` for the React Compiler family: match the upstream
/// `node_modules` source filter and [`may_contain_react_code`] gate, and skip files
/// with multiple `<script>` sections (vue/astro/svelte). The latter is required for
/// correctness, not just speed — the cache on [`ContextHost`] is per file, so it
/// would replay the first script section's findings for every later section.
///
/// The result is cached on [`ContextHost`] so the 20+ rules in the React
/// Compiler family evaluate the gate once per file instead of once per rule.
pub fn should_run_react_compiler(ctx: &ContextHost) -> bool {
    if let Some(should_run) = ctx.react_compiler_should_run.get() {
        return should_run;
    }

    let should_run = !ctx.file_path().to_string_lossy().contains("node_modules")
        && !ctx
            .file_extension()
            .is_some_and(|ext| LINT_PARTIAL_LOADER_EXTENSIONS.iter().any(|e| e == &ext))
        && may_contain_react_code(ctx.semantic());

    ctx.react_compiler_should_run.set(Some(should_run));
    should_run
}

/// Port of `mayContainReactCode` in `eslint-plugin-react-hooks`'s
/// `src/shared/RunReactCompiler.ts`, extended to admit wrapped top-level
/// components and sharpened with O(1) AST node bitsets and a bounded SIMD
/// hook-call check so non-React files with PascalCase or `export default`
/// helpers bail out before invoking `oxc_react_compiler::lint`.
fn may_contain_react_code(semantic: &Semantic) -> bool {
    let nodes = semantic.nodes();
    let program = nodes.program();
    if !program.body.iter().any(is_top_level_react_code) {
        return false;
    }

    if nodes.contains_any(&JSX_NODE_TYPES) {
        return true;
    }

    let has_calls = nodes.contains(AstType::CallExpression);

    // Unlike the TS implementation, require JSX, an opt-in directive, or a
    // plausible hook call before launching the compiler in lint mode (`infer`
    // with no dynamic gating), since otherwise discovery queues 0 functions.
    if nodes.contains(AstType::Directive) {
        if has_calls && program.source_text.len() > HOOK_TEXT_SCAN_MAX_BYTES {
            return true;
        }
        if has_function_opt_in_directive(semantic) {
            return true;
        }
    }

    if !has_calls {
        return false;
    }

    if program.source_text.len() > HOOK_TEXT_SCAN_MAX_BYTES {
        return true;
    }

    source_may_contain_hook_call(program.source_text)
}

fn has_function_opt_in_directive(semantic: &Semantic) -> bool {
    let scoping = semantic.scoping();
    let nodes = semantic.nodes();
    for scope_id in scoping.scope_descendants_from_root() {
        if !scoping.scope_flags(scope_id).is_function() {
            continue;
        }
        let directives = match nodes.get_node(scoping.get_node_id(scope_id)).kind() {
            AstKind::Function(func) => {
                func.body.as_deref().map_or(&[][..], |body| body.directives.as_slice())
            }
            AstKind::ArrowFunctionExpression(arrow) => {
                arrow.get_function_body().map_or(&[][..], |body| body.directives.as_slice())
            }
            _ => &[][..],
        };
        if directives.iter().any(|directive| {
            directive
                .expression
                .value
                .as_str()
                .is_some_and(|value| matches!(value, "use memo" | "use forget"))
        }) {
            return true;
        }
    }
    false
}

fn is_top_level_react_code(statement: &Statement) -> bool {
    match statement {
        Statement::ExportDeclaration(export) => is_react_declaration(&export.declaration),
        Statement::ExportDefaultDeclaration(export) => match &export.declaration {
            ExportDefaultDeclarationKind::FunctionDeclaration(func) => {
                func.r#type == FunctionType::FunctionDeclaration
                    && func.id.as_ref().is_none_or(|id| is_component_or_hook_name(&id.name))
            }
            declaration => declaration.as_expression().is_some_and(is_react_initializer),
        },
        _ => statement.as_declaration().is_some_and(is_react_declaration),
    }
}

fn is_react_declaration(declaration: &Declaration) -> bool {
    match declaration {
        Declaration::FunctionDeclaration(func) => {
            func.r#type == FunctionType::FunctionDeclaration
                && func.id.as_ref().is_some_and(|id| is_component_or_hook_name(&id.name))
        }
        Declaration::VariableDeclaration(declaration) => {
            declaration.declarations.iter().any(|declarator| {
                matches!(&declarator.id, BindingPattern::BindingIdentifier(id) if is_component_or_hook_name(&id.name))
                    && declarator.init.as_ref().is_some_and(is_react_initializer)
            })
        }
        _ => false,
    }
}

fn is_react_initializer(mut expr: &Expression) -> bool {
    loop {
        match expr.without_parentheses() {
            Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_) => {
                return true;
            }
            // Unlike the TS implementation, admit memo() and forwardRef() callbacks
            // here too so the compiler can discover them in wrapped-only files.
            Expression::CallExpression(call)
                if react_wrapper_callee_name(&call.callee).is_some() =>
            {
                let Some(callback) = call.arguments.first().and_then(|arg| arg.as_expression())
                else {
                    return false;
                };
                expr = callback;
            }
            _ => return false,
        }
    }
}

/// `/^[A-Z]/` or `/^use[A-Z0-9]/`.
fn is_component_or_hook_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.first().is_some_and(u8::is_ascii_uppercase)
        || (bytes.starts_with(b"use")
            && bytes.get(3).is_some_and(|b| b.is_ascii_uppercase() || b.is_ascii_digit()))
}

/// Shared `run_once` body for the React Compiler family of rules: report the
/// shared run's findings for `category` under the calling rule's name.
pub fn run_react_compiler_rule(ctx: &LintContext, category: ErrorCategory) {
    for diagnostic in ctx.react_compiler_results().diagnostics_for(category) {
        ctx.diagnostic(diagnostic.clone());
    }
}
