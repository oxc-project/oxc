use oxc_allocator::{Allocator, ArenaVec, BitSet, TakeIn};
use oxc_ast::ast::*;
use oxc_semantic::{Scoping, SymbolId};
use oxc_syntax::scope::ScopeId;

use crate::TraverseCtx;

pub struct Revisit<'a> {
    changes: BitSet<'a>,
    local: BitSet<'a>,
    dirty: BitSet<'a>,
    ancestors: BitSet<'a>,
    skipped_scopes: BitSet<'a>,
    has_skips: bool,
    first: bool,
    full: bool,
    pub(crate) skipped: Option<ArenaVec<'a, Statement<'a>>>,
}

impl<'a> Revisit<'a> {
    pub(crate) fn new(scoping: &Scoping, allocator: &'a Allocator) -> Self {
        let bits = || BitSet::new_in(scoping.scopes_len(), allocator);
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
        }
    }

    pub(crate) fn begin(&mut self) {
        self.changes.clear();
        self.local.clear();
        self.skipped_scopes.clear();
        self.has_skips = false;
    }

    pub(crate) fn mark(&mut self, scope: ScopeId) {
        if !self.first {
            self.changes.set_bit(if scope.index() < self.changes.capacity() {
                scope.index()
            } else {
                0
            });
        }
    }

    pub(crate) fn mark_local(&mut self, scope: ScopeId) {
        if scope.index() < self.local.capacity() {
            self.local.set_bit(scope.index());
        } else {
            self.mark(scope);
        }
    }

    pub(crate) fn finish(&mut self, scoping: &Scoping, symbols: &BitSet<'_>, global: bool) {
        let root = scoping.root_scope_id();
        self.full = std::mem::take(&mut self.first) || global;
        if self.full {
            return;
        }
        for index in symbols.ones() {
            let symbol = SymbolId::from_usize(index);
            let scope = scoping.symbol_scope_id(symbol);
            let owner = scoping
                .scope_ancestors(scope)
                .find(|&scope| scoping.scope_flags(scope).is_function())
                .unwrap_or(root);
            self.mark(owner);
        }
        if self.changes.has_bit(root.index()) {
            self.full = true;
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
        || ctx.state.symbols.summaries_changed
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
