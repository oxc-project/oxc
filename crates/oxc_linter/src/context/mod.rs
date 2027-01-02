#![expect(rustdoc::private_intra_doc_links)] // useful for intellisense

use std::{ffi::OsStr, ops::Deref, path::Path, rc::Rc};

use javascript_globals::{GLOBALS, GLOBALS_BUILTIN, GLOBALS_ES2026};

use oxc_allocator::Allocator;
use oxc_ast::ast::IdentifierReference;
use oxc_cfg::ControlFlowGraph;
use oxc_diagnostics::{OxcDiagnostic, Severity};
use oxc_semantic::{IsGlobalReference, Semantic, SymbolId};
use oxc_span::Span;

#[cfg(debug_assertions)]
use crate::rule::RuleFixMeta;
use crate::{
    FrameworkFlags, ModuleRecord, OxlintEnv, OxlintGlobals, OxlintSettings, WEBSITE_BASE_RULES_URL,
    config::{GlobalValue, plugins::plugin_display_name},
    disable_directives::DisableDirectives,
    fixer::{Fix, FixKind, Message, PossibleFixes, RuleFix, RuleFixer},
    frameworks::FrameworkOptions,
    utils::{ReactCompilerResults, build_react_compiler_results},
};

mod host;
pub use host::{ContextHost, ContextSubHost, ContextSubHostOptions};

/// Contains all of the state and context specific to this lint rule.
///
/// Includes information like the rule name, plugin name, and severity of the rule.
/// It also has a reference to the shared linting data [`ContextHost`], which is the same for all rules.
#[derive(Clone)]
#[must_use]
pub struct LintContext<'a> {
    /// Shared context independent of the rule being linted.
    parent: Rc<ContextHost<'a>>,
    /// Name of the plugin this rule belongs to. Example: `eslint`, `unicorn`, `react`
    current_plugin_name: &'static str,
    /// Kebab-cased name of the current rule being linted. Example: `no-unused-vars`, `no-undef`.
    current_rule_name: &'static str,
    /// Capabilities of the current rule to fix issues. Indicates whether:
    /// - Rule cannot be auto-fixed [`RuleFixMeta::None`]
    /// - Rule needs an auto-fix to be written still [`RuleFixMeta::FixPending`]
    /// - Rule can be fixed in some cases [`RuleFixMeta::Conditional`]
    /// - Rule is fully auto-fixable [`RuleFixMeta::Fixable`]
    #[cfg(debug_assertions)]
    current_rule_fix_capabilities: RuleFixMeta,
    /// Current rule severity. Allows for user severity overrides, e.g.
    /// ```json
    /// // .oxlintrc.json
    /// {
    ///   "rules": {
    ///     "no-debugger": "error"
    ///   }
    /// }
    /// ```
    severity: Severity,
}

impl<'a> Deref for LintContext<'a> {
    type Target = Semantic<'a>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        self.parent.semantic()
    }
}

