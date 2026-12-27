use oxc_ast::ast::*;
use oxc_ast_visit::Visit;
use oxc_syntax::symbol::SymbolId;
use oxc_traverse::BoundIdentifier;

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

    let mut rebinder = ClassReferencesRebinder { from: outer_symbol, to: inner_symbol, ctx };
    // Decorators are outside the class's scope
    if let Some(heritage) = &class.heritage {
        rebinder.visit_class_heritage(heritage);
    }
    rebinder.visit_class_body(&class.body);
}

/// Rebind references to a class expression's own name in an expression which has moved out of the
/// class, into the current scope. They now resolve to the outer binding of that name, if any.
/// `var C = class C { [f(C)] = 1; }` -> `var C = (_f = f(C), class C { ... });`
pub fn rebind_references_moved_out_of_class<'a>(
    expr: &Expression<'a>,
    class_name: &BoundIdentifier<'a>,
    ctx: &mut TraverseCtx<'a>,
) {
    let outer_symbol = ctx.scoping().find_binding(ctx.current_scope_id(), class_name.name);
    // For a class declaration, both are the same binding
    if let Some(outer_symbol) = outer_symbol
        && outer_symbol != class_name.symbol_id
    {
        ClassReferencesRebinder { from: class_name.symbol_id, to: outer_symbol, ctx }
            .visit_expression(expr);
    }
}

struct ClassReferencesRebinder<'a, 'ctx> {
    from: SymbolId,
    to: SymbolId,
    ctx: &'ctx mut TraverseCtx<'a>,
}

impl<'a> Visit<'a> for ClassReferencesRebinder<'a, '_> {
    fn visit_identifier_reference(&mut self, ident: &IdentifierReference<'a>) {
        let reference_id = ident.reference_id();
        if self.ctx.scoping().get_reference(reference_id).symbol_id() == Some(self.from) {
            self.ctx.rebind_reference(reference_id, ident.name, self.to);
        }
    }
}
