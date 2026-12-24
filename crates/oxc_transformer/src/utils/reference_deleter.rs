use oxc_ast::ast::{Expression, IdentifierReference};
use oxc_ast_visit::Visit;
use oxc_syntax::reference::ReferenceFlags;

use crate::context::TraverseCtx;

/// Delete the references in `expr`, which is being removed from the AST.
pub fn delete_references_in_expression<'a>(expr: &Expression<'a>, ctx: &mut TraverseCtx<'a>) {
    ReferenceDeleter { ctx }.visit_expression(expr);
}

/// Visitor which deletes all references in an expression that's removed from the AST.
struct ReferenceDeleter<'a, 'ctx> {
    ctx: &'ctx mut TraverseCtx<'a>,
}

impl<'a> Visit<'a> for ReferenceDeleter<'a, '_> {
    fn visit_identifier_reference(&mut self, ident: &IdentifierReference<'a>) {
        let Some(reference_id) = ident.reference_id.get() else { return };

        if self.ctx.state.source_type.is_typescript() {
            // TypeScript must still count this as a use when it removes unused imports.
            // It deletes the reference after that, along with all type references.
            let flags = self.ctx.scoping_mut().get_reference_mut(reference_id).flags_mut();
            if flags.is_value() {
                *flags = ReferenceFlags::ValueAsType;
            }
        } else {
            self.ctx.delete_reference_for_identifier(ident);
        }
    }
}
