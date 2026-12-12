//! Debug-only consistency oracle for the incremental semantic refresh.
//!
//! The compressor keeps `Scoping` in sync with the AST incrementally: AST
//! mutations record dropped references, direct `eval` calls and declarations
//! on [`crate::state::PassChanges`], and the pass flush applies them (see
//! [`crate::compression_pass`]). [`assert_semantic_consistent`] checks the
//! result after every flush with a single walk of the live program, so the
//! whole unit-test corpus doubles as a bookkeeping check at zero release cost.
//!
//! It checks, for the live program:
//!
//! 1. **Over-prune**: no live reference is marked removed in this pass. Pruning
//!    a live reference is the unsafe direction and produces incorrect output.
//! 2. **Under-prune**: every reference still in a symbol's resolved-references
//!    list appears in the program. A violation means a site discarded a subtree
//!    without a `drop_*` / `replace_*` helper (stale references silently block
//!    optimizations), or the caller passed a `scoping` inconsistent with
//!    `program`. References minted during the run are exempt: the capacity
//!    guard (see `PassChanges::removed_references`) deliberately leaves a
//!    same-pass mint-then-drop unmarked.
//! 3. **Reference flags**: a reference in a read position has
//!    `ReferenceFlags::Read`, and a reference in a write position has
//!    `ReferenceFlags::Write`. A rewrite that moves a reference into a new
//!    position must update its flags, or later passes see the wrong usage
//!    (e.g. #21546: `x == null && (x = e)` -> `x ??= e` left `x` write-only).
//!    Extra flags are conservative and not checked, and neither are
//!    references in TypeScript type positions. The one discount flag,
//!    `ReferenceFlags::MemberWriteTarget`, is checked in the other direction:
//!    a reference carrying it must sit in the object of a member write target
//!    (`a.b = 1`, `a.b++`, `delete a.b`). The check is permissive — it accepts
//!    anything in that object except computed keys and conditional tests — so
//!    it only catches the flag left on a moved-out plain read.
//! 4. **Direct eval**: every live direct `eval(...)` call of the global `eval`
//!    has `ScopeFlags::DirectEval` on its reference's scope and every ancestor.
//!    The flush only re-derives these flags when an eval call is dropped, so
//!    this fails if a pass forms a new direct eval call. Locally bound `eval`
//!    callees are exempt (see `remove_sequence_expression`).
//! 5. **Redeclarations**: no declaration removed from
//!    `Scoping::symbol_redeclarations` this pass is still in the program, and
//!    every declaration still recorded there is (the reverse: a site dropped a
//!    declaration without a `drop_*` / `replace_*` helper, which silently blocks
//!    e.g. `catch (a) { var a }` removals). Declarations whose span is shared
//!    are skipped, as the flush cannot prune them either.
//! 6. **Reference ids**: every live `IdentifierReference` has a reference id.
//!    One without came from a plain `clone_in`, and is invisible to every
//!    reference count — the unsafe direction.
//! 7. **Symbol usage**: the usage table (`SymbolState::usage`) holds the
//!    counts of each symbol's resolved references. A violation means a site
//!    minted a reference, changed its flags or dropped it without the
//!    `TraverseCtx` helpers that update the table.
//!
//! Every failure names the pass being flushed, the span of the offending node
//! (or where a vanished reference was last seen), and the helper call that last
//! minted, re-flagged or dropped it, from [`crate::oracle_journal`].

use oxc_allocator::BitSet;
use oxc_ast::ast::*;
use oxc_ast_visit::{
    Visit,
    walk::{
        walk_assignment_expression, walk_assignment_target_property_identifier,
        walk_call_expression, walk_catch_parameter, walk_expression, walk_simple_assignment_target,
        walk_unary_expression, walk_update_expression,
    },
};
use oxc_semantic::{Scoping, SymbolId};
use oxc_span::Span;
use oxc_syntax::reference::ReferenceFlags;
use rustc_hash::FxHashSet;

use crate::{
    TraverseCtx,
    compression_pass::has_unique_span,
    oracle_journal::{At, OracleJournal},
    state::MinifierState,
    symbol_value::ReferenceCounts,
    traverse_context::{
        RedeclaredBindings, as_direct_eval_call, catch_parameter_symbol, redeclared_symbols,
    },
};

