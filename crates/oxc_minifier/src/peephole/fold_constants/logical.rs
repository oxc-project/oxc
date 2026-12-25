use oxc_ast::ast::*;
use oxc_ecmascript::{
    constant_evaluation::{ConstantEvaluation, ConstantValue, DetermineValueType, ValueType},
    side_effects::MayHaveSideEffects,
};
use oxc_span::GetSpan;
use oxc_syntax::operator::LogicalOperator;

use super::super::PeepholeOptimizations;
use crate::TraverseCtx;

impl<'a> PeepholeOptimizations {
    pub fn fold_logical_expr(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::LogicalExpression(e) = expr else { return };
        match e.operator {
            LogicalOperator::And | LogicalOperator::Or => Self::try_fold_and_or(expr, ctx),
            LogicalOperator::Coalesce => Self::try_fold_coalesce(expr, ctx),
        }
    }

    /// Try to fold a AND / OR node.
    ///
    /// port from [closure-compiler](https://github.com/google/closure-compiler/blob/09094b551915a6487a980a783831cba58b5739d1/src/com/google/javascript/jscomp/PeepholeFoldConstants.java#L587)
    pub fn try_fold_and_or(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::LogicalExpression(logical_expr) = expr else {
            return;
        };

        let op = logical_expr.operator;
        debug_assert!(matches!(op, LogicalOperator::And | LogicalOperator::Or));

        // A boolean left operand always produces itself when combined with the
        // identity Boolean literal on the right: `x && true` or `x || false`.
        if matches!(
            logical_expr.right.evaluate_value(ctx),
            Some(ConstantValue::Boolean(value)) if value == op.is_and()
        ) && logical_expr.left.value_type(ctx).is_boolean()
            && !logical_expr.right.may_have_side_effects(ctx)
        {
            ctx.drop_expression(&logical_expr.right);
            ctx.replace_expression_with(expr, |e, _ctx| {
                let Expression::LogicalExpression(e) = e else {
                    unreachable!();
                };
                e.unbox().left
            });
            return;
        }

        if let Some(lval) = Self::evaluate_visited_operand_to_boolean(&logical_expr.left, ctx) {
            // (TRUE || x) => TRUE (also, (3 || x) => 3)
            // (FALSE && x) => FALSE
            if lval == op.is_or() {
                // Preserve `0 && (module.exports = { ... })` — esbuild emits
                // it on Node platform as a parse-time hint for
                // `cjs-module-lexer` to detect named CJS exports
                // (https://github.com/evanw/esbuild/blob/v0.28.0/internal/linker/linker.go#L5127-L5138).
                // The expression is unreachable at runtime, but dropping it
                // breaks ESM `import { X } from "<cjs-pkg>"` consumers.
                // Restores the bailout removed by the #8618 refactor; the
                // original lived at #4878.
                if op.is_and() && is_cjs_module_exports_hint(&logical_expr.right) {
                    return;
                }
                ctx.replace_expression_with(expr, Self::take_logical_left);
                return;
            }
            ctx.replace_expression_with(expr, Self::unfold_right_from_logical_expression);
        } else if let Expression::LogicalExpression(left_child) = &logical_expr.left
            && left_child.operator == logical_expr.operator
            && let Some(right_boolean) = left_child.right.evaluate_value_to_boolean(ctx)
            && right_boolean == logical_expr.operator.is_and()
            && !left_child.right.may_have_side_effects(ctx)
        {
            // `a || false || b` => `a || b`
            // `a && true && b` => `a && b`
            ctx.replace_expression_with(&mut logical_expr.left, Self::take_logical_left);
        }
    }

    /// `ToBoolean` of the left operand of `&&` or `||`, which was visited before its parent.
    ///
    /// A visited `a && b && c` is still there because `a && b` has no known value, so only `c` can
    /// decide it. Evaluating `a && b` again for each operand after it would take quadratic time.
    fn evaluate_visited_operand_to_boolean(
        operand: &Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<bool> {
        if let Expression::LogicalExpression(e) = operand
            && !e.operator.is_coalesce()
            && matches!(e.left, Expression::LogicalExpression(_))
            && !is_cjs_module_exports_hint(&e.right)
        {
            return e.right.evaluate_value_to_boolean(ctx).filter(|&v| v == e.operator.is_or());
        }
        operand.evaluate_value_to_boolean(ctx)
    }

    /// Try to fold a nullish coalesce `foo ?? bar`.
    pub fn try_fold_coalesce(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::LogicalExpression(logical_expr) = expr else {
            return;
        };
        debug_assert_eq!(logical_expr.operator, LogicalOperator::Coalesce);
        // In `a ?? b ?? c`, reaching `c` requires `b` to evaluate to null or undefined.
        let (operand, is_chain) = match &logical_expr.left {
            Expression::LogicalExpression(inner) if inner.operator.is_coalesce() => {
                (&inner.right, true)
            }
            left => (left, false),
        };
        match operand.value_type(ctx) {
            ValueType::Null | ValueType::Undefined if is_chain => {
                // `a ?? null ?? c` => `a ?? c`
                if !operand.may_have_side_effects(ctx) {
                    ctx.replace_expression_with(&mut logical_expr.left, Self::take_logical_left);
                }
            }
            ValueType::Null | ValueType::Undefined => {
                ctx.replace_expression_with(expr, Self::unfold_right_from_logical_expression);
            }
            ValueType::Number
            | ValueType::BigInt
            | ValueType::String
            | ValueType::Boolean
            | ValueType::Object => {
                // non-nullish condition => this expression evaluates to the left side.
                ctx.replace_expression_with(expr, Self::unfold_left_from_logical_expression);
            }
            ValueType::Undetermined => {}
        }
    }

    fn take_logical_left(e: Expression<'a>, ctx: &mut TraverseCtx<'a>) -> Expression<'a> {
        let Expression::LogicalExpression(e) = e else { unreachable!() };
        ctx.drop_expression(&e.right);
        e.unbox().left
    }

    /// Unfold the left side of the logical expression.
    /// `X && true`, `X || false`, `5 ?? **`
    fn unfold_left_from_logical_expression(
        e: Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let Expression::LogicalExpression(e) = e else {
            unreachable!();
        };
        let e = e.unbox();
        ctx.drop_expression(&e.right);
        // `(o.f OP V)()` => `(0, o.f)()`
        Self::preserve_indirect_access_if_needed(e.right.span(), e.left, ctx)
    }

    /// Unfold the right side of the logical expression.
    /// `true && X`, `false || X`, `null ?? X`, `undefined ?? X`
    fn unfold_right_from_logical_expression(
        e: Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let Expression::LogicalExpression(e) = e else {
            unreachable!();
        };
        let mut e = e.unbox();
        if Self::remove_unused_expression(&mut e.left, ctx) {
            ctx.drop_expression(&e.left);
            // `(V OP o.f)` => `(0, o.f)`
            // `(V OP x)` => `x`
            Self::preserve_indirect_access_if_needed(e.left.span(), e.right, ctx)
        } else {
            // `(a(), V) OP 1` => `(a(), V, 1)`
            Self::join_sequence(e.span, e.left, e.right, ctx)
        }
    }
}

/// `true` when `expr` matches esbuild's [`cjs-module-lexer`] hint shape:
/// `module.exports = { ... }`. Used by [`PeepholeOptimizations`] to keep
/// constant-folding and unused-expression removal from dropping the
/// surrounding `0 && (module.exports = { ... })` statement.
///
/// esbuild emits this single shape (no `||`, no `exports.X`, no chains) on
/// the Node platform; see [linker.go#L5127-L5139][esbuild] for the
/// construction site.
///
/// [`cjs-module-lexer`]: https://github.com/nodejs/cjs-module-lexer
/// [esbuild]: https://github.com/evanw/esbuild/blob/v0.28.0/internal/linker/linker.go#L5127-L5138
pub fn is_cjs_module_exports_hint(expr: &Expression<'_>) -> bool {
    let Expression::AssignmentExpression(assign) = expr else {
        return false;
    };
    assign.operator.is_assign()
        && assign
            .left
            .as_member_expression()
            .is_some_and(|m| m.is_specific_member_access("module", "exports"))
}
