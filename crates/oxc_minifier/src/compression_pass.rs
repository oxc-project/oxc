//! Completion of Normalize and peephole compression passes.
//!
//! AST mutations accumulate removed semantic references, dropped direct
//! `eval` calls and dropped declarations of redeclared symbols on
//! [`crate::state::PassChanges`]. Both Normalize and each peephole pass cross
//! the same completion boundary: prune those references and declarations,
//! refresh direct-eval scope flags, then derive function reachability from the
//! settled semantic state.

use oxc_ast_visit::{Visit, VisitJs, walk_js::walk_call_expression};
use rustc_hash::FxHashSet;

use oxc_ast::ast::*;
use oxc_semantic::{Scoping, SymbolId};
use oxc_span::Span;
use oxc_syntax::scope::ScopeId;

use crate::{
    ReusableTraverseCtx, TraverseCtx,
    minifier_traverse::traverse_mut_with_ctx,
    peephole::PeepholeOptimizations,
    state::{DcePassChangesLike, MinifierState, Mode, PassChanges},
    symbol_liveness,
    traverse_context::{RedeclaredBindings, as_direct_eval_call},
};

/// The fixed-point decision produced by one completed peephole pass.
#[must_use]
pub struct PassOutcome {
    pub(crate) needs_another_pass: bool,
    /// The pass recorded an AST change, which is all that the full-mode rule
    /// asks for another pass.
    #[cfg(debug_assertions)]
    pub(crate) changed_ast: bool,
    #[cfg(debug_assertions)]
    pub(crate) found_newly_dead: bool,
    /// The first few call sites that recorded the pass's AST changes.
    #[cfg(debug_assertions)]
    pub(crate) change_sites: crate::state::ChangeSites,
}

/// Whether `span` identifies exactly one recorded declaration of `symbol_id`.
///
/// Bindings with synthesized spans (e.g. `SPAN` from a transform) can share one,
/// and then a span cannot tell which of them a dropped binding was. Such
/// declarations are never pruned: a stale redeclaration only keeps optimizations
/// conservative, while pruning the wrong one would drop a live declaration.
pub fn has_unique_span(scoping: &Scoping, symbol_id: SymbolId, span: Span) -> bool {
    let mut matching = scoping
        .symbol_redeclarations(symbol_id)
        .iter()
        .filter(|redeclaration| redeclaration.span == span);
    matching.next().is_some() && matching.next().is_none()
}

/// Remove [`PassChanges::removed_declarations`] from
/// `Scoping::symbol_redeclarations`, so e.g. `catch (a) { var a }` can drop `a`
/// once the `var` is gone (#27548). A declaration is identified by its symbol
/// and binding span; keys whose span is shared are skipped (see
/// [`has_unique_span`]).
///
/// Unlike a `ReferenceId`, a dropped binding can reappear: `KeepVar` re-emits
/// dropped `var`s with their symbol and span, and records them in
/// [`PassChanges::reemitted_declarations`]. Only when a removed declaration was
/// re-emitted is the program walked to keep those still present. Skipping the
/// walk otherwise relies on `KeepVar` being the only site that re-emits a
/// dropped binding, which the debug-only semantic oracle checks: no pruned
/// declaration may still be in the program.
///
/// On return, `removed_declarations` holds exactly the pruned declarations;
/// [`flush_pass_changes`] clears it after the oracle has run.
///
/// Removals are applied in hash-set order. The order does not matter unless
/// every declaration of a symbol is removed: `remove_symbol_declaration` stops
/// tracking a symbol once one declaration is left, so the last one is never
/// removed and the symbol's span and flags describe whichever removed
/// declaration that was. Nothing declares such a symbol anymore, so this is
/// harmless.
fn prune_removed_declarations<'a, M: Mode>(
    program: &Program<'a>,
    ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
) {
    let PassChanges { removed_declarations: removed, reemitted_declarations: reemitted, .. } =
        &mut ctx.state.pass_changes;
    let scoping = ctx.scoping.scoping();
    removed.retain(|&(symbol_id, span)| has_unique_span(scoping, symbol_id, span));
    // `is_disjoint` iterates the smaller set.
    if !removed.is_disjoint(reemitted) {
        RedeclaredBindings::new(scoping, |symbol_id, span| {
            removed.remove(&(symbol_id, span));
        })
        .visit_program(program);
    }
    ctx.remove_dropped_declarations();
}

