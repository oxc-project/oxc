//! Estimate printed bytes after substitution, including grouping, token
//! separation, and the cost of copying arguments read more than once.

use oxc_ast::ast::*;
use oxc_ecmascript::{constant_evaluation::ConstantValue, with_number_literal};
use oxc_syntax::{
    operator::{BinaryOperator, LogicalOperator, UnaryOperator, UpdateOperator},
    precedence::{GetPrecedence, Precedence},
};

use super::{InlineFunction, Operand, PeepholeOptimizations, Source, arguments::ArgumentPlan};
use crate::{TraverseCtx, generated::ancestor::Ancestor, literal_size};

pub(super) fn literal_cost(expr: &Expression<'_>) -> Option<usize> {
    match expr {
        Expression::NumericLiteral(n) => literal_size::finite_number(n.value),
        Expression::StringLiteral(s) if s.value.len() <= 64 => {
            literal_size::constant_upper_bound(&ConstantValue::String(s.value))
        }
        Expression::BigIntLiteral(n) if n.value.len() <= 64 => Some(n.value.len() + 1),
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

// Each binding and each read costs one byte after mangling.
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

pub(super) struct CallCost {
    original: usize,
    replacement: usize,
}

impl CallCost {
    pub(super) fn shrinks(&self) -> bool {
        self.replacement < self.original
    }

    pub(super) fn growth(&self) -> usize {
        self.replacement.saturating_sub(self.original)
    }
}

impl<'a> InlineFunction<'a> {
    pub(super) fn direct_cost(
        &self,
        call: &CallExpression<'a>,
        arguments: &ArgumentPlan,
        ctx: &TraverseCtx<'a>,
    ) -> CallCost {
        // Extra commas between rest arguments survive in the new array.
        let arity = if self.params.rest {
            call.arguments.len().min(self.params.arity)
        } else {
            call.arguments.len()
        };
        let replacement = if arguments.effects != 0 {
            self.replacement_cost(call, ctx) + arguments.copies + arguments.effects + 2
        } else if self.folds_to_boolean(call, ctx) {
            // A boolean prints as !0 or !1, at worst with parentheses.
            // Discount the literal arguments that disappear in the fold.
            4usize.saturating_sub(call.arguments.len())
        } else {
            self.replacement_cost(call, ctx) + arguments.copies
        };
        CallCost { original: call_syntax(arity), replacement }
    }

    // Price the result of constant folding without constructing a speculative
    // tree or evaluating identifiers in the detached snapshot.
    fn folds_to_boolean(&self, call: &CallExpression<'a>, ctx: &TraverseCtx<'a>) -> bool {
        let Expression::BinaryExpression(binary) = self.body else { return false };
        if self.params.captures
            || self.params.rest
            || !(binary.operator.is_equality() || binary.operator.is_compare())
            || call.arguments.iter().any(|arg| {
                !arg.to_expression().is_literal() || stable_argument_cost(arg, ctx).is_none()
            })
        {
            return false;
        }
        let mut reads = self.params.reads.iter();
        let mut operand = |expr: &'a Expression<'a>| {
            if expr.is_identifier_reference() {
                let Source::Argument(index) = reads.next()?.source else { return None };
                call.arguments.get(index).map(Argument::to_expression)
            } else {
                expr.is_literal().then_some(expr)
            }
        };
        let (Some(left), Some(right)) = (operand(&binary.left), operand(&binary.right)) else {
            return false;
        };
        matches!(
            ctx.eval_binary_operation(binary.operator, left, right),
            Some(ConstantValue::Boolean(_))
        )
    }

    fn replacement_cost(&self, call: &CallExpression<'a>, ctx: &TraverseCtx<'a>) -> usize {
        let mut cost = self.syntax;
        // The expression statement pass strips the synthetic void, including
        // any parentheses required only by its unary operand.
        if let Expression::UnaryExpression(unary) = self.body
            && unary.operator.is_void()
            && matches!(ctx.parent(), Ancestor::ExpressionStatementExpression(_))
        {
            cost = cost.saturating_sub(void_cost(&unary.argument));
        }
        if matches!(self.body, Expression::ObjectExpression(_))
            && matches!(
                ctx.parent(),
                Ancestor::ArrowFunctionExpressionBody(_)
                    | Ancestor::ExpressionStatementExpression(_)
            )
        {
            cost += 2;
        }
        for &Operand { source, parent, adjacent, .. } in self.params.reads {
            let Source::Argument(index) = source else {
                cost += 1;
                continue;
            };
            if self.params.rest && index + 1 == self.params.arity {
                cost += 2;
                continue;
            }
            let Some(arg) = call.arguments.get(index) else {
                cost += "void 0".len() + parens(Precedence::Prefix, parent);
                continue;
            };
            if parent != Precedence::Lowest {
                let arg = arg.to_expression();
                cost += parens(argument_precedence(arg, ctx), parent) + adjacent.space(arg);
                if adjacent.needs_indirection(arg, ctx) {
                    cost += "(0,)".len();
                }
            }
        }
        let result = match self.body {
            Expression::Identifier(_) if self.params.rest => Precedence::Member,
            Expression::Identifier(_) => {
                let Source::Argument(index) = self.params.reads[0].source else {
                    return cost
                        + if matches!(ctx.parent(), Ancestor::UnaryExpressionArgument(p) if p.operator().is_delete() || (p.operator().is_typeof() && matches!(self.params.reads[0].source, Source::Global(_))))
                        {
                            "(0,)".len()
                        } else {
                            0
                        };
                };
                let Some(arg) = call.arguments.get(index) else {
                    return cost + 2;
                };
                let arg = arg.to_expression();
                if PeepholeOptimizations::should_keep_indirect_access(arg, ctx) {
                    return "(0,)".len();
                }
                argument_precedence(arg, ctx)
            }
            expr if expr.get_member_expr().is_some() => {
                if matches!(
                    ctx.parent(),
                    Ancestor::CallExpressionCallee(_)
                        | Ancestor::TaggedTemplateExpressionTag(_)
                        | Ancestor::DecoratorExpression(_)
                ) || matches!(ctx.parent(), Ancestor::UnaryExpressionArgument(p) if p.operator().is_delete())
                {
                    cost += "(0,)".len();
                }
                precedence(expr)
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
            // A single-use declaration is often folded into a following
            // member access. Account for possible grouping at its destination.
            Ancestor::VariableDeclaratorInit(decl)
                if let BindingPattern::BindingIdentifier(id) = decl.id()
                    && ctx.state.symbols.references(id.symbol_id()).has_single_read() =>
            {
                Precedence::Postfix
            }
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

pub(super) fn void_cost(expr: &Expression<'_>) -> usize {
    if precedence(expr) <= Precedence::Exponentiation { "void()".len() } else { "void ".len() }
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
    Typeof,
    Callee,
    NamedEvaluation,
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
            UnaryOperator::Typeof => Self::Typeof,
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
    // A parameter read produces a value even when its argument was a
    // reference. Substitution must not bind a receiver or form direct eval.
    pub(super) fn needs_indirection<'a>(self, arg: &Expression<'a>, ctx: &TraverseCtx<'a>) -> bool {
        match self {
            Self::Typeof => {
                matches!(arg, Expression::Identifier(id) if ctx.is_global_reference(id))
            }
            Self::Callee => arg.get_member_expr().is_some() || arg.is_specific_id("eval"),
            _ => false,
        }
    }

    pub(super) fn space(self, expr: &Expression<'_>) -> usize {
        match self {
            Self::None | Self::Typeof | Self::Callee | Self::NamedEvaluation => 0,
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

pub(super) fn stable_argument_cost<'a>(arg: &Argument<'a>, ctx: &TraverseCtx<'a>) -> Option<usize> {
    match arg {
        Argument::Identifier(_) => {
            let (_, symbol) = PeepholeOptimizations::stable_argument_binding(arg, ctx)?;
            // A single-use initializer can be substituted before this plan
            // runs. It may then require a temporary to preserve its effects.
            if ctx.state.symbols.references(symbol).has_single_read()
                && ctx.state.symbols.value(symbol).is_some()
            {
                return None;
            }
            (ctx.current_scope_flags().is_strict_mode()
                && !ctx.current_scope_flags().contains_direct_eval()
                && PeepholeOptimizations::is_initialized_local(symbol, ctx))
            .then_some(1)
        }
        _ => literal_cost(arg.as_expression()?),
    }
}

// A whole-body walk cannot assume a lexical initializer seen during the
// main traversal precedes each call.
pub(super) fn stable_body_argument_cost<'a>(
    arg: &Argument<'a>,
    ctx: &TraverseCtx<'a>,
) -> Option<usize> {
    if let Argument::Identifier(id) = arg {
        let scoping = ctx.scoping();
        let symbol = scoping.get_reference(id.reference_id()).symbol_id()?;
        if !scoping.symbol_flags(symbol).is_function_scoped_declaration() {
            return None;
        }
    }
    stable_argument_cost(arg, ctx)
}
