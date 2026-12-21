//! Macros for declaring lints and secret scanners.
use proc_macro::TokenStream;
use syn::parse_macro_input;

mod declare_oxc_lint;
mod json_schema_noop;

/// Macro used to declare an oxc lint rule
///
/// Every lint declaration consists of 4 parts:
///
/// 1. The documentation
/// 2. The lint's struct
/// 3. The lint's category
/// 4. What kind of auto-fixes the lint supports, if any
///
/// And optionally, a 5th part for defining configuration if there are any config options.
/// The config value may be a local type or a type path such as `shared::rule::RuleConfig`.
/// Declaring a config type sets `RuleFlags::HAS_CONFIG` in `RuleMeta::FLAGS`.
///
/// ## Documentation
/// Lint rule documentation added here will be used to build documentation pages
/// for [our website](https://oxc.rs). Please make sure they are clear and
/// concise. Remember, end users will depend on it to understand the purpose of
/// the lint and how to use it!
///
/// ## Category
/// Please see the [rule category
/// documentation](https://oxc.rs/docs/contribute/linter.html#rule-category) for
/// a full list of categories and their descriptions.
///
/// ## Recommended rules
///
/// Add the standalone `recommended` keyword among the options after the category
/// to set `RuleFlags::IS_RECOMMENDED` in `RuleMeta::FLAGS`. It can appear before
/// or after a fix kind or other options.
///
/// ```rust,ignore
/// declare_oxc_lint!(
///     /// Docs...
///     MyRule,
///     eslint,
///     restriction,
///     recommended,
///     conditional_fix,
///     version = "next",
/// );
/// ```
///
/// ## Auto-fixes
///
/// Lints that support auto-fixes **must** specify what kind of auto-fixes they
/// support. Here are some examples:
/// - `none`: no auto-fixes are available (default)
/// - `pending`: auto-fixes are planned but not yet implemented
/// - `fix`: safe, automatic fixes are available
/// - `suggestion`: automatic fixes are available, but may not be safe
/// - `conditional_fix`: automatic fixes are available in some cases
/// - `dangerous_fix`: automatic fixes are available, but may be dangerous
///
/// More generally, auto-fix categories follow this pattern:
/// ```text
/// [conditional?]_[fix|suggestion|dangerous]
/// ```
/// ...meaning that these are also valid:
/// - `suggestion_fix` (supports safe fixes and suggestions)
/// - `conditional_dangerous_fix` (sometimes provides dangerous fixes)
/// - `dangerous_fix_dangerous_suggestion` (provides dangerous fixes and suggestions in all cases)
///
/// `pending` and `none` are special cases that do not follow this pattern.
///
/// ## Integration markers
/// You can optionally add an integration marker immediately after the rule's struct
/// name in parentheses. Currently the only supported marker is `tsgolint`:
///
/// ```rust,ignore
/// declare_oxc_lint!(
///     /// Docs...
///     MyRule(tsgolint),
///     eslint,
///     style,
///     fix
/// );
/// ```
///
/// Adding `(tsgolint)` sets `RuleFlags::IS_TSGOLINT_RULE` in `RuleMeta::FLAGS`, which
/// allows the `oxlint` CLI to surface this rule to the external `tsgolint`
/// executable. Rules without the marker leave this flag unset and are
/// ignored by that integration. Only one marker is allowed and any other value
/// will result in a compile error.
///
/// # Example
///
/// ```rust,ignore
/// use oxc_macros::declare_oxc_lint;
///
/// #[derive(Debug, Default, Clone)]
/// pub struct NoDebugger(Box<NoDebuggerConfig>);
///
/// #[derive(Debug, Default, Clone, JsonSchema)]
/// #[serde(rename_all = "camelCase", default)]
/// pub struct NoDebuggerConfig {
///    /// Explanation for the config goes here.
///    allow: Vec<CompactStr>,
/// }
///
/// declare_oxc_lint!(
///     /// ### What it does
///     ///
///     /// Checks for usage of the `debugger` statement
///     ///
///     /// ### Why is this bad?
///     ///
///     /// `debugger` statements do not affect functionality when a debugger isn't attached.
///     /// They're most commonly an accidental debugging leftover.
///     ///
///     /// ### Examples
///     ///
///     /// Examples of **incorrect** code for this rule:
///     /// ```js
///     /// const data = await getData();
///     /// const result = complexCalculation(data);
///     /// debugger;
///     /// ```
///     ///
///     /// Examples of **correct** code for this rule:
///     /// ```js
///     /// // Not a debugger statement
///     /// var debug = require('foo');
///     /// ```
///     NoDebugger,
///     eslint,
///     correctness,
///     fix,
///     config = NoDebuggerConfig,
/// );
/// ```
#[proc_macro]
pub fn declare_oxc_lint(input: TokenStream) -> TokenStream {
    let metadata = parse_macro_input!(input as declare_oxc_lint::LintRuleMeta);
    declare_oxc_lint::declare_oxc_lint(metadata)
}

/// Same as `declare_oxc_lint`, but doesn't do imports.
/// Enables multiple usages in a single file.
#[proc_macro]
pub fn declare_oxc_lint_test(input: TokenStream) -> TokenStream {
    let mut metadata = parse_macro_input!(input as declare_oxc_lint::LintRuleMeta);
    metadata.used_in_test = true;
    declare_oxc_lint::declare_oxc_lint(metadata)
}

/// No-op replacement for `#[derive(schemars::JsonSchema)]`, used by `oxc_linter` when
/// the `ruledocs` feature is disabled so that rule config schemas are not compiled.
///
/// Accepts (and ignores) the same helper attributes as the real derive.
#[proc_macro_derive(JsonSchemaNoop, attributes(schemars, serde, validate))]
pub fn json_schema_noop(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as syn::DeriveInput);
    json_schema_noop::derive(&input).into()
}