/// Consume the [`crate::state::PassChanges`] accumulator: batch-prune removed
/// resolved references from scoping, refresh direct-eval flags if an
/// `eval(...)` call was dropped, remove dropped redeclarations, and
/// re-initialize the accumulator.
///
/// Pass completion calls this after Normalize (so the fixed-point loop starts
/// against already-pruned scoping and Normalize's drops cost no extra
/// peephole pass) and after every peephole pass — quiet ones included, where
/// every step below is a cheap no-op.
fn flush_pass_changes<'a, M: Mode>(
    program: &Program<'a>,
    ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
) -> bool {
    let had_removed_references = !ctx.state.pass_changes.removed_references.is_empty();
    let liveness_inputs_changed = ctx.state.pass_changes.direct_eval_dropped
        || (had_removed_references && symbol_liveness::dead_references_affect_analysis(ctx));

    // (1) Resolved references — direct consumption, no walk.
    //     Change data is built by `replace_*` / `drop_*` helpers as subtrees
    //     are removed and is consumed here in one batch.
    if had_removed_references {
        ctx.prune_removed_references();
    }

    // (2) Direct-eval — gated full walk only when an eval was dropped.
    if ctx.state.pass_changes.direct_eval_dropped {
        let scoping = ctx.scoping();
        let mut live = LiveDirectEvalCollector::new(scoping);
        live.visit_program(program);
        let scopes = live.scopes;
        ctx.refresh_direct_eval_flags(&scopes);
    }

    // (3) Declarations — drop the redeclarations of removed declarations.
    if !ctx.state.pass_changes.removed_declarations.is_empty() {
        prune_removed_declarations(program, ctx);
    }

    // Debug-only: check the settled scoping against the live program, while
    // `pass_changes` still holds this pass's removed references and pruned
    // declarations.
    #[cfg(debug_assertions)]
    crate::semantic_oracle::assert_semantic_consistent(program, ctx);

    // (4) Reset the accumulator for the next pass.
    if had_removed_references {
        ctx.state.pass_changes.removed_references.clear();
    }
    ctx.state.pass_changes.direct_eval_dropped = false;
    ctx.state.pass_changes.dce.reset();
    ctx.state.pass_changes.removed_declarations.clear();
    ctx.state.pass_changes.reemitted_declarations.clear();
    ctx.state.pass_changes.dirty_symbols.clear();
    liveness_inputs_changed
}

/// Complete semantic bookkeeping by flushing accumulated changes into
/// scoping, then deriving function reachability from those settled references.
/// Keeping the pair together makes the ordering structural.
fn finish_pass<'a, M: Mode>(
    program: &Program<'a>,
    ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    force_liveness_analysis: bool,
) -> bool {
    let liveness_inputs_changed = flush_pass_changes(program, ctx);
    symbol_liveness::analyze(program, ctx, force_liveness_analysis || liveness_inputs_changed)
}

/// Finish Normalize's semantic journal before the unconditional first
/// peephole pass. Normalize's shape changes do not drive fixed-point
/// convergence, so consume the revisit request and ignore newly dead functions:
/// pass one runs regardless and consumes both forms of progress.
pub fn finish_normalize_pass<'a, M: Mode>(
    program: &Program<'a>,
    ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
) {
    let _ = ctx.state.take_revisit_requested();
    #[cfg(debug_assertions)]
    let _ = ctx.state.take_change_sites();
    finish_pass(program, ctx, /* force_liveness_analysis */ true);
    debug_assert_pass_changes_clean(ctx);
}