/// Assert that `ctx.scoping()` is consistent with `program` after a pass flush.
///
/// Must run after the flush has pruned references, refreshed direct-eval flags
/// and pruned declarations, but before it resets
/// [`crate::state::PassChanges`], which still holds this pass's removed
/// references and pruned declarations. See the module docs for the checks.
pub fn assert_semantic_consistent(program: &Program<'_>, ctx: &mut TraverseCtx<'_>) {
    let scoping = ctx.scoping.scoping();
    let MinifierState {
        pass_changes,
        oracle_live_references: live,
        oracle_journal: journal,
        symbols,
        ..
    } = &mut ctx.state;
    let pass = journal.pass();
    live.clear();
    let initial_references_len = live.capacity();
    let mut oracle = SemanticOracle {
        scoping,
        journal: &mut *journal,
        removed_references: &pass_changes.removed_references,
        pruned_declarations: &pass_changes.removed_declarations,
        live: &mut *live,
        target_flags: ReferenceFlags::Write,
        in_target_wrapper: false,
        catch_parameter: None,
        in_member_write_object: false,
        live_unique_declarations: 0,
    };
    oracle.visit_program(program);

    // Every recorded declaration with a unique span must still be live. Count
    // instead of collecting, so the check allocates nothing unless it fails.
    let recorded_unique_declarations = scoping
        .redeclared_symbols()
        .map(|(symbol_id, _)| {
            scoping
                .symbol_redeclarations(symbol_id)
                .iter()
                .filter(|declaration| has_unique_span(scoping, symbol_id, declaration.span))
                .count()
        })
        .sum::<usize>();
    if oracle.live_unique_declarations != recorded_unique_declarations {
        let mut live_declarations = FxHashSet::default();
        RedeclaredBindings::new(scoping, |symbol_id, span| {
            live_declarations.insert((symbol_id, span));
        })
        .visit_program(program);
        for (symbol_id, declarations) in scoping.redeclared_symbols() {
            for declaration in declarations {
                let declaration = (symbol_id, declaration.span);
                assert!(
                    !has_unique_span(scoping, symbol_id, declaration.1)
                        || live_declarations.contains(&declaration),
                    "semantic oracle ({pass}): stale redeclaration: `{}` ({symbol_id:?}) declared \
                     at {} is still in `Scoping::symbol_redeclarations` but its binding is gone \
                     from the program — a drop site bypassed the `drop_*` / `replace_*` helpers",
                    scoping.symbol_name(symbol_id),
                    At(declaration.1),
                );
            }
        }
    }

    for (index, reference_ids) in scoping.resolved_references().enumerate() {
        let symbol_id = SymbolId::from_usize(index);
        let mut counts = ReferenceCounts::default();
        for &reference_id in reference_ids {
            counts.record(scoping.get_reference(reference_id).flags());
        }
        let usage = symbols.usage(symbol_id);
        assert!(
            usage == counts,
            "semantic oracle ({pass}): the usage table is out of step with the resolved \
             references of `{}` (declared at {}): table {usage:?}, references {counts:?} — a \
             site minted, re-flagged or dropped a reference without the `TraverseCtx` helpers. \
             Its references:{}",
            scoping.symbol_name(symbol_id),
            At(scoping.symbol_span(symbol_id)),
            journal.describe_symbol_references(scoping, symbol_id),
        );
        for &reference_id in reference_ids {
            let idx = reference_id.index();
            assert!(
                idx >= initial_references_len || live.has_bit(idx),
                "semantic oracle ({pass}): under-prune: reference {idx} to `{}`{} is still in its \
                 resolved-references list but its node is gone from the program{} — a drop site \
                 bypassed the `drop_*` / `replace_*` helpers, or the caller passed a `scoping` \
                 inconsistent with `program`",
                scoping.symbol_name(symbol_id),
                journal.describe_span(reference_id),
                journal.describe_reference(reference_id),
            );
        }
    }
}

struct SemanticOracle<'s, 'b> {
    scoping: &'s Scoping,
    /// Records where each live reference is, and names the helper call that
    /// last touched a reference in failure messages.
    journal: &'s mut OracleJournal,
    removed_references: &'s BitSet<'b>,
    pruned_declarations: &'s FxHashSet<(SymbolId, Span)>,
    live: &'s mut BitSet<'b>,
    /// Flags an identifier in the current simple assignment target position
    /// must have: `Write`, or `Read | Write` for compound assignment and update.
    target_flags: ReferenceFlags,
    /// Set while walking into a TypeScript wrapper of an assignment target
    /// (`(x as T) = 1`, `x! = 1`), whose inner identifier is a write, not a read.
    in_target_wrapper: bool,
    catch_parameter: Option<SymbolId>,
    /// Set while walking the object of a member write target or `delete`
    /// argument, where `ReferenceFlags::MemberWriteTarget` is allowed.
    in_member_write_object: bool,
    /// Live declarations of redeclared symbols whose binding span is unique
    /// among the symbol's recorded declarations.
    live_unique_declarations: usize,
}

