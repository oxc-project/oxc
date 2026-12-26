use std::{
    cell::{Cell, OnceCell, RefCell},
    ffi::OsStr,
    path::Path,
    rc::Rc,
    sync::{Arc, LazyLock},
};

use oxc_allocator::{Allocator, ArenaBox};
use oxc_parser::Token;
use oxc_semantic::Semantic;
use oxc_span::{SourceType, Span};

use crate::{
    AllowWarnDeny, FrameworkFlags,
    config::{
        LintConfig, LintPlugins, OxlintEnv, OxlintGlobals, OxlintSettings,
        plugins::plugin_display_name,
    },
    disable_directives::{
        DisableDirectives, DisableDirectivesBuilder, create_unused_directives_messages,
    },
    fixer::{FixKind, Message},
    frameworks::FrameworkOptions,
    loader::DIRECTIVES_ACROSS_SCRIPTS_EXTENSIONS,
    module_record::ModuleRecord,
    options::LintOptions,
    rules::RuleEnum,
    utils::{ReactCompilerEnvOptions, ReactCompilerResults},
};

#[cfg(not(test))]
use crate::frameworks::{
    has_jest_imports, has_vitest_imports, is_jestlike_file, is_vitestlike_file,
};

use super::LintContext;

/// Stores shared information about a script block being linted.
pub struct ContextSubHost<'a> {
    /// Semantic information about the file being linted, which includes scopes, symbols and AST nodes.
    /// See [`Semantic`].
    pub(super) semantic: Semantic<'a>,
    /// Cross module information.
    pub(super) module_record: Arc<ModuleRecord>,
    /// Information about specific rules that should be disabled or enabled, via comment directives like
    /// `eslint-disable` or `eslint-disable-next-line`.
    pub(super) disable_directives: DisableDirectives,
    // Specific framework options, for example, whether the context is inside `<script setup>` in Vue files.
    pub(super) framework_options: FrameworkOptions,
    /// Parser tokens collected during parsing.
    /// Empty if parsing failed, or tokens are disabled (no JS plugins).
    pub(super) parser_tokens: ArenaBox<'a, [Token]>,
    /// The source text offset of the sub host
    pub(super) source_text_offset: u32,
    /// Source text of the whole file, if the caller gave it.
    /// See [`ContextSubHostOptions::file_source_text`].
    file_source_text: Option<&'a str>,
    /// Whether `eslint-` directives are recognized, in addition to `oxlint-` directives.
    respect_eslint_disable_directives: bool,
}

impl<'a> ContextSubHost<'a> {
    #[cfg(all(target_pointer_width = "64", target_endian = "little"))]
    pub(crate) fn source_text_offset(&self) -> u32 {
        self.source_text_offset
    }

    /// # Panics
    /// If `semantic.cfg()` is `None`.
    pub fn new(
        semantic: Semantic<'a>,
        module_record: Arc<ModuleRecord>,
        source_text_offset: u32,
        options: ContextSubHostOptions<'a>,
    ) -> Self {
        // We should always check for `semantic.cfg()` being `Some` since we depend on it and it is
        // unwrapped without any runtime checks after construction.
        assert!(
            semantic.cfg().is_some(),
            "`LintContext` depends on `Semantic::cfg`, Build your semantic with cfg enabled(`SemanticBuilder::with_cfg`)."
        );

        let disable_directives = DisableDirectivesBuilder::new()
            .with_respect_eslint_disable_directives(options.respect_eslint_disable_directives)
            .build(semantic.source_text(), semantic.comments());

        Self {
            semantic,
            module_record,
            source_text_offset,
            disable_directives,
            framework_options: options.framework_options,
            parser_tokens: options.parser_tokens,
            file_source_text: options.file_source_text,
            respect_eslint_disable_directives: options.respect_eslint_disable_directives,
        }
    }

    /// Shared reference to the [`Semantic`] analysis
    #[inline]
    pub fn semantic(&self) -> &Semantic<'a> {
        &self.semantic
    }

    /// Shared reference to the [`FrameworkOptions`]
    pub fn framework_options(&self) -> FrameworkOptions {
        self.framework_options
    }

    /// Source text of this script block.
    #[inline]
    pub fn source_text(&self) -> &'a str {
        self.semantic.source_text()
    }
}

