use oxc_allocator::{Allocator, ArenaVec, BitSet, TakeIn};
use oxc_ast::ast::*;
use oxc_semantic::{Scoping, SymbolId};
use oxc_syntax::scope::ScopeId;

use crate::{TraverseCtx, symbol_state::SymbolState};

/// Decides which function bodies a pass has to visit. All sets contain scopes of functions, or the
/// root. See `docs/CORRECTNESS.md` for the rules.
pub struct Revisit<'a> {
    /// The functions changed by this pass, including what closures in them can depend on.
    changes: BitSet<'a>,
    /// The functions changed by this pass in a way that doesn't matter to closures in them.
    local: BitSet<'a>,
    /// `changes` of the previous pass.
    dirty: BitSet<'a>,
    /// The functions on the way to one that the previous pass changed, and those functions.
    ancestors: BitSet<'a>,
    /// The functions skipped by this pass.
    skipped_scopes: BitSet<'a>,
    has_skips: bool,
    first: bool,
    /// Whether this pass visits everything.
    full: bool,
    /// The statements of the body being skipped.
    pub(crate) skipped: Option<ArenaVec<'a, Statement<'a>>>,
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
            changes: bits(),
            local: bits(),
            dirty: bits(),
            ancestors: bits(),
            skipped_scopes: bits(),
            has_skips: false,
            first: true,
            full: true,
            skipped: None,
            changed_since_reuse: functions,
        }
    }

    pub(crate) fn begin(&mut self) {
        self.changes.clear();
        self.local.clear();
        self.skipped_scopes.clear();
        self.has_skips = false;
    }

    fn mark_for_reuse(&mut self, scope: ScopeId) {
        if scope.index() < self.changed_since_reuse.capacity() {
            self.changed_since_reuse.set_bit(scope.index());
        }
    }

    pub(crate) fn take_changed_since_reuse(&mut self) -> Vec<ScopeId> {
        let functions = self.changed_since_reuse.ones().map(ScopeId::from_usize).collect();
        self.changed_since_reuse.clear();
        functions
    }

    pub(crate) fn mark(&mut self, scope: ScopeId) {
        self.mark_for_reuse(scope);
        // A scope that is newer than the sets stands for everything.
        self.changes.set_bit(if scope.index() < self.changes.capacity() {
            scope.index()
        } else {
            0
        });
    }

    pub(crate) fn mark_local(&mut self, scope: ScopeId) {
        self.mark_for_reuse(scope);
        if scope.index() < self.local.capacity() {
            self.local.set_bit(scope.index());
        } else {
            self.mark(scope);
        }
    }

    /// Closures don't have to be visited again for the changes in this pass.
    pub(crate) fn make_changes_local(&mut self, symbols: &mut SymbolState<'_>) {
        self.local.union(&self.changes);
        self.changes.clear();
        symbols.symbols_to_revisit.clear();
    }

    pub(crate) fn finish(&mut self, scoping: &Scoping, symbols: &SymbolState<'_>, global: bool) {
        let root = scoping.root_scope_id();
        let owner = |index: usize| {
            function_around(scoping, scoping.symbol_scope_id(SymbolId::from_usize(index)))
        };
        // Only calls depend on what is known about a function.
        for index in symbols.summarized_functions.ones() {
            for call in scoping.get_resolved_references(SymbolId::from_usize(index)) {
                self.mark_local(function_around(scoping, call.scope_id()));
            }
        }
        for index in symbols.symbols_to_revisit.ones() {
            // Without references, only the declaration is left to remove.
            if symbols.usage(SymbolId::from_usize(index)).live_references() == 0 {
                self.mark_local(owner(index));
            } else {
                self.mark(owner(index));
            }
        }
        // A closure may not capture these anymore.
        for index in symbols.changed_symbols.ones() {
            self.mark_for_reuse(owner(index));
        }
        self.full = std::mem::take(&mut self.first) || global || self.changes.has_bit(root.index());
        if self.full {
            return;
        }
        std::mem::swap(&mut self.dirty, &mut self.changes);
        self.ancestors.clear();
        for index in self.dirty.ones().chain(self.local.ones()) {
            for scope in scoping.scope_ancestors(ScopeId::from_usize(index)) {
                if scope.index() < self.ancestors.capacity() {
                    if self.ancestors.has_bit(scope.index()) {
                        break;
                    }
                    self.ancestors.set_bit(scope.index());
                }
            }
        }
    }
}

/// The innermost function that contains `scope`, or the root.
fn function_around(scoping: &Scoping, scope: ScopeId) -> ScopeId {
    let mut scopes = scoping.scope_ancestors(scope);
    scopes
        .find(|&scope| scoping.scope_flags(scope).is_function())
        .unwrap_or_else(|| scoping.root_scope_id())
}

pub fn has_seen_reference(ctx: &TraverseCtx<'_>, symbol: SymbolId) -> bool {
    let revisit = &ctx.state.revisit;
    ctx.state.symbols.seen_references.has_bit(symbol.index())
        || (revisit.has_skips
            && ctx.scoping().get_resolved_references(symbol).any(|reference| {
                ctx.scoping()
                    .scope_ancestors(reference.scope_id())
                    .any(|scope| revisit.skipped_scopes.contains(scope.index()))
            }))
}

pub fn skip_settled_body<'a>(body: &mut FunctionBody<'a>, ctx: &mut TraverseCtx<'a>) -> bool {
    let revisit = &ctx.state.revisit;
    let scope = ctx.current_scope_id();
    if revisit.full
        || scope.index() >= revisit.ancestors.capacity()
        || revisit.ancestors.has_bit(scope.index())
        || ctx.is_tree_shake_only()
        || (ctx.state.private_member_usage.has_private_uses
            && !ctx.state.private_member_usage.is_at_root())
    {
        return false;
    }
    if ctx.scoping().scope_ancestors(scope).any(|parent| revisit.dirty.contains(parent.index())) {
        return false;
    }
    ctx.state.revisit.skipped_scopes.set_bit(scope.index());
    ctx.state.revisit.has_skips = true;
    ctx.state.revisit.skipped = Some(body.statements.take_in(ctx));
    true
}
