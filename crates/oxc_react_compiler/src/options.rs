//! Compiler options.
//!
//! [`PluginOptions`] is the public configuration surface, mirroring the upstream
//! Babel plugin's options. String-valued options are modelled as enums here; the
//! `FromStr` impls map the upstream string spellings (used by the snapshot test
//! pragma parser) onto those enums.

use std::{fmt, str::FromStr};

use crate::ExhaustiveEffectDepsMode;
use crate::diagnostics::{Diagnostic, ErrorCategory};

use crate::react_compiler_hir::environment_config::EnvironmentConfig;

/// Which functions the compiler considers for compilation.
///
/// Mirrors the upstream `compilationMode` option.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum CompilationMode {
    /// Compile functions inferred to be components or hooks (default).
    #[default]
    Infer,
    /// Compile only functions declared with component/hook syntax.
    Syntax,
    /// Compile only functions with an opt-in directive.
    Annotation,
    /// Compile every top-level function.
    All,
}

impl FromStr for CompilationMode {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "infer" => Self::Infer,
            "syntax" => Self::Syntax,
            "annotation" => Self::Annotation,
            "all" => Self::All,
            _ => return Err(()),
        })
    }
}

/// Action for a diagnostic category, ordered by strictness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DiagnosticPolicy {
    /// Skip the check and omit its findings.
    Ignore,
    /// Report a warning and allow optimization.
    Warn,
    /// Report an error and allow optimization unless the file abort threshold is met.
    Error,
    /// Report an error and skip the affected optimization.
    Bailout,
}

impl fmt::Display for DiagnosticPolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Ignore => "ignore",
            Self::Warn => "warn",
            Self::Bailout => "bailout",
            Self::Error => "error",
        })
    }
}

impl FromStr for DiagnosticPolicy {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "ignore" => Ok(Self::Ignore),
            "warn" => Ok(Self::Warn),
            "bailout" => Ok(Self::Bailout),
            "error" => Ok(Self::Error),
            _ => Err(()),
        }
    }
}

/// Which findings abort the file transform.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum PanicThreshold {
    /// Do not escalate findings (default).
    #[default]
    None,
    /// Abort on bailouts.
    CriticalErrors,
    /// Abort on errors and bailouts.
    AllErrors,
}

impl FromStr for PanicThreshold {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "none" => Self::None,
            "critical_errors" => Self::CriticalErrors,
            "all_errors" => Self::AllErrors,
            _ => return Err(()),
        })
    }
}

/// Target configuration for the compiler
#[derive(Debug, Clone)]
pub enum CompilerTarget {
    /// Standard React version target
    Version(String), // "17", "18", "19"
    /// Meta-internal target with custom runtime module
    MetaInternal {
        kind: String, // "donotuse_meta_internal"
        runtime_module: String,
    },
}

impl Default for CompilerTarget {
    /// Targets React 19. (A field-carrying variant can't be a derived `#[default]`.)
    fn default() -> Self {
        CompilerTarget::Version("19".to_string())
    }
}

/// Feature-flag gating configuration (see the `gating` option).
#[derive(Debug, Clone)]
pub struct GatingConfig {
    /// Module the gating flag is imported from.
    pub source: String,
    /// Name of the imported flag that guards compiled functions at runtime.
    pub import_specifier_name: String,
}

/// Directive-driven gating configuration (see the `dynamic_gating` option).
#[derive(Debug, Clone)]
pub struct DynamicGatingConfig {
    /// Module the `"use memo if(<flag>)"` gate imports its flag from.
    pub source: String,
}

/// Options for the React Compiler, mirroring the upstream
/// `babel-plugin-react-compiler` plugin options.
#[derive(Debug, Clone)]
pub struct PluginOptions {
    /// Which functions the compiler attempts to compile. See [`CompilationMode`].
    pub compilation_mode: CompilationMode,

    /// Which resolved diagnostic levels fail the file. See [`PanicThreshold`].
    pub panic_threshold: PanicThreshold,

    /// Select category policies instead of legacy validation switches.
    /// Omitted categories retain the default check enablement and bailout behavior.
    pub diagnostics: Option<crate::FxIndexMap<ErrorCategory, DiagnosticPolicy>>,

    /// React version (or Meta-internal runtime) the output targets. Selects which
    /// `react/compiler-runtime` module the memo-cache `c` helper is imported from.
    pub target: CompilerTarget,

    /// Feature-flag gating. When set, each compiled function is emitted *alongside*
    /// its original and guarded at runtime by the imported flag, so the optimized
    /// version only runs when the flag is on. Applies to original (not JSX-outlined)
    /// functions.
    pub gating: Option<GatingConfig>,