#[non_exhaustive]
pub struct ContextSubHostOptions<'a> {
    pub framework_options: FrameworkOptions,
    pub parser_tokens: ArenaBox<'a, [Token]>,
    pub respect_eslint_disable_directives: bool,
    /// Source text of the whole file that contains this script block.
    ///
    /// Give it for every block of a Vue or Svelte file, so that a disable directive in one
    /// `<script>` block also applies to the blocks after it, like in ESLint. Without it, each
    /// directive applies only in its own block.
    ///
    /// [`ContextHost`] reads this value and `respect_eslint_disable_directives` from the first
    /// block only.
    pub file_source_text: Option<&'a str>,
}

impl Default for ContextSubHostOptions<'_> {
    fn default() -> Self {
        Self {
            framework_options: FrameworkOptions::Default,
            parser_tokens: ArenaBox::new_empty_boxed_slice(),
            respect_eslint_disable_directives: true,
            file_source_text: None,
        }
    }
}

/// Disable directives of all the script blocks of a file, with positions in the whole file.
struct FileDisableDirectives<'a> {
    directives: DisableDirectives,
    /// Source text of the whole file. Fixes for unused directives use it.
    source_text: &'a str,
}

/// Stores shared information about a file being linted.
///
/// When linting a file, there are a number of shared resources that are
/// independent of the rule being linted. [`ContextHost`] stores this context
/// subset. When a lint rule is run, a [`LintContext`] with rule-specific
/// information is spawned using [`ContextHost::spawn`].
///
/// ## API Encapsulation
///
/// In most cases, lint rules should be interacting with a [`LintContext`].  The
/// only current exception to this is
/// [should_run](`crate::rule::Rule::should_run`). Just before a file is linted,
/// rules are filtered out based on that method. Creating a [`LintContext`] for
/// rules that would never get run is a waste of resources, so they must use
/// [`ContextHost`].
///
/// ## References
/// - [Flyweight Pattern](https://en.wikipedia.org/wiki/Flyweight_pattern)
#[must_use]
#[non_exhaustive]
pub struct ContextHost<'a> {
    /// A file can have multiple script entries.
    /// Some rules (like vue) need the information of the other entries.
    pub(super) sub_hosts: Vec<ContextSubHost<'a>>,
    /// Disable directives of all the script blocks, for files with two or more script blocks
    /// where a directive in one `<script>` block also applies to the blocks after it (Vue and
    /// Svelte).
    ///
    /// If this is `Some`, it decides which diagnostics are suppressed and which directives are
    /// unused, instead of the directives of each [`ContextSubHost`].
    file_disable_directives: Option<FileDisableDirectives<'a>>,
    /// Allocator that owns the parsed AST and related semantic data.
    pub(super) allocator: &'a Allocator,
    /// The current index which will be linted.
    current_sub_host_index: Cell<usize>,
    /// Diagnostics reported by the linter.
    ///
    /// Contains diagnostics for all rules across a single file.
    diagnostics: RefCell<Vec<Message>>,
    /// Whether or not to apply code fixes during linting. Defaults to
    /// [`FixKind::None`] (no fixing).
    ///
    /// Set via the `--fix`, `--fix-suggestions`, and `--fix-dangerously` CLI
    /// flags.
    pub(crate) fix: FixKind,
    /// Path to the file being linted.
    pub(super) file_path: Box<Path>,
    /// Extension of the file being linted.
    file_extension: Option<Box<OsStr>>,
    /// Global linter configuration, such as globals to include and the target
    /// environments, and other settings.
    pub(super) config: Arc<LintConfig>,
    /// Front-end frameworks that might be in use in the target file.
    pub(super) frameworks: FrameworkFlags,
    /// If true, the linter will create "ignore this section / line" fixes for all diagnostics
    with_ignore_fixes: bool,
    /// Lazily-computed shared result of the React Compiler lint run, reused by
    /// every rule in the React Compiler family (`react/hooks`, `react/refs`, …).
    /// Stays empty until the first such rule runs on this file.
    pub(super) react_compiler_results: OnceCell<ReactCompilerResults>,
    /// Cached result of `should_run_react_compiler` for the current file so all
    /// React Compiler family rules share one gate evaluation.
    pub(crate) react_compiler_should_run: Cell<Option<bool>>,
    /// Config-derived environment additions for that shared run (from the
    /// `react/capitalized-calls` rule's options).
    react_compiler_env_options: Option<Arc<ReactCompilerEnvOptions>>,
}

