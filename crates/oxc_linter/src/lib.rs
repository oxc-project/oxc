#![expect(clippy::self_named_module_files)]
// for rules.rs
// RuleEnum contains rule configs with interior mutability (e.g. Regex),
// but Hash/Eq/Ord are based only on the rule id, so it's safe as a map key.
#![expect(clippy::mutable_key_type)]
// Rule::from_configuration returns Result but documenting errors is not useful here.
#![expect(clippy::missing_errors_doc)]
#![expect(
    clippy::try_from_instead_of_from_str,
    reason = "Replacing TryFrom<&str> would break existing callers of the linter API"
)]

use std::{path::Path, rc::Rc};

use oxc_allocator::{Allocator, AllocatorPool};
use oxc_ast::ast_kind::AST_TYPE_MAX;
use oxc_data_structures::box_macros::boxed_array;
use oxc_semantic::{AstNode, AstNodes, AstTypesBitset, NodeId, Semantic};

// JS plugins are only supported on 64-bit little-endian platforms
#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
use std::{
    iter,
    ptr::{self, NonNull},
    string::ToString,
    time::Duration,
};

#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
use oxc_allocator::{
    ArenaVec, CloneIn, TakeIn,
    fixed_size::{ACTIVE_SIZE, RawTransferMetadata},
};
#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
use oxc_ast::ast::{Comment, CommentContent, CommentKind, Program};
#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
use oxc_ast_visit::utf8_to_utf16::Utf8ToUtf16;
#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
use oxc_diagnostics::OxcDiagnostic;
#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
use oxc_estree_tokens::update_tokens_as_js;
#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
use oxc_parser::{Source, Token};
#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
use oxc_span::{SourceType, Span};

#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
use crate::external_linter::GlobalsAndEnvs;

mod ast_util;
mod config;
mod context;
mod disable_directives;
mod external_linter;
mod external_plugin_store;
mod fixer;
mod frameworks;
mod globals;
mod module_graph_scc;
mod module_graph_visitor;
mod module_record;
mod options;
mod rule;
mod service;
mod suppression;
pub(crate) mod timing;
mod tsgolint;
mod utils;

pub mod loader;
pub mod rules;
pub mod table;

mod generated {
    mod rule_runner_impls;
    pub mod rules_enum;
}

#[cfg(test)]
mod tester;

mod lint_runner;

pub use crate::config::{normalize_rule_name, plugins::normalize_plugin_name};
pub use crate::disable_directives::{
    DirectivePrefix, DisableDirectives, DisableRuleComment, RuleCommentRule, RuleCommentType,
    create_unused_directives_messages,
};
pub use crate::{
    config::{
        Config, ConfigBuilderError, ConfigStore, ConfigStoreBuilder, ESLintRule, LintIgnoreMatcher,
        LintPlugins, OxlintOptions, Oxlintrc, ResolvedLinterState, RuleConfig,
    },
    context::{ContextSubHost, ContextSubHostOptions, LintContext},
    external_linter::{
        ExternalLinter, ExternalLinterCreateWorkspaceCb, ExternalLinterDestroyWorkspaceCb,
        ExternalLinterLintFileCb, ExternalLinterLoadPluginCb, ExternalLinterSetupRuleConfigsCb,
        JsFix, LintFileFailure, LintFileOutput, LintFileResult, LintFileTiming, LintFileTimings,
        LoadPluginResult, convert_and_merge_js_fixes,
    },
    external_plugin_store::{ExternalOptionsId, ExternalPluginStore, ExternalRuleId},
    fixer::{Fix, FixKind, Fixer, Message, PossibleFixes, oxc_code_short_canonical_name},
    frameworks::FrameworkFlags,
    lint_runner::{DirectivesStore, LintRunner, LintRunnerBuilder},
    loader::LINTABLE_EXTENSIONS,
    module_record::ModuleRecord,
    options::LintOptions,
    options::{AllowWarnDeny, InvalidFilterKind, LintFilter, LintFilterKind},
    rule::{
        RuleCategory, RuleFixMeta, RuleFlags, RuleMeta, RuleRunFunctionsImplemented, RuleRunner,
    },
    service::{LintService, LintServiceOptions, OsFileSystem, RuntimeFileSystem},
    suppression::{OxlintSuppressionFileAction, SuppressionManager},
    timing::{RuleTimingRecord, RuleTimingSource, RuleTimingStore},
    tsgolint::{TsGoLintRun, TsGoLintState},
    utils::read_to_string,
};
use crate::{
    config::{LintConfig, OxlintEnv, OxlintGlobals, OxlintSettings},
    context::ContextHost,
    fixer::CompositeFix,
    loader::LINT_PARTIAL_LOADER_EXTENSIONS,
    rules::RuleEnum,
    timing::{RuleTimingRecorder, RuleTimingStat},
};

#[cfg(target_pointer_width = "64")]
#[test]
fn size_asserts() {
    // `RuleEnum` runs in a really tight loop, make sure it is small for CPU cache.
    // A reduction from 168 bytes to 16 results 15% performance improvement.
    // See codspeed in https://github.com/oxc-project/oxc/pull/1783
    assert_eq!(size_of::<RuleEnum>(), 16);
}

#[inline]
fn get_timing_stat<const TIMINGS: bool>(
    timing_stats: &mut Option<Vec<RuleTimingStat>>,
    rule_index: usize,
) -> Option<&mut RuleTimingStat> {
    if TIMINGS {
        Some(&mut timing_stats.as_mut().expect("missing rule timing stats")[rule_index])
    } else {
        None
    }
}

