use rustc_hash::FxHashSet;

use oxc_allocator::{Allocator, ArenaBox, ArenaVec, BitSet};
use oxc_ast::ast::{Comment, Program, VariableDeclaration};
use oxc_data_structures::stack::NonEmptyStack;
use oxc_semantic::Scoping;
use oxc_span::{SourceType, Span};
use oxc_str::{Ident, IdentHashSet};
use oxc_syntax::{node::NodeId, scope::ScopeId, symbol::SymbolId};

use crate::{CompressOptions, peephole::PlacementBindings, symbol_state::SymbolState};

/// Compression pipeline selected for this run.
#[derive(Clone, Copy)]
pub enum CompressionMode {
    /// Remove dead code and apply size-reducing transformations.
    Full,
    /// Remove dead and unused code without otherwise shrinking the output.
    /// This still runs the constant folds needed to expose removable branches,
    /// but skips transforms whose only purpose is smaller syntax. Rolldown uses
    /// this pipeline for tree-shaking with or without output minification.
    TreeShakeOnly,
}

/// Immutable configuration shared by all compression passes in one run.
struct CompressionConfig {
    source_type: SourceType,
    options: CompressOptions,
    mode: CompressionMode,
    /// Start offsets of calls marked `@__NOINLINE__`, shared across passes.
    no_inline: FxHashSet<u32>,
}

/// Changes accumulated between two pass-completion boundaries. Live from
/// `MinifierState::new` so the pre-loop `Normalize` pass records drops through
/// the same typed helpers as the peephole loop; consumed and reset or resized
/// by [`crate::compression_pass`] after Normalize and every peephole pass.
pub struct PassChanges<'a> {
    /// Whether the completed pass changed facts or AST shape in a way that
    /// requires another peephole traversal. This signal does not itself force
    /// liveness analysis; changes to graph inputs gate that work independently.
    revisit_requested: bool,

    /// Number of AST changes recorded so far in the run, so a declaration can
    /// tell whether it changed since it was last seen. Wraps.
    pub(crate) ast_changes: u32,

    /// A statement-list rewrite happened after its children had been traversed.
    /// Tree-shake-only mode must run one ordinary follow-up pass for it because
    /// the rewrite can enable a parent-sensitive optimization.
    pub(crate) late_statement_rewrite: bool,

    /// The first few call sites that recorded an AST change this pass, for
    /// the debug check that a skipped pass would have changed nothing.
    #[cfg(debug_assertions)]
    pub(crate) change_sites: ChangeSites,

    /// `ReferenceId`s whose AST node has been removed and not re-installed
    /// in any later mutation this pass.
    ///
    /// `TraverseCtx::create_reference` grows this bitset so the drop collector
    /// can also mark references created and discarded in the same pass.
    pub(crate) removed_references: BitSet<'a>,

    /// At least one direct `eval(...)` call was dropped this pass. Gates
    /// the small `LiveDirectEvalCollector` walk at flush time.
    pub(crate) direct_eval_dropped: bool,

    /// Declarations `(symbol, binding span)` of redeclared symbols found in dropped
    /// subtrees, to remove from `Scoping::symbol_redeclarations` at flush time.
    pub(crate) removed_declarations: FxHashSet<(SymbolId, Span)>,

    /// Declarations `(symbol, binding span)` of redeclared symbols that `KeepVar`
    /// re-emitted. These may be in `removed_declarations` and still be live.
    pub(crate) reemitted_declarations: FxHashSet<(SymbolId, Span)>,

    /// Symbols that lost their last counted live reference while a statement
    /// list was being minimized (see `record_dirty_symbols`). A list retries its
    /// declarations of the symbols recorded during its own minimization.
    pub(crate) dirty_symbols: ArenaVec<'a, SymbolId>,

    /// Set while `minimize_statements` runs. Symbols freed at any other time
    /// are seen by their statement list's own minimization, which runs later,
    /// so recording them would only cost time.
    pub(crate) record_dirty_symbols: bool,
}

