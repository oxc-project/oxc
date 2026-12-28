use oxc_allocator::{CloneIn, GetAllocator, TakeIn};
use oxc_ast::{ast::*, builder::AstBuild};
use oxc_ast_visit::{VisitJsMut, walk_js_mut};
use oxc_span::{GetSpanMut, Span};

use super::{InlineFunction, Operand};
use crate::TraverseCtx;

impl<'a> InlineFunction<'a> {
    pub(super) fn expand(
        call: &mut CallExpression<'a>,
        body: &'a Expression<'a>,
        operands: &[Operand],
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let span = call.span;
        let mut result = body.clone_in(ctx.allocator());
        {
            let mut substitute =
                Substitute { args: &mut call.arguments, operands: operands.iter(), span, ctx };
            substitute.visit_expression(&mut result);
            debug_assert!(substitute.operands.next().is_none());
        }
        result
    }
}

struct Substitute<'b, 'a> {
    args: &'b mut [Argument<'a>],
    operands: std::slice::Iter<'b, Operand>,
    span: Span,
    ctx: &'b mut TraverseCtx<'a>,
}

impl<'a> VisitJsMut<'a> for Substitute<'_, 'a> {
    fn visit_expression(&mut self, expr: &mut Expression<'a>) {
        if matches!(expr, Expression::Identifier(_)) {
            let operand = self.operands.next().unwrap();
            let arg = self.args[usize::from(operand.index)].to_expression_mut();
            *expr = if !operand.copy {
                arg.take_in(self.ctx)
            } else if let Expression::Identifier(id) = arg {
                let symbol = self.ctx.scoping().get_reference(id.reference_id()).symbol_id();
                self.ctx.new_read_identifier(id.span, id.name, symbol)
            } else {
                let literal = arg.clone_in(self.ctx.allocator());
                literal.set_node_id(self.ctx.ast.node_id());
                literal
            };
            return;
        }
        expr.set_node_id(self.ctx.ast.node_id());
        *expr.span_mut() = self.span;
        walk_js_mut::walk_expression(self, expr);
    }

    fn visit_identifier_name(&mut self, id: &mut IdentifierName<'a>) {
        id.set_node_id(self.ctx.ast.node_id());
        id.span = self.span;
    }
}
