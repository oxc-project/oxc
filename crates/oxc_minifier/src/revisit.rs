use oxc_allocator::{Allocator, ArenaVec, BitSet, TakeIn};
use oxc_ast::ast::*;
use oxc_semantic::{Scoping, SymbolId};
use oxc_syntax::scope::ScopeId;

use crate::{TraverseCtx, symbol_state::SymbolState};

/// Decides which function bodies a pass has to visit. All sets contain scopes of functions, or the
/// root. See `docs/CORRECTNESS.md` for the rules.
pub struct Revisit<'a> {
    /// The functions that the next pass has to visit.
    next: BitSet<'a>,
    /// Whether the next pass has to visit everything.
    next_is_full: bool,
    /// The functions that this pass visits: `next` of the previous pass, and the way to them.
    visited: BitSet<'a>,
    /// Whether this pass visits everything.
    is_full: bool,
    /// The functions skipped by this pass.
    skipped_scopes: BitSet<'a>,
    has_skips: bool,
    /// The statements of the body being skipped.
    pub(crate) skipped: Option<ArenaVec<'a, Statement<'a>>>,
    /// The functions whose body will move to another function in the next pass, or that got the body
    /// of another one in this pass. The next pass can still remove some of their variables.
    moving: BitSet<'a>,
    /// The functions that changed since `reuse_variables` last looked at them.
    changed_since_reuse: BitSet<'a>,
}

impl<'a> Revisit<'a> {
    pub(crate) fn new(scoping: &Scoping, allocator: &'a Allocator) -> Self {
        let bits = || BitSet::new_in(scoping.scopes_len(), allocator);
        let mut functions = bits();
        for scope in scoping.scope_descendants_from_root() {
            if scoping.scope_flags(scope).is_function() {
                functions.set_bit(scope.index());
            }
        }
        Self {
            next: bits(),
            next_is_full: false,
            visited: bits(),
            is_full: true,
            skipped_scopes: bits(),
            has_skips: false,
            skipped: None,
            moving: bits(),
            changed_since_reuse: functions,
        }
    }

    pub(crate) fn begin_pass(&mut self) {
        self.next.clear();
        self.moving.clear();
        self.skipped_scopes.clear();
        self.has_skips = false;
    }

    /// Visit the function again in the next pass.
    pub(crate) fn revisit(&mut self, function: ScopeId) {
        // The sets have no room for functions that were created since.
        if function.index() < self.next.capacity() {
            self.next.set_bit(function.index());
        } else {
            self.next_is_full = true;
        }
    }

    /// Visit the function that contains `scope` again in the next pass, and look for variables to
    /// reuse in it.
    pub(crate) fn revisit_function_around(&mut self, scope: ScopeId, scoping: &Scoping) {
        let function = function_around(scoping, scope);
        self.revisit(function);
        self.mark_changed(function);
    }

    /// The function got the variables of another one.
    pub(crate) fn receive_body(&mut self, function: ScopeId) {
        self.postpone_reuse(function);
        self.mark_changed(function);
    }

    /// Wait for the next pass before reusing the variables of the function.
    pub(crate) fn postpone_reuse(&mut self, function: ScopeId) {
        if function.index() < self.moving.capacity() {
            self.moving.set_bit(function.index());
        }
    }

    pub(crate) fn mark_changed(&mut self, function: ScopeId) {
        if function.index() < self.changed_since_reuse.capacity() {
            self.changed_since_reuse.set_bit(function.index());
        }
    }

    /// The functions in which variables could be reused that couldn't before, in order.
    pub(crate) fn take_changed_since_reuse(
        &mut self,
        scoping: &Scoping,
        symbols: &SymbolState<'_>,
    ) -> Vec<ScopeId> {
        // A variable that lost a reference may be needed for less long, or not captured anymore.
        for index in symbols.less_used.ones() {
            let scope_id = scoping.symbol_scope_id(SymbolId::from_usize(index));
            self.mark_changed(function_around(scoping, scope_id));
        }
        let functions: Vec<_> = self
            .changed_since_reuse
            .ones()
            .filter(|&function| !self.moving.has_bit(function))
            .map(ScopeId::from_usize)
            .collect();
        for function in &functions {
            self.changed_since_reuse.unset_bit(function.index());
        }
        functions
    }