impl<'a> LintContext<'a> {
    /// Get information such as the control flow graph, bound symbols, AST, etc.
    /// for the file being linted.
    ///
    /// Refer to [`Semantic`]'s documentation for more information.
    #[inline]
    pub fn semantic(&self) -> &Semantic<'a> {
        self.parent.semantic()
    }

    /// Allocator that owns the parsed AST and semantic data.
    #[inline]
    pub fn allocator(&self) -> &'a Allocator {
        self.parent.allocator()
    }

    /// Shared per-file result of the React Compiler lint run, for the React
    /// Compiler family of rules. The compiler runs at most once per file, on
    /// first access; it never runs when no rule in the family is enabled.
    pub fn react_compiler_results(&self) -> &ReactCompilerResults {
        self.parent
            .react_compiler_results
            .get_or_init(|| build_react_compiler_results(&self.parent))
    }

    #[inline]
    pub fn module_record(&self) -> &ModuleRecord {
        self.parent.module_record()
    }

    /// Get the control flow graph for the current program.
    #[inline]
    pub fn cfg(&self) -> &ControlFlowGraph {
        // SAFETY: `LintContext::new` is the only way to construct a `LintContext` and we always
        // assert the existence of control flow so it should always be `Some`.
        unsafe { self.parent.semantic().cfg().unwrap_unchecked() }
    }

    /// Check for another fix in the same automatic pass. Individual editor actions
    /// remain available, and probing a directive must not mark it as used.
    pub(crate) fn has_competing_fix(
        &self,
        span: Span,
        kinds: FixKind,
        matches: impl Fn(&crate::RuleEnum) -> bool,
    ) -> bool {
        self.parent.fix.can_apply(kinds)
            && self.parent.automatic_fix_rules.as_deref().is_some_and(|rules| {
                rules.iter().any(|(rule, _)| {
                    matches(rule)
                        && !self.disable_directives().matches_rule(rule.name(), span, false)
                })
            })
    }

    /// List of all disable directives in the file being linted.
    #[inline]
    pub fn disable_directives(&self) -> &DisableDirectives {
        self.parent.disable_directives()
    }

    /// Get a snippet of source text covered by the given [`Span`]. For details,
    /// see [`Span::source_text`].
    pub fn source_range(&self, span: Span) -> &'a str {
        span.source_text(self.parent.semantic().source_text())
    }

    /// Finds the next occurrence of the given token within a bounded span,
    /// starting from the specified position, skipping over comments.
    ///
    /// Returns the offset from `start` if the token is found before `end`,
    /// otherwise returns `None`.
    #[expect(clippy::cast_possible_truncation)]
    pub fn find_next_token_within(&self, start: u32, end: u32, token: &str) -> Option<u32> {
        let source = self.source_range(Span::new(start, end));

        source
            .match_indices(token)
            .find(|(a, _)| !self.is_inside_comment(start + *a as u32))
            .map(|(a, _)| a as u32)
    }

    /// Finds the previous occurrence of the given token within a bounded span,
    /// starting from the specified position, skipping over comments.
    ///
    /// Returns the offset from `start` if the token is found before `end`,
    /// otherwise returns `None`.
    #[expect(clippy::cast_possible_truncation)]
    pub fn find_prev_token_within(&self, start: u32, end: u32, token: &str) -> Option<u32> {
        let source = self.source_range(Span::new(start, end));

        source
            .rmatch_indices(token)
            .find(|(a, _)| !self.is_inside_comment(start + *a as u32))
            .map(|(a, _)| a as u32)
    }

    /// Path to the file currently being linted.
    #[inline]
    pub fn file_path(&self) -> &Path {
        &self.parent.file_path
    }

    /// Extension of the file currently being linted, without the leading dot.
    #[inline]
    pub fn file_extension(&self) -> Option<&OsStr> {
        self.parent.file_extension()
    }

    /// Plugin settings
    #[inline]
    pub fn settings(&self) -> &OxlintSettings {
        &self.parent.config.settings
    }

    /// Sets of global variables that have been enabled or disabled.
    #[inline]
    pub fn globals(&self) -> &OxlintGlobals {
        &self.parent.config.globals
    }

    /// Checks if the provided identifier is a reference to a global variable.
    pub fn is_reference_to_global_variable(&self, ident: &IdentifierReference) -> bool {
        let name = ident.name.as_str();
        ident.is_global_reference(self.scoping())
            && !self.globals().get(name).is_some_and(|value| *value == GlobalValue::Off)
    }

    /// Checks if the provided identifier is a reference to a global variable.
    pub fn get_global_variable_value(&self, name: &str) -> Option<GlobalValue> {
        if !self.scoping().root_unresolved_references().contains_key(name) {
            return None;
        }

        if let Some(value) = self.globals().get(name) {
            return Some(*value);
        }

        self.get_env_global_entry(name)
    }

    /// Runtime environments turned on/off by the user.
    ///
    /// Examples of environments are `builtin`, `browser`, `node`, etc.
    #[inline]
    pub fn env(&self) -> &OxlintEnv {
        &self.parent.config.env
    }

    fn get_env_global_entry(&self, var: &str) -> Option<GlobalValue> {
        // builtin is always readonly
        if GLOBALS_BUILTIN.contains_key(var) {
            return Some(GlobalValue::Readonly);
        }

        for env in self.env().iter() {
            if let Some(env) = GLOBALS.get(env)
                && let Some(value) = env.get(var)
            {
                return Some(GlobalValue::from(*value));
            }
        }

        None
    }

    /// Checks if a given variable named is defined as a global variable in the current environment.
    ///
    /// Example:
    /// - `is_global_defined("Date")` returns `true` because it is a global builtin in all environments.
    /// - `is_global_defined("HTMLElement")` returns `true` only if the `browser` environment is enabled.
    /// - `is_global_defined("globalThis")` returns `true` only if the `es2020` environment or higher is enabled.
    /// - `is_global_defined("myGlobalVar")` returns `true` only if it is defined in the `globals` section as a non "off" value.
    pub fn is_global_defined(&self, var: &str) -> bool {
        if !self.scoping().root_unresolved_references().contains_key(var) {
            return false;
        }
        if self.globals().is_enabled(var) {
            return true;
        }
        self.env_contains_var(var)
            || (self.is_html_script()
                && self.parent.sub_hosts.iter().any(|script| {
                    let semantic = script.semantic();
                    semantic.source_type().is_script()
                        && semantic.scoping().get_root_binding(var.into()).is_some()
                }))
    }

    pub fn is_ecma_script_global(&self, var: &str) -> bool {
        if !self.scoping().root_unresolved_references().contains_key(var) {
            return false;
        }

        GLOBALS_ES2026.contains_key(var) || GLOBALS_BUILTIN.contains_key(var)
    }

    fn env_contains_var(&self, var: &str) -> bool {
        if GLOBALS_BUILTIN.contains_key(var) {
            return true;
        }
        for env in self.env().iter() {
            if let Some(env) = GLOBALS.get(env)
                && env.contains_key(var)
            {
                return true;
            }
        }
        false
    }

    /* Diagnostics */

    /// Add a diagnostic message to the list of diagnostics. Outputs a diagnostic with the current rule
    /// name, severity, and a link to the rule's documentation URL.
    fn add_diagnostic(&self, mut message: Message) {
        if self.parent.disable_directives().contains(self.current_rule_name, message.span) {
            return;
        }
        message.error = message
            .error
            .with_error_code(plugin_display_name(self.current_plugin_name), self.current_rule_name)
            .with_url(format!(
                "{}/{}/{}.html",
                WEBSITE_BASE_RULES_URL, self.current_plugin_name, self.current_rule_name
            ));
        if message.error.severity != self.severity {
            message.error = message.error.with_severity(self.severity);
        }

        self.parent.push_diagnostic(message);
    }

    /// Report a lint rule violation.
    ///
    /// Use [`LintContext::diagnostic_with_fix`] to provide an automatic fix.
    #[cold]
    #[inline(never)]
    pub fn diagnostic(&self, diagnostic: OxcDiagnostic) {
        self.add_diagnostic(Message::new(diagnostic, PossibleFixes::None));
    }

    /// Report a lint rule violation and provide an automatic fix.
    ///
    /// The second argument is a [closure] that takes a [`RuleFixer`] and
    /// returns something that can turn into a `CompositeFix`.
    ///
    /// Fixes created this way should not create parse errors or change the
    /// semantics of the linted code. If your fix may change the code's
    /// semantics, use [`LintContext::diagnostic_with_suggestion`] instead. If
    /// your fix has the potential to create parse errors, use
    /// [`LintContext::diagnostic_with_dangerous_fix`].
    ///
    /// [closure]: <https://doc.rust-lang.org/book/ch13-01-closures.html>
    #[inline]
    pub fn diagnostic_with_fix<C, F>(&self, diagnostic: OxcDiagnostic, fix: F)
    where
        C: Into<RuleFix>,
        F: FnOnce(RuleFixer<'_, 'a>) -> C,
    {
        self.diagnostic_with_fix_of_kind(diagnostic, FixKind::SafeFix, fix);
    }

    /// Report a lint rule violation and provide a suggestion for fixing it.
    ///
    /// The second argument is a [closure] that takes a [`RuleFixer`] and
    /// returns something that can turn into a `CompositeFix`.
    ///
    /// Fixes created this way should not create parse errors, but have the
    /// potential to change the code's semantics. If your fix is completely safe
    /// and definitely does not change semantics, use [`LintContext::diagnostic_with_fix`].
    /// If your fix has the potential to create parse errors, use
    /// [`LintContext::diagnostic_with_dangerous_fix`].
    ///
    /// [closure]: <https://doc.rust-lang.org/book/ch13-01-closures.html>
    #[inline]
    pub fn diagnostic_with_suggestion<C, F>(&self, diagnostic: OxcDiagnostic, fix: F)
    where
        C: Into<RuleFix>,
        F: FnOnce(RuleFixer<'_, 'a>) -> C,
    {
        self.diagnostic_with_fix_of_kind(diagnostic, FixKind::Suggestion, fix);
    }

    /// Report a lint rule violation and provide a suggestion for fixing it.
    ///
    /// The second argument is a [closure] that takes a [`RuleFixer`] and
    /// returns something that can turn into a `CompositeFix`.
    ///
    /// Fixes created this way should not create parse errors, but have the
    /// potential to change the code's semantics. If your fix is completely safe
    /// and definitely does not change semantics, use [`LintContext::diagnostic_with_fix`].
    /// If your fix has the potential to create parse errors, use
    /// [`LintContext::diagnostic_with_dangerous_fix`].
    ///
    /// [closure]: <https://doc.rust-lang.org/book/ch13-01-closures.html>
    #[inline]
    pub fn diagnostic_with_dangerous_suggestion<C, F>(&self, diagnostic: OxcDiagnostic, fix: F)
    where
        C: Into<RuleFix>,
        F: FnOnce(RuleFixer<'_, 'a>) -> C,
    {
        self.diagnostic_with_fix_of_kind(diagnostic, FixKind::DangerousSuggestion, fix);
    }

    /// Report a lint rule violation and provide a potentially dangerous
    /// automatic fix for it.
    ///
    /// The second argument is a [closure] that takes a [`RuleFixer`] and
    /// returns something that can turn into a `CompositeFix`.
    ///
    /// Dangerous fixes should be avoided and are not applied by default with
    /// `--fix`. Use this method if:
    /// - Your fix is experimental and you want to test it out in the wild
    ///   before marking it as safe.
    /// - Your fix is extremely aggressive and risky, but you want to provide
    ///   it as an option to users.
    ///
    /// When possible, prefer [`LintContext::diagnostic_with_fix`]. If the only
    /// risk your fix poses is minor(ish) changes to code semantics, use
    /// [`LintContext::diagnostic_with_suggestion`] instead.
    ///
    /// [closure]: <https://doc.rust-lang.org/book/ch13-01-closures.html>
    ///
    #[inline]
    pub fn diagnostic_with_dangerous_fix<C, F>(&self, diagnostic: OxcDiagnostic, fix: F)
    where
        C: Into<RuleFix>,
        F: FnOnce(RuleFixer<'_, 'a>) -> C,
    {
        self.diagnostic_with_fix_of_kind(diagnostic, FixKind::DangerousFix, fix);
    }

    /// Report a lint rule violation and provide an automatic fix of a specific kind.
    ///
    /// The second argument is a [closure] that takes a [`RuleFixer`] and
    /// returns something that can turn into a [`RuleFix`].
    ///
    /// [closure]: <https://doc.rust-lang.org/book/ch13-01-closures.html>
    pub fn diagnostic_with_fix_of_kind<C, F>(
        &self,
        mut diagnostic: OxcDiagnostic,
        fix_kind: FixKind,
        fix: F,
    ) where
        C: Into<RuleFix>,
        F: FnOnce(RuleFixer<'_, 'a>) -> C,
    {
        let fix = self.create_fix(fix_kind, fix, Some(&mut diagnostic));
        self.emit_single_fix(diagnostic, fix);
    }

    /// Non-generic emit tail shared by the `diagnostic_with_fix*` family, kept
    /// out of the generic methods so it is compiled once rather than
    /// monomorphized at every rule call site.
    fn emit_single_fix(&self, diagnostic: OxcDiagnostic, fix: Option<Fix>) {
        if let Some(fix) = fix {
            self.add_diagnostic(Message::new(diagnostic, PossibleFixes::Single(fix)));
        } else {
            self.diagnostic(diagnostic);
        }
    }

    /// Report a lint rule violation and provide an automatic fix of a specific kind.
    /// This method is used when the rule can provide multiple fixes for the same diagnostic.
    pub fn diagnostics_with_multiple_fixes<C, F1, F2>(
        &self,
        diagnostic: OxcDiagnostic,
        fix_one: (FixKind, F1),
        fix_two: (FixKind, F2),
    ) where
        C: Into<RuleFix>,
        F1: FnOnce(RuleFixer<'_, 'a>) -> C,
        F2: FnOnce(RuleFixer<'_, 'a>) -> C,
    {
        // Alternative fixes keep their own messages. Neither supplies the diagnostic's help.
        let first = self.create_fix(fix_one.0, fix_one.1, None);
        let second = self.create_fix(fix_two.0, fix_two.1, None);
        let fixes = match (first, second) {
            (None, None) => return self.diagnostic(diagnostic),
            (Some(fix), None) | (None, Some(fix)) => vec![fix],
            (Some(first), Some(second)) => vec![first, second],
        };
        self.add_diagnostic(Message::new(diagnostic, PossibleFixes::Multiple(fixes)));
    }

    /// Report a lint rule violation and provide multiple suggestions for fixing it.
    ///
    /// The second argument is an iterator of [`RuleFix`] values representing
    /// the available suggestions.
    ///
    /// Use this when a rule violation can be fixed in multiple ways and the user
    /// should choose which fix to apply.
    pub fn diagnostic_with_suggestions<I>(&self, diagnostic: OxcDiagnostic, suggestions: I)
    where
        I: IntoIterator<Item = RuleFix>,
    {
        let fixes_result: Vec<Fix> = suggestions
            .into_iter()
            .filter_map(|rule_fix| {
                #[cfg(debug_assertions)]
                debug_assert!(
                    self.current_rule_fix_capabilities.supports_fix(rule_fix.kind()),
                    "Rule `{}` does not support this fix kind. Did you forget to update fix capabilities in declare_oxc_lint?.\n\tSupported fix kinds: {:?}\n\tAttempted fix kind: {:?}",
                    self.current_rule_name,
                    FixKind::from(self.current_rule_fix_capabilities),
                    rule_fix.kind()
                );

                if self.parent.fix.can_apply(rule_fix.kind()) && !rule_fix.is_empty() {
                    Some(rule_fix.into_fix(self.source_text()))
                } else {
                    None
                }
            })
            .collect();

        if fixes_result.is_empty() {
            self.diagnostic(diagnostic);
        } else {
            self.add_diagnostic(Message::new(diagnostic, PossibleFixes::Multiple(fixes_result)));
        }
    }

    fn create_fix<C, F>(
        &self,
        fix_kind: FixKind,
        fix: F,
        diagnostic: Option<&mut OxcDiagnostic>,
    ) -> Option<Fix>
    where
        C: Into<RuleFix>,
        F: FnOnce(RuleFixer<'_, 'a>) -> C,
    {
        let fixer = RuleFixer::new(fix_kind, self);
        let rule_fix: RuleFix = fix(fixer).into();
        self.finish_create_fix(fix_kind, rule_fix, diagnostic)
    }

    /// Non-generic tail of [`LintContext::create_fix`].
    ///
    /// `create_fix` is generic over the fixer closure and its return type, so it
    /// is monomorphized at every rule call site (hundreds of them). Keeping only
    /// the closure evaluation in the generic shim and routing the rest of the
    /// body through this non-generic function lets the bulk of the logic be
    /// compiled once instead of duplicated per instantiation.
    fn finish_create_fix(
        &self,
        #[cfg_attr(not(debug_assertions), expect(unused_variables))] fix_kind: FixKind,
        mut rule_fix: RuleFix,
        diagnostic: Option<&mut OxcDiagnostic>,
    ) -> Option<Fix> {
        // Kept here rather than in the generic `create_fix` so the formatting machinery for
        // this message is compiled once, not once per rule call site.
        #[cfg(debug_assertions)]
        debug_assert!(
            self.current_rule_fix_capabilities.supports_fix(fix_kind),
            "Rule `{}` does not support safe fixes. Did you forget to update fix capabilities in declare_oxc_lint?.\n\tSupported fix kinds: {:?}\n\tAttempted fix kind: {:?}",
            self.current_rule_name,
            FixKind::from(self.current_rule_fix_capabilities),
            rule_fix.kind()
        );
        let apply = self.parent.fix.can_apply(rule_fix.kind()) && !rule_fix.is_empty();
        if let Some(diagnostic) = diagnostic
            && diagnostic.help.is_none()
        {
            diagnostic.help = rule_fix.diagnostic_help(apply);
        }

        if apply {
            let fix = rule_fix.into_fix(self.source_text());
            #[cfg(debug_assertions)]
            {
                if fix.span.size() > 1 {
                    debug_assert!(
                        fix.message.as_ref().is_some_and(|msg| !msg.is_empty()),
                        "Rule `{}/{}` fix should have a message for a complex fix. Did you forget to add a message?\n   Source text: {:?}\n    Fixed text: {:?}\nhelp: You can add a message to a fix with `RuleFix.with_message()`",
                        self.current_plugin_name,
                        self.current_rule_name,
                        self.source_range(fix.span),
                        fix.content
                    );
                }
            }

            Some(fix)
        } else {
            None
        }
    }

    /// Framework flags, indicating front-end frameworks that might be in use.
    pub fn frameworks(&self) -> FrameworkFlags {
        self.parent.frameworks
    }

    /// Returns the framework options for the current script block.
    /// For Vue files, this can be `FrameworkOptions::VueSetup` if we're in a `<script setup>` block.
    pub fn frameworks_options(&self) -> FrameworkOptions {
        self.parent.frameworks_options()
    }

    pub(crate) fn is_html_script(&self) -> bool {
        self.frameworks_options() == FrameworkOptions::Html
    }

    // Other scripts and event handlers can read and write top-level bindings
    // in a classic script. Module and local bindings stay private.
    pub(crate) fn is_html_global(&self, symbol_id: SymbolId) -> bool {
        self.is_html_script()
            && self.source_type().is_script()
            && self.scoping().symbol_scope_id(symbol_id) == self.scoping().root_scope_id()
    }

    pub fn other_file_hosts(&self) -> Vec<&ContextSubHost<'a>> {
        self.parent.other_file_hosts()
    }
}