impl<'a> PassChanges<'a> {
    pub fn new(references_len: usize, allocator: &'a Allocator) -> Self {
        Self {
            revisit_requested: false,
            ast_changes: 0,
            late_statement_rewrite: false,
            #[cfg(debug_assertions)]
            change_sites: ChangeSites::default(),
            removed_references: BitSet::new_in(references_len, allocator),
            direct_eval_dropped: false,
            removed_declarations: FxHashSet::default(),
            reemitted_declarations: FxHashSet::default(),
            dirty_symbols: ArenaVec::new_in(&allocator),
            record_dirty_symbols: false,
        }
    }

    /// Record `symbol_id`, whose last counted live reference was just dropped,
    /// if a statement list is being minimized.
    #[inline]
    pub(crate) fn symbol_became_unused(&mut self, symbol_id: SymbolId) {
        if self.record_dirty_symbols {
            self.dirty_symbols.push(symbol_id);
        }
    }
}

/// State associated with one function body, class static block, or the program root.
pub struct BodyFrame<'a> {
    /// Semantic scope containing the body's top-level statements.
    pub scope_id: ScopeId,

    /// Whether a preceding statement could observe a later hoisted variable
    /// before its initializer runs. The program root also starts unsafe when a
    /// module loader could expose its bindings through a cycle.
    pub hoisted_var_inlining_unsafe: bool,

    /// Source offset after the first unconditional top-level `super()` call,
    /// used to distinguish initialized and uninitialized derived-constructor
    /// `this` accesses.
    pub this_initialized_at: Option<u32>,

    pub annex_b_functions: IdentHashSet<'a>,
    pub iife_vars: Option<ArenaBox<'a, VariableDeclaration<'a>>>,
}

impl BodyFrame<'_> {
    pub fn new(scope_id: ScopeId) -> Self {
        Self {
            scope_id,
            hoisted_var_inlining_unsafe: false,
            this_initialized_at: None,
            annex_b_functions: IdentHashSet::default(),
            iife_vars: None,
        }
    }
}

pub struct MinifierState<'a> {
    /// Source semantics, compression options, and pipeline selection fixed for
    /// the lifetime of this run.
    config: CompressionConfig,

    comment_moves: Option<Vec<(NodeId, NodeId)>>,

    /// Dense per-pass values, persistent metadata, and optional
    /// reachability data indexed by semantic symbols.
    pub(crate) symbols: SymbolState<'a>,

    /// Private-name usage scoped by nested classes. This tracks `#name`
    /// strings, not semantic `SymbolId`s, so it deliberately stays outside
    /// `SymbolState`.
    pub private_member_usage: PrivateMemberUsageStack<'a>,

    /// One frame per enclosing function body or class static block (program root at the bottom).
    pub body_frames: NonEmptyStack<BodyFrame<'a>>,

    /// Statement-list rewrites can revisit a statement after later declarators have been
    /// traversed. Symbol values cannot establish initialization order during those rewrites.
    pub reprocessing_statements: bool,

    /// Per-pass change accumulator populated by typed mutation helpers and
    /// consumed by `compression_pass` after Normalize and every peephole pass.
    pub(crate) pass_changes: PassChanges<'a>,

    /// Reused statement indices for retrying declarations dirtied while the
    /// current statement list was minimized.
    pub(crate) dirty_statement_scratch: ArenaVec<'a, usize>,

    pub(crate) placement_function_scopes: ArenaVec<'a, ScopeId>,
    pub(crate) placement_bindings: Option<PlacementBindings<'a>>,

    /// Scratch set of live references for the semantic oracle (see
    /// `crate::semantic_oracle`), grown alongside `PassChanges::removed_references`.
    #[cfg(debug_assertions)]
    pub(crate) oracle_live_references: BitSet<'a>,

    /// The current pass and the helper calls that last touched each
    /// reference, for the semantic oracle's error messages.
    #[cfg(debug_assertions)]
    pub(crate) oracle_journal: crate::oracle_journal::OracleJournal,
}

