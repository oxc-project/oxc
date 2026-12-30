//! Estimate printed bytes after substitution, including grouping and token separation.

use oxc_ast::ast::*;
use oxc_ecmascript::{constant_evaluation::ConstantValue, with_number_literal};
use oxc_syntax::{
    operator::{BinaryOperator, LogicalOperator, UnaryOperator, UpdateOperator},
    precedence::{GetPrecedence, Precedence},
};

use super::{ArgumentMask, InlineFunction, Operand, PeepholeOptimizations, Source};
use crate::{TraverseCtx, generated::ancestor::Ancestor, literal_size};

pub(super) fn literal_cost(expr: &Expression<'_>) -> Option<usize> {
    match expr {
        Expression::NumericLiteral(n) => literal_size::finite_number(n.value),
        Expression::StringLiteral(s) if s.value.len() <= 64 => {
            literal_size::constant_upper_bound(&ConstantValue::String(s.value))
        }
        Expression::BooleanLiteral(_) => Some(literal_size::BOOLEAN),
        Expression::NullLiteral(_) => Some(literal_size::NULL),
        _ => None,
    }
}

// Assume one byte for the mangled callee. Argument expressions that are
// emitted once cancel out, leaving just the parentheses and separators.
pub(super) fn call_syntax(arity: usize) -> usize {
    "f()".len() + arity.saturating_sub(1)
}

// Each parameter binding and each read costs one byte after mangling.
pub(super) fn declaration_cost(
    arity: usize,
    reads: usize,
    syntax: usize,
    initializer: bool,
) -> usize {
    let header = if initializer {
        // The declarator can share a keyword with its neighbours. A function
        // expression might still be shortened to an arrow on a later pass.
        ",f=".len() + "=>".len() + if arity == 1 { 0 } else { 2 }
    } else {
        "function f(){return}".len()
    };
    header + arity + reads + arity.saturating_sub(1) + syntax
}

impl<'a> InlineFunction<'a> {
    pub(super) fn copy_cost(&self, call: &CallExpression<'a>) -> Option<usize> {
        if matches!(self.order, super::ArgumentOrder::Direct) {
            return Some(0);
        }
        let mut cost = 0;
        for operand in self.operands {
            if operand.copy
                && let Source::Argument(index) = operand.source
            {
                cost += match &call.arguments[usize::from(index)] {
                    Argument::Identifier(_) => 1,
                    arg => literal_cost(arg.to_expression())?,
                };
            }
        }
        Some(cost)
    }

    pub(super) fn replacement_cost(
        &self,
        call: &CallExpression<'a>,
        effects: ArgumentMask,
        ctx: &TraverseCtx<'a>,
    ) -> usize {
        let mut cost = self.syntax;
        for &Operand { source, parent, adjacent, .. } in self.operands {
            let Source::Argument(index) = source else { continue };
            if parent != Precedence::Lowest {
                let arg = call.arguments[usize::from(index)].to_expression();
                cost += parens(argument_precedence(arg, ctx), parent) + adjacent.space(arg);
            }
        }
        if !effects.is_empty() || matches!(self.body, Expression::SequenceExpression(_)) {
            return cost + effects.count() + 2;
        }
        let result = match self.body {
            Expression::Identifier(_) => {
                let Source::Argument(index) = self.operands[0].source else {
                    let indirect = matches!(ctx.parent(), Ancestor::UnaryExpressionArgument(p)
                        if p.operator().is_delete() || (p.operator().is_typeof()
                            && matches!(self.operands[0].source, Source::Global(_))));
                    return cost + usize::from(indirect) * "(0,)".len();
                };
                let arg = call.arguments[usize::from(index)].to_expression();
                if PeepholeOptimizations::should_keep_indirect_access(arg, ctx) {
                    return "(0,)".len();
                }
                argument_precedence(arg, ctx)
            }
            Expression::StaticMemberExpression(_)
            | Expression::ComputedMemberExpression(_)
            | Expression::ChainExpression(_) => {
                if matches!(
                    ctx.parent(),
                    Ancestor::CallExpressionCallee(_)
                        | Ancestor::TaggedTemplateExpressionTag(_)
                        | Ancestor::DecoratorExpression(_)
                ) || matches!(ctx.parent(), Ancestor::UnaryExpressionArgument(p) if p.operator().is_delete())
                {
                    cost += "(0,)".len();
                }
                precedence(self.body)
            }
            Expression::NumericLiteral(n) if matches!(ctx.parent(), Ancestor::StaticMemberExpressionObject(p) if !p.optional()) =>
            {
                cost += dot_space(n.value);
                precedence(self.body)
            }
            expr => precedence(expr),
        };
        let parent = match ctx.parent() {
            Ancestor::LogicalExpressionLeft(p) => logical_left(*p.operator()),
            Ancestor::LogicalExpressionRight(p) => p.operator().precedence(),
            Ancestor::ConditionalExpressionTest(_) => Precedence::Conditional,
            Ancestor::BinaryExpressionLeft(p) => binary_operands(*p.operator()).0,
            Ancestor::BinaryExpressionRight(p) => binary_operands(*p.operator()).1,
            Ancestor::UnaryExpressionArgument(_) => Precedence::Exponentiation,
            Ancestor::AwaitExpressionArgument(_) => Precedence::Prefix,
            Ancestor::NewExpressionCallee(_) => Precedence::Call,
            Ancestor::CallExpressionCallee(_)
            | Ancestor::StaticMemberExpressionObject(_)
            | Ancestor::ComputedMemberExpressionObject(_)
            | Ancestor::PrivateFieldExpressionObject(_)
            | Ancestor::ClassHeritageExpression(_)
            | Ancestor::DecoratorExpression(_)
            | Ancestor::TaggedTemplateExpressionTag(_) => Precedence::Postfix,
            _ => Precedence::Lowest,
        };
        cost + parens(result, parent)
    }
}

