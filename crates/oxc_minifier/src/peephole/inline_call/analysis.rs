//! Validate a candidate and record operand uses in JavaScript evaluation
//! order. Track which reads precede any effect, exception or conditional branch.

use oxc_ast::ast::*;
use oxc_syntax::{
    operator::BinaryOperator,
    precedence::{GetPrecedence, Precedence},
};

use super::{
    ArgumentOrder, MAX_NODES, Operand,
    cost::{Adjacent, binary_operands, literal_cost, logical_left, parens, precedence},
};
use crate::TraverseCtx;

pub(super) struct Analysis<'b, 'a> {
    pub(super) operands: [Operand; MAX_NODES],
    pub(super) reads: usize,
    pub(super) nodes: usize,
    pub(super) strict: bool,
    pub(super) syntax: usize,
    pub(super) eager: usize,
    pub(super) params: &'b FormalParameters<'a>,
}

impl<'a> Analysis<'_, 'a> {
    pub(super) fn argument_order(&self) -> ArgumentOrder {
        let operands = &self.operands[..self.reads];
        if self.reads == self.params.items.len()
            && self.reads <= self.eager
            && operands.iter().enumerate().all(|(i, op)| usize::from(op.index) == i)
        {
            return ArgumentOrder::Direct;
        }
        let used = operands.iter().fold(0, |mask, op| mask | (1 << op.index));
        ArgumentOrder::Check { used, eager: u8::try_from(self.eager).unwrap() }
    }

    pub(super) fn record(
        &mut self,
        expr: &Expression<'a>,
        parent: Precedence,
        ctx: &TraverseCtx<'a>,
    ) -> Option<()> {
        self.record_operand(expr, parent, Adjacent::None, ctx)
    }

    fn record_operand(
        &mut self,
        expr: &Expression<'a>,
        parent: Precedence,
        adjacent: Adjacent,
        ctx: &TraverseCtx<'a>,
    ) -> Option<()> {
        if self.nodes == MAX_NODES {
            return None;
        }
        self.nodes += 1;
        // In sloppy code user-defined coercions and getters can inspect Function.caller.
        match expr {
            Expression::Identifier(id) => {
                let symbol = ctx.scoping().get_reference(id.reference_id()).symbol_id()?;
                if !ctx.scoping().symbol_redeclarations(symbol).is_empty() {
                    return None;
                }
                let index = self.params.items.iter().position(|param| {
                    let BindingPattern::BindingIdentifier(id) = &param.pattern else {
                        return false;
                    };
                    id.symbol_id() == symbol
                })?;
                let index = u8::try_from(index).unwrap();
                if let Some(previous) =
                    self.operands[..self.reads].iter_mut().rfind(|op| op.index == index)
                {
                    previous.copy = true;
                }
                self.operands[self.reads] = Operand { index, copy: false, parent, adjacent };
                self.reads += 1;
                return Some(());
            }
            Expression::UnaryExpression(e)
                if !e.operator.is_delete()
                    && !e.operator.is_typeof()
                    && (self.strict
                        || !(e.operator.is_arithmetic() || e.operator.is_bitwise())) =>
            {
                self.record_operand(
                    &e.argument,
                    Precedence::Exponentiation,
                    e.operator.into(),
                    ctx,
                )?;
                self.syntax += e.operator.as_str().len() + usize::from(e.operator.is_keyword());
            }
            Expression::BinaryExpression(e)
                if self.strict
                    || matches!(
                        e.operator,
                        BinaryOperator::StrictEquality | BinaryOperator::StrictInequality
                    ) =>
            {
                let (left, right) = binary_operands(e.operator);
                self.record(&e.left, left, ctx)?;
                self.record_operand(&e.right, right, e.operator.into(), ctx)?;
                self.syntax += e.operator.as_str().len() + 2 * usize::from(e.operator.is_keyword());
            }
            Expression::StaticMemberExpression(e) if self.strict && !e.optional => {
                self.record_operand(&e.object, Precedence::Postfix, Adjacent::Dot, ctx)?;
                self.syntax += 1 + e.property.name.len();
            }
            Expression::ComputedMemberExpression(e) if self.strict && !e.optional => {
                self.record(&e.object, Precedence::Postfix, ctx)?;
                self.record(&e.expression, Precedence::Lowest, ctx)?;
                self.syntax += 2;
            }
            Expression::LogicalExpression(e) => {
                self.record(&e.left, logical_left(e.operator), ctx)?;
                // Argument evaluation cannot move into a branch that may be skipped.
                self.eager = self.eager.min(self.reads);
                self.record(&e.right, e.operator.precedence(), ctx)?;
                self.syntax += e.operator.as_str().len();
            }
            Expression::ConditionalExpression(e) => {
                self.record(&e.test, Precedence::Conditional, ctx)?;
                self.eager = self.eager.min(self.reads);
                self.record(&e.consequent, Precedence::Comma, ctx)?;
                self.record(&e.alternate, Precedence::Comma, ctx)?;
                self.syntax += 2;
            }
            _ => self.syntax += literal_cost(expr)?,
        }
        // A coercion or exception here must not precede a later argument.
        // For example, a & ~b consumes both arguments before ~, but ~a & b does not.
        if !expr.is_literal() {
            self.eager = self.eager.min(self.reads);
        }
        self.syntax += parens(precedence(expr), parent) + adjacent.space(expr);
        Some(())
    }
}