/// Run and finish one ordinary peephole pass as a single transaction.
///
/// The returned outcome combines AST/fact progress with newly published dead
/// functions. A revisit request alone does not force liveness recomputation;
/// reference removal and dropped direct eval continue to gate that analysis.
///
/// In full mode any recorded AST change asks for another pass. Tree-shake-only
/// mode asks only when a fact that a decision read this pass changed after
/// the read, or when an explicit shape/invalidation signal says the next
/// traversal can decide differently (see
/// [`crate::state::MinifierState::revisit_is_demanded`] and
/// [Demand-driven passes](../docs/CORRECTNESS.md#demand-driven-passes)).
/// Full mode keeps the broader rule because its size rewrites fold a parent
/// with an already-exited child (`a++, a === 6` → `++a === 6`), which no fact
/// read records.
pub fn run_peephole_pass<'a, M: Mode>(
    program: &mut Program<'a>,
    ctx: &mut ReusableTraverseCtx<'a, MinifierState<'a, M>>,
) -> PassOutcome {
    debug_assert_pass_changes_clean(ctx.get_mut());
    #[cfg(debug_assertions)]
    ctx.state_mut().oracle_journal.next_peephole_pass();
    ctx.state_mut().symbols.reset_values();
    traverse_mut_with_ctx(&mut PeepholeOptimizations::default(), program, ctx);

    let ctx = ctx.get_mut();
    // Debug-only guard for every binding's reference counts, before the flush
    // (the semantic oracle checks them again after it). With
    // `debug_assert_no_over_prune`, which checks that no reference whose read
    // was forgotten is still in the program, it keeps single-use checks from
    // seeing fewer reads than the program has.
    #[cfg(debug_assertions)]
    for symbol_id in ctx.scoping().symbol_ids() {
        ctx.debug_assert_reference_counts_current(symbol_id);
    }
    let revisit_requested = ctx.state.take_revisit_requested();
    #[cfg(debug_assertions)]
    let change_sites = ctx.state.take_change_sites();
    let revisit = if ctx.is_tree_shake_only() {
        revisit_requested && ctx.state.revisit_is_demanded()
    } else {
        revisit_requested
    };
    let newly_dead = finish_pass(program, ctx, /* force_liveness_analysis */ false);
    debug_assert!(
        !newly_dead || revisit_requested,
        "ordinary liveness progress must follow a recorded pass change"
    );
    debug_assert_pass_changes_clean(ctx);

    PassOutcome {
        needs_another_pass: revisit || newly_dead,
        #[cfg(debug_assertions)]
        changed_ast: revisit_requested,
        #[cfg(debug_assertions)]
        found_newly_dead: newly_dead,
        #[cfg(debug_assertions)]
        change_sites,
    }
}

/// Debug-only check of the tree-shake-only rule: when it skips a pass that
/// the full-mode rule would run, run that pass and assert that it changes
/// nothing. `previous` is the outcome of the pass that ended the loop.
#[cfg(debug_assertions)]
pub fn debug_assert_skipped_pass_is_idle<'a, M: Mode>(
    previous: &PassOutcome,
    program: &mut Program<'a>,
    ctx: &mut ReusableTraverseCtx<'a, MinifierState<'a, M>>,
) {
    if previous.needs_another_pass || !previous.changed_ast {
        return;
    }
    let pass = ctx.get_mut().state.oracle_journal.pass().to_string();
    let outcome = run_peephole_pass(program, ctx);
    assert!(
        !outcome.changed_ast && !outcome.found_newly_dead,
        "the tree-shake-only rule ended the loop after {pass}, but the next pass still \
         changed the AST (newly dead functions: {}). No fact read before the change records it; \
         see docs/CORRECTNESS.md#demand-driven-passes. That pass's changes were recorded at:\n{}\n\
         and its predecessor's at:\n{}",
        outcome.found_newly_dead,
        format_change_sites(&outcome.change_sites),
        format_change_sites(&previous.change_sites),
    );
}

#[cfg(debug_assertions)]
fn format_change_sites(sites: &crate::state::ChangeSites) -> String {
    sites.iter().map(|site| format!("  {site}")).collect::<Vec<_>>().join("\n")
}

#[inline]
fn debug_assert_pass_changes_clean<'a, M: Mode>(ctx: &TraverseCtx<'a, MinifierState<'a, M>>) {
    debug_assert!(ctx.state.pass_changes_are_clean());
}

/// Walks the live program to find scopes containing direct `eval(...)` calls.
/// Used by [`flush_pass_changes`] only when at least one direct eval call was
/// dropped this pass (gated via
/// [`crate::state::PassChanges::direct_eval_dropped`]).
struct LiveDirectEvalCollector<'s> {
    scoping: &'s Scoping,
    scopes: FxHashSet<ScopeId>,
}

impl<'s> LiveDirectEvalCollector<'s> {
    fn new(scoping: &'s Scoping) -> Self {
        Self { scoping, scopes: FxHashSet::default() }
    }
}

impl<'a> VisitJs<'a> for LiveDirectEvalCollector<'_> {
    fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
        if let Some(ident) = as_direct_eval_call(it)
            && let Some(reference_id) = ident.reference_id.get()
        {
            let scope_id = self.scoping.get_reference(reference_id).scope_id();
            self.scopes.insert(scope_id);
        }
        // Recurse — `eval` may be nested in another call's arguments, e.g. `foo(eval('x'))`.
        walk_call_expression(self, it);
    }
}
