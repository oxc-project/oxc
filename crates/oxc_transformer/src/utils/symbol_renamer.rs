use rustc_hash::FxHashMap;

use oxc_allocator::TakeIn;
use oxc_ast::ast::*;
use oxc_ast_visit::{VisitMut, walk_mut};
use oxc_semantic::{ScopeId, SymbolId};
use oxc_str::Ident;

use crate::context::TraverseCtx;

/// Rename bindings shadowing references in expressions moved into a new scope.
pub struct SymbolRenamer<'a, 'v> {
    clashing_symbols: &'v mut FxHashMap<SymbolId, Ident<'a>>,
    ctx: &'v TraverseCtx<'a>,
}

impl<'a, 'v> SymbolRenamer<'a, 'v> {
    pub fn new(
        clashing_symbols: &'v mut FxHashMap<SymbolId, Ident<'a>>,
        scope_id: ScopeId,
        ctx: &'v mut TraverseCtx<'a>,
    ) -> Self {
        for (&symbol_id, name) in clashing_symbols.iter_mut() {
            *name = ctx.generate_uid_name(name);
            ctx.scoping_mut().rename_symbol(symbol_id, scope_id, *name);
        }
        Self { clashing_symbols, ctx }
    }
}

impl<'a> VisitMut<'a> for SymbolRenamer<'a, '_> {
    fn visit_assignment_target_property(&mut self, property: &mut AssignmentTargetProperty<'a>) {
        let AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(shorthand) = property
        else {
            return walk_mut::walk_assignment_target_property(self, property);
        };

        // Shorthand shares one identifier for the property key and the assignment target.
        let key_name = shorthand.binding.name;
        self.visit_assignment_target_property_identifier(shorthand);
        if shorthand.binding.name == key_name {
            return;
        }

        let span = shorthand.span;
        let key = PropertyKey::new_static_identifier(shorthand.binding.span, key_name, self.ctx);
        let target = AssignmentTarget::AssignmentTargetIdentifier(
            self.ctx.alloc(shorthand.binding.take_in(self.ctx)),
        );
        let target = if let Some(init) = shorthand.init.take() {
            AssignmentTargetMaybeDefault::new_assignment_target_with_default(
                span, target, init, self.ctx,
            )
        } else {
            AssignmentTargetMaybeDefault::from(target)
        };
        *property = AssignmentTargetProperty::new_assignment_target_property_property(
            span, key, target, self.ctx,
        );
    }

    fn visit_binding_identifier(&mut self, ident: &mut BindingIdentifier<'a>) {
        let symbol_id = ident.symbol_id();
        if let Some(new_name) = self.clashing_symbols.get(&symbol_id) {
            ident.name = *new_name;
        }
    }

    fn visit_identifier_reference(&mut self, ident: &mut IdentifierReference<'a>) {
        let reference_id = ident.reference_id();
        if let Some(symbol_id) = self.ctx.scoping().get_reference(reference_id).symbol_id()
            && let Some(new_name) = self.clashing_symbols.get(&symbol_id)
        {
            ident.name = *new_name;
        }
    }
}
