//! Expand a detached template. Move each argument on its final use and mint
//! fresh semantic references for all other identifiers in the new subtree.

use oxc_allocator::{ArenaVec, CloneIn, GetAllocator, TakeIn};
use oxc_ast::{ast::*, builder::AstBuild};
use oxc_ast_visit::{VisitJsMut, walk_js_mut};
use oxc_span::{GetSpanMut, Span};
use oxc_syntax::symbol::SymbolId;

use super::{Access, InlineFunction, Operand, Parameters, PeepholeOptimizations, Source};
use crate::TraverseCtx;

impl<'a> InlineFunction<'a> {
    pub(super) fn expand(
        call: &mut CallExpression<'a>,
        body: &'a Expression<'a>,
        params: Parameters<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let span = call.span;
        if params.rest {
            let elements = ArenaVec::from_iter_in(
                call.arguments.drain(params.arity - 1..).map(ArrayExpressionElement::from),
                ctx,
            );
            call.arguments.push(Argument::new_array_expression(span, elements, ctx));
        }
        let mut result = body.clone_in(ctx.allocator());
        {
            let mut substitute =
                Substitute { args: &mut call.arguments, reads: params.reads.iter(), span, ctx };
            substitute.visit_expression(&mut result);
            debug_assert!(substitute.reads.next().is_none());
        }
        result
    }
}

struct Substitute<'b, 'a> {
    args: &'b mut [Argument<'a>],
    reads: std::slice::Iter<'a, Operand<'a>>,
    span: Span,
    ctx: &'b mut TraverseCtx<'a>,
}

impl<'a> Substitute<'_, 'a> {
    fn restore_capture(
        &mut self,
        id: &mut IdentifierReference<'a>,
        symbol: SymbolId,
        access: Access,
    ) {
        let name = self.ctx.scoping().symbol_ident(symbol);
        if name != id.name {
            id.name = name.clone_in(self.ctx.allocator());
        }
        self.ctx.state.symbols.seen_references.set_bit(symbol.index());
        id.span = self.span;
        id.set_node_id(self.ctx.ast.node_id());
        let reference = match access {
            Access::Read => self.ctx.create_read_reference(id.name, Some(symbol)),
            Access::Write | Access::ReadWrite => {
                self.ctx.create_write_reference(id.name, symbol, access == Access::ReadWrite)
            }
            Access::MemberWrite => self.ctx.create_member_write_reference(id.name, symbol),
        };
        id.reference_id.set(Some(reference));
    }
}

impl<'a> VisitJsMut<'a> for Substitute<'_, 'a> {
    fn visit_expression(&mut self, expr: &mut Expression<'a>) {
        if let Expression::Identifier(id) = expr {
            let read = self.reads.next().unwrap();
            let index = match read.source {
                Source::Argument(index) => index,
                Source::Global(name) => {
                    *expr = self.ctx.new_read_identifier(self.span, name, None);
                    return;
                }
                Source::Capture(symbol, access) => {
                    self.restore_capture(id, symbol, access);
                    return;
                }
            };
            let Some(arg) = self.args.get_mut(index) else {
                *expr = Expression::new_void_0(self.span, self.ctx);
                return;
            };
            let arg = arg.to_expression_mut();
            *expr = if !read.copy {
                arg.take_in(self.ctx)
            } else if let Expression::Identifier(id) = arg {
                let symbol = self.ctx.scoping().get_reference(id.reference_id()).symbol_id();
                self.ctx.new_read_identifier(id.span, id.name, symbol)
            } else {
                let literal = arg.clone_in(self.ctx.allocator());
                literal.set_node_id(self.ctx.ast.node_id());
                literal
            };
            if read.adjacent.needs_indirection(expr, self.ctx) {
                *expr = PeepholeOptimizations::preserve_indirect_access(
                    self.span,
                    expr.take_in(self.ctx),
                    self.ctx,
                );
            }
            return;
        }
        expr.set_node_id(self.ctx.ast.node_id());
        *expr.span_mut() = self.span;
        walk_js_mut::walk_expression(self, expr);
    }

    fn visit_simple_assignment_target(&mut self, target: &mut SimpleAssignmentTarget<'a>) {
        match target {
            SimpleAssignmentTarget::AssignmentTargetIdentifier(id) => {
                let Source::Capture(symbol, access) = self.reads.next().unwrap().source else {
                    unreachable!()
                };
                self.restore_capture(id, symbol, access);
            }
            SimpleAssignmentTarget::StaticMemberExpression(member) => {
                member.set_node_id(self.ctx.ast.node_id());
                member.span = self.span;
                self.visit_static_member_expression(member);
            }
            _ => unreachable!(),
        }
    }

    fn visit_chain_element(&mut self, element: &mut ChainElement<'a>) {
        element.set_node_id(self.ctx.ast.node_id());
        *element.span_mut() = self.span;
        walk_js_mut::walk_chain_element(self, element);
    }

    fn visit_template_element(&mut self, element: &mut TemplateElement<'a>) {
        element.set_node_id(self.ctx.ast.node_id());
        element.span = self.span;
    }

    fn visit_spread_element(&mut self, element: &mut SpreadElement<'a>) {
        element.set_node_id(self.ctx.ast.node_id());
        element.span = self.span;
        walk_js_mut::walk_spread_element(self, element);
    }

    fn visit_object_property(&mut self, prop: &mut ObjectProperty<'a>) {
        prop.set_node_id(self.ctx.ast.node_id());
        prop.span = self.span;
        prop.shorthand = false;
        walk_js_mut::walk_object_property(self, prop);
    }

    fn visit_identifier_name(&mut self, id: &mut IdentifierName<'a>) {
        id.set_node_id(self.ctx.ast.node_id());
        id.span = self.span;
    }
}