    /// Enables per-function gating via a `"use memo if(<flag>)"` body directive. A
    /// directive's flag takes precedence over `gating`.
    pub dynamic_gating: Option<DynamicGatingConfig>,

    /// Run for diagnostics only, without rewriting the program. Set by [`lint`];
    /// resolves to [`CompilerOutputMode::Lint`] when no `output_mode` is given.
    ///
    /// [`lint`]: crate::lint
    pub no_emit: bool,

    /// Requested output mode. Resolved together with `no_emit` by
    /// [`CompilerOutputMode::from_opts`]; `None` defaults to `Client` (or `Lint`
    /// when `no_emit` is set).
    pub output_mode: Option<CompilerOutputMode>,

    /// ESLint rule names whose `eslint-disable` comments make the compiler skip the
    /// function they cover when memo dependency validation is disabled. Defaults to
    /// `react-hooks/exhaustive-deps` and `react-hooks/rules-of-hooks`.
    pub eslint_suppression_rules: Option<Vec<String>>,

    /// Whether Flow suppression comments (e.g. `$FlowFixMe`) likewise make the
    /// compiler skip the function they cover.
    pub flow_suppressions: bool,

    /// Compile a function even when it carries an opt-out directive
    /// (`"use no memo"` / `"use no forget"`), ignoring the opt-out.
    pub ignore_use_no_forget: bool,

    /// Additional directive strings that opt a function or module out of compilation,
    /// on top of the built-in `"use no memo"` / `"use no forget"`.
    pub custom_opt_out_directives: Option<Vec<String>>,

    /// In lint output mode, skip the reactive-scope passes for functions without
    /// `useMemo`/`useCallback`. Those passes only report `Todo` and `Invariant`
    /// diagnostics, so set this only when those diagnostics are not needed.
    pub lint_skip_reactive_scope_passes: bool,

    /// Compiler environment: feature flags, validation toggles, and custom hook/type
    /// definitions for the compilation passes. See [`EnvironmentConfig`].
    pub environment: EnvironmentConfig,
}

impl Default for PluginOptions {
    /// The compiler's standard defaults. Override fields with struct-update syntax:
    /// `PluginOptions { ..Default::default() }`.
    fn default() -> Self {
        PluginOptions {
            compilation_mode: CompilationMode::default(),
            panic_threshold: PanicThreshold::default(),
            diagnostics: None,
            target: CompilerTarget::default(),
            gating: None,
            dynamic_gating: None,
            no_emit: false,
            output_mode: None,
            eslint_suppression_rules: None,
            flow_suppressions: true,
            ignore_use_no_forget: false,
            custom_opt_out_directives: None,
            lint_skip_reactive_scope_passes: false,
            environment: EnvironmentConfig::default(),
        }
    }
}

/// The compiler's output mode: the requested [`PluginOptions::output_mode`], or the
/// value [`from_opts`](Self::from_opts) resolves from the options.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum CompilerOutputMode {
    /// Server-side rendering; enables SSR-specific optimizations.
    Ssr,
    /// Client rendering (the default).
    #[default]
    Client,
    /// Validate and report diagnostics only; the program is not rewritten.
    Lint,
}

impl FromStr for CompilerOutputMode {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "ssr" => Self::Ssr,
            "client" => Self::Client,
            "lint" => Self::Lint,
            _ => return Err(()),
        })
    }
}