    /// Add the functions that depend on what this pass learned about symbols, and return whether
    /// another pass is needed.
    pub(crate) fn finish_pass(
        &mut self,
        scoping: &Scoping,
        symbols: &SymbolState<'_>,
        revisit_everything: bool,
    ) -> bool {
        // Only calls depend on what is known about a function.
        for index in symbols.summarized_functions.ones() {
            self.revisit_references(SymbolId::from_usize(index), scoping, |_, _| true);
        }
        // The declaration can depend on every reference: a function with fewer calls can be inlined.
        for index in symbols.less_used.ones() {
            let scope_id = scoping.symbol_scope_id(SymbolId::from_usize(index));
            self.revisit(function_around(scoping, scope_id));
        }
        for index in symbols.symbols_to_revisit.ones() {
            self.revisit_references(SymbolId::from_usize(index), scoping, |_, _| true);
        }
        for &(symbol_id, has_earlier_reads) in &symbols.better_known {
            self.revisit_references(symbol_id, scoping, |this, function| {
                has_earlier_reads || this.is_skipped(function, scoping)
            });
        }
        self.is_full = std::mem::take(&mut self.next_is_full) || revisit_everything;
        if self.is_full {
            return true;
        }
        if self.next.is_empty() {
            return false;
        }
        for &symbol_id in &symbols.collected_objects {
            self.revisit_references(symbol_id, scoping, |_, _| true);
        }
        self.visited.clear();
        for index in self.next.ones() {
            for scope in scoping.scope_ancestors(ScopeId::from_usize(index)) {
                if scope.index() < self.visited.capacity() {
                    if self.visited.has_bit(scope.index()) {
                        break;
                    }
                    self.visited.set_bit(scope.index());
                }
            }
        }
        true
    }

    fn revisit_references(
        &mut self,
        symbol_id: SymbolId,
        scoping: &Scoping,
        filter: impl Fn(&Self, ScopeId) -> bool,
    ) {
        for reference in scoping.get_resolved_references(symbol_id) {
            let function = function_around(scoping, reference.scope_id());
            if filter(self, function) {
                self.revisit(function);
            }
        }
    }

    /// Whether this pass skipped the function that contains `scope`.
    fn is_skipped(&self, scope: ScopeId, scoping: &Scoping) -> bool {
        self.has_skips
            && scoping
                .scope_ancestors(scope)
                .any(|scope| self.skipped_scopes.contains(scope.index()))
    }
}

/// The innermost function that contains `scope`, or the root.
pub fn function_around(scoping: &Scoping, scope: ScopeId) -> ScopeId {
    let mut scopes = scoping.scope_ancestors(scope);
    scopes
        .find(|&scope| scoping.scope_flags(scope).is_function())
        .unwrap_or_else(|| scoping.root_scope_id())
}

pub fn has_seen_reference(ctx: &TraverseCtx<'_>, symbol: SymbolId) -> bool {
    let revisit = &ctx.state.revisit;
    ctx.state.symbols.seen_references.has_bit(symbol.index())
        || (revisit.has_skips
            && ctx
                .scoping()
                .get_resolved_references(symbol)
                .any(|reference| revisit.is_skipped(reference.scope_id(), ctx.scoping())))
}

pub fn skip_settled_body<'a>(body: &mut FunctionBody<'a>, ctx: &mut TraverseCtx<'a>) -> bool {
    let revisit = &ctx.state.revisit;
    let scope = ctx.current_scope_id();
    if revisit.is_full
        || scope.index() >= revisit.visited.capacity()
        || revisit.visited.has_bit(scope.index())
        || ctx.is_tree_shake_only()
        || (ctx.state.private_member_usage.has_private_uses
            && !ctx.state.private_member_usage.is_at_root())
    {
        return false;
    }
    ctx.state.revisit.skipped_scopes.set_bit(scope.index());
    ctx.state.revisit.has_skips = true;
    ctx.state.revisit.skipped = Some(body.statements.take_in(ctx));
    true
}