impl SemanticOracle<'_, '_> {
    fn assert_flags(&self, ident: &IdentifierReference<'_>, required: ReferenceFlags) {
        let Some(reference_id) = ident.reference_id.get() else { return };
        let flags = self.scoping.get_reference(reference_id).flags();
        // Expressions inside TypeScript types (`{ [a]: T }` in a type literal)
        // are type references, not reads.
        if flags.intersects(ReferenceFlags::Type | ReferenceFlags::ValueAsType) {
            return;
        }
        assert!(
            flags.contains(required),
            "semantic oracle ({}): stale reference flags: `{}` (reference {}) at {} is in a \
             position that needs {required:?} but has {flags:?}{} — a rewrite moved the \
             reference without updating its flags",
            self.journal.pass(),
            ident.name,
            reference_id.index(),
            At(ident.span),
            self.journal.describe_reference(reference_id),
        );
    }

    fn with_member_write_object(&mut self, value: bool, f: impl FnOnce(&mut Self)) {
        let previous = std::mem::replace(&mut self.in_member_write_object, value);
        f(self);
        self.in_member_write_object = previous;
    }

    fn with_target_flags(&mut self, flags: ReferenceFlags, f: impl FnOnce(&mut Self)) {
        let previous = std::mem::replace(&mut self.target_flags, flags);
        f(self);
        self.target_flags = previous;
    }
}

impl<'a> Visit<'a> for SemanticOracle<'_, '_> {
    fn visit_identifier_reference(&mut self, it: &IdentifierReference<'a>) {
        let Some(reference_id) = it.reference_id.get() else {
            panic!(
                "semantic oracle ({}): missing reference id: `{}` at {} has none — a site built \
                 it with a plain `clone_in`, which leaves it out of every reference count; move \
                 the node or mint a reference instead",
                self.journal.pass(),
                it.name,
                At(it.span),
            );
        };
        let idx = reference_id.index();
        let flags = self.scoping.get_reference(reference_id).flags();
        assert!(
            !flags.is_member_write_target()
                || self.in_member_write_object
                || flags.intersects(ReferenceFlags::Type | ReferenceFlags::ValueAsType),
            "semantic oracle ({}): stale member-write flag: `{}` (reference {idx}) at {} has \
             `MemberWriteTarget` but is not in the object of a member write target{} — a \
             rewrite moved it into a plain read without clearing the flag, so its reads are \
             discounted",
            self.journal.pass(),
            it.name,
            At(it.span),
            self.journal.describe_reference(reference_id),
        );
        // `contains` is false past capacity — the capacity guard
        // (see `PassChanges::removed_references`).
        assert!(
            !self.removed_references.contains(idx),
            "semantic oracle ({}): over-prune: reference {idx} (`{}`) at {} is marked removed \
             but still appears in the live program{} — the drop helper was given a subtree \
             that stays in the program, or the node was moved out of it first",
            self.journal.pass(),
            it.name,
            At(it.span),
            self.journal.describe_reference(reference_id),
        );
        self.journal.record_span(reference_id, it.span);
        if idx < self.live.capacity() {
            self.live.set_bit(idx);
        }
    }

    fn visit_expression(&mut self, it: &Expression<'a>) {
        if std::mem::take(&mut self.in_target_wrapper) {
            // The wrapped target itself is checked by `visit_simple_assignment_target`.
            // Through a nested wrapper, keep looking for the target.
            self.in_target_wrapper = matches!(
                it,
                Expression::TSAsExpression(_)
                    | Expression::TSSatisfiesExpression(_)
                    | Expression::TSNonNullExpression(_)
                    | Expression::TSTypeAssertion(_)
                    | Expression::ParenthesizedExpression(_)
            );
        } else if let Expression::Identifier(ident) = it {
            self.assert_flags(ident, ReferenceFlags::Read);
        }
        // Sub-expressions are read positions, even inside an assignment target
        // (`a[b] = c`, `[x = d] = e`).
        self.with_target_flags(ReferenceFlags::Write, |oracle| walk_expression(oracle, it));
    }

    fn visit_assignment_expression(&mut self, it: &AssignmentExpression<'a>) {
        let flags = if it.operator == AssignmentOperator::Assign {
            ReferenceFlags::Write
        } else {
            ReferenceFlags::read_write()
        };
        self.with_target_flags(flags, |oracle| walk_assignment_expression(oracle, it));
    }

    fn visit_update_expression(&mut self, it: &UpdateExpression<'a>) {
        self.with_target_flags(ReferenceFlags::read_write(), |oracle| {
            walk_update_expression(oracle, it);
        });
    }