impl std::fmt::Debug for ContextHost<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ContextHost").field("file_path", &self.file_path).finish_non_exhaustive()
    }
}

impl<'a> ContextHost<'a> {
    /// # Panics
    /// If `sub_hosts` is empty.
    pub fn new<P: AsRef<Path>>(
        file_path: P,
        sub_hosts: Vec<ContextSubHost<'a>>,
        allocator: &'a Allocator,
        options: LintOptions,
        config: Arc<LintConfig>,
    ) -> Self {
        const DIAGNOSTICS_INITIAL_CAPACITY: usize = 16;

        assert!(
            !sub_hosts.is_empty(),
            "ContextHost requires at least one ContextSubHost to be analyzed"
        );

        let file_path = file_path.as_ref().to_path_buf().into_boxed_path();
        let file_extension = file_path.extension().map(|ext| ext.to_owned().into_boxed_os_str());
        // Build the table now: running JS plugins later converts the comment spans to UTF-16.
        let file_disable_directives =
            Self::build_file_disable_directives(&sub_hosts, file_extension.as_deref());

        Self {
            sub_hosts,
            file_disable_directives,
            allocator,
            current_sub_host_index: Cell::new(0),
            diagnostics: RefCell::new(Vec::with_capacity(DIAGNOSTICS_INITIAL_CAPACITY)),
            fix: options.fix,
            file_path,
            file_extension,
            config,
            frameworks: options.framework_hints,
            with_ignore_fixes: options.with_ignore_fixes,
            react_compiler_results: OnceCell::new(),
            react_compiler_should_run: Cell::new(None),
            react_compiler_env_options: None,
        }
        .sniff_for_frameworks()
    }

    /// Builds one table of disable directives for all the script blocks of a Vue or Svelte file.
    ///
    /// Returns `None` for other files, for files with one script block (they use the table of
    /// their block), and if the caller did not give the source text of the whole file.
    fn build_file_disable_directives(
        sub_hosts: &[ContextSubHost<'a>],
        file_extension: Option<&OsStr>,
    ) -> Option<FileDisableDirectives<'a>> {
        let extension = file_extension?.to_str()?;
        if !DIRECTIVES_ACROSS_SCRIPTS_EXTENSIONS.contains(&extension) || sub_hosts.len() < 2 {
            return None;
        }
        let first = &sub_hosts[0];
        let source_text = first.file_source_text?;
        debug_assert!(
            sub_hosts.is_sorted_by_key(|sub_host| sub_host.source_text_offset),
            "script blocks must be in file order"
        );
        let directives = DisableDirectivesBuilder::new()
            .with_respect_eslint_disable_directives(first.respect_eslint_disable_directives)
            .build_for_sections(
                source_text,
                sub_hosts
                    .iter()
                    .map(|sub_host| (sub_host.semantic.comments(), sub_host.source_text_offset)),
            );
        Some(FileDisableDirectives { directives, source_text })
    }

    /// Set the config-derived environment additions for the shared React
    /// Compiler run. Must happen before the first React Compiler family rule
    /// runs on this file.
    pub fn with_react_compiler_env_options(
        mut self,
        env_options: Arc<ReactCompilerEnvOptions>,
    ) -> Self {
        self.react_compiler_env_options = Some(env_options);
        self
    }

