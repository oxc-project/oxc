use oxc_allocator::TakeIn;
use oxc_ast::ast::*;
use oxc_ecmascript::{
    GlobalContext,
    constant_evaluation::{ConstantEvaluation, ConstantValue, DetermineValueType},
    side_effects::MayHaveSideEffects,
};
use oxc_span::{GetSpan, SPAN};
use oxc_str::JSStr;
use oxc_syntax::operator::BinaryOperator;

use super::super::PeepholeOptimizations;
use crate::TraverseCtx;

impl<'a> PeepholeOptimizations {
    /// Lower bound for the minified size of a string addition operand, along with
    /// whether folding it would materialize a non-inlineable tracked constant or a call
    /// that `replace_known_global_methods` kept because its value prints longer.
    fn string_expression_size_lower_bound(
        expr: &Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<(usize, bool)> {
        let result = match expr {
            Expression::StringLiteral(lit) => {
                (Self::escaped_template_literal_len(lit.value) + 2, false)
            }
            Expression::TemplateLiteral(lit) if lit.is_no_substitution_template() => {
                // The raw spelling, not the cooked value, is what codegen emits.
                (lit.quasis[0].value.raw.len() + 2, false)
            }
            Expression::NumericLiteral(lit) => (Self::number_literal_source_len(lit.value)?, false),
            Expression::BooleanLiteral(_) => (2, false),
            Expression::NullLiteral(_) => (4, false),
            Expression::Identifier(ident) => (
                ident.name.len(),
                ident
                    .reference_id
                    .get()
                    .and_then(|reference_id| ctx.scoping().get_reference(reference_id).symbol_id())
                    .is_some_and(|symbol_id| {
                        ctx.state.symbols.value(symbol_id).is_some_and(|value| {
                            value.initialized_constant().is_some()
                                && !value.can_inline_initialized_constant(
                                    ctx.state.symbols.references(symbol_id),
                                    Self::retained_name_len(symbol_id, ident.name, ctx),
                                )
                        })
                    }),
            ),
            Expression::CallExpression(e) => (Self::call_size_lower_bound(e), true),
            Expression::BinaryExpression(e) if e.operator == BinaryOperator::Addition => {
                let (left_size, left_has_non_inlineable) =
                    Self::string_expression_size_lower_bound(&e.left, ctx)?;
                let (right_size, right_has_non_inlineable) =
                    Self::string_expression_size_lower_bound(&e.right, ctx)?;
                (left_size + 1 + right_size, left_has_non_inlineable || right_has_non_inlineable)
            }
            _ => return None,
        };
        Some(result)
    }

    /// The length of a concatenation of string literals and tracked string
    /// constants, without building the string. `None` for other operands.
    fn string_concatenation_len(expr: &Expression<'a>, ctx: &TraverseCtx<'a>) -> Option<usize> {
        match expr {
            Expression::StringLiteral(lit) => Some(lit.value.len()),
            Expression::Identifier(ident) => {
                match ctx.get_constant_value_for_reference_id(ident.reference_id.get()?)? {
                    ConstantValue::String(s) => Some(s.len()),
                    _ => None,
                }
            }
            Expression::BinaryExpression(e) if e.operator == BinaryOperator::Addition => Some(
                Self::string_concatenation_len(&e.left, ctx)?
                    + Self::string_concatenation_len(&e.right, ctx)?,
            ),
            _ => None,
        }
    }

    /// Whether folding would print a longer string than `e` because it
    /// materializes a non-inlineable tracked constant.
    fn string_fold_is_longer(
        e: &BinaryExpression<'a>,
        result_len: impl FnOnce() -> Option<usize>,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        let Some((left_size, left_has_non_inlineable)) =
            Self::string_expression_size_lower_bound(&e.left, ctx)
        else {
            return false;
        };
        let Some((right_size, right_has_non_inlineable)) =
            Self::string_expression_size_lower_bound(&e.right, ctx)
        else {
            return false;
        };
        (left_has_non_inlineable || right_has_non_inlineable)
            && result_len().is_some_and(|len| len + 2 > left_size + 1 + right_size)
    }

    // Simplified version of `tryFoldAdd` from closure compiler.
    pub(super) fn try_fold_add(
        e: &mut BinaryExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        if !e.may_have_side_effects(ctx) {
            // Every link of a long chain is visited, so reject before evaluating
            // builds the whole string again.
            if Self::string_fold_is_longer(
                e,
                || {
                    Some(
                        Self::string_concatenation_len(&e.left, ctx)?
                            + Self::string_concatenation_len(&e.right, ctx)?,
                    )
                },
                ctx,
            ) {
                return None;
            }
            if let Some(v) = e.evaluate_value(ctx) {
                if let ConstantValue::Number(result) = &v
                    && Self::folded_numeric_expression_is_shorter(e, *result) == Some(false)
                {
                    return Self::try_fold_int32_add_sub(e, ctx);
                }
                if let ConstantValue::String(result) = &v
                    && Self::string_fold_is_longer(
                        e,
                        || Some(Self::escaped_template_literal_len(*result)),
                        ctx,
                    )
                {
                    return None;
                }
                return Some(ctx.value_to_expr(e.span, v));
            }
        }
        debug_assert_eq!(e.operator, BinaryOperator::Addition);

        if let Some(expr) = Self::try_fold_add_op(&mut e.left, &mut e.right, e.span, ctx) {
            return Some(expr);
        }

        // a + 'b' + 'c' -> a + 'bc'
        // Only sound when the inner operator is also `+`: for e.g. `(x - 'b') + 'c'` the inner
        // string operand is numerically coerced (`x - 'b'` is `x - NaN`), so the literals must
        // not be pulled out and merged.
        if let Expression::BinaryExpression(left_binary_expr) = &mut e.left
            && ctx.rows.read(left_binary_expr).operator == BinaryOperator::Addition
            && ctx.rows.read(left_binary_expr).right.value_type(ctx).is_string()
        {
            if let (Some(left_str), Some(right_str)) = (
                ctx.rows.read(left_binary_expr).right.get_side_free_string_value(ctx),
                e.right.get_side_free_string_value(ctx),
            ) {
                let span = left_binary_expr
                    .right
                    .span()
                    .merge_within(e.right.span(), e.span)
                    .unwrap_or(SPAN);
                let value = JSStr::from_js_strs_array_in([left_str, right_str], ctx);
                let right = Expression::new_string_literal(span, value, None, ctx);
                let left = left_binary_expr.left.take_in(ctx);
                return Some(Expression::new_binary_expression(
                    e.span, left, e.operator, right, ctx,
                ));
            }

            if let Some(new_right) =
                Self::try_fold_add_op(&mut left_binary_expr.right, &mut e.right, e.span, ctx)
            {
                let left = left_binary_expr.left.take_in(ctx);
                return Some(Expression::new_binary_expression(
                    e.span, left, e.operator, new_right, ctx,
                ));
            }
        }

        Self::try_fold_int32_add_sub(e, ctx)
    }

    fn try_fold_add_op(
        left_expr: &mut Expression<'a>,
        right_expr: &mut Expression<'a>,
        parent_span: Span,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        if let Expression::TemplateLiteral(left) = left_expr {
            let left = ctx.rows.write(left);
            // "`${a}b` + `x${y}`" => "`${a}bx${y}`"
            if let Expression::TemplateLiteral(right) = right_expr {
                let right = ctx.rows.write(right);
                let span = ctx.rows.write(&mut left.span);
                *span = span.merge_within(*ctx.rows.read(&right.span), parent_span).unwrap_or(SPAN);
                let left_last_quasi =
                    left.quasis.last_mut().expect("template literal must have at least one quasi");
                let mut right_quasis = right.quasis.drain(..);
                let right_first_quasi =
                    right_quasis.next().expect("template literal must have at least one quasi");
                Self::append_template_element(
                    ctx.rows.write(left_last_quasi),
                    ctx.rows.read(&right_first_quasi),
                    ctx,
                );
                left.quasis.extend(right_quasis);
                left.expressions.extend(right.expressions.drain(..));
                return Some(left_expr.take_in(ctx));
            }

            // "`${x}y` + 'z'" => "`${x}yz`"
            if let Some(right_str) = right_expr.get_side_free_string_value(ctx) {
                let span = ctx.rows.write(&mut left.span);
                *span =
                    span.merge_within(right_expr.span_in(ctx.rows), parent_span).unwrap_or(SPAN);
                let last_quasi =
                    left.quasis.last_mut().expect("template literal must have at least one quasi");
                let last_quasi = ctx.rows.write(last_quasi);
                last_quasi.value.raw = Self::concat_template_literal_raw(
                    [
                        last_quasi.value.raw.as_str(),
                        Self::escape_string_for_template_literal(right_str).as_ref(),
                    ],
                    ctx,
                );
                let new_cooked = last_quasi
                    .value
                    .cooked
                    .map(|cooked| JSStr::from_js_strs_array_in([cooked, right_str], ctx));
                last_quasi.value.cooked = new_cooked;
                return Some(left_expr.take_in(ctx));
            }
        } else if let Expression::TemplateLiteral(right) = right_expr {
            let right = ctx.rows.write(right);
            // "'x' + `y${z}`" => "`xy${z}`"
            if let Some(left_str) = left_expr.get_side_free_string_value(ctx) {
                let span = ctx.rows.write(&mut right.span);
                *span = span.merge_within(left_expr.span_in(ctx.rows), parent_span).unwrap_or(SPAN);
                let first_quasi = right
                    .quasis
                    .first_mut()
                    .expect("template literal must have at least one quasi");
                let first_quasi = ctx.rows.write(first_quasi);
                first_quasi.value.raw = Self::concat_template_literal_raw(
                    [
                        Self::escape_string_for_template_literal(left_str).as_ref(),
                        first_quasi.value.raw.as_str(),
                    ],
                    ctx,
                );
                let new_cooked = first_quasi
                    .value
                    .cooked
                    .map(|cooked| JSStr::from_js_strs_array_in([left_str, cooked], ctx));
                first_quasi.value.cooked = new_cooked;
                return Some(right_expr.take_in(ctx));
            }
        }

        // remove useless `+ ""` (e.g. `typeof foo + ""` -> `typeof foo`)
        if Self::evaluates_to_empty_string(left_expr) && right_expr.value_type(ctx).is_string() {
            return Some(right_expr.take_in(ctx));
        } else if Self::evaluates_to_empty_string(right_expr)
            && left_expr.value_type(ctx).is_string()
        {
            return Some(left_expr.take_in(ctx));
        }

        None
    }

    fn evaluates_to_empty_string(e: &Expression<'a>) -> bool {
        match e {
            Expression::StringLiteral(s) => s.value.is_empty(),
            Expression::ArrayExpression(a) => a.elements.is_empty(),
            _ => false,
        }
    }
}
