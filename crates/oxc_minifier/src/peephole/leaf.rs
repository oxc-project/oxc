use std::ops::Range;

use oxc_syntax::{scope::ScopeId, symbol::SymbolId};

use crate::{
    TraverseCtx,
    generated::ancestor::Ancestor,
    symbol_metadata::{FunctionSummary, MemberWriteEffect},
    symbol_state::SymbolState,
    symbol_value::{FreshValueKind, ValueOrigin},
};

/// Record unchanged leaf functions during the second pass. Earlier passes can still
/// expose inlining opportunities, and most small programs never need a third walk.
#[derive(Default)]
pub struct LeafFunctions {
    pass: u16,
    recording: Option<(ScopeId, usize)>,
    captures: Vec<(SymbolId, Facts)>,
    ranges: Vec<Option<(ScopeId, Range<usize>)>>,
}

/// What peephole rewrites inside a function can learn about a captured binding.
/// A skipped function would not react to a change in any of these, so a fact
/// that a rewrite starts reading through `SymbolState` belongs here too.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Facts {
    summary: FunctionSummary,
    member_writes: MemberWriteEffect,
    only_member_write_targets: bool,
    value: Option<(ValueOrigin, FreshValueKind)>,
}

impl Facts {
    /// `None` when the binding may be inlined, so the function has to be walked.
    fn stable(id: SymbolId, symbols: &SymbolState<'_>) -> Option<Self> {
        let usage = symbols.references(id);
        let value = symbols.value(id);
        // A removed use can make a capture inlineable. An initializer folded
        // in a later pass can also make a previously opaque read constant.
        // The single-read check also covers edits from outside the function:
        // `inline_single_use_declarations` moves a declaration to its only read.
        if !usage.has_multiple_reads()
            || usage.has_writes()
            || value.is_some_and(|value| {
                value.initialized_value.is_some()
                    || value.boolean_falsy
                    || value.kind == FreshValueKind::Object
            })
        {
            return None;
        }
        Some(Self {
            summary: symbols.function_summary(id),
            member_writes: symbols.member_write_effect(id),
            only_member_write_targets: usage.has_only_member_write_target_reads(),
            value: value.map(|value| (value.origin, value.kind)),
        })
    }
}

impl LeafFunctions {
    pub fn next_pass(&mut self) {
        self.pass += 1;
    }

    pub fn invalidate(&mut self) {
        self.recording = None;
    }

    pub fn enter(scope: ScopeId, ctx: &mut TraverseCtx<'_>) -> bool {
        let parent = ctx.current_scope_id();
        let pass = ctx.state.leaves.pass;
        if pass < 2 {
            return false;
        }
        // Entering a nested function disqualifies its parent. There is only
        // ever one candidate, even with arbitrarily deep nesting.
        ctx.state.leaves.invalidate();
        if matches!(
            ctx.parent(),
            Ancestor::CallExpressionCallee(_) | Ancestor::NewExpressionCallee(_)
        ) || ctx.scoping().scope_flags(scope).contains_direct_eval()
        {
            if let Some(slot) = ctx.state.leaves.ranges.get_mut(scope.index()) {
                *slot = None;
            }
            return false;
        }
        let leaves = &mut ctx.state.leaves;
        if pass == 2 {
            leaves.recording = Some((scope, leaves.captures.len()));
            return false;
        }
        let Some(slot) = leaves.ranges.get_mut(scope.index()) else { return false };
        let Some((owner, range)) = slot else { return false };
        let captures = &leaves.captures[range.clone()];
        let symbols = &mut ctx.state.symbols;
        if *owner != parent
            || captures.iter().any(|&(id, facts)| Facts::stable(id, symbols) != Some(facts))
        {
            *slot = None;
            return false;
        }
        // Later declarations still need to see reads that preceded them.
        for &(id, _) in captures {
            symbols.seen_references.set_bit(id.index());
        }
        true
    }

    pub fn exit(&mut self, scope: ScopeId, parent: ScopeId) {
        if let Some((candidate, start)) = self.recording.take() {
            debug_assert_eq!(candidate, scope);
            if self.ranges.len() <= scope.index() {
                self.ranges.resize(scope.index() + 1, None);
            }
            self.ranges[scope.index()] = Some((parent, start..self.captures.len()));
        }
    }

    pub fn reference(id: SymbolId, ctx: &mut TraverseCtx<'_>) {
        let Some((scope, _)) = ctx.state.leaves.recording else { return };
        // Object property inlining collects reads on one pass and consumes them
        // on the next, even when the collecting pass made no local edits.
        if ctx.state.symbols.object_reads.contains_key(&id) {
            ctx.state.leaves.invalidate();
        } else if ctx.scoping().symbol_scope_id(id) != scope {
            match Facts::stable(id, &ctx.state.symbols) {
                Some(facts) => ctx.state.leaves.captures.push((id, facts)),
                None => ctx.state.leaves.invalidate(),
            }
        }
    }
}