    /// Config-derived environment additions for the shared React Compiler run.
    pub(crate) fn react_compiler_env_options(&self) -> &ReactCompilerEnvOptions {
        static DEFAULT: LazyLock<ReactCompilerEnvOptions> =
            LazyLock::new(ReactCompilerEnvOptions::default);
        self.react_compiler_env_options.as_deref().unwrap_or(&DEFAULT)
    }

    /// The current [`ContextSubHost`]
    pub fn current_sub_host(&self) -> &ContextSubHost<'a> {
        &self.sub_hosts[self.current_sub_host_index.get()]
    }

    /// Allocator that owns the parsed AST and semantic data.
    #[inline]
    pub fn allocator(&self) -> &'a Allocator {
        self.allocator
    }

    /// Get mutable reference to the current [`ContextSubHost`]
    fn current_sub_host_mut(&mut self) -> &mut ContextSubHost<'a> {
        &mut self.sub_hosts[self.current_sub_host_index.get()]
    }

    // Whether the current sub host is the first one.
    pub fn is_first_sub_host(&self) -> bool {
        self.current_sub_host_index.get() == 0
    }

    /// Shared reference to the [`Semantic`] analysis of current script block.
    #[inline]
    pub fn semantic(&self) -> &Semantic<'a> {
        &self.current_sub_host().semantic
    }

    /// Mutable reference to the [`Semantic`] analysis of current script block.
    #[inline]
    pub fn semantic_mut(&mut self) -> &mut Semantic<'a> {
        &mut self.current_sub_host_mut().semantic
    }

    /// Shared reference to the [`ModuleRecord`] of the current script block.
    #[inline]
    pub fn module_record(&self) -> &ModuleRecord {
        &self.current_sub_host().module_record
    }

    /// Shared reference to the [`DisableDirectives`] of the current script block.
    ///
    /// Its spans are positions in the current script block. To check whether a directive turns
    /// off a rule, use [`ContextHost::is_rule_disabled`]: in Vue and Svelte files, a directive in
    /// an earlier script block can also turn off a rule.
    pub fn disable_directives(&self) -> &DisableDirectives {
        &self.current_sub_host().disable_directives
    }

    /// Whether a disable directive turns off `rule_name` at `span`, a span in the current script
    /// block. Marks the matching directives as used.
    pub fn is_rule_disabled(&self, rule_name: &str, span: Span) -> bool {
        match &self.file_disable_directives {
            Some(file) => file
                .directives
                .contains(rule_name, span.move_right(self.current_sub_host().source_text_offset)),
            None => self.disable_directives().contains(rule_name, span),
        }
    }

    /// Shared reference to the parser tokens collected for this script block.
    pub fn parser_tokens(&self) -> &[Token] {
        &self.current_sub_host().parser_tokens[..]
    }

    /// Mutable reference to the parser tokens collected for this script block.
    pub fn parser_tokens_mut(&mut self) -> &mut ArenaBox<'a, [Token]> {
        &mut self.current_sub_host_mut().parser_tokens
    }

    /// Path to the file being linted.
    ///
    /// When created from a [`LintService`](`crate::service::LintService`), this
    /// will be an absolute path.
    #[inline]
    pub fn file_path(&self) -> &Path {
        &self.file_path
    }

    /// Extension of the file currently being linted, without the leading dot.
    #[inline]
    pub fn file_extension(&self) -> Option<&OsStr> {
        self.file_extension.as_deref()
    }

    /// The source type of the file being linted, e.g. JavaScript, TypeScript,
    /// CJS, ESM, etc.
    #[inline]
    pub fn source_type(&self) -> &SourceType {
        self.semantic().source_type()
    }

    #[inline]
    pub fn plugins(&self) -> LintPlugins {
        self.config.plugins
    }

    #[inline]
    pub fn settings(&self) -> &OxlintSettings {
        &self.config.settings
    }

    #[inline]
    pub fn globals(&self) -> &OxlintGlobals {
        &self.config.globals
    }

    #[inline]
    pub fn env(&self) -> &OxlintEnv {
        &self.config.env
    }

    #[inline]
    pub fn source_text(&self) -> &'a str {
        self.current_sub_host().source_text()
    }

    /// Add a diagnostic message to the end of the list of diagnostics. Can be used
    /// by any rule to report issues.
    #[inline]
    pub(crate) fn push_diagnostic(&self, mut diagnostic: Message) {
        if self.with_ignore_fixes {
            let source_text = self.source_text();
            diagnostic.add_ignore_fix(self.current_sub_host().source_text_offset, source_text);
        }
        if self.current_sub_host().source_text_offset != 0 {
            diagnostic.move_offset(self.current_sub_host().source_text_offset);
        }
        self.diagnostics.borrow_mut().push(diagnostic);
    }

    // Append a list of diagnostics. Only used in report_unused_directives.
    fn append_diagnostics(&self, mut diagnostics: Vec<Message>) {
        if self.with_ignore_fixes {
            let source_text = self.source_text();
            for diagnostic in &mut diagnostics {
                diagnostic.add_ignore_fix(self.current_sub_host().source_text_offset, source_text);
            }
        }
        if self.current_sub_host().source_text_offset != 0 {
            let offset = self.current_sub_host().source_text_offset;
            for diagnostic in &mut diagnostics {
                diagnostic.move_offset(offset);
            }
        }
        self.diagnostics.borrow_mut().extend(diagnostics);
    }

    pub fn rewind_sub_hosts(&self) {
        self.current_sub_host_index.set(0);
        self.react_compiler_should_run.set(None);
    }

    pub fn next_sub_host(&self) -> bool {
        let next_index = self.current_sub_host_index.get() + 1;
        if next_index < self.sub_hosts.len() {
            self.current_sub_host_index.set(next_index);
            self.react_compiler_should_run.set(None);
            true
        } else {
            false
        }
    }

    /// Report unused enable/disable directives of all the script blocks, and add them as
    /// messages to the diagnostics.
    ///
    /// This changes the current script block.
    pub fn report_unused_directives(&self, severity: AllowWarnDeny) {
        if let Some(file) = &self.file_disable_directives {
            // The spans are positions in the whole file, so do not move them.
            self.diagnostics.borrow_mut().extend(create_unused_directives_messages(
                &file.directives,
                severity,
                Some((self.fix, file.source_text)),
            ));
            return;
        }

        self.rewind_sub_hosts();
        loop {
            self.append_diagnostics(create_unused_directives_messages(
                self.disable_directives(),
                severity,
                Some((self.fix, self.source_text())),
            ));

            if !self.next_sub_host() {
                break;
            }
        }
    }

    /// Take ownership of all diagnostics collected during linting.
    pub fn take_diagnostics(&self) -> Vec<Message> {
        // NOTE: diagnostics are only ever borrowed here and in push_diagnostic, append_diagnostics.
        // The latter drops the reference as soon as the function returns, so
        // this should never panic.
        let mut messages = self.diagnostics.borrow_mut();
        std::mem::take(&mut *messages)
    }

    /// Take ownership of the disable directives from the first sub host.
    /// This consumes the `ContextHost`.
    ///
    /// # Panics
    /// Panics if `sub_hosts` contains more than one sub host.
    pub fn into_disable_directives(self) -> Option<DisableDirectives> {
        assert!(
            self.sub_hosts.len() <= 1,
            "into_disable_directives expects at most one sub host, but found {}",
            self.sub_hosts.len()
        );
        self.sub_hosts.into_iter().next().map(|sub_host| sub_host.disable_directives)
    }

    #[cfg(debug_assertions)]
    pub fn get_diagnostics(&self, cb: impl FnOnce(&mut Vec<Message>)) {
        cb(self.diagnostics.borrow_mut().as_mut());
    }

    #[cfg(debug_assertions)]
    pub fn diagnostic_count(&self) -> usize {
        self.diagnostics.borrow().len()
    }

    /// Creates a new [`LintContext`] for a specific rule.
    pub fn spawn(self: Rc<Self>, rule: &RuleEnum, severity: AllowWarnDeny) -> LintContext<'a> {
        let rule_name = rule.name();
        let plugin_name = rule.plugin_name();

        LintContext {
            parent: self,
            current_rule_name: rule_name,
            current_plugin_name: plugin_name,
            current_plugin_display_name: plugin_display_name(plugin_name),
            #[cfg(debug_assertions)]
            current_rule_fix_capabilities: rule.fix(),
            severity: severity.into(),
        }
    }

    /// Run one native rule's callbacks for allocation profiling, without linter setup or teardown.
    ///
    /// Uses the same eligibility and AST type filters as the regular rule runner.
    #[cfg(feature = "track_allocations")]
    pub fn run_rule_for_allocations(self: Rc<Self>, rule: &RuleEnum, severity: AllowWarnDeny) {
        let run_info = rule.run_info();
        let ast_types = rule.types_info();
        if rule.is_tsgolint_rule()
            || (run_info == crate::RuleRunFunctionsImplemented::Run
                && ast_types.is_some_and(|types| !self.semantic().nodes().contains_any(types)))
            || !rule.should_run(&self)
        {
            return;
        }

        let ctx = self.spawn(rule, severity);
        if run_info.is_run_once_implemented() {
            rule.run_once::<false>(&ctx, None);
        }
        if run_info.is_run_implemented() {
            for node in ctx.nodes() {
                if ast_types.is_none_or(|types| types.has(node.kind().ty())) {
                    rule.run::<false>(node, &ctx, None);
                }
            }
        }
    }

    /// Creates a new [`LintContext`] for testing purposes only.
    #[cfg(test)]
    pub(crate) fn spawn_for_test(self: Rc<Self>) -> LintContext<'a> {
        LintContext {
            parent: Rc::clone(&self),
            current_rule_name: "",
            current_plugin_name: "eslint",
            current_plugin_display_name: "eslint",
            #[cfg(debug_assertions)]
            current_rule_fix_capabilities: crate::rule::RuleFixMeta::None,
            severity: oxc_diagnostics::Severity::Warning,
        }
    }

    /// Inspect the target file for clues about what frameworks are being used.
    /// Should only be called once immediately after construction.
    ///
    /// Before invocation, `self.frameworks` contains hints obtained at the
    /// project level. For example, Oxlint may (eventually) search for a
    /// `package.json`` and look for relevant dependencies. This method builds
    /// on top of those hints, providing a more granular understanding of the
    /// frameworks in use.
    #[cfg(not(test))]
    fn sniff_for_frameworks(mut self) -> Self {
        if self.plugins().has_test() {
            let vitest_like =
                is_vitestlike_file(&self.file_path) || has_vitest_imports(self.module_record());
            let jest_like =
                is_jestlike_file(&self.file_path) || has_jest_imports(self.module_record());

            self.frameworks.set(FrameworkFlags::Vitest, vitest_like);
            self.frameworks.set(FrameworkFlags::Jest, jest_like);
        }

        self
    }

    /// Currently Oxlint isn't searching if Jest or Vitest is in `package.json`.
    /// Once the method read the `package.json` we can discard this conditional flag,
    /// and rely on the tester to create the correct `package.json` to have a reliable
    /// sniff method.
    #[cfg(test)]
    fn sniff_for_frameworks(mut self) -> Self {
        if self.plugins().has_test() {
            self.frameworks.set(FrameworkFlags::Vitest, self.plugins().has_vitest());

            self.frameworks.set(FrameworkFlags::Jest, self.plugins().has_jest());
        }

        self
    }

    /// Returns the framework hints for the target file.
    #[inline]
    pub fn frameworks(&self) -> FrameworkFlags {
        self.frameworks
    }

    pub fn frameworks_options(&self) -> FrameworkOptions {
        self.current_sub_host().framework_options
    }

    pub fn other_file_hosts(&self) -> Vec<&ContextSubHost<'a>> {
        self.sub_hosts
            .iter()
            .enumerate()
            .filter(|&(index, _)| index != self.current_sub_host_index.get())
            .map(|(_, sub_host)| sub_host)
            .collect()
    }
}

impl<'a> From<ContextHost<'a>> for Vec<Message> {
    fn from(ctx_host: ContextHost<'a>) -> Self {
        ctx_host.diagnostics.into_inner()
    }
}