#[cfg(debug_assertions)]
fn cmp_diagnostics_for_runtime_optimization_assertion(
    left: &Message,
    right: &Message,
) -> std::cmp::Ordering {
    left.error
        .labels
        .iter()
        .map(|label| (label.offset(), label.len(), label.primary(), label.label()))
        .cmp(
            right
                .error
                .labels
                .iter()
                .map(|label| (label.offset(), label.len(), label.primary(), label.label())),
        )
        .then_with(|| left.error.message.cmp(&right.error.message))
        .then_with(|| left.error.help.cmp(&right.error.help))
        .then_with(|| left.error.note.cmp(&right.error.note))
        .then_with(|| left.error.severity.cmp(&right.error.severity))
        .then_with(|| left.error.code.cmp(&right.error.code))
        .then_with(|| left.error.url.cmp(&right.error.url))
        .then_with(|| left.span.cmp(&right.span))
        .then_with(|| left.fixes.cmp_fix_sequence(&right.fixes))
}

const NODE_TILE_SIZE: usize = 4096;
/// Minimum active rules before switching from node-major to L2-tiled rule-major dispatch.
const RULE_MAJOR_MIN_RULES: usize = 128;

/// Per-thread scratch buffers for dispatching rules to AST nodes by node type.
///
/// Reused across files, so the single traversal in [`execute_rules`] — which visits each node once
/// and dispatches it only to the rules registered for its type — incurs no per-file allocation.
/// (Per-file allocation is what previously made bucketing worthwhile only for very large files.)
struct RuleBuckets {
    /// `by_type[ast_type]` = indices, into the per-file `rules` slice, of rules that run on that AST
    /// node type. A boxed fixed-size array so indexing by an `AstType` elides bounds checks.
    by_type: Box<[Vec<usize>; AST_TYPE_MAX as usize + 1]>,
    /// Indices of rules that run on every node (rules without `types_info`).
    any_type: Vec<usize>,
    /// Scratch buffers for L2-tiled rule-major dispatch when `rules.len() >= RULE_MAJOR_MIN_RULES`.
    nodes_by_type: Box<[Vec<NodeId>; AST_TYPE_MAX as usize + 1]>,
    populated_nodes: AstTypesBitset,
    multi_type_rules: Vec<usize>,
    cursors: Vec<(NodeId, usize, usize)>,
}

impl RuleBuckets {
    fn clear(&mut self) {
        for bucket in &mut *self.by_type {
            bucket.clear();
        }
        self.any_type.clear();
        self.multi_type_rules.clear();
    }

    fn dispatch_multi_type<'a, const TIMINGS: bool>(
        &mut self,
        ast_types: &AstTypesBitset,
        nodes: &AstNodes<'a>,
        rule: &RuleEnum,
        ctx: &LintContext<'a>,
        mut stat: Option<&mut RuleTimingStat>,
    ) {
        self.cursors.clear();
        for ty in ast_types {
            let ty_idx = ty as usize;
            if let Some(&head) = self.nodes_by_type[ty_idx].first() {
                self.cursors.push((head, ty_idx, 0));
            }
        }
        while self.cursors.len() > 1 {
            let mut best = 0;
            for pos in 1..self.cursors.len() {
                if self.cursors[pos].0 < self.cursors[best].0 {
                    best = pos;
                }
            }
            let (best_id, ty_idx, idx) = self.cursors[best];
            let bucket = &self.nodes_by_type[ty_idx];
            if idx + 1 < bucket.len() {
                self.cursors[best] = (bucket[idx + 1], ty_idx, idx + 1);
            } else {
                self.cursors.swap_remove(best);
            }
            rule.run::<TIMINGS>(nodes.get_node(best_id), ctx, stat.as_deref_mut());
        }
        if let Some(&(_, ty_idx, idx)) = self.cursors.first() {
            for &id in &self.nodes_by_type[ty_idx][idx..] {
                rule.run::<TIMINGS>(nodes.get_node(id), ctx, stat.as_deref_mut());
            }
        }
    }

    fn run_tiled<'a, const TIMINGS: bool>(
        &mut self,
        wanted: &AstTypesBitset,
        rules: &[(&RuleEnum, LintContext<'a>)],
        nodes: &AstNodes<'a>,
        timing_stats: &mut Option<Vec<RuleTimingStat>>,
    ) {
        let mut node_iter = nodes.iter();
        loop {
            for ty in &self.populated_nodes {
                self.nodes_by_type[ty as usize].clear();
            }
            self.populated_nodes = AstTypesBitset::new();

            let mut tile_count = 0usize;
            for node in node_iter.by_ref().take(NODE_TILE_SIZE) {
                tile_count += 1;
                let ty = node.kind().ty();
                if wanted.has(ty) {
                    self.populated_nodes.set(ty);
                    self.nodes_by_type[ty as usize].push(node.id());
                }
            }
            if tile_count == 0 {
                break;
            }
            for ty in &self.populated_nodes {
                let node_ids = &self.nodes_by_type[ty as usize];
                for &rule_index in &self.by_type[ty as usize] {
                    let (rule, ctx) = &rules[rule_index];
                    let mut stat = get_timing_stat::<TIMINGS>(timing_stats, rule_index);
                    for &id in node_ids {
                        rule.run::<TIMINGS>(nodes.get_node(id), ctx, stat.as_deref_mut());
                    }
                }
            }
            for i in 0..self.multi_type_rules.len() {
                let rule_index = self.multi_type_rules[i];
                let (rule, ctx) = &rules[rule_index];
                if let Some(ast_types) = rule.types_info()
                    && self.populated_nodes.intersects(ast_types)
                {
                    let stat = get_timing_stat::<TIMINGS>(timing_stats, rule_index);
                    self.dispatch_multi_type::<TIMINGS>(ast_types, nodes, rule, ctx, stat);
                }
            }
        }
    }
}

thread_local! {
    static RULE_BUCKETS: std::cell::RefCell<RuleBuckets> = std::cell::RefCell::new(RuleBuckets {
        by_type: boxed_array![Vec::new(); AST_TYPE_MAX as usize + 1],
        any_type: Vec::new(),
        nodes_by_type: boxed_array![Vec::new(); AST_TYPE_MAX as usize + 1],
        populated_nodes: AstTypesBitset::new(),
        multi_type_rules: Vec::new(),
        cursors: Vec::new(),
    });
}

