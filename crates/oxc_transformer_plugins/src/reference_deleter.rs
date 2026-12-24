use oxc_ast::ast::IdentifierReference;
use oxc_ast_visit::Visit;
use oxc_semantic::Scoping;

/// Delete the references of identifiers in a subtree which has been removed from the AST.
pub struct ReferenceDeleter<'s> {
    scoping: &'s mut Scoping,
}

impl<'s> ReferenceDeleter<'s> {
    pub fn new(scoping: &'s mut Scoping) -> Self {
        Self { scoping }
    }
}

impl<'a> Visit<'a> for ReferenceDeleter<'_> {
    fn visit_identifier_reference(&mut self, ident: &IdentifierReference<'a>) {
        let Some(reference_id) = ident.reference_id.get() else { return };
        match self.scoping.get_reference(reference_id).symbol_id() {
            Some(symbol_id) => self.scoping.delete_resolved_reference(symbol_id, reference_id),
            None => self.scoping.delete_root_unresolved_reference(ident.name, reference_id),
        }
    }
}
