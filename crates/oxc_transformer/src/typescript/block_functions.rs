use oxc_ast::ast::*;
use oxc_ast_visit::VisitJs;
use oxc_ecmascript::{BoundNames, IsSimpleParameterList};
use oxc_semantic::{ReferenceId, ScopeId, Scoping, SymbolId};
use oxc_traverse::{Ancestor, BoundIdentifier};
use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;

use crate::context::TraverseCtx;

#[derive(Default)]
pub(super) struct BlockFunctions<'a> {
    pending: SmallVec<[(ScopeId, BoundIdentifier<'a>); 2]>,
    merged: FxHashMap<SymbolId, SymbolId>,
    parameters: FxHashMap<ScopeId, ParameterReferences>,
}

impl<'a> BlockFunctions<'a> {
    pub(super) fn record(&mut self, id: &BindingIdentifier<'a>, ctx: &TraverseCtx<'a>) {
        let scope = ctx.current_hoist_scope_id();
        let scoping = ctx.scoping();
        if let Some(existing) = scoping.get_binding(scope, id.name)
            && scoping.has_runtime_declaration(existing)
        {
            // The JS binder works in source order. Earlier declarations block hoisting,
            // but a later var or function redeclares the hoisted symbol.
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
            self.merged.entry(existing).or_insert(id.symbol_id());
        }
        if scope != scoping.root_scope_id()
            && let Some(params) = ctx.ancestors().find_map(|ancestor| match ancestor {
                Ancestor::FunctionBody(f) => Some(f.params()),
                Ancestor::ArrowFunctionExpressionBody(f) => Some(f.params()),
                _ => None,
            })
            && !params.is_simple_parameter_list()
        {
            self.parameters.entry(scope).or_insert_with(|| {
                let mut references = ParameterReferences::default();
                references.visit_formal_parameters(params);
                references
            });
        }
        self.pending.push((scope, BoundIdentifier::from_binding_ident(id)));
    }

    pub(super) fn update_bindings(&self, pattern: &impl BoundNames<'a>) {
        if !self.merged.is_empty() {
            pattern.bound_names(&mut |id| {
                if let Some(&symbol) = self.merged.get(&id.symbol_id()) {
                    id.symbol_id.set(Some(symbol));
                }
            });
        }
    }

    // TypeScript keeps block functions local. Apply the JS binder's Annex B.3.2
    // hoists once type-only declarations can no longer block them.
    pub(super) fn hoist(&self, ctx: &mut TraverseCtx<'a>) {
        let mut changes = SmallVec::<[(ReferenceId, SymbolId); 4]>::new();
        for &(scope, ref binding) in &self.pending {
            let scoping = ctx.scoping();
            let block = scoping.symbol_scope_id(binding.symbol_id);
            let outer = scoping.find_binding(scope, binding.name);
            if let Some(existing) = outer
                && scoping.symbol_scope_id(existing) == scope
            {
                if self.merged.get(&existing) != Some(&binding.symbol_id) {
                    continue;
                }
                merge_declarations(ctx.scoping_mut(), binding.symbol_id, existing);
            }
            ctx.scoping_mut().move_binding_by_symbol_id(block, scope, binding.symbol_id);

            let scoping = ctx.scoping();
            let resolved = outer.map_or(&[][..], |id| scoping.get_resolved_reference_ids(id));
            // An ordinary function's implicit arguments object stops lookup even
            // when an outer scope has a binding named `arguments`.
            let unresolved = if outer.is_none() || binding.name == "arguments" {
                scoping
                    .root_unresolved_references()
                    .get(binding.name.as_str())
                    .map_or(&[][..], |ids| ids.as_slice())
            } else {
                &[]
            };
            let parameters = self.parameters.get(&scope);
            for &reference in resolved.iter().chain(unresolved) {
                if parameters.is_some_and(|params| params.0.contains(&reference)) {
                    continue;
                }
                let from = scoping.get_reference(reference).scope_id();
                for ancestor in scoping.scope_ancestors(from) {
                    if ancestor == scope {
                        changes.push((reference, binding.symbol_id));
                        break;
                    }
                    if binding.name == "arguments" {
                        let flags = scoping.scope_flags(ancestor);
                        if flags.is_function() && !flags.is_arrow() {
                            break;
                        }
                    }
                }
            }
            // Removing the block binding can expose an intervening lexical declaration.
            if let Some(target) = scoping.find_binding(block, binding.name)
                && target != binding.symbol_id
            {
                changes.extend(
                    scoping
                        .get_resolved_reference_ids(binding.symbol_id)
                        .iter()
                        .map(|&id| (id, target)),
                );
            }
            for (reference, symbol) in changes.drain(..) {
                ctx.rebind_reference(reference, binding.name, symbol);
            }
        }
    }
}

// Parameter initializers share the function scope but cannot see its body declarations.
#[derive(Default)]
struct ParameterReferences(FxHashSet<ReferenceId>);

impl<'a> VisitJs<'a> for ParameterReferences {
    fn visit_identifier_reference(&mut self, id: &IdentifierReference<'a>) {
        self.0.insert(id.reference_id());
    }
}

fn merge_declarations(scoping: &mut Scoping, first: SymbolId, later: SymbolId) {
    let flags = scoping.symbol_flags(later);
    if scoping.symbol_redeclarations(later).is_empty() {
        scoping.add_symbol_redeclaration(
            first,
            flags,
            scoping.symbol_declaration(later),
            scoping.symbol_span(later),
        );
    } else {
        for decl in scoping.symbol_redeclarations(later).to_vec() {
            scoping.add_symbol_redeclaration(first, decl.flags, decl.declaration, decl.span);
        }
        scoping.clear_symbol_redeclarations(later);
    }
    scoping.union_symbol_flag(first, flags);
}