impl CompilerOutputMode {
    pub fn from_opts(opts: &PluginOptions) -> Self {
        match opts.output_mode {
            Some(Self::Ssr) => Self::Ssr,
            Some(Self::Lint) => Self::Lint,
            _ if opts.no_emit => Self::Lint,
            _ => Self::Client,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct DiagnosticPolicies {
    levels: [DiagnosticPolicy; ErrorCategory::ALL.len()],
}

impl Default for DiagnosticPolicies {
    fn default() -> Self {
        Self { levels: ErrorCategory::DEFAULT_LEVELS }
    }
}

impl DiagnosticPolicies {
    pub fn set_level(&mut self, category: ErrorCategory, level: DiagnosticPolicy) {
        self.levels[category as usize] = level;
    }

    pub fn level(&self, category: ErrorCategory) -> DiagnosticPolicy {
        self.levels[category as usize]
    }

    pub fn enabled(&self, category: ErrorCategory) -> bool {
        self.level(category) != DiagnosticPolicy::Ignore
    }

    fn apply_legacy_validation_flags(&mut self, env: &EnvironmentConfig) {
        use DiagnosticPolicy::{Ignore, Warn};
        use ErrorCategory as Category;

        // Legacy options distinguish report-only checks from compilation errors.
        let mut set = |category: Category, flag: Option<bool>| {
            if let Some(enabled) = flag {
                self.set_level(
                    category,
                    if enabled { category.legacy_enabled_level() } else { Ignore },
                );
            }
        };
        set(Category::Hooks, env.validate_hooks_usage);
        set(Category::Refs, env.validate_ref_access_during_render);
        set(Category::RenderSetState, env.validate_no_set_state_in_render);
        set(Category::MemoDependencies, env.validate_exhaustive_memoization_dependencies);
        set(Category::PreserveManualMemo, env.validate_preserve_existing_memoization_guarantees);
        set(Category::Purity, env.validate_no_impure_functions_in_render);
        set(Category::VoidUseMemo, env.validate_no_void_use_memo);
        set(Category::EffectDerivationsOfState, env.validate_no_derived_computations_in_effects);

        if env.validate_no_capitalized_calls.is_some() {
            set(Category::CapitalizedCalls, Some(true));
        }
        if env.validate_exhaustive_effect_dependencies != ExhaustiveEffectDepsMode::Off {
            set(Category::EffectExhaustiveDependencies, Some(true));
        }
        set(Category::EffectSetState, env.validate_no_set_state_in_effects);
        set(Category::ErrorBoundaries, env.validate_no_jsx_in_try_statements);
        set(Category::StaticComponents, env.validate_static_components);
        if env.validate_no_derived_computations_in_effects_exp {
            // The experimental legacy check is report-only.
            self.set_level(Category::EffectDerivationsOfState, Warn);
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct ResolvedPluginOptions {
    pub diagnostic_levels: DiagnosticPolicies,
    pub file_abort_threshold: Option<DiagnosticPolicy>,
    output_mode: CompilerOutputMode,
    pub environment: EnvironmentConfig,
    pub compilation_mode: CompilationMode,
    pub target: CompilerTarget,
    pub gating: Option<GatingConfig>,
    pub dynamic_gating: Option<DynamicGatingConfig>,
    pub eslint_suppression_rules: Option<Vec<String>>,
    pub flow_suppressions: bool,
    pub ignore_use_no_forget: bool,
    pub custom_opt_out_directives: Option<Vec<String>>,
    pub lint_skip_reactive_scope_passes: bool,
}

impl ResolvedPluginOptions {
    pub fn output_mode(&self) -> CompilerOutputMode {
        self.output_mode
    }
}

impl PluginOptions {
    pub(crate) fn resolve(self) -> Result<ResolvedPluginOptions, Diagnostic> {
        use ErrorCategory as Category;

        let output_mode = CompilerOutputMode::from_opts(&self);
        let env = self.environment;
        let mut diagnostic_levels = DiagnosticPolicies::default();
        if let Some(overrides) = self.diagnostics {
            for (category, policy) in overrides {
                if category == Category::Config {
                    return Err(crate::diagnostics::diagnostic(
                        Category::Config,
                        "Invalid configuration always aborts compilation. Remove Config from diagnostics.",
                    ));
                }
                diagnostic_levels.set_level(category, policy);
            }
        } else {
            diagnostic_levels.apply_legacy_validation_flags(&env);
        }

        for &category in Category::ALL {
            let level = diagnostic_levels.level(category);
            let minimum = category.minimum_policy();
            if level < minimum {
                return Err(crate::diagnostics::diagnostic(
                    Category::Config,
                    format!(
                        "Invalid React Compiler diagnostics configuration: {} requires at least `{minimum}`",
                        category.as_str(),
                    ),
                ));
            }
        }

        Ok(ResolvedPluginOptions {
            diagnostic_levels,
            file_abort_threshold: match self.panic_threshold {
                PanicThreshold::None => None,
                PanicThreshold::CriticalErrors => Some(DiagnosticPolicy::Bailout),
                PanicThreshold::AllErrors => Some(DiagnosticPolicy::Error),
            },
            output_mode,
            environment: env,
            compilation_mode: self.compilation_mode,
            target: self.target,
            gating: self.gating,
            dynamic_gating: self.dynamic_gating,
            eslint_suppression_rules: self.eslint_suppression_rules,
            flow_suppressions: self.flow_suppressions,
            ignore_use_no_forget: self.ignore_use_no_forget,
            custom_opt_out_directives: self.custom_opt_out_directives,
            lint_skip_reactive_scope_passes: self.lint_skip_reactive_scope_passes,
        })
    }
}
