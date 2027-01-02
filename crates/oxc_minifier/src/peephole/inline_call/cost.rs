//! Estimate printed bytes after substitution, including grouping and token separation.

use oxc_ast::ast::*;
use oxc_ecmascript::{constant_evaluation::ConstantValue, with_number_literal};
use oxc_syntax::{
    operator::{BinaryOperator, LogicalOperator, UnaryOperator, UpdateOperator},
    precedence::{GetPrecedence, Precedence},
};

use super::{ArgumentOrder, ArgumentPlan, InlineFunction, Operand, PeepholeOptimizations, Source};
use crate::{TraverseCtx, generated::ancestor::Ancestor, literal_size};

/// A shrinking site can disappear before the next pass. Only charge growth
/// against the shared saving from removing the declaration.
#[derive(Default)]
pub(super) struct CallSites {
    calls: usize,
    growth: usize,
    pub(super) inline_all: bool,
}

impl CallSites {
    pub(super) fn new(inline_all: bool) -> Self {
        Self { inline_all, ..Self::default() }
    }

    pub(super) fn record(&mut self, site: InlineCost) {
        self.calls += 1;
        self.growth = self.growth.saturating_add(site.growth());
    }

    pub(super) fn finish(
        &mut self,
        references: impl FnOnce() -> usize,
        declaration: usize,
    ) -> bool {
        if self.calls == 0 {
            return false;
        }
        // Scoping still counts dropped references. Any unpriced read keeps the helper.
        let profitable = self.calls == references() && self.growth < declaration;
        self.inline_all |= profitable;
        self.calls = 0;
        self.growth = 0;
        profitable
    }
}

/// Estimated printed bytes that differ between the original and inlined code.
#[derive(Clone, Copy, Default)]
pub(in crate::peephole) struct InlineCost {
    removed: usize,
    added: usize,
}

impl InlineCost {
    pub(super) fn shrinks(self) -> bool {
        self.added < self.removed
    }

    fn growth(self) -> usize {
        self.added.saturating_sub(self.removed)
    }

    fn shrinks_group(self, calls: usize, declaration: usize, setup: usize) -> bool {
        setup.saturating_add(self.growth().saturating_mul(calls)) < declaration
    }

    pub(super) fn profitable_statement_helper(body: usize, arity: usize, calls: usize) -> bool {
        let site = Self { removed: call_syntax(arity) + arity, added: body };
        let declaration = "function f(){}".len() + arity + arity.saturating_sub(1) + body;
        site.shrinks_group(calls, declaration, 0)
    }

    pub(in crate::peephole) fn add_binding(&mut self, param: usize, argument: usize, reads: usize) {
        self.removed += param + argument;
        self.added =
            self.added.saturating_add(reads.saturating_mul(argument.saturating_sub(param)));
    }

    pub(in crate::peephole) fn has_bindings(self) -> bool {
        self.removed != 0
    }

    pub(in crate::peephole) fn shrinks_iife(mut self, arrow: bool) -> bool {
        self.removed += if arrow { "(=>)()" } else { "function(){return}()" }.len();
        self.shrinks()
    }
}

pub(super) fn literal_cost(expr: &Expression<'_>) -> Option<usize> {
    match expr {
        Expression::NumericLiteral(n) if n.value.is_nan() => Some("NaN".len()),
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

impl ArgumentPlan {
    fn prefix_cost(self) -> usize {
        "()".len() + "a=,".len() * self.saved.count() + self.effects.count()
    }
}

impl<'a> InlineFunction<'a> {
    pub(super) fn copy_cost(&self, call: &CallExpression<'a>) -> Option<usize> {
        if matches!(self.order, ArgumentOrder::Direct) {
            return Some(0);
        }
        let mut cost = 0;
        for operand in self.operands {
            if operand.copy
                && let Source::Argument(index) = operand.source
            {
                let Some(arg) = call.arguments.get(usize::from(index)) else { continue };
                cost += match arg {
                    Argument::Identifier(_) => 1,
                    arg => literal_cost(arg.to_expression())?,
                };
            }
        }
        Some(cost)
    }

    pub(super) fn profitable_with_temporaries(
        &self,
        arguments: ArgumentPlan,
        calls: usize,
    ) -> bool {
        let slots = arguments.saved.count();
        let site = InlineCost {
            removed: call_syntax(usize::from(self.arity)),
            added: self.syntax + self.operands.len() + arguments.prefix_cost(),
        };
        site.shrinks_group(calls, self.declaration_cost, "var ".len() + 2 * slots)
    }

    pub(super) fn site_cost(
        &self,
        call: &CallExpression<'a>,
        arguments: ArgumentPlan,
        copies: usize,
        ctx: &TraverseCtx<'a>,
    ) -> InlineCost {
        let mut removed =
            call_syntax(call.arguments.len()) + usize::from(self.explicit_receiver) * ".call".len();
        if let ArgumentOrder::Check { used, .. } = self.order {
            let retained = used.union(arguments.effects);
            if retained.count() < call.arguments.len() {
                for (index, arg) in call.arguments.iter().enumerate() {
                    if !retained.contains(index) {
                        // Credit only a lower bound. Escaping can make a string longer.
                        removed += match arg {
                            Argument::StringLiteral(s) => s.value.len() + 2,
                            Argument::BooleanLiteral(_) => literal_size::BOOLEAN,
                            Argument::NullLiteral(_) => literal_size::NULL,
                            _ => 1,
                        };
                    }
                }
            }
        }
        InlineCost { removed, added: self.replacement_cost(call, arguments, ctx) + copies }
    }

    fn replacement_cost(
        &self,
        call: &CallExpression<'a>,
        arguments: ArgumentPlan,
        ctx: &TraverseCtx<'a>,
    ) -> usize {
        let mut cost = self.syntax;
        for &Operand { source, parent, adjacent, .. } in self.operands {
            let Source::Argument(index) = source else { continue };
            // Missing arguments have no source bytes to cancel against a read.
            let Some(arg) = call.arguments.get(usize::from(index)) else {
                cost += "void 0".len() + parens(Precedence::Prefix, parent);
                continue;
            };
            if parent != Precedence::Lowest {
                let arg = arg.to_expression();
                cost += if adjacent.needs_indirect_call(arg) {
                    "(0,)".len()
                } else {
                    parens(argument_precedence(arg, ctx), parent) + adjacent.space(arg)
                };
            }
        }
        if !arguments.effects.is_empty() {
            return cost + arguments.prefix_cost();
        }
        if matches!(self.body, Expression::SequenceExpression(_)) {
            return cost + 2;
        }
        let result = match self.body {
            Expression::Identifier(_) | Expression::ThisExpression(_) => {
                let Source::Argument(index) = self.operands[0].source else {
                    let indirect = matches!(ctx.parent(), Ancestor::UnaryExpressionArgument(p)
                        if p.operator().is_delete() || (p.operator().is_typeof()
                            && matches!(self.operands[0].source, Source::Global(_))));
                    return cost + usize::from(indirect) * "(0,)".len();
                };
                let Some(arg) = call.arguments.get(usize::from(index)) else { return cost };
                let arg = arg.to_expression();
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
    Call,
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
    pub(super) fn needs_indirect_call(self, expr: &Expression<'_>) -> bool {
        self == Self::Call && PeepholeOptimizations::needs_indirect_call(expr)
    }

    pub(super) fn space(self, expr: &Expression<'_>) -> usize {
        match self {
            Self::None | Self::Call => 0,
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
