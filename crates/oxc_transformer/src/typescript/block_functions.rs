use std::collections::hash_map::Entry;

use rustc_hash::{FxHashMap, FxHashSet};

use oxc_ast::ast::*;
use oxc_ast_visit::VisitJs;
use oxc_ecmascript::IsSimpleParameterList;
use oxc_semantic::{ReferenceId, ScopeId, Scoping, SymbolId};
use oxc_str::Ident;
use oxc_traverse::Ancestor;

use crate::context::TraverseCtx;

/// Plain block functions that Annex B.3.2 hoists into one non-strict JS var scope.
#[derive(Default)]
pub(super) struct BlockFunctions<'a> {
    bindings: FxHashMap<Ident<'a>, SymbolId>,
    parameters: FxHashSet<ReferenceId>,
}

impl<'a> BlockFunctions<'a> {
    pub(super) fn new(ctx: &TraverseCtx<'a>) -> Self {
        let mut functions = Self::default();
        // Parameter initializers share the function scope but cannot see body declarations.
        if ctx.current_hoist_scope_id() != ctx.scoping().root_scope_id()
            && let Some(params) = ctx.ancestors().find_map(|ancestor| match ancestor {
                Ancestor::FunctionBody(f) => Some(f.params()),
                Ancestor::ArrowFunctionExpressionBody(f) => Some(f.params()),
                _ => None,
            })
            && !params.is_simple_parameter_list()
        {
            functions.visit_formal_parameters(params);
        }
        functions
    }

    pub(super) fn record(&mut self, id: &BindingIdentifier<'a>, ctx: &TraverseCtx<'a>) {
        let scoping = ctx.scoping();
        let symbol = id.symbol_id();
        let Entry::Vacant(entry) = self.bindings.entry(id.name) else { return };
        if let Some(existing) = scoping.get_binding(ctx.current_hoist_scope_id(), id.name)
            && scoping.has_runtime_declaration(existing)
        {
            // Earlier declarations block the hoist. A later var or function shares
            // the binding, so reuse its ID and leave all its declarations intact.
            let flags = scoping.symbol_flags(existing);
            let span = scoping
                .symbol_redeclarations(existing)
                .iter()
                .find(|decl| decl.flags.is_runtime_declaration())
                .map_or_else(|| scoping.symbol_span(existing), |decl| decl.span);
            if !(flags.is_function_scoped_declaration() || flags.is_function())
                || span.start <= id.span.start
            {
                return;
            }
            id.symbol_id.set(Some(existing));
        }
        entry.insert(symbol);
    }

    // Wait for type-only declarations to be erased before looking up outer bindings.
    pub(super) fn hoist(&self, scope: ScopeId, ctx: &mut TraverseCtx<'a>) {
        let scoping = ctx.scoping_mut();
        for (&name, &symbol) in &self.bindings {
            let block = scoping.symbol_scope_id(symbol);
            let existing = scoping.get_binding(scope, name);
            if let Some(existing) = existing {
                scoping.prepend_symbol_declaration(existing, symbol);
                scoping.remove_binding(block, name);
            } else {
                scoping.move_binding_by_symbol_id(block, scope, symbol);
            }
            // Moving the block binding can expose an intervening lexical declaration.
            if let Some(target) = scoping.find_binding(block, name)
                && target != symbol
            {
                scoping.rebind_references(Some(symbol), target, |_, _| true);
            }
            if existing.is_some() {
                continue;
            }

            let visible = |scoping: &Scoping, reference| {
                !self.parameters.contains(&reference)
                    && visible_from(scoping, scope, name, reference)
            };
            if let Some(parent) = scoping.scope_parent_id(scope)
                && let Some(outer) = scoping.find_binding(parent, name)
            {
                scoping.rebind_references(Some(outer), symbol, visible);
            }
            scoping.rebind_references(None, symbol, visible);
        }
    }
}

impl<'a> VisitJs<'a> for BlockFunctions<'a> {
    fn visit_identifier_reference(&mut self, id: &IdentifierReference<'a>) {
        self.parameters.insert(id.reference_id());
    }
}

// An ordinary function's implicit `arguments` stops lookup at its scope.
fn visible_from(
    scoping: &Scoping,
    scope: ScopeId,
    name: Ident<'_>,
    reference: ReferenceId,
) -> bool {
    let from = scoping.get_reference(reference).scope_id();
    for ancestor in scoping.scope_ancestors(from) {
        if ancestor == scope {
            return true;
        }
        if name == "arguments" {
            let flags = scoping.scope_flags(ancestor);
            if flags.is_function() && !flags.is_arrow() {
                break;
            }
        }
    }
    false
}