fn execute_rules<'a, const TIMINGS: bool>(
    rules: &[(&RuleEnum, LintContext<'a>)],
    semantic: &Semantic<'a>,
    with_runtime_optimization: bool,
    mut timing_recorder: Option<&mut RuleTimingRecorder>,
) {
    let mut timing_stats = TIMINGS.then(|| vec![RuleTimingStat::default(); rules.len()]);

    if with_runtime_optimization {
        // Bucket rules by the AST node types they care about into a reused per-thread buffer, then
        // make a single pass over the AST, dispatching each node only to the rules registered for
        // its type. This replaces "every rule tests every node" (which dominated dispatch cost in
        // profiles), and because the buffer is reused there is no per-file allocation — so this is
        // a win for files of all sizes, not just large ones.
        //
        // When many rules are enabled (`rules.len() >= RULE_MAJOR_MIN_RULES`), switching rules on
        // every AST node thrashes `RuleEnum::run_dispatch` branch prediction and icache; instead,
        // group L2-sized node tiles by type and dispatch rule-major in ascending `NodeId` order.
        RULE_BUCKETS.with_borrow_mut(|buckets| {
            buckets.clear();

            let nodes = semantic.nodes();
            let use_rule_major = rules.len() >= RULE_MAJOR_MIN_RULES && nodes.len() >= 128;
            let mut wanted = AstTypesBitset::new();
            let mut has_typed_rules = false;

            for (rule_index, (rule, ctx)) in rules.iter().enumerate() {
                let run_info = rule.run_info();
                if let Some(ast_types) = rule.types_info()
                    && run_info.is_run_implemented()
                {
                    if use_rule_major {
                        if nodes.contains_any(ast_types) {
                            has_typed_rules = true;
                            let mut iter = ast_types.iter();
                            if let Some(first) = iter.next() {
                                if iter.next().is_none() {
                                    wanted.set(first);
                                    buckets.by_type[first as usize].push(rule_index);
                                } else {
                                    for ty in ast_types {
                                        wanted.set(ty);
                                    }
                                    buckets.multi_type_rules.push(rule_index);
                                }
                            }
                        }
                    } else {
                        for ty in ast_types {
                            buckets.by_type[ty as usize].push(rule_index);
                        }
                    }
                } else if run_info.is_run_implemented() {
                    buckets.any_type.push(rule_index);
                }

                if run_info.is_run_once_implemented() {
                    let timing_stat = get_timing_stat::<TIMINGS>(&mut timing_stats, rule_index);
                    rule.run_once::<TIMINGS>(ctx, timing_stat);
                }
            }

            if use_rule_major {
                if has_typed_rules {
                    buckets.run_tiled::<TIMINGS>(&wanted, rules, nodes, &mut timing_stats);
                }
                for &rule_index in &buckets.any_type {
                    let (rule, ctx) = &rules[rule_index];
                    let mut stat = get_timing_stat::<TIMINGS>(&mut timing_stats, rule_index);
                    for node in nodes {
                        rule.run::<TIMINGS>(node, ctx, stat.as_deref_mut());
                    }
                }
                return;
            }

            for node in semantic.nodes() {
                for &rule_index in &buckets.by_type[node.kind().ty() as usize] {
                    let (rule, ctx) = &rules[rule_index];
                    let timing_stat = get_timing_stat::<TIMINGS>(&mut timing_stats, rule_index);
                    rule.run::<TIMINGS>(node, ctx, timing_stat);
                }
                for &rule_index in &buckets.any_type {
                    let (rule, ctx) = &rules[rule_index];
                    let timing_stat = get_timing_stat::<TIMINGS>(&mut timing_stats, rule_index);
                    rule.run::<TIMINGS>(node, ctx, timing_stat);
                }
            }
        });
    } else {
        // Unoptimized reference path: every rule runs on every node, with no type filtering. Used
        // only in debug builds, to assert the optimized path produces identical diagnostics.
        for (rule_index, (rule, ctx)) in rules.iter().enumerate() {
            let timing_stat = get_timing_stat::<TIMINGS>(&mut timing_stats, rule_index);
            rule.run_once::<TIMINGS>(ctx, timing_stat);

            for node in semantic.nodes() {
                let timing_stat = get_timing_stat::<TIMINGS>(&mut timing_stats, rule_index);
                rule.run::<TIMINGS>(node, ctx, timing_stat);
            }
        }
    }

    if TIMINGS {
        let timing_recorder = timing_recorder.as_mut().expect("missing rule timing recorder");
        for ((rule, _), stat) in rules.iter().zip(timing_stats.expect("missing rule timing stats"))
        {
            timing_recorder.record_native(rule.plugin_name(), rule.name(), stat);
        }
    }
}

/// Base URL for the documentation, used to generate rule documentation URLs when a diagnostic is reported.
const WEBSITE_BASE_RULES_URL: &str = "https://oxc.rs/docs/guide/usage/linter/rules";

#[derive(Debug)]
#[expect(clippy::struct_field_names)]
pub struct Linter {
    options: LintOptions,
    config: ConfigStore,
    external_linter: Option<ExternalLinter>,
    workspace_uri: Option<Box<str>>,
}

impl Linter {
    pub fn new(
        options: LintOptions,
        config: ConfigStore,
        external_linter: Option<ExternalLinter>,
    ) -> Self {
        Self { options, config, external_linter, workspace_uri: None }
    }

    #[must_use]
    pub fn with_workspace_uri(mut self, workspace_uri: Option<&str>) -> Self {
        self.workspace_uri = workspace_uri.map(Box::from);
        self
    }

    /// Set the kind of auto fixes to apply.
    #[must_use]
    pub fn with_fix(mut self, kind: FixKind) -> Self {
        self.options.fix = kind;
        self
    }

    #[must_use]
    pub fn with_report_unused_directives(mut self, report_config: Option<AllowWarnDeny>) -> Self {
        self.options.report_unused_directive = report_config;
        self
    }

    pub(crate) fn options(&self) -> &LintOptions {
        &self.options
    }

    pub(crate) fn respect_eslint_disable_directives(&self) -> bool {
        self.config.respect_eslint_disable_directives()
    }

    /// Returns the number of rules that will are being used, unless there
    /// nested configurations in use, in which case it returns `None` since the
    /// number of rules depends on which file is being linted.
    pub fn number_of_rules(&self, type_aware: bool) -> Option<usize> {
        self.config.number_of_rules(type_aware)
    }

    /// Return `true` if `Linter` has an external linter (JS plugins).
    pub fn has_external_linter(&self) -> bool {
        self.external_linter.is_some()
    }

    /// # Panics
    /// Panics if running in debug mode and the number of diagnostics does not match when running with/without optimizations
    pub fn run<'a>(
        &self,
        path: &Path,
        context_sub_hosts: Vec<ContextSubHost<'a>>,
        allocator: &'a Allocator,
    ) -> Vec<Message> {
        self.run_with_disable_directives::<false>(path, context_sub_hosts, allocator, None, None).0
    }

    /// Same as `run` but also returns the disable directives for the file
    ///
    /// # Parameters
    /// - `js_allocator_pool`: Optional pool of fixed-size allocators for copying AST before JS transfer.
    ///   When `Some`, the AST will be copied into a fixed-size allocator before passing to JS plugins,
    ///   allowing the main allocator to be a standard (non-fixed-size) allocator.
    ///
    /// # Panics
    /// Panics in debug mode if running with and without optimizations produces different diagnostic counts.
    pub fn run_with_disable_directives<'a, const TIMINGS: bool>(
        &self,
        path: &Path,
        context_sub_hosts: Vec<ContextSubHost<'a>>,
        allocator: &'a Allocator,
        js_allocator_pool: Option<&AllocatorPool>,
        rule_timing_store: Option<&RuleTimingStore>,
    ) -> (Vec<Message>, Option<DisableDirectives>) {
        let ResolvedLinterState { rules, config, external_rules, react_compiler_env_options } =
            self.config.resolve(path);
        let mut timing_recorder = TIMINGS.then(|| RuleTimingRecorder::with_capacity(rules.len()));

        let mut host = ContextHost::new(path, context_sub_hosts, allocator, self.options, config)
            .with_react_compiler_env_options(react_compiler_env_options);
        if self.options.fix.is_some() && !self.options.with_ignore_fixes {
            host.automatic_fix_rules = Some(std::sync::Arc::clone(&rules));
        }
        let mut ctx_host = Rc::new(host);

        #[cfg(debug_assertions)]
        let mut current_diagnostic_index = 0;

        let is_partial_loader_file = ctx_host
            .file_extension()
            .is_some_and(|ext| LINT_PARTIAL_LOADER_EXTENSIONS.iter().any(|e| e == &ext));

        // Linting is done in 3 passes over the sub hosts.
        //
        // 1. Native rules
        // 2. JS plugin rules
        // 3. Unused directives
        //
        // Each pass must be complete before the next can start:
        //
        // `run_external_rules` (JS plugins) destroys the AST of the sub host it runs on - it clears the AST references
        // from that sub host's `Semantic`, and converts that AST's spans to UTF-16 in place.
        // Some native rules read the ASTs of *other* sub hosts via `ContextHost::other_file_hosts`
        // (e.g. `vue/valid-define-emits` checks the `<script>` block for `export default { emits }`
        // while linting the `<script setup>` block), so no AST can be destroyed or mutated until pass 1 is complete.
        //
        // A directive counts as used if it suppressed a diagnostic from either a native rule or a JS plugin rule,
        // so this has to come after both passes above.

        // Pass 1: Run native rules on every sub host in turn
        loop {
            let semantic = ctx_host.semantic();
            let rules = rules
                .iter()
                .filter(|(rule, _)| {
                    if rule.is_tsgolint_rule() {
                        return false;
                    }

                    // If only the `run` function is implemented, we can skip running the file entirely if the current
                    // file does not contain any of the relevant AST node types.
                    if rule.run_info() == RuleRunFunctionsImplemented::Run
                        && let Some(ast_types) = rule.types_info()
                        && !semantic.nodes().contains_any(ast_types)
                    {
                        return false;
                    }

                    rule.should_run(&ctx_host)
                })
                .map(|(rule, config)| (rule, Rc::clone(&ctx_host).spawn(rule, config.severity)))
                .collect::<Vec<_>>();

            execute_rules::<TIMINGS>(&rules, semantic, true, timing_recorder.as_mut());

            #[cfg(debug_assertions)]
            {
                let diagnostics_after_optimized = ctx_host.diagnostic_count();
                execute_rules::<false>(&rules, semantic, false, None);
                let diagnostics_after_unoptimized = ctx_host.diagnostic_count();
                ctx_host.get_diagnostics(|diagnostics| {
                    let optimized_diagnostics = &diagnostics[current_diagnostic_index..diagnostics_after_optimized];
                    let unoptimized_diagnostics = &diagnostics[diagnostics_after_optimized..diagnostics_after_unoptimized];

                    // Check that we have the same number of diagnostics
                    assert_eq!(
                        optimized_diagnostics.len(),
                        unoptimized_diagnostics.len(),
                        "Running with and without optimizations produced different diagnostic counts: {} vs {}.\nThis can be caused by a mismatch between the rule definition and generated RuleRunner impl. Try `cargo run -p oxc_linter_codegen` to regenerate.",
                        optimized_diagnostics.len(),
                        unoptimized_diagnostics.len()
                    );

                    let mut sorted_optimized = optimized_diagnostics.iter().collect::<Vec<_>>();
                    let mut sorted_unoptimized = unoptimized_diagnostics.iter().collect::<Vec<_>>();

                    sorted_optimized
                        .sort_unstable_by(|left, right| {
                            cmp_diagnostics_for_runtime_optimization_assertion(left, right)
                        });
                    sorted_unoptimized
                        .sort_unstable_by(|left, right| {
                            cmp_diagnostics_for_runtime_optimization_assertion(left, right)
                        });

                    for (opt_diag, unopt_diag) in
                        sorted_optimized.iter().zip(sorted_unoptimized.iter())
                    {
                        assert_eq!(
                            *opt_diag,
                            *unopt_diag,
                            "Diagnostic differs between optimized and unoptimized runs for {}",
                            path.strip_prefix(std::env::current_dir().unwrap_or_default())
                                .unwrap_or(path)
                                .display(),
                        );
                    }

                    diagnostics.truncate(current_diagnostic_index + optimized_diagnostics.len());
                });
            }

            // If no next `<script>` block found, the complete file is finished linting
            if !ctx_host.next_sub_host() {
                break;
            }

            #[cfg(debug_assertions)]
            {
                current_diagnostic_index = ctx_host.diagnostic_count();
            }
        }

        // Pass 2: Run JS plugin rules on every sub host in turn
        ctx_host.rewind_sub_hosts();
        loop {
            self.run_external_rules(
                &external_rules,
                path,
                &mut ctx_host,
                allocator,
                js_allocator_pool,
                rule_timing_store,
            );

            if !ctx_host.next_sub_host() {
                break;
            }
        }

        // Pass 3: Report unused enable/disable directives for every sub host.
        // Reporting unused directives is handled differently with type-aware linting,
        // so this only applies to partial loader files (Vue/Astro/Svelte).
        if let Some(severity) = self.options.report_unused_directive
            && severity.is_warn_deny()
            && is_partial_loader_file
        {
            ctx_host.rewind_sub_hosts();
            loop {
                ctx_host.report_unused_directives(severity);

                if !ctx_host.next_sub_host() {
                    break;
                }
            }
        }

        let diagnostics = ctx_host.take_diagnostics();
        let disable_directives = if is_partial_loader_file {
            None
        } else {
            Rc::try_unwrap(ctx_host).unwrap().into_disable_directives()
        };

        let result = (diagnostics, disable_directives);
        if TIMINGS {
            let timing_recorder = timing_recorder.expect("missing rule timing recorder");
            rule_timing_store.expect("missing rule timing store").merge(
                timing_recorder.into_timings().into_iter().map(|(key, stat)| RuleTimingRecord {
                    source: key.source,
                    plugin_name: key.plugin_name.into_owned(),
                    rule_name: key.rule_name.into_owned(),
                    duration: stat.duration,
                    calls: stat.calls,
                }),
            );
        }
        result
    }

    #[cfg(all(target_pointer_width = "64", target_endian = "little"))]
    fn run_external_rules<'a>(
        &self,
        external_rules: &[(ExternalRuleId, ExternalOptionsId, AllowWarnDeny)],
        path: &Path,
        ctx_host: &mut Rc<ContextHost<'a>>,
        allocator: &'a Allocator,
        js_allocator_pool: Option<&AllocatorPool>,
        rule_timing_store: Option<&RuleTimingStore>,
    ) {
        if external_rules.is_empty() {
            return;
        }

        let ctx_host = Rc::get_mut(ctx_host).unwrap();

        if self.options.with_ignore_fixes {
            // JS diagnostics arrive after the AST and comment references have been cleared.
            ctx_host.current_sub_host().prepare_disable_fixes();
        }

        // We need a `&mut Program` here, but `Semantic` only contains a `&Program`, along with `&` references
        // to all other nodes in the AST.
        //
        // Use a very dodgy hack to achieve this.
        //
        // 1. Get an immutable reference to `&Program` from the `AstNodes` contained in `Semantic`.
        // 2. Call `Semantic::clear_ast_references` to discard all references it holds to AST nodes and comments.
        // 3. Make a bitwise copy of the `Program`.
        // 4. Allocate it back into arena, yielding a `&mut Program`.
        //
        // Within this function, this is sound.
        // The dangerous part is copying the `ArenaVec`s (`program.body` etc), but `ArenaVec` only contains a pointer
        // which has no ownership semantics, and they cannot contain `Drop` types. So as long as we don't hold
        // references to any of the *contents* of the original `ArenaVec`, and don't use it after its been copied,
        // we can't violate aliasing rules.
        //
        // Here we create the `&Program` in a block from which it doesn't escape, ensuring the reference doesn't live
        // while the copy lives, and we empty all AST node/comment references from `Semantic`, ensuring there's no way
        // to access references to AST nodes after this point, which could alias the `&mut Program` we've created.
        //
        // What we CAN'T protect against is if some other references to AST nodes have been already stashed somewhere,
        // and that would be UB. At present, we don't do that, but there is nothing statically preventing that,
        // so it'd be easy for someone add code which inadvertently causes UB, without any idea they were doing that.
        //
        // TODO: We need to fix this. We should avoid the need for a mutable AST here by converting AST node spans
        // to UTF-16 during deserialization on JS side - but that is not easy to achieve without a heavy perf penalty.
        // This current hack *is* unsound, but is unlikely to bite in practice, so we can live with it for now.
        let program = {
            let semantic = ctx_host.semantic_mut();
            let program = semantic.nodes().program();
            semantic.clear_ast_references();
            // SAFETY: Only somewhat safe! See above.
            let program = unsafe { NonNull::from(program).read() };
            allocator.alloc(program)
        };

        // If `js_allocator_pool` is provided, use clone-into-fixed-allocator approach
        if let Some(js_allocator_pool) = js_allocator_pool {
            self.clone_into_fixed_size_allocator_and_run_external_rules(
                external_rules,
                path,
                ctx_host,
                program,
                js_allocator_pool,
                rule_timing_store,
            );
            return;
        }

        // `allocator` is a fixed-size allocator, so no need to clone AST into a new one
        let tokens = ctx_host.parser_tokens_mut().take_in(&allocator).into_arena_slice_mut();

        // If file has a hashbang, add it to comments.
        // It will be converted to a `Shebang` comment on JS side.
        if let Some(hashbang) = &program.hashbang {
            program
                .comments
                .insert(0, Comment::new(hashbang.span.start, hashbang.span.end, CommentKind::Line));
        }

        self.convert_and_call_external_linter(
            external_rules,
            path,
            ctx_host,
            program,
            tokens,
            allocator,
            rule_timing_store,
        );
    }

    #[cfg(not(all(target_pointer_width = "64", target_endian = "little")))]
    fn run_external_rules<'a>(
        &self,
        _external_rules: &[(ExternalRuleId, ExternalOptionsId, AllowWarnDeny)],
        _path: &Path,
        _ctx_host: &mut Rc<ContextHost<'a>>,
        _allocator: &'a Allocator,
        _js_allocator_pool: Option<&AllocatorPool>,
        _rule_timing_store: Option<&RuleTimingStore>,
    ) {
        // External rules (JS plugins) are not supported on non-64-bit or big-endian platforms
    }

    /// Clone AST into a fixed-size allocator and run external rules.
    ///
    /// This copies the AST and source text from the standard allocator into a fixed-size
    /// allocator before passing to JS plugins. This allows using standard allocators for
    /// parsing/linting while still supporting JS plugin raw transfer.
    #[cfg(all(target_pointer_width = "64", target_endian = "little"))]
    fn clone_into_fixed_size_allocator_and_run_external_rules(
        &self,
        external_rules: &[(ExternalRuleId, ExternalOptionsId, AllowWarnDeny)],
        path: &Path,
        ctx_host: &ContextHost<'_>,
        original_program: &mut Program<'_>,
        js_allocator_pool: &AllocatorPool,
        rule_timing_store: Option<&RuleTimingStore>,
    ) {
        let js_allocator_guard = js_allocator_pool.get();
        let js_allocator = &*js_allocator_guard;

        // Get the original source text from the `Program`, and replace it with an empty string.
        // This avoids cloning the original source text, which can be large.
        let original_source_text = original_program.source_text;
        original_program.source_text = "";

        // Copy source text to the fixed-size allocator.
        // We have to allocate source text first, because the JS deserializer expects source text
        // to be later in the buffer than all other strings in the AST, and the allocator bumps downwards.
        //
        // Copy it via `Source`, which writes `Source::PADDING` zero bytes after it.
        // `deserializeStr` in JS-side deserializer relies on this.
        // `into_str` cannot fail, because the `Source` was created from a `&str`.
        let new_source_text =
            Source::from_str(original_source_text, SourceType::default(), js_allocator)
                .into_str()
                .unwrap();

        // If file has a hashbang, add it to comments.
        // It will be converted to a `Shebang` comment on JS side.
        // Move the original comments out to avoid cloning them again below.
        let comments = if let Some(hashbang) = &original_program.hashbang {
            let mut comments_with_hashbang =
                ArenaVec::with_capacity_in(original_program.comments.len() + 1, &js_allocator);
            comments_with_hashbang.push(Comment::new(
                hashbang.span.start,
                hashbang.span.end,
                CommentKind::Line,
            ));
            comments_with_hashbang.extend(original_program.comments.drain(..));

            Some(comments_with_hashbang)
        } else {
            None
        };

        // Clone `Program` into fixed-size allocator.
        // We need to allocate the `Program` struct ITSELF in the allocator, not just its contents.
        // `clone_in` returns a value on the stack, but we need it in the allocator for raw transfer.
        let program = {
            let mut program = original_program.clone_in(js_allocator);
            program.source_text = new_source_text;
            js_allocator.alloc(program)
        };

        // If added hashbang comment, set comments to the new `Vec<Comment>` including hashbang comment
        if let Some(comments) = comments {
            program.comments = comments;
        }

        // Clone tokens into fixed-size allocator
        let tokens = js_allocator.alloc_slice_copy(ctx_host.parser_tokens());

        self.convert_and_call_external_linter(
            external_rules,
            path,
            ctx_host,
            program,
            tokens,
            js_allocator,
            rule_timing_store,
        );

        // The `AllocatorGuard` (`js_allocator_guard`) is dropped here, returning the allocator to the pool.
        // This ensures that we never have too many allocators in play at once, avoiding OOM.
    }

    /// Convert spans to UTF-16, write metadata, call external linter, and process diagnostics.
    ///
    /// This is the common code path shared by both `run_external_rules` and
    /// `clone_into_fixed_size_allocator_and_run_external_rules`.
    #[cfg(all(target_pointer_width = "64", target_endian = "little"))]
    fn convert_and_call_external_linter(
        &self,
        external_rules: &[(ExternalRuleId, ExternalOptionsId, AllowWarnDeny)],
        path: &Path,
        ctx_host: &ContextHost<'_>,
        program: &mut Program<'_>,
        tokens: &mut [Token],
        allocator: &Allocator,
        rule_timing_store: Option<&RuleTimingStore>,
    ) {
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

        // If partial source (Vue/Astro/Svelte), trim the leading newline after `<script>`
        let is_partial = !has_bom && ctx_host.current_sub_host().source_text_offset() > 0;
        let trim_leading = match source_text.as_bytes() {
            [b'\r', b'\n', ..] if is_partial => 2u32,
            [b'\n', ..] if is_partial => 1,
            _ => 0,
        };
        if trim_leading > 0 {
            source_text = &source_text[trim_leading as usize..];
            program.source_text = source_text;
        }

        #[expect(clippy::cast_possible_truncation)]
        let source_text_utf8_end =
            source_text.len() as u32 + if has_bom { BOM_LEN as u32 } else { trim_leading };

        // Create span converter.
        // If source starts with BOM, create converter which ignores the BOM.
        let span_converter = if has_bom {
            #[expect(clippy::cast_possible_truncation)]
            Utf8ToUtf16::new_with_offset(source_text, BOM_LEN as u32)
        } else if trim_leading > 0 {
            Utf8ToUtf16::new_with_offset(source_text, trim_leading)
        } else {
            Utf8ToUtf16::new(source_text)
        };

        let (first_non_ascii_offset, last_non_ascii_char_end_offset) =
            span_converter.non_ascii_offsets();

        // Convert the end of the (trimmed) source text to the UTF-16 offsets used by JS plugins.
        let mut source_text_utf16_len = source_text_utf8_end;
        if let Some(mut converter) = span_converter.converter() {
            converter.convert_offset(&mut source_text_utf16_len);
        }

        // Convert token spans to UTF-16 and update token kinds
        #[expect(clippy::if_not_else, clippy::cast_possible_truncation)]
        let (tokens_offset, tokens_len) = if !tokens.is_empty() {
            update_tokens_as_js(tokens, program, &span_converter);
            (tokens.as_ptr() as u32, tokens.len() as u32)
        } else {
            (0, 0)
        };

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

        // Get offset of `Program` within buffer (bottom 32 bits of pointer)
        let program_offset = ptr::from_ref(program) as u32;

        // Write offset of `Program` in metadata at end of buffer
        let is_ts = program.source_type.is_typescript();
        let is_jsx = program.source_type.is_jsx();
        let metadata = RawTransferMetadata {
            data_offset: program_offset,
            tokens_offset,
            tokens_len,
            first_non_ascii_offset,
            last_non_ascii_char_end_offset,
            is_ts,
            is_jsx,
            has_bom,
        };
        // `RawTransferMetadata` is at offset `ACTIVE_SIZE` in the block, immediately before the `ChunkFooter`.
        // SAFETY: `Allocator` was created by `FixedSizeAllocator`, so it's a fixed-size allocator,
        // and its block has a `RawTransferMetadata`-sized region at offset `ACTIVE_SIZE`.
        // The position is aligned for `RawTransferMetadata`.
        unsafe {
            let metadata_ptr =
                allocator.fixed_size_block_ptr().add(ACTIVE_SIZE).cast::<RawTransferMetadata>();
            debug_assert!(
                metadata_ptr.addr().get().is_multiple_of(align_of::<RawTransferMetadata>())
            );
            metadata_ptr.write(metadata);
        }

        let path_string = path.to_string_lossy();
        let path_string = path_string.as_ref();

        let settings_json = match &ctx_host.settings().json {
            Some(json) => serde_json::to_string(&json).unwrap_or_else(|e| {
                let message = format!("Error serializing settings.\nFile path: {path_string}\n{e}");
                ctx_host.push_diagnostic(Message::new(
                    OxcDiagnostic::error(message),
                    PossibleFixes::None,
                ));
                "{}".to_string()
            }),
            None => "{}".to_string(),
        };

        let globals_and_envs = GlobalsAndEnvs::new(ctx_host);
        let globals_json = serde_json::to_string(&globals_and_envs).unwrap_or_else(|e| {
            let message = format!("Error serializing globals.\nFile path: {path_string}\n{e}");
            ctx_host
                .push_diagnostic(Message::new(OxcDiagnostic::error(message), PossibleFixes::None));
            "{}".to_string()
        });

        // `external_linter` always exists when `external_rules` is not empty
        let external_linter = self.external_linter.as_ref().unwrap();

        // Pass AST and rule IDs + options IDs to JS
        let result = (external_linter.lint_file)(
            path_string.to_owned(),
            external_rules.iter().map(|(rule_id, _, _)| rule_id.raw()).collect(),
            external_rules.iter().map(|(_, options_id, _)| options_id.raw()).collect(),
            settings_json,
            globals_json,
            rule_timing_store.is_some(),
            self.workspace_uri.as_ref().map(ToString::to_string),
            allocator,
        );
        match result {
            Ok(LintFileOutput { diagnostics, timings }) => {
                self.record_external_timings(rule_timing_store, external_rules, timings);

                for diagnostic in diagnostics {
                    // Convert UTF-16 offsets back to UTF-8.
                    // External plugins may report locations outside the source text, or which end
                    // before they start. Clamp them to the end of the source, and represent
                    // reversed locations as empty spans at their stated start.
                    //
                    // Also make sure offsets do not fall in middle of a multi-byte UTF-8 character.
                    // That's possible if UTF-16 offset points to middle of a surrogate pair.
                    let start = diagnostic.start.min(source_text_utf16_len);
                    let end = diagnostic.end.min(source_text_utf16_len).max(start);
                    let mut span = Span::new(start, end);
                    span_converter.convert_span_back(&mut span);

                    let (external_rule_id, _options_id, severity) =
                        external_rules[diagnostic.rule_index as usize];
                    let (plugin_name, rule_name) =
                        self.config.resolve_plugin_rule_names(external_rule_id);

                    if ctx_host
                        .disable_directives()
                        .contains(&format!("{plugin_name}/{rule_name}"), span)
                    {
                        continue;
                    }

                    // Convert a `Vec<JsFix>` to a `Fix`, including converting spans back to UTF-8
                    let create_fix = |fixes, fix_kind| match convert_and_merge_js_fixes(
                        fixes,
                        original_source_text,
                        &span_converter,
                        has_bom,
                    ) {
                        Ok(fix) => Some(fix.with_kind(fix_kind)),
                        Err(err) => {
                            let fixes_type = if fix_kind.contains(FixKind::Suggestion) {
                                "suggestions"
                            } else {
                                "fixes"
                            };
                            let message = format!(
                                "Plugin `{plugin_name}/{rule_name}` returned invalid {fixes_type}.\nFile path: {path_string}\n{err}"
                            );
                            ctx_host.push_diagnostic(Message::new(
                                OxcDiagnostic::error(message),
                                PossibleFixes::None,
                            ));
                            None
                        }
                    };

                    // Convert fix
                    let fix = diagnostic.fixes.and_then(|fixes| create_fix(fixes, FixKind::Fix));

                    // Convert suggestions (only if fix kind allows suggestions), and combine with fix
                    let possible_fixes = if let Some(suggestions) = diagnostic.suggestions
                        && ctx_host.fix.can_apply(FixKind::Suggestion)
                    {
                        debug_assert!(
                            !suggestions.is_empty(),
                            "`diagnostic.suggestions` should be `None` if there are no suggestions"
                        );

                        let suggestions = suggestions.into_iter().filter_map(|suggestion| {
                            create_fix(suggestion.fixes, FixKind::Suggestion)
                                .map(|fix| fix.with_message(suggestion.message))
                        });

                        PossibleFixes::from_iter(iter::chain(fix, suggestions))
                    } else {
                        PossibleFixes::from(fix)
                    };

                    ctx_host.push_diagnostic(Message::new(
                        OxcDiagnostic::error(diagnostic.message)
                            .with_label(span)
                            .with_error_code(plugin_name.to_string(), rule_name.to_string())
                            .with_severity(severity.into()),
                        possible_fixes,
                    ));
                }
            }
            Err(LintFileFailure { message: error, timings }) => {
                self.record_external_timings(rule_timing_store, external_rules, timings);

                // All JS plugin diagnostics for this file are lost, including those from rules which
                // did not throw, so we can't tell which directives would have suppressed one.
                ctx_host.disable_directives().mark_all_disable_directives_used();

                let message =
                    format!("Error running JS plugin.\nFile path: {path_string}\n{error}");
                ctx_host.push_diagnostic(Message::new(
                    OxcDiagnostic::error(message),
                    PossibleFixes::None,
                ));
            }
        }
    }

    #[cfg(all(target_pointer_width = "64", target_endian = "little"))]
    fn record_external_timings(
        &self,
        rule_timing_store: Option<&RuleTimingStore>,
        external_rules: &[(ExternalRuleId, ExternalOptionsId, AllowWarnDeny)],
        timings: Option<LintFileTimings>,
    ) {
        let Some(rule_timing_store) = rule_timing_store else { return };

        let Some(timings) = timings else { return };

        if let Some(duration) = Self::duration_from_millis(timings.runtime_ms) {
            rule_timing_store.record_js_plugin_runtime(duration);
        }
        rule_timing_store.merge(
            timings
                .rules
                .into_iter()
                .filter_map(|timing| self.external_rule_timing_record(external_rules, timing)),
        );
    }

    #[cfg(all(target_pointer_width = "64", target_endian = "little"))]
    fn external_rule_timing_record(
        &self,
        external_rules: &[(ExternalRuleId, ExternalOptionsId, AllowWarnDeny)],
        timing: LintFileTiming,
    ) -> Option<RuleTimingRecord> {
        let (external_rule_id, _, _) =
            external_rules.get(usize::try_from(timing.rule_index).ok()?)?;
        let duration = Self::duration_from_millis(timing.duration_ms)?;
        let (plugin_name, rule_name) = self.config.resolve_plugin_rule_names(*external_rule_id);

        Some(RuleTimingRecord {
            source: RuleTimingSource::JsPlugin,
            plugin_name: plugin_name.to_string(),
            rule_name: rule_name.to_string(),
            duration,
            calls: timing.calls,
        })
    }

    #[cfg(all(target_pointer_width = "64", target_endian = "little"))]
    fn duration_from_millis(duration_ms: f64) -> Option<Duration> {
        Duration::try_from_secs_f64(duration_ms / 1000.0).ok()
    }
}

