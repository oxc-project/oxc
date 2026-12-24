use oxc_allocator::{CloneIn, GetAllocator};
use oxc_ast::{ast::*, builder::AstBuild};
use oxc_ast_visit::{VisitJsMut, walk_js_mut};
use oxc_span::{GetSpanMut, Span};

use super::InlineFunction;
use crate::TraverseCtx;

impl<'a> InlineFunction<'a> {
    pub(super) fn expand(
        call: &mut CallExpression<'a>,
        body: &'a Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Expression<'a> {
        let span = call.span;
        let mut result = body.clone_in(ctx.allocator());
        {
            let mut substitute = Substitute { args: call.arguments.drain(..), span, ctx };
            substitute.visit_expression(&mut result);
            debug_assert!(substitute.args.next().is_none());
        }
        result
    }
}

// The analysis accepts only parameter reads, once each in evaluation order.
// Stop at each argument so its existing node and reference IDs stay intact.
struct Substitute<'b, 'a, I> {
    args: I,
    span: Span,
    ctx: &'b TraverseCtx<'a>,
}

impl<'a, I: Iterator<Item = Argument<'a>>> VisitJsMut<'a> for Substitute<'_, 'a, I> {
    fn visit_expression(&mut self, expr: &mut Expression<'a>) {
        if matches!(expr, Expression::Identifier(_)) {
            *expr = self.args.next().unwrap().into_expression();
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
