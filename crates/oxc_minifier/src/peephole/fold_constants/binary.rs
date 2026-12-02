use oxc_allocator::TakeIn;
use oxc_ast::ast::*;
use oxc_ecmascript::{
    ToJsString,
    constant_evaluation::{
        ConstantEvaluation, ConstantValue, DetermineValueType, IsInt32OrUint32, ValueType,
    },
    side_effects::MayHaveSideEffects,
    with_number_literal,
};
use oxc_span::{GetSpan, SPAN};
use oxc_syntax::{
    operator::BinaryOperator,
    precedence::{GetPrecedence, Precedence},
};

use super::super::PeepholeOptimizations;
use crate::{TraverseCtx, generated::ancestor::Ancestor};

/// `Number.MAX_SAFE_INTEGER`
pub(super) const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

impl<'a> PeepholeOptimizations {
    fn extract_numeric_values(
        e: &BinaryExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<(f64, f64)> {
        if let (Expression::NumericLiteral(left), Expression::NumericLiteral(right)) =
            (&e.left, &e.right)
        {
            return Some((left.value, right.value));
        }
        // `undefined` has no literal form (`void 0` is a unary expression) and
        // a tracked-constant read is an identifier, so fall back to the
        // evaluator, which also applies ToNumber (`undefined` → NaN, `null` →
        // 0, `'2'` → 2) and refuses operands with side effects.
        if !Self::is_cheap_to_number_operand(&e.left) || !Self::is_cheap_to_number_operand(&e.right)
        {
            return None;
        }
        let left = e.left.get_side_free_number_value(ctx)?;
        let right = e.right.get_side_free_number_value(ctx)?;
        Some((left, right))
    }

    /// Operand shapes whose ToNumber evaluation is allocation-free. Evaluating
    /// the rest is wasted work here: a `BigIntLiteral` heap-allocates a bigint
    /// only for ToNumber to bail, a `CallExpression` attempts string-method
    /// folds that build strings, and neither can pass the small-result size
    /// filters anyway.
    fn is_cheap_to_number_operand(e: &Expression<'a>) -> bool {
        matches!(
            e,
            Expression::NumericLiteral(_)
                | Expression::StringLiteral(_)
                | Expression::BooleanLiteral(_)
                | Expression::NullLiteral(_)
                | Expression::Identifier(_)
                | Expression::UnaryExpression(_)
        )
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    #[expect(clippy::float_cmp)]
    pub fn fold_binary_expr(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::BinaryExpression(e) = expr else { return };
        // Do not fold `1/0` and `-1/0`: codegen prints the non-finite numbers
        // in exactly this form, so like `!0` and `void 0` above, folding them
        // cannot shrink the output and only records a change on every run.
        if e.operator == BinaryOperator::Division
            && matches!(&e.right, Expression::NumericLiteral(r) if r.value == 0.0 && r.value.is_sign_positive())
            && matches!(&e.left, Expression::NumericLiteral(l) if l.value.abs() == 1.0)
            && !Self::is_delete_argument(ctx)
        {
            return;
        }
        // TODO: tryReduceOperandsForOp

        // https://github.com/evanw/esbuild/blob/v0.24.2/internal/js_ast/js_ast_helpers.go#L1136
        // https://github.com/evanw/esbuild/blob/v0.24.2/internal/js_ast/js_ast_helpers.go#L1222
        let span = e.span;
        let changed = match e.operator {
            BinaryOperator::Equality
            | BinaryOperator::Inequality
            | BinaryOperator::StrictEquality
            | BinaryOperator::StrictInequality
            | BinaryOperator::LessThan
            | BinaryOperator::GreaterThan
            | BinaryOperator::LessEqualThan
            | BinaryOperator::GreaterEqualThan
            | BinaryOperator::ShiftRight
            | BinaryOperator::Instanceof => ctx.eval_binary(e),
            BinaryOperator::BitwiseAnd | BinaryOperator::BitwiseOR | BinaryOperator::BitwiseXOR => {
                ctx.eval_binary(e).or_else(|| Self::try_fold_left_child_op(e, ctx))
            }
            BinaryOperator::Addition => Self::try_fold_add(e, ctx),
            BinaryOperator::Subtraction => {
                // Subtraction of small-ish integers can definitely be folded without issues
                Self::extract_numeric_values(e, ctx)
                    .filter(|(left, right)| {
                        left.is_nan()
                            || left.is_finite()
                            || right.is_nan()
                            || right.is_finite()
                            || (left.fract() == 0.0
                                && right.fract() == 0.0
                                && (left.abs() as usize) <= 0xFFFF_FFFF
                                && (right.abs() as usize) <= 0xFFFF_FFFF)
                    })
                    .filter(|(left, right)| {
                        Self::folded_numeric_expression_is_shorter(e, left - right) != Some(false)
                    })
                    .and_then(|_| ctx.eval_binary(e))
                    .or_else(|| Self::try_fold_int32_add_sub(e, ctx))
            }
            BinaryOperator::Multiplication
            | BinaryOperator::Exponential
            | BinaryOperator::Remainder => {
                let shorter_numeric_expression = match e.operator {
                    BinaryOperator::Multiplication => {
                        Self::try_fold_shorter_numeric_expression(e, ctx)
                    }
                    // Number exponentiation is implementation-approximated, so only fold
                    // integer-valued operands where the result is an exact safe integer.
                    BinaryOperator::Exponential => Self::extract_numeric_values(e, ctx)
                        .filter(|(base, exponent)| base.fract() == 0.0 && exponent.fract() == 0.0)
                        .and_then(|_| Self::try_fold_safe_integer_numeric_expression(e, ctx)),
                    BinaryOperator::Remainder => {
                        Self::try_fold_safe_integer_numeric_expression(e, ctx)
                    }
                    _ => None,
                };
                shorter_numeric_expression.or_else(|| {
                    Self::extract_numeric_values(e, ctx)
                        .filter(|(left, right)| {
                            *left == 0.0
                                || left.is_nan()
                                || left.is_infinite()
                                || *right == 0.0
                                || right.is_nan()
                                || right.is_infinite()
                                // Small number multiplication.
                                || (e.operator == BinaryOperator::Multiplication
                                    && left.abs() <= 255.0
                                    && left.fract() == 0.0
                                    && right.abs() <= 255.0
                                    && right.fract() == 0.0)
                        })
                        .and_then(|_| ctx.eval_binary(e))
                })
            }
            BinaryOperator::Division => {
                Self::try_fold_shorter_numeric_expression(e, ctx).or_else(|| {
                    Self::extract_numeric_values(e, ctx)
                        .filter(|(left, right)| {
                            *left == 0.0
                                || left.is_nan()
                                || left.is_infinite()
                                || *right == 0.0
                                || right.is_nan()
                                || right.is_infinite()
                        })
                        .and_then(|_| ctx.eval_binary(e))
                })
            }
            BinaryOperator::ShiftLeft => {
                Self::extract_numeric_values(e, ctx).and_then(|(left, right)| {
                    let result = e.evaluate_value(ctx)?.into_number()?;
                    let left_len = Self::approximate_printed_int_char_count(left);
                    let right_len = Self::approximate_printed_int_char_count(right);
                    let result_len = Self::approximate_printed_int_char_count(result);
                    (result_len <= left_len + 2 + right_len)
                        .then(|| ctx.value_to_expr(span, ConstantValue::Number(result)))
                })
            }
            BinaryOperator::ShiftRightZeroFill => {
                Self::extract_numeric_values(e, ctx).and_then(|(left, right)| {
                    let result = e.evaluate_value(ctx)?.into_number()?;
                    let left_len = Self::approximate_printed_int_char_count(left);
                    let right_len = Self::approximate_printed_int_char_count(right);
                    let result_len = Self::approximate_printed_int_char_count(result);
                    (result_len <= left_len + 3 + right_len)
                        .then(|| ctx.value_to_expr(span, ConstantValue::Number(result)))
                })
            }
            BinaryOperator::In => None,
        }
        // Last, so that operands which evaluate fold first: `void 0 - 0` becomes `NaN`, not
        // `+void 0`.
        .or_else(|| Self::try_fold_numeric_identity(e, ctx));
        if let Some(changed) = changed {
            ctx.replace_expression(expr, changed);
        }
    }

    // https://github.com/evanw/esbuild/blob/v0.24.2/internal/js_ast/js_ast_helpers.go#L1128
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    #[must_use]
    fn approximate_printed_int_char_count(value: f64) -> usize {
        let mut count = if value.is_infinite() {
            "Infinity".len()
        } else if value.is_nan() {
            "NaN".len()
        } else {
            1 + value.abs().log10().floor() as usize
        };
        if value.is_sign_negative() {
            count += 1;
        }
        count
    }

    /// Lower bound for the minified size of a numeric expression. Parentheses are deliberately
    /// omitted, so accepting a fold based on this count cannot make the output longer.
    ///
    /// `**` is excluded because engines approximate exponentiation differently, so a folded
    /// result could differ from the runtime value.
    pub(super) fn numeric_expression_size_lower_bound(expr: &Expression<'a>) -> Option<usize> {
        match expr {
            // Minified codegen prints non-finite numbers as `1/0` or `-1/0`, which the next run
            // measures as a division.
            Expression::NumericLiteral(lit) if lit.value.is_infinite() => {
                Some(usize::from(lit.value.is_sign_negative()) + "1/0".len())
            }
            Expression::NumericLiteral(lit) => Self::number_literal_source_len(lit.value),
            Expression::UnaryExpression(e)
                if matches!(
                    e.operator,
                    UnaryOperator::UnaryNegation | UnaryOperator::UnaryPlus
                ) =>
            {
                Some(1 + Self::numeric_expression_size_lower_bound(&e.argument)?)
            }
            Expression::BinaryExpression(e)
                if matches!(
                    e.operator,
                    BinaryOperator::Addition
                        | BinaryOperator::Subtraction
                        | BinaryOperator::Multiplication
                        | BinaryOperator::Division
                        | BinaryOperator::Remainder
                ) =>
            {
                Self::binary_numeric_expression_size_lower_bound(e)
            }
            _ => None,
        }
    }

    fn binary_numeric_expression_size_lower_bound(e: &BinaryExpression<'a>) -> Option<usize> {
        Some(
            Self::numeric_expression_size_lower_bound(&e.left)?
                + e.operator.as_str().len()
                + Self::numeric_expression_size_lower_bound(&e.right)?,
        )
    }

    pub(in crate::peephole) fn number_literal_source_len(value: f64) -> Option<usize> {
        value.is_finite().then(|| {
            usize::from(value.is_sign_negative()) + with_number_literal(value.abs(), str::len)
        })
    }

    fn try_fold_shorter_numeric_expression(
        e: &BinaryExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let original_len = Self::binary_numeric_expression_size_lower_bound(e)?;
        let result = e.evaluate_value(ctx)?.into_number()?;
        (Self::number_literal_source_len(result)? <= original_len)
            .then(|| ctx.value_to_expr(e.span, ConstantValue::Number(result)))
    }

    fn try_fold_safe_integer_numeric_expression(
        e: &BinaryExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        Self::extract_numeric_values(e, ctx)?;
        let result = e.evaluate_value(ctx)?.into_number()?;
        let is_safe_integer = result.fract() == 0.0 && result.abs() <= MAX_SAFE_INTEGER;
        (is_safe_integer && Self::folded_numeric_expression_is_shorter(e, result) == Some(true))
            .then(|| ctx.value_to_expr(e.span, ConstantValue::Number(result)))
    }

    pub(super) fn folded_numeric_expression_is_shorter(
        e: &BinaryExpression<'a>,
        result: f64,
    ) -> Option<bool> {
        let original_len = Self::binary_numeric_expression_size_lower_bound(e)?;
        Some(Self::number_literal_source_len(result)? <= original_len)
    }

    /// The value of a numeric literal that is a safe integer.
    pub(super) fn safe_int_literal(expr: &Expression<'a>) -> Option<f64> {
        let Expression::NumericLiteral(lit) = expr else { return None };
        (lit.value.fract() == 0.0 && lit.value.abs() <= MAX_SAFE_INTEGER).then_some(lit.value)
    }

    pub(super) fn combine_int32_offsets(
        left_op: BinaryOperator,
        c1: f64,
        right_op: BinaryOperator,
        c2: f64,
    ) -> Option<f64> {
        // `A` is within `[-2^31, 2^32 - 1]`, so `A + k` for an integer `k` up to this bound is an
        // integer within `[-MAX_SAFE_INTEGER, MAX_SAFE_INTEGER]`, which IEEE-754 computes exactly.
        // `c1 ± c2` below is exact while it is at most `2^53`, and rounds to at least `2^53`
        // otherwise, so either way the bound check is exact.
        const MAX_SAFE_OFFSET: f64 = MAX_SAFE_INTEGER - 4_294_967_295.0;

        let s1 = if left_op == BinaryOperator::Addition { c1 } else { -c1 };
        let s2 = if right_op == BinaryOperator::Addition { c2 } else { -c2 };
        let combined = s1 + s2;
        if s1.abs() > MAX_SAFE_OFFSET || combined.abs() > MAX_SAFE_OFFSET {
            return None;
        }
        if combined == 0.0 {
            return Some(0.0);
        }
        let original_len =
            2 + Self::number_literal_source_len(c1)? + Self::number_literal_source_len(c2)?;
        if 1 + Self::number_literal_source_len(combined.abs())? > original_len {
            return None;
        }
        Some(combined)
    }

    /// Folds additive identities and constant offsets around an expression `A` known to be an
    /// int32 or uint32, such as the result of a bitwise operator:
    ///
    /// * `A + 0`, `0 + A`, `A - 0` -> `A`
    /// * `(A ± c1) ± c2` -> `A ± c`, or `A` when the offsets cancel out
    pub(super) fn try_fold_int32_add_sub(
        e: &mut BinaryExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        if e.right.is_number_0() && e.left.is_int32_or_uint32(ctx) {
            return Some(e.left.take_in(ctx));
        }
        if e.operator == BinaryOperator::Addition
            && e.left.is_number_0()
            && e.right.is_int32_or_uint32(ctx)
        {
            return Some(e.right.take_in(ctx));
        }

        let c2 = Self::safe_int_literal(&e.right)?;
        let Expression::BinaryExpression(left_bin) = &mut e.left else { return None };
        if !matches!(left_bin.operator, BinaryOperator::Addition | BinaryOperator::Subtraction) {
            return None;
        }
        let c1 = Self::safe_int_literal(&left_bin.right)?;
        if !left_bin.left.is_int32_or_uint32(ctx) {
            return None;
        }

        let combined = Self::combine_int32_offsets(left_bin.operator, c1, e.operator, c2)?;
        if combined == 0.0 {
            return Some(left_bin.left.take_in(ctx));
        }

        let new_op =
            if combined > 0.0 { BinaryOperator::Addition } else { BinaryOperator::Subtraction };
        let new_abs = combined.abs();

        let right_span = left_bin.right.span().merge_within(e.right.span(), e.span).unwrap_or(SPAN);
        let right = ctx.value_to_expr(right_span, ConstantValue::Number(new_abs));
        Some(Expression::new_binary_expression(
            e.span,
            left_bin.left.take_in(ctx),
            new_op,
            right,
            ctx,
        ))
    }

    /// Folds `A - 0`, `A * 1`, `1 * A` and `A / 1`.
    ///
    /// For every number `n`, `n - 0`, `n * 1` and `n / 1` are `n` (including `-0`, `NaN` and the
    /// infinities), so when `A` is a number the operation is dropped. Otherwise each of them is
    /// `ToNumber(A)` (and throws a `TypeError` for a `BigInt`, just like `+A`), so `A` is
    /// converted with the shorter unary `+` instead.
    fn try_fold_numeric_identity(
        e: &mut BinaryExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        // This only shrinks code, so it is left out of tree-shake-only mode.
        if ctx.is_tree_shake_only() {
            return None;
        }
        let is_literal = |expr: &Expression<'a>, value: f64| {
            matches!(expr, Expression::NumericLiteral(lit)
                if lit.value.to_bits() == value.to_bits())
        };
        let operand = match e.operator {
            BinaryOperator::Subtraction if is_literal(&e.right, 0.0) => &mut e.left,
            BinaryOperator::Division | BinaryOperator::Multiplication
                if is_literal(&e.right, 1.0) =>
            {
                &mut e.left
            }
            BinaryOperator::Multiplication if is_literal(&e.left, 1.0) => &mut e.right,
            _ => return None,
        };
        let value_type = operand.value_type(ctx);
        if value_type.is_bigint() {
            return None;
        }
        // `delete (A - 0)` is `true`, but `delete A` would delete the reference `A`, e.g. the
        // non-configurable `Math.PI`. Keep a conversion there; `delete +A` is still a value.
        if value_type.is_number() && !Self::is_delete_argument(ctx) {
            return Some(operand.take_in(ctx));
        }
        // `+A` needs parentheses when `A` binds less tightly than a prefix operator, and
        // `+ ++a` needs a space; neither is shorter than the original.
        let binds_loosely = matches!(
            operand,
            Expression::SequenceExpression(_)
                | Expression::AssignmentExpression(_)
                | Expression::YieldExpression(_)
                | Expression::ArrowFunctionExpression(_)
                | Expression::ConditionalExpression(_)
                | Expression::LogicalExpression(_)
                | Expression::BinaryExpression(_)
                | Expression::PrivateInExpression(_)
        ) || matches!(
            operand,
            Expression::UpdateExpression(u)
                if u.prefix && u.operator == UpdateOperator::Increment
        );
        // A leading `+` printed right after another `+` needs a space (`a+ +b`), which costs the
        // byte this saves, unless the original needed parentheses there (`a+(b-0)`). Then
        // rewriting `a+1*b` only breaks up repeated text that compresses well.
        let needs_space = Self::printed_after_plus(ctx, Precedence::Prefix) == Some(true);
        let had_parens = Self::printed_after_plus(ctx, e.operator.precedence()).is_none();
        let saves_bytes = had_parens || !needs_space;
        (!binds_loosely && saves_bytes).then(|| {
            Expression::new_unary_expression(
                e.span,
                UnaryOperator::UnaryPlus,
                operand.take_in(ctx),
                ctx,
            )
        })
    }

    /// How an expression with `precedence` would be printed in place of the current node:
    /// `Some(true)` right after a `+` character, so that a leading `+` needs a space,
    /// `Some(false)` after anything else, and `None` wrapped in parentheses.
    fn printed_after_plus(ctx: &TraverseCtx<'a>, mut precedence: Precedence) -> Option<bool> {
        for ancestor in ctx.ancestors() {
            match ancestor {
                // Printed first in `A op B`, so whatever precedes `A op B` precedes it.
                Ancestor::BinaryExpressionLeft(parent) => {
                    let parent_precedence = parent.operator().precedence();
                    if precedence < parent_precedence
                        || (precedence == parent_precedence
                            && parent_precedence.is_right_associative())
                        // `-a ** b` is a syntax error, so a prefix operand of `**` is wrapped.
                        || (precedence == Precedence::Prefix
                            && *parent.operator() == BinaryOperator::Exponential)
                    {
                        return None;
                    }
                    precedence = parent_precedence;
                }
                Ancestor::BinaryExpressionRight(parent) => {
                    let parent_precedence = parent.operator().precedence();
                    if precedence < parent_precedence
                        || (precedence == parent_precedence
                            && !parent_precedence.is_right_associative())
                    {
                        return None;
                    }
                    return Some(*parent.operator() == BinaryOperator::Addition);
                }
                Ancestor::UnaryExpressionArgument(parent) => {
                    if precedence < Precedence::Prefix {
                        return None;
                    }
                    return Some(*parent.operator() == UnaryOperator::UnaryPlus);
                }
                _ => return Some(false),
            }
        }
        Some(false)
    }

    fn try_fold_left_child_op(
        e: &mut BinaryExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let op = e.operator;
        debug_assert!(matches!(
            op,
            BinaryOperator::BitwiseAnd | BinaryOperator::BitwiseOR | BinaryOperator::BitwiseXOR
        ));

        // Shape check first: `may_have_side_effects` walks the subtree, so it
        // must not run for the common non-matching case.
        let Expression::BinaryExpression(left) = &e.left else {
            return None;
        };
        if left.operator != op {
            return None;
        }
        if e.right.may_have_side_effects(ctx) {
            return None;
        }

        let Expression::BinaryExpression(left) = &mut e.left else { unreachable!() };

        let (v, expr_to_move);
        if !left.left.may_have_side_effects(ctx)
            && let Some(result) = ctx.eval_binary_operation(op, &left.left, &e.right)
        {
            (v, expr_to_move) = (result, &mut left.right);
        } else if !left.right.may_have_side_effects(ctx)
            && let Some(result) = ctx.eval_binary_operation(op, &left.right, &e.right)
        {
            (v, expr_to_move) = (result, &mut left.left);
        } else {
            return None;
        }

        Some(Expression::new_binary_expression(
            e.span,
            expr_to_move.take_in(ctx),
            op,
            ctx.value_to_expr(
                left.right.span().merge_within(e.right.span(), e.span).unwrap_or(SPAN),
                v,
            ),
            ctx,
        ))
    }

    pub fn fold_binary_typeof_comparison(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::BinaryExpression(e) = expr else { return };
        // `typeof a == typeof a` -> `true`, `typeof a != typeof a` -> `false`
        if e.operator.is_equality()
            && let (Expression::UnaryExpression(left), Expression::UnaryExpression(right)) =
                (&e.left, &e.right)
            && left.operator.is_typeof()
            && right.operator.is_typeof()
            && let (Expression::Identifier(left_ident), Expression::Identifier(right_ident)) =
                (&left.argument, &right.argument)
            && left_ident.name == right_ident.name
        {
            let b = matches!(e.operator, BinaryOperator::StrictEquality | BinaryOperator::Equality);
            let new_expr = Expression::new_boolean_literal(e.span, b, ctx);
            ctx.replace_expression(expr, new_expr);
            return;
        }

        // `typeof a === 'asd` -> `false``
        // `typeof a !== 'b'` -> `true``
        if let Expression::UnaryExpression(left) = &e.left
            && left.operator.is_typeof()
            && e.operator.is_equality()
            && !e.left.may_have_side_effects(ctx)
        {
            fn is_typeof_string(s: &str) -> bool {
                matches!(
                    s,
                    "string"
                        | "number"
                        | "bigint"
                        | "boolean"
                        | "symbol"
                        | "undefined"
                        | "object"
                        | "function"
                        | "unknown" // IE
                )
            }

            let is_strict = matches!(
                e.operator,
                BinaryOperator::StrictEquality | BinaryOperator::StrictInequality
            );

            let may_be_equal = match &e.right {
                Expression::StringLiteral(string_lit) => {
                    string_lit.value.as_str().is_some_and(is_typeof_string)
                }
                right => {
                    let ty = right.value_type(ctx);
                    matches!(ty, ValueType::Undetermined | ValueType::String)
                        // a loose comparison with an object can be `true` via ToPrimitive
                        // (e.g. `typeof foo == ['object']` is true when `foo` is an object),
                        // so only fold when the object's string value is statically known
                        // to not be a typeof result
                        || (ty == ValueType::Object
                            && !is_strict
                            && right.to_js_string(ctx).is_none_or(|s| is_typeof_string(&s)))
                }
            };

            if may_be_equal || e.right.may_have_side_effects(ctx) {
                return;
            }

            let new_expr = Expression::new_boolean_literal(
                e.span,
                matches!(e.operator, BinaryOperator::StrictInequality | BinaryOperator::Inequality),
                ctx,
            );
            ctx.replace_expression(expr, new_expr);
        }
    }
}