#[cfg(test)]
#[test]
fn tiled_rule_major_dispatch_parity_and_timings() {
    use oxc_parser::Source;
    use oxc_semantic::SemanticBuilder;
    use rustc_hash::FxHashMap;
    use std::sync::Arc;

    let mut store = ExternalPluginStore::default();
    let cfg = ConfigStoreBuilder::all().build(&mut store).unwrap();
    let linter = Linter::new(
        LintOptions::default(),
        ConfigStore::new(cfg, FxHashMap::default(), store),
        None,
    );
    let path = Path::new("tiled.tsx");
    let st = oxc_span::SourceType::tsx();
    let mut big = String::from("\u{FEFF}");
    for i in 0..450 {
        use std::fmt::Write;
        let _ = writeln!(
            big,
            "export function f{i}(x: number) {{ if (x == {i}) return f{i}(x + 1); return x; }}"
        );
    }
    let timings = RuleTimingStore::new();
    for src in [big.as_str(), "", "const α = 1;\r\n"] {
        let allocator = Allocator::default();
        let ret = Source::from_str(src, st, &allocator).parse();
        let sem = SemanticBuilder::new_linter().build(&ret.program).semantic;
        if !src.is_empty() && src.len() > 1000 {
            assert!(sem.nodes().len() > NODE_TILE_SIZE);
        }
        let mr = Arc::new(ModuleRecord::new(path, &ret.module_record, &sem));
        let host = ContextSubHost::new(sem, mr, 0, ContextSubHostOptions::default());
        let _ = linter.run_with_disable_directives::<true>(
            path,
            vec![host],
            &allocator,
            None,
            Some(&timings),
        );
    }
    assert!(timings.collect().iter().any(|r| r.calls > 0));
}
