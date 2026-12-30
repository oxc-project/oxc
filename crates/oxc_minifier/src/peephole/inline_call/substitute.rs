use oxc_allocator::{ArenaVec, CloneIn, GetAllocator, TakeIn};
use oxc_ast::{ast::*, builder::AstBuild};
use oxc_ast_visit::{VisitJsMut, walk_js_mut};
use oxc_span::{GetSpanMut, Span};
use oxc_str::Ident;
use oxc_syntax::symbol::SymbolId;

use super::{CallPlan, Operand, Source};
use crate::TraverseCtx;

impl<'a> CallPlan<'a> {
    pub(super) fn expand(
        &self,
        call: &mut CallExpression<'a>,
        locals: &[(Ident<'a>, SymbolId)],
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let span = call.span;
        let mut sequence = ArenaVec::new_in(ctx);
        let prefix = self.arguments.saved.union(self.arguments.effects);
        if !prefix.is_empty() {
            sequence.reserve_exact(prefix.count() + 1);
            let mut slots = locals.iter();
            for (index, arg) in call.arguments.iter_mut().enumerate() {
                if !prefix.contains(index) {
                    continue;
                }
                let arg = arg.to_expression_mut();
                let value = arg.take_in(ctx);
                if self.arguments.saved.contains(index) {
                    let &(name, binding) = slots.next().unwrap();
                    sequence.push(ctx.new_local_assignment(span, name, binding, value));
                    *arg = ctx.new_read_identifier(span, name, Some(binding));
                } else {
                    sequence.push(value);
                }
            }
        }
        let mut result = self.body.clone_in(ctx.allocator());
        {
            let mut substitute =
                Substitute { args: &mut call.arguments, operands: self.operands.iter(), span, ctx };
            substitute.visit_expression(&mut result);
            debug_assert!(substitute.operands.next().is_none());
        }
        if sequence.is_empty() {
            return result;
        }
        sequence.push(result);
        Expression::new_sequence_expression(span, sequence, ctx)
    }
}

struct Substitute<'b, 'a> {
    args: &'b mut [Argument<'a>],
    operands: std::slice::Iter<'b, Operand<'a>>,
    span: Span,
    ctx: &'b mut TraverseCtx<'a>,
}

impl<'a> VisitJsMut<'a> for Substitute<'_, 'a> {
    fn visit_expression(&mut self, expr: &mut Expression<'a>) {
        if let Expression::Identifier(id) = expr {
            let Source::Argument(index) = self.operands.as_slice()[0].source else {
                self.visit_identifier_reference(id);
                return;
            };
            let operand = self.operands.next().unwrap();
            let arg = self.args[usize::from(index)].to_expression_mut();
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
        if let Expression::StaticMemberExpression(member) = expr {
            self.visit_static_member_expression(member);
            return;
        }
        expr.set_node_id(self.ctx.ast.node_id());
        *expr.span_mut() = self.span;
        walk_js_mut::walk_expression(self, expr);
    }

    fn visit_identifier_reference(&mut self, id: &mut IdentifierReference<'a>) {
        let reference = match self.operands.next().unwrap().source {
            Source::Capture(symbol, flags) => {
                self.ctx.state.symbols.seen_references.set_bit(symbol.index());
                id.name = self.ctx.scoping().symbol_ident(symbol).clone_in(self.ctx.allocator());
                self.ctx.create_reference(id.name, Some(symbol), flags)
            }
            Source::Global(name) => self.ctx.create_read_reference(name, None),
            Source::Argument(_) => unreachable!(),
        };
        id.span = self.span;
        id.set_node_id(self.ctx.ast.node_id());
        id.reference_id.set(Some(reference));
    }

    fn visit_static_member_expression(&mut self, member: &mut StaticMemberExpression<'a>) {
        member.set_node_id(self.ctx.ast.node_id());
        member.span = self.span;
        walk_js_mut::walk_static_member_expression(self, member);
    }

    fn visit_identifier_name(&mut self, id: &mut IdentifierName<'a>) {
        id.set_node_id(self.ctx.ast.node_id());
        id.span = self.span;
    }
}

pub(super) fn expand_statements<'a>(
    body: &[Statement<'a>],
    operands: &[Operand<'a>],
    call: &mut CallExpression<'a>,
    output: &mut ArenaVec<'a, Statement<'a>>,
    ctx: &mut TraverseCtx<'a>,
) {
    let span = call.span;
    let mut sub = Substitute { args: &mut call.arguments, operands: operands.iter(), span, ctx };
    for stmt in body {
        output.push(match stmt {
            Statement::IfStatement(guard) => {
                let Statement::ThrowStatement(throw) = &guard.consequent else { unreachable!() };
                let mut test = guard.test.clone_in(sub.ctx.allocator());
                let mut value = throw.argument.clone_in(sub.ctx.allocator());
                sub.visit_expression(&mut test);
                sub.visit_expression(&mut value);
                let throw = Statement::new_throw_statement(span, value, sub.ctx);
                Statement::new_if_statement(span, test, throw, None, sub.ctx)
            }
            Statement::ExpressionStatement(effect) => {
                let mut expr = effect.expression.clone_in(sub.ctx.allocator());
                sub.visit_expression(&mut expr);
                Statement::new_expression_statement(span, expr, sub.ctx)
            }
            _ => unreachable!(),
        });
    }
    debug_assert!(sub.operands.next().is_none());
}
