use oxc_allocator::ArenaHashMap;
use oxc_ast::ast::*;
use oxc_ast_visit::{VisitJsMut, walk_js_mut};
use oxc_str::Ident;
use oxc_syntax::symbol::SymbolId;

use crate::TraverseCtx;

use super::PeepholeOptimizations;

/// Writes new names of bindings to their declarations and references.
///
/// `TraverseCtx::rename_local_binding` picks a unique name and updates `Scoping`, but leaves the
/// AST to the caller.
pub struct BindingRenamer<'a, 'b> {
    pub names: &'b ArenaHashMap<'a, SymbolId, Ident<'a>>,
    pub ctx: &'b mut TraverseCtx<'a>,
}

impl<'a> BindingRenamer<'a, '_> {
    fn new_name(&self, ident: &IdentifierReference<'a>) -> Option<Ident<'a>> {
        let symbol_id = self.ctx.scoping().get_reference(ident.reference_id()).symbol_id()?;
        self.names.get(&symbol_id).copied()
    }
}

impl<'a> VisitJsMut<'a> for BindingRenamer<'a, '_> {
    fn visit_binding_identifier(&mut self, ident: &mut BindingIdentifier<'a>) {
        if let Some(&name) = self.names.get(&ident.symbol_id()) {
            ident.name = name;
        }
    }

    fn visit_identifier_reference(&mut self, ident: &mut IdentifierReference<'a>) {
        if let Some(name) = self.new_name(ident) {
            ident.name = name;
        }
    }

    fn visit_object_property(&mut self, property: &mut ObjectProperty<'a>) {
        walk_js_mut::walk_object_property(self, property);
        PeepholeOptimizations::expand_renamed_shorthand(property, self.ctx);
    }

    fn visit_binding_property(&mut self, property: &mut BindingProperty<'a>) {
        walk_js_mut::walk_binding_property(self, property);
        property.shorthand &= property
            .value
            .get_binding_identifier()
            .is_some_and(|ident| property.key.is_specific_id(ident.name.as_str()));
    }

    /// `{ a } = b` becomes `{ a: renamed } = b`.
    fn visit_assignment_target_property(&mut self, property: &mut AssignmentTargetProperty<'a>) {
        if let AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(shorthand) = property
            && let Some(name) = self.new_name(&shorthand.binding)
        {
            let ctx = &mut *self.ctx;
            let (span, binding) = (shorthand.span, &shorthand.binding);
            let key = PropertyKey::new_static_identifier(binding.span, binding.name, ctx);
            let target = AssignmentTarget::new_assignment_target_identifier_with_reference_id(
                binding.span,
                name,
                binding.reference_id(),
                ctx,
            );
            let target = match shorthand.init.take() {
                Some(init) => AssignmentTargetMaybeDefault::new_assignment_target_with_default(
                    span, target, init, ctx,
                ),
                None => AssignmentTargetMaybeDefault::from(target),
            };
            // The reference and the default moved, so nothing is dropped.
            *property = AssignmentTargetProperty::new_assignment_target_property_property(
                span, key, target, ctx,
            );
            ctx.notice_change();
        }
        walk_js_mut::walk_assignment_target_property(self, property);
    }
}