    fn visit_simple_assignment_target(&mut self, it: &SimpleAssignmentTarget<'a>) {
        if it.is_member_expression() {
            self.with_member_write_object(true, |oracle| {
                walk_simple_assignment_target(oracle, it);
            });
            return;
        }
        match it {
            SimpleAssignmentTarget::AssignmentTargetIdentifier(ident) => {
                self.assert_flags(ident, self.target_flags);
            }
            SimpleAssignmentTarget::TSAsExpression(_)
            | SimpleAssignmentTarget::TSSatisfiesExpression(_)
            | SimpleAssignmentTarget::TSNonNullExpression(_)
            | SimpleAssignmentTarget::TSTypeAssertion(_) => {
                if let Some(Expression::Identifier(ident)) =
                    it.get_expression().map(Expression::get_inner_expression)
                {
                    self.assert_flags(ident, self.target_flags);
                }
                self.in_target_wrapper = true;
            }
            _ => {}
        }
        walk_simple_assignment_target(self, it);
    }

    fn visit_assignment_target_property_identifier(
        &mut self,
        it: &AssignmentTargetPropertyIdentifier<'a>,
    ) {
        // `({ x } = o)` and `({ x = d } = o)` write `x`.
        self.assert_flags(&it.binding, ReferenceFlags::Write);
        walk_assignment_target_property_identifier(self, it);
    }

    fn visit_unary_expression(&mut self, it: &UnaryExpression<'a>) {
        let in_member_write_object =
            it.operator == UnaryOperator::Delete || self.in_member_write_object;
        self.with_member_write_object(in_member_write_object, |oracle| {
            walk_unary_expression(oracle, it);
        });
    }

    fn visit_computed_member_expression(&mut self, it: &ComputedMemberExpression<'a>) {
        self.visit_expression(&it.object);
        // The key is a plain read.
        self.with_member_write_object(false, |oracle| oracle.visit_expression(&it.expression));
    }

    fn visit_conditional_expression(&mut self, it: &ConditionalExpression<'a>) {
        // The test is a plain read; the branches may be the written object.
        self.with_member_write_object(false, |oracle| oracle.visit_expression(&it.test));
        self.visit_expression(&it.consequent);
        self.visit_expression(&it.alternate);
    }

    fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
        if let Some(ident) = as_direct_eval_call(it)
            && let Some(reference_id) = ident.reference_id.get()
        {
            let reference = self.scoping.get_reference(reference_id);
            // No symbol = unresolved = the global `eval`. Same scope derivation
            // as `LiveDirectEvalCollector`.
            if reference.symbol_id().is_none() {
                for scope_id in self.scoping.scope_ancestors(reference.scope_id()) {
                    assert!(
                        self.scoping.scope_flags(scope_id).contains_direct_eval(),
                        "semantic oracle ({}): stale direct-eval flags: scope {scope_id:?} is \
                         missing `ScopeFlags::DirectEval` for the live direct `eval(...)` call \
                         at {} — a pass formed a new direct eval call without dropping one — \
                         see `PassChanges::direct_eval_dropped`",
                        self.journal.pass(),
                        At(it.span),
                    );
                }
            }
        }
        walk_call_expression(self, it);
    }

    fn visit_binding_identifier(&mut self, it: &BindingIdentifier<'a>) {
        let Some(symbol_id) = it.symbol_id.get() else { return };
        for symbol_id in
            redeclared_symbols(symbol_id, self.scoping, self.catch_parameter == Some(symbol_id))
        {
            let declaration = (symbol_id, it.span);
            if has_unique_span(self.scoping, symbol_id, it.span) {
                self.live_unique_declarations += 1;
            }
            assert!(
                !self.pruned_declarations.contains(&declaration),
                "semantic oracle ({}): revived declaration: `{}` at {} was removed from \
                 `Scoping::symbol_redeclarations` but is still in the program{} — a site moved \
                 or cloned a binding out of a subtree it dropped without `KeepVar` \
                 re-emitting it — see `PassChanges::reemitted_declarations`",
                self.journal.pass(),
                it.name,
                At(it.span),
                self.journal.describe_declaration(declaration),
            );
        }
    }

    fn visit_catch_parameter(&mut self, it: &CatchParameter<'a>) {
        let previous = std::mem::replace(&mut self.catch_parameter, catch_parameter_symbol(it));
        walk_catch_parameter(self, it);
        self.catch_parameter = previous;
    }
}

/// Record where every reference in `program` is, so a later failure can name
/// the span of a reference that was dropped without a helper. Run before
/// Normalize; every oracle walk refreshes the spans after that.
pub fn record_reference_spans(program: &Program<'_>, ctx: &mut TraverseCtx<'_>) {
    struct SpanRecorder<'j>(&'j mut OracleJournal);
    impl<'a> Visit<'a> for SpanRecorder<'_> {
        fn visit_identifier_reference(&mut self, it: &IdentifierReference<'a>) {
            if let Some(reference_id) = it.reference_id.get() {
                self.0.record_span(reference_id, it.span);
            }
        }
    }
    SpanRecorder(&mut ctx.state.oracle_journal).visit_program(program);
}