// Match the operand thresholds in the binary expression printer. The base
// of ** must be an UpdateExpression, so even a unary base needs parentheses.
pub(super) fn binary_operands(op: BinaryOperator) -> (Precedence, Precedence) {
    if op == BinaryOperator::Exponential {
        (Precedence::Prefix, op.lower_precedence())
    } else {
        (op.lower_precedence(), op.precedence())
    }
}

pub(super) fn logical_left(op: LogicalOperator) -> Precedence {
    if op == LogicalOperator::Coalesce { op.precedence() } else { op.lower_precedence() }
}

fn argument_precedence(expr: &Expression<'_>, ctx: &TraverseCtx<'_>) -> Precedence {
    // Normalize prices the outer call before a nested helper has been replaced.
    // Use its projected result without walking the nested call tree.
    if let Expression::CallExpression(call) = expr
        && let Expression::Identifier(id) = &call.callee
        && let Some(symbol) = ctx.scoping().get_reference(id.reference_id()).symbol_id()
        && let Some(plan) = ctx.state.symbols.inline_functions.get(&symbol)
    {
        return if matches!(plan.body, Expression::Identifier(_)) {
            Precedence::Lowest
        } else {
            precedence(plan.body)
        };
    }
    precedence(expr)
}

pub(super) fn parens(child: Precedence, parent: Precedence) -> usize {
    let mixed_coalescing = matches!(
        (child, parent),
        (Precedence::LogicalAnd | Precedence::LogicalOr, Precedence::NullishCoalescing)
    );
    if child <= parent || mixed_coalescing { 2 } else { 0 }
}

pub(super) fn precedence(expr: &Expression<'_>) -> Precedence {
    match expr {
        Expression::BooleanLiteral(_) => Precedence::Prefix,
        Expression::NumericLiteral(n) if n.value.is_sign_negative() => Precedence::Prefix,
        Expression::ChainExpression(_) => Precedence::Postfix,
        Expression::NewExpression(e) if e.arguments.is_empty() => Precedence::Postfix,
        Expression::ArrowFunctionExpression(_) => Precedence::Assign,
        Expression::SequenceExpression(_)
        | Expression::AssignmentExpression(_)
        | Expression::YieldExpression(_)
        | Expression::ConditionalExpression(_)
        | Expression::LogicalExpression(_)
        | Expression::BinaryExpression(_)
        | Expression::UnaryExpression(_)
        | Expression::AwaitExpression(_)
        | Expression::UpdateExpression(_)
        | Expression::NewExpression(_)
        | Expression::CallExpression(_) => expr.precedence(),
        _ => Precedence::Member,
    }
}

// Even without parentheses, two tokens may need a separating space after
// substitution, as in `1 .length`, `x+ +y` or `- --x`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Adjacent {
    None,
    Dot,
    Plus,
    Minus,
}

impl From<BinaryOperator> for Adjacent {
    fn from(op: BinaryOperator) -> Self {
        match op {
            BinaryOperator::Addition => Self::Plus,
            BinaryOperator::Subtraction => Self::Minus,
            _ => Self::None,
        }
    }
}

impl From<UnaryOperator> for Adjacent {
    fn from(op: UnaryOperator) -> Self {
        match op {
            UnaryOperator::UnaryPlus => Self::Plus,
            UnaryOperator::UnaryNegation => Self::Minus,
            _ => Self::None,
        }
    }
}

impl From<UpdateOperator> for Adjacent {
    fn from(op: UpdateOperator) -> Self {
        match op {
            UpdateOperator::Increment => Self::Plus,
            UpdateOperator::Decrement => Self::Minus,
        }
    }
}

impl Adjacent {
    pub(super) fn space(self, expr: &Expression<'_>) -> usize {
        match self {
            Self::None => 0,
            Self::Dot => match expr {
                Expression::NumericLiteral(n) => dot_space(n.value),
                _ => 0,
            },
            Self::Plus | Self::Minus => usize::from(match expr {
                Expression::NumericLiteral(n) => self == Self::Minus && n.value.is_sign_negative(),
                Expression::UnaryExpression(e) => self == Self::from(e.operator),
                Expression::UpdateExpression(e) => e.prefix && self == Self::from(e.operator),
                _ => false,
            }),
        }
    }
}

fn dot_space(value: f64) -> usize {
    usize::from(
        value.is_sign_positive()
            && value.is_finite()
            && with_number_literal(value, |s| s.bytes().all(|b| b.is_ascii_digit())),
    )
}