impl<'a> MinifierState<'a> {
    pub(crate) fn new(
        program: &Program<'a>,
        options: CompressOptions,
        mode: CompressionMode,
        scoping: &Scoping,
        allocator: &'a Allocator,
    ) -> Self {
        let source_type = program.source_type;
        let no_inline = program
            .comments
            .iter()
            .filter(|comment| comment.is_no_inline_annotation())
            .map(|comment| comment.attached_to)
            .collect();
        let tree_shake_only = matches!(mode, CompressionMode::TreeShakeOnly);
        let symbols = SymbolState::new(source_type, &options, tree_shake_only, scoping, allocator);
        Self {
            config: CompressionConfig { source_type, options, mode, no_inline },
            comment_moves: (!program.comments.is_empty()).then(Vec::new),
            symbols,
            private_member_usage: PrivateMemberUsageStack::new(),
            body_frames: NonEmptyStack::new(BodyFrame::new(scoping.root_scope_id())),
            reprocessing_statements: false,
            pass_changes: PassChanges::new(scoping.references_len(), allocator),
            dirty_statement_scratch: ArenaVec::new_in(&allocator),
            placement_function_scopes: ArenaVec::new_in(&allocator),
            placement_bindings: None,
            #[cfg(debug_assertions)]
            oracle_live_references: BitSet::new_in(scoping.references_len(), allocator),
            #[cfg(debug_assertions)]
            oracle_journal: crate::oracle_journal::OracleJournal::new(scoping.references_len()),
        }
    }

    /// Whether `Normalize`'s member-write scan should seed persistent metadata,
    /// i.e. whether any consumer is live in this configuration. In full
    /// minify the default-mode write-only property drop reads
    /// hazardous-member state and the shared drop predicate reads possible
    /// prototype mutation. In tree-shake-only mode the default path is disabled
    /// and only the `property_write_side_effects: false` opt-in drop reads the
    /// prototype state, so with the knob left on nothing reads the effects and
    /// seeding is skipped.
    pub(crate) fn should_track_member_write_effects(&self) -> bool {
        !self.is_tree_shake_only() || !self.options().treeshake.property_write_side_effects
    }

    pub(crate) fn is_no_inline(&self, span: Span) -> bool {
        self.config.no_inline.contains(&span.start)
    }

    pub(crate) fn options(&self) -> &CompressOptions {
        &self.config.options
    }

    pub(crate) fn move_comments(&mut self, from: NodeId, to: NodeId) {
        if let Some(moves) = &mut self.comment_moves
            && from != NodeId::DUMMY
            && to != NodeId::DUMMY
            && from != to
        {
            moves.push((from, to));
        }
    }

    pub(crate) fn apply_comment_moves(&mut self, comments: &[Comment]) {
        let Some(moves) = &mut self.comment_moves else { return };
        if moves.is_empty() {
            return;
        }
        moves.sort_unstable_by_key(|&(from, _)| from);
        debug_assert!(moves.windows(2).all(|pair| pair[0].0 != pair[1].0));
        for comment in comments {
            if comment.is_annotation() {
                continue;
            }
            let Some(mut owner) = comment.node_id.get() else { continue };
            while let Ok(index) = moves.binary_search_by_key(&owner, |&(from, _)| from) {
                owner = moves[index].1;
                comment.node_id.set(Some(owner));
            }
        }
    }

    pub(crate) fn source_type(&self) -> SourceType {
        self.config.source_type
    }

    pub(crate) fn is_tree_shake_only(&self) -> bool {
        matches!(self.config.mode, CompressionMode::TreeShakeOnly)
    }

    /// Request another peephole traversal after the current pass completes.
    ///
    /// This is deliberately separate from [`Self::record_ast_change`] for
    /// future fact-only callers such as #24060. Such a caller may enable more
    /// transforms without changing the AST, resolved references, or direct-eval
    /// scope flags.
    pub(crate) fn request_revisit(&mut self) {
        self.pass_changes.revisit_requested = true;
    }

