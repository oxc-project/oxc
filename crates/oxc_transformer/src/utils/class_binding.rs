use oxc_ast::ast::*;
use oxc_ast_visit::Visit;
use oxc_syntax::symbol::SymbolId;

use crate::context::TraverseCtx;

/// Rebind references to `outer_symbol` within the scope of `class` to `inner_symbol`.
///
/// For use when a class declaration becomes a class expression assigned to a variable of the same
/// name. References inside the class now resolve to the class expression's own binding.
/// `class C { static x = C; }` -> `var C = class C { static x = C; }`
pub fn rebind_class_references<'a>(
    class: &Class<'a>,
    outer_symbol: SymbolId,
    inner_symbol: SymbolId,
    ctx: &mut TraverseCtx<'a>,
) {
    if ctx.scoping().get_resolved_reference_ids(outer_symbol).is_empty() {
        return;
    }

    let mut rebinder = ClassReferencesRebinder { outer_symbol, inner_symbol, ctx };
    // Decorators are outside the class's scope
    if let Some(heritage) = &class.heritage {
        rebinder.visit_class_heritage(heritage);
    }
    rebinder.visit_class_body(&class.body);
}

struct ClassReferencesRebinder<'a, 'ctx> {
    outer_symbol: SymbolId,
    inner_symbol: SymbolId,
    ctx: &'ctx mut TraverseCtx<'a>,
}

impl<'a> Visit<'a> for ClassReferencesRebinder<'a, '_> {
    fn visit_identifier_reference(&mut self, ident: &IdentifierReference<'a>) {
        let reference_id = ident.reference_id();
        if self.ctx.scoping().get_reference(reference_id).symbol_id() == Some(self.outer_symbol) {
            self.ctx.rebind_reference(reference_id, ident.name, self.inner_symbol);
        }
    }
}