    /// Record an AST change and schedule the traversal needed to consume it.
    /// Typed mutation helpers use this as their AST-change entry point.
    #[cfg_attr(debug_assertions, track_caller)]
    pub(crate) fn record_ast_change(&mut self) {
        if self.is_tree_shake_only() {
            self.pass_changes.ast_changes = self.pass_changes.ast_changes.wrapping_add(1);
            #[cfg(debug_assertions)]
            self.pass_changes.change_sites.record(std::panic::Location::caller());
        }
        self.request_revisit();
    }

    /// Request a follow-up pass for a statement-list rewrite that can change a
    /// parent-sensitive decision without changing a tracked symbol fact.
    pub(crate) fn request_late_statement_rewrite(&mut self) {
        self.pass_changes.late_statement_rewrite = true;
    }

    /// Return whether the completed pass requested another traversal, then
    /// reset the signal for the next pass.
    pub(crate) fn take_revisit_requested(&mut self) -> bool {
        std::mem::take(&mut self.pass_changes.revisit_requested)
    }

    #[cfg(debug_assertions)]
    pub(crate) fn take_change_sites(&mut self) -> ChangeSites {
        std::mem::take(&mut self.pass_changes.change_sites)
    }

    /// Whether another pass can decide anything differently: a fact some
    /// decision read this pass has changed since, a late statement-list rewrite
    /// needs the normal traversal, or the flush will change declarations or
    /// direct-`eval` scope flags, which are not tracked per read. See
    /// [Demand-driven passes](../docs/CORRECTNESS.md#demand-driven-passes).
    pub(crate) fn revisit_is_demanded(&self) -> bool {
        self.pass_changes.late_statement_rewrite
            || !self.pass_changes.removed_declarations.is_empty()
            || self.pass_changes.direct_eval_dropped
            || self.symbols.read_fact_changed()
    }

    /// Whether every per-pass change has been consumed.
    pub(crate) fn pass_changes_are_clean(&self) -> bool {
        !self.pass_changes.revisit_requested
            && self.pass_changes.removed_references.is_empty()
            && !self.pass_changes.direct_eval_dropped
            && self.pass_changes.removed_declarations.is_empty()
            && self.pass_changes.reemitted_declarations.is_empty()
    }
}

/// Private member names used in each currently enclosing class.
pub struct PrivateMemberUsageStack<'a> {
    stack: NonEmptyStack<IdentHashSet<'a>>,
}

impl<'a> PrivateMemberUsageStack<'a> {
    pub fn new() -> Self {
        Self { stack: NonEmptyStack::new(IdentHashSet::default()) }
    }

    /// Whether all class scopes have been exited.
    pub fn is_at_root(&self) -> bool {
        self.stack.is_exhausted()
    }

    pub fn enter_class(&mut self) {
        self.stack.push(IdentHashSet::default());
    }

    /// Exit a class and propagate uses of names declared by an outer class.
    pub fn exit_class(&mut self, declared_private_members: impl Iterator<Item = Ident<'a>>) {
        let mut used_private_members = self.stack.pop();
        declared_private_members.for_each(|name| {
            used_private_members.remove(&name);
        });
        self.stack.last_mut().extend(used_private_members);
    }

    pub fn record_use(&mut self, name: Ident<'a>) {
        self.stack.last_mut().insert(name);
    }

    pub fn is_used(&self, name: &Ident<'a>) -> bool {
        self.stack.last().contains(name)
    }
}

/// The first few distinct call sites that recorded an AST change. A fixed
/// array, so debug builds allocate no more than release builds.
#[cfg(debug_assertions)]
#[derive(Debug, Default)]
pub struct ChangeSites([Option<&'static std::panic::Location<'static>>; 8]);

#[cfg(debug_assertions)]
impl ChangeSites {
    fn record(&mut self, site: &'static std::panic::Location<'static>) {
        for slot in &mut self.0 {
            match slot {
                Some(recorded) if *recorded == site => return,
                Some(_) => {}
                None => {
                    *slot = Some(site);
                    return;
                }
            }
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &'static std::panic::Location<'static>> {
        self.0.iter().flatten().copied()
    }
}
