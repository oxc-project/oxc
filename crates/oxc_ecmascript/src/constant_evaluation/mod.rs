mod call_expr;
mod equality_comparison;
mod is_int32_or_uint32;
mod is_literal_value;
mod url_encoding;

pub use crate::{ConstantValue, DetermineValueType, ValueType};
pub use is_int32_or_uint32::IsInt32OrUint32;
pub use is_literal_value::IsLiteralValue;

use num_bigint::BigInt;
use num_traits::{ToPrimitive, Zero};
use oxc_allocator::GetAllocator;
use oxc_ast::{ast::*, builder::GetAstBuilder};
use oxc_str::{JSStr, JSStrBuilder};
use smallvec::SmallVec;

use equality_comparison::{abstract_equality_comparison, strict_equality_comparison};

use crate::{
    ToBigInt, ToBoolean, ToInt32, ToJsString as ToJsStringTrait, ToNumber, ToUint32,
    is_less_than::is_less_than,
    side_effects::{MayHaveSideEffects, MayHaveSideEffectsContext},
    to_numeric::ToNumeric,
};

pub trait ConstantEvaluationCtx<'a>:
    MayHaveSideEffectsContext<'a> + GetAstBuilder<'a> + GetAllocator<'a>
{
}

pub trait ConstantEvaluation<'a>: MayHaveSideEffects<'a> {
    /// Evaluate the expression to a constant value.
    ///
    /// Use the specific functions (e.g. [`ConstantEvaluation::evaluate_value_to_boolean`], [`ConstantEvaluation::evaluate_value`]).
    ///
    /// - target_ty: How the result will be used.
    ///   For example, if the result will be converted to a boolean,
    ///   passing `Some(ValueType::Boolean)` will allow us to utilize that information.
    fn evaluate_value_to(
        &self,
        ctx: &impl ConstantEvaluationCtx<'a>,
        target_ty: Option<ValueType>,
    ) -> Option<ConstantValue<'a>>;

    /// Evaluate the expression to a constant value.
    ///
    /// If you know the result will be converted to a specific type, use other functions (e.g. [`ConstantEvaluation::evaluate_value_to_boolean`]).
    fn evaluate_value(&self, ctx: &impl ConstantEvaluationCtx<'a>) -> Option<ConstantValue<'a>> {
        self.evaluate_value_to(ctx, None)
    }

    /// Evaluate the expression to a constant value and convert it to a number.
    fn evaluate_value_to_number(&self, ctx: &impl ConstantEvaluationCtx<'a>) -> Option<f64> {
        self.evaluate_value_to(ctx, Some(ValueType::Number))?.to_number(ctx)
    }

    /// Evaluate the expression to a constant value and convert it to a bigint.
    fn evaluate_value_to_bigint(&self, ctx: &impl ConstantEvaluationCtx<'a>) -> Option<BigInt> {
        self.evaluate_value_to(ctx, Some(ValueType::BigInt))?.into_bigint()
    }

    /// Evaluate the expression to a constant value and convert it to a boolean.
    fn evaluate_value_to_boolean(&self, ctx: &impl ConstantEvaluationCtx<'a>) -> Option<bool> {
        self.evaluate_value_to(ctx, Some(ValueType::Boolean))?.to_boolean(ctx)
    }

    /// Evaluate the expression to a constant value and convert it to a string.
    fn evaluate_value_to_string(&self, ctx: &impl ConstantEvaluationCtx<'a>) -> Option<JSStr<'a>> {
        self.evaluate_value_to(ctx, Some(ValueType::String))?.into_js_str(ctx)
    }

    fn get_side_free_number_value(&self, ctx: &impl ConstantEvaluationCtx<'a>) -> Option<f64> {
        let value = self.evaluate_value_to_number(ctx)?;
        // Calculating the number value, if any, is likely to be faster than calculating side effects,
        // and there are only a very few cases where we can compute a number value, but there could
        // also be side effects. e.g. `void doSomething()` has value NaN, regardless of the behavior
        // of `doSomething()`
        (!self.may_have_side_effects(ctx)).then_some(value)
    }

    fn get_side_free_bigint_value(&self, ctx: &impl ConstantEvaluationCtx<'a>) -> Option<BigInt> {
        let value = self.evaluate_value_to_bigint(ctx)?;
        (!self.may_have_side_effects(ctx)).then_some(value)
    }

    fn get_side_free_boolean_value(&self, ctx: &impl ConstantEvaluationCtx<'a>) -> Option<bool> {
        let value = self.evaluate_value_to_boolean(ctx)?;
        (!self.may_have_side_effects(ctx)).then_some(value)
    }

    fn get_side_free_string_value(
        &self,
        ctx: &impl ConstantEvaluationCtx<'a>,
    ) -> Option<JSStr<'a>> {
        let value = self.evaluate_value_to_string(ctx)?;
        (!self.may_have_side_effects(ctx)).then_some(value)
    }
}

impl<'a> ConstantValue<'a> {
    /// `ToString` as a [`JSStr`], keeping the lone surrogates of a string value.
    ///
    /// [`ToJsString`](crate::ToJsString) produces UTF-8, so it declines a string value with a lone
    /// surrogate.
    pub fn into_js_str(self, ctx: &impl ConstantEvaluationCtx<'a>) -> Option<JSStr<'a>> {
        match self {
            Self::String(value) => Some(value),
            value => value.to_js_string(ctx).map(|value| JSStr::from_cow_in(&value, ctx)),
        }
    }
}

/// `ToString` of an expression as a [`JSStr`], so string literals that contain lone surrogates
/// evaluate instead of declining.
pub fn evaluate_to_js_string<'a>(
    expr: &Expression<'a>,
    ctx: &impl ConstantEvaluationCtx<'a>,
) -> Option<JSStr<'a>> {
    match expr {
        Expression::StringLiteral(lit) => Some(lit.value),
        // A template with no substitutions has a single quasi,
        // whose cooked value is already the WTF-8 string.
        Expression::TemplateLiteral(lit) if lit.expressions.is_empty() => lit.single_quasi(),
        _ => expr.to_js_string(ctx).map(|value| JSStr::from_cow_in(&value, ctx)),
    }
}

impl<'a, T: ConstantEvaluation<'a>> ConstantEvaluation<'a> for Option<T> {
    fn evaluate_value(&self, ctx: &impl ConstantEvaluationCtx<'a>) -> Option<ConstantValue<'a>> {
        self.as_ref().and_then(|t| t.evaluate_value(ctx))
    }

    fn evaluate_value_to(
        &self,
        ctx: &impl ConstantEvaluationCtx<'a>,
        target_ty: Option<ValueType>,
    ) -> Option<ConstantValue<'a>> {
        self.as_ref().and_then(|t| t.evaluate_value_to(ctx, target_ty))
    }
}

impl<'a> ConstantEvaluation<'a> for IdentifierReference<'a> {
    fn evaluate_value_to(
        &self,
        ctx: &impl ConstantEvaluationCtx<'a>,
        _target_ty: Option<ValueType>,
    ) -> Option<ConstantValue<'a>> {
        match self.name.as_str() {
            "undefined" if ctx.is_global_reference(self) => Some(ConstantValue::Undefined),
            "NaN" if ctx.is_global_reference(self) => Some(ConstantValue::Number(f64::NAN)),
            "Infinity" if ctx.is_global_reference(self) => {
                Some(ConstantValue::Number(f64::INFINITY))
            }
            _ => self
                .reference_id
                .get()
                .and_then(|reference_id| ctx.get_constant_value_for_reference_id(reference_id)),
        }
    }
}

impl<'a> ConstantEvaluation<'a> for Expression<'a> {
    fn evaluate_value_to(
        &self,
        ctx: &impl ConstantEvaluationCtx<'a>,
        target_ty: Option<ValueType>,
    ) -> Option<ConstantValue<'a>> {
        let result = match target_ty {
            Some(ValueType::Boolean) => self.to_boolean(ctx).map(ConstantValue::Boolean),
            // Trying `ToNumber` before the unary evaluator would rescan each suffix of an
            // arithmetic unary chain with an unknown operand.
            Some(ValueType::Number) if matches!(self, Expression::UnaryExpression(unary) if unary.operator.is_arithmetic()) => {
                None
            }
            Some(ValueType::Number) => self.to_number(ctx).map(ConstantValue::Number),
            Some(ValueType::BigInt) => self.to_big_int(ctx).map(ConstantValue::BigInt),
            Some(ValueType::String) => evaluate_to_js_string(self, ctx).map(ConstantValue::String),
            _ => None,
        };
        if result.is_some() {
            return result;
        }

        match self {
            Expression::BinaryExpression(e) => e.evaluate_value_to(ctx, target_ty),
            Expression::LogicalExpression(e) => e.evaluate_value_to(ctx, target_ty),
            Expression::UnaryExpression(e) => e.evaluate_value_to(ctx, target_ty),
            Expression::Identifier(ident) => ident.evaluate_value_to(ctx, target_ty),
            Expression::NumericLiteral(lit) => Some(ConstantValue::Number(lit.value)),
            Expression::NullLiteral(_) => Some(ConstantValue::Null),
            Expression::BooleanLiteral(lit) => Some(ConstantValue::Boolean(lit.value)),
            Expression::BigIntLiteral(lit) => lit.to_big_int(ctx).map(ConstantValue::BigInt),
            Expression::StringLiteral(lit) => Some(ConstantValue::String(lit.value)),
            Expression::StaticMemberExpression(e) => e.evaluate_value_to(ctx, target_ty),
            Expression::ComputedMemberExpression(e) => e.evaluate_value_to(ctx, target_ty),
            Expression::CallExpression(e) => e.evaluate_value_to(ctx, target_ty),
            Expression::SequenceExpression(e) => {
                // For sequence expression, the value is the value of the RHS.
                e.expressions.last().and_then(|e| e.evaluate_value_to(ctx, target_ty))
            }
            _ => None,
        }
    }
}

impl<'a> ConstantEvaluation<'a> for BinaryExpression<'a> {
    fn evaluate_value_to(
        &self,
        ctx: &impl ConstantEvaluationCtx<'a>,
        target_ty: Option<ValueType>,
    ) -> Option<ConstantValue<'a>> {
        // FIXME: skipped for now to avoid performance regression, can be removed
        if target_ty == Some(ValueType::Boolean) {
            return None;
        }

        binary_operation_evaluate_value_to(self.operator, &self.left, &self.right, ctx, target_ty)
    }
}

pub fn binary_operation_evaluate_value<'a, Ctx: ConstantEvaluationCtx<'a>>(
    operator: BinaryOperator,
    left: &Expression<'a>,
    right: &Expression<'a>,
    ctx: &Ctx,
) -> Option<ConstantValue<'a>> {
    binary_operation_evaluate_value_to(operator, left, right, ctx, None)
}

fn binary_operation_evaluate_value_to<'a>(
    operator: BinaryOperator,
    left: &Expression<'a>,
    right: &Expression<'a>,
    ctx: &impl ConstantEvaluationCtx<'a>,
    _target_ty: Option<ValueType>,
) -> Option<ConstantValue<'a>> {
    match operator {
        BinaryOperator::Addition => {
            use crate::to_primitive::ToPrimitive;
            let right_to_primitive = right.to_primitive(ctx);
            if right_to_primitive.is_string() == Some(true) {
                return evaluate_string_addition(left, right, ctx);
            }
            let left_to_primitive = left.to_primitive(ctx);
            match (left_to_primitive.is_string(), right_to_primitive.is_string()) {
                (Some(true), _) => evaluate_string_addition(left, right, ctx),
                (Some(false), Some(false)) => {
                    let left_to_numeric_type = left_to_primitive.to_numeric(ctx);
                    let right_to_numeric_type = right_to_primitive.to_numeric(ctx);
                    if left_to_numeric_type.is_number() && right_to_numeric_type.is_number() {
                        let lval = left.evaluate_value_to_number(ctx)?;
                        let rval = right.evaluate_value_to_number(ctx)?;
                        return Some(ConstantValue::Number(lval + rval));
                    }
                    if left_to_numeric_type.is_bigint() && right_to_numeric_type.is_bigint() {
                        let lval = left.evaluate_value_to_bigint(ctx)?;
                        let rval = right.evaluate_value_to_bigint(ctx)?;
                        return Some(ConstantValue::BigInt(lval + rval));
                    }
                    None
                }
                // An operand of unknown type may still evaluate to a string, which makes `+`
                // concatenate. Use the evaluated primitive values instead. Evaluate the right
                // operand first so an unknown operand in a left-nested chain bails out early.
                _ => {
                    let rval = right.evaluate_value(ctx)?;
                    let lval = left.evaluate_value(ctx)?;
                    add_primitive_values(lval, rval, ctx)
                }
            }
        }
        BinaryOperator::Subtraction => {
            let lval = left.evaluate_value_to_number(ctx)?;
            let rval = right.evaluate_value_to_number(ctx)?;
            Some(ConstantValue::Number(lval - rval))
        }
        BinaryOperator::Division => {
            let lval = left.evaluate_value_to_number(ctx)?;
            let rval = right.evaluate_value_to_number(ctx)?;
            Some(ConstantValue::Number(lval / rval))
        }
        BinaryOperator::Remainder => {
            let lval = left.evaluate_value_to_number(ctx)?;
            let rval = right.evaluate_value_to_number(ctx)?;
            Some(ConstantValue::Number(if rval.is_zero() { f64::NAN } else { lval % rval }))
        }
        BinaryOperator::Multiplication => {
            let lval = left.evaluate_value_to_number(ctx)?;
            let rval = right.evaluate_value_to_number(ctx)?;
            Some(ConstantValue::Number(lval * rval))
        }
        BinaryOperator::Exponential => {
            let lval = left.evaluate_value_to_number(ctx)?;
            let rval = right.evaluate_value_to_number(ctx)?;
            // `Number::exponentiate` is not IEEE 754 `pow`, which `f64::powf`
            // implements. `pow` returns `1` for a base of `1` whatever the
            // exponent, and for an exponent of `0` whatever the base; the
            // abstract operation instead returns `NaN` when the exponent is
            // `NaN`, and when the base has magnitude `1` and the exponent is
            // infinite. Only the exponent-is-zero case is shared, and `powf`
            // already agrees there.
            // <https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Exponentiation>
            // <https://tc39.es/ecma262/#sec-numeric-types-number-exponentiate>
            #[expect(clippy::float_cmp)]
            let base_is_one = lval.abs() == 1.0;
            let result = if rval.is_nan() || (base_is_one && rval.is_infinite()) {
                f64::NAN
            } else {
                lval.powf(rval)
            };
            // For now, ignore the result if it large or has a decimal part
            // so that the output does not become bigger than the input.
            if result.is_finite() && (result.fract() != 0.0 || result.abs().log10() > 4.0) {
                return None;
            }
            Some(ConstantValue::Number(result))
        }
        BinaryOperator::ShiftLeft => {
            let left = left.evaluate_value_to_number(ctx)?;
            let right = right.evaluate_value_to_number(ctx)?;
            let left = left.to_int_32();
            let right = right.to_uint_32() & 31;
            Some(ConstantValue::Number(f64::from(left << right)))
        }
        BinaryOperator::ShiftRight => {
            let left = left.evaluate_value_to_number(ctx)?;
            let right = right.evaluate_value_to_number(ctx)?;
            let left = left.to_int_32();
            let right = right.to_uint_32() & 31;
            Some(ConstantValue::Number(f64::from(left >> right)))
        }
        BinaryOperator::ShiftRightZeroFill => {
            let left = left.evaluate_value_to_number(ctx)?;
            let right = right.evaluate_value_to_number(ctx)?;
            let left = left.to_uint_32();
            let right = right.to_uint_32() & 31;
            Some(ConstantValue::Number(f64::from(left >> right)))
        }
        BinaryOperator::LessThan => is_less_than(ctx, left, right).map(|value| match value {
            ConstantValue::Undefined => ConstantValue::Boolean(false),
            _ => value,
        }),
        BinaryOperator::GreaterThan => is_less_than(ctx, right, left).map(|value| match value {
            ConstantValue::Undefined => ConstantValue::Boolean(false),
            _ => value,
        }),
        BinaryOperator::LessEqualThan => is_less_than(ctx, right, left).map(|value| match value {
            ConstantValue::Boolean(true) | ConstantValue::Undefined => {
                ConstantValue::Boolean(false)
            }
            ConstantValue::Boolean(false) => ConstantValue::Boolean(true),
            _ => unreachable!(),
        }),
        BinaryOperator::GreaterEqualThan => {
            is_less_than(ctx, left, right).map(|value| match value {
                ConstantValue::Boolean(true) | ConstantValue::Undefined => {
                    ConstantValue::Boolean(false)
                }
                ConstantValue::Boolean(false) => ConstantValue::Boolean(true),
                _ => unreachable!(),
            })
        }
        BinaryOperator::BitwiseAnd => {
            if left.value_type(ctx).is_bigint() && right.value_type(ctx).is_bigint() {
                let left_biginit = left.evaluate_value_to_bigint(ctx)?;
                let right_bigint = right.evaluate_value_to_bigint(ctx)?;
                return Some(ConstantValue::BigInt(left_biginit & right_bigint));
            }
            let left_int = left.evaluate_value_to_number(ctx)?.to_int_32();
            let right_int = right.evaluate_value_to_number(ctx)?.to_int_32();
            Some(ConstantValue::Number(f64::from(left_int & right_int)))
        }
        BinaryOperator::BitwiseOR => {
            if left.value_type(ctx).is_bigint() && right.value_type(ctx).is_bigint() {
                let left_biginit = left.evaluate_value_to_bigint(ctx)?;
                let right_bigint = right.evaluate_value_to_bigint(ctx)?;
                return Some(ConstantValue::BigInt(left_biginit | right_bigint));
            }
            let left_int = left.evaluate_value_to_number(ctx)?.to_int_32();
            let right_int = right.evaluate_value_to_number(ctx)?.to_int_32();
            Some(ConstantValue::Number(f64::from(left_int | right_int)))
        }
        BinaryOperator::BitwiseXOR => {
            if left.value_type(ctx).is_bigint() && right.value_type(ctx).is_bigint() {
                let left_biginit = left.evaluate_value_to_bigint(ctx)?;
                let right_bigint = right.evaluate_value_to_bigint(ctx)?;
                return Some(ConstantValue::BigInt(left_biginit ^ right_bigint));
            }
            let left_int = left.evaluate_value_to_number(ctx)?.to_int_32();
            let right_int = right.evaluate_value_to_number(ctx)?.to_int_32();
            Some(ConstantValue::Number(f64::from(left_int ^ right_int)))
        }
        BinaryOperator::Instanceof => {
            if let Expression::Identifier(right_ident) = right {
                let name = right_ident.name.as_str();
                if matches!(name, "Object" | "Number" | "Boolean" | "String")
                    && ctx.is_global_reference(right_ident)
                {
                    let left_ty = left.value_type(ctx);
                    if left_ty.is_undetermined() {
                        return None;
                    }
                    if name == "Object" {
                        if !left_ty.is_object() {
                            return Some(ConstantValue::Boolean(false));
                        }
                        if matches!(
                            left,
                            Expression::ArrayExpression(_)
                                | Expression::RegExpLiteral(_)
                                | Expression::FunctionExpression(_)
                                | Expression::ArrowFunctionExpression(_)
                                | Expression::ClassExpression(_)
                        ) | matches!(left, Expression::ObjectExpression(obj_expr) if obj_expr.properties.is_empty())
                        {
                            return Some(ConstantValue::Boolean(true));
                        }
                        // NOTE: `{ __proto__: null } instanceof Object` is false
                        return None;
                    }
                    return Some(ConstantValue::Boolean(false));
                }
            }
            None
        }
        BinaryOperator::StrictEquality => {
            let value = strict_equality_comparison(ctx, left, right)?;
            Some(ConstantValue::Boolean(value))
        }
        BinaryOperator::StrictInequality => {
            let value = strict_equality_comparison(ctx, left, right)?;
            Some(ConstantValue::Boolean(!value))
        }
        BinaryOperator::Equality => {
            let value = abstract_equality_comparison(ctx, left, right)?;
            Some(ConstantValue::Boolean(value))
        }
        BinaryOperator::Inequality => {
            let value = abstract_equality_comparison(ctx, left, right)?;
            Some(ConstantValue::Boolean(!value))
        }
        BinaryOperator::In => None,
    }
}

fn evaluate_string_addition<'a>(
    left: &Expression<'a>,
    right: &Expression<'a>,
    ctx: &impl ConstantEvaluationCtx<'a>,
) -> Option<ConstantValue<'a>> {
    use crate::to_primitive::ToPrimitive;

    let rval = right.evaluate_value_to_string(ctx)?;

    let Expression::BinaryExpression(first_bin) = left else {
        let lval = left.evaluate_value_to_string(ctx)?;
        return Some(ConstantValue::String(concat_two_js_strs(lval, rval, ctx)));
    };
    if first_bin.operator != BinaryOperator::Addition {
        let lval = left.evaluate_value_to_string(ctx)?;
        return Some(ConstantValue::String(concat_two_js_strs(lval, rval, ctx)));
    }

    let mut chain = SmallVec::<&BinaryExpression<'a>, 8>::new();
    chain.push(first_bin);
    let mut leftmost = &first_bin.left;
    while let Expression::BinaryExpression(bin) = leftmost
        && bin.operator == BinaryOperator::Addition
    {
        chain.push(bin);
        leftmost = &bin.left;
    }

    let (prefix, string_ops) = if leftmost.to_primitive(ctx).is_string() == Some(true) {
        (leftmost, chain.as_slice())
    } else if let Some(first_string_idx) =
        chain.iter().rposition(|bin| bin.right.to_primitive(ctx).is_string() == Some(true))
    {
        (&chain[first_string_idx].left, &chain[..=first_string_idx])
    } else {
        let lval = left.evaluate_value_to_string(ctx)?;
        return Some(ConstantValue::String(concat_two_js_strs(lval, rval, ctx)));
    };

    let mut parts = SmallVec::<JSStr<'a>, 8>::with_capacity(string_ops.len() + 2);
    parts.push(rval);
    for bin in string_ops {
        parts.push(bin.right.evaluate_value_to_string(ctx)?);
    }
    parts.push(prefix.evaluate_value_to_string(ctx)?);

    let mut non_empty = None;
    let mut non_empty_count = 0usize;
    let mut capacity = 0usize;
    for &value in &parts {
        if !value.is_empty() {
            non_empty = Some(value);
            non_empty_count += 1;
            capacity = capacity.checked_add(value.len())?;
        }
    }
    let joined = match non_empty_count {
        0 => JSStr::empty(),
        1 => non_empty.unwrap(),
        _ => {
            let mut builder = JSStrBuilder::with_capacity_in(capacity, ctx);
            for value in parts.into_iter().rev() {
                if !value.is_empty() {
                    builder.push_js_str(value);
                }
            }
            builder.into_js_str()
        }
    };
    Some(ConstantValue::String(joined))
}

fn concat_two_js_strs<'a>(
    left: JSStr<'a>,
    right: JSStr<'a>,
    ctx: &impl ConstantEvaluationCtx<'a>,
) -> JSStr<'a> {
    if left.is_empty() {
        right
    } else if right.is_empty() {
        left
    } else {
        JSStr::from_js_strs_array_in([left, right], ctx)
    }
}

/// Apply `+` to primitive values.
///
/// <https://tc39.es/ecma262/#sec-applystringornumericbinaryoperator>
fn add_primitive_values<'a>(
    left: ConstantValue<'a>,
    right: ConstantValue<'a>,
    ctx: &impl ConstantEvaluationCtx<'a>,
) -> Option<ConstantValue<'a>> {
    match (left, right) {
        (ConstantValue::String(lval), rval) => {
            let rval = rval.into_js_str(ctx)?;
            Some(ConstantValue::String(concat_two_js_strs(lval, rval, ctx)))
        }
        (lval, ConstantValue::String(rval)) => {
            let lval = lval.into_js_str(ctx)?;
            Some(ConstantValue::String(concat_two_js_strs(lval, rval, ctx)))
        }
        (ConstantValue::BigInt(lval), ConstantValue::BigInt(rval)) => {
            Some(ConstantValue::BigInt(lval + rval))
        }
        // Mixing BigInt and other numeric values throws.
        (ConstantValue::BigInt(_), _) | (_, ConstantValue::BigInt(_)) => None,
        (lval, rval) => Some(ConstantValue::Number(lval.to_number(ctx)? + rval.to_number(ctx)?)),
    }
}

impl<'a> ConstantEvaluation<'a> for LogicalExpression<'a> {
    fn evaluate_value_to(
        &self,
        ctx: &impl ConstantEvaluationCtx<'a>,
        target_ty: Option<ValueType>,
    ) -> Option<ConstantValue<'a>> {
        match self.operator {
            LogicalOperator::And => match self.left.evaluate_value_to_boolean(ctx) {
                Some(true) => self.right.evaluate_value(ctx),
                Some(false) => self.left.evaluate_value(ctx),
                None => {
                    // ToBoolean(a && false) -> false
                    if target_ty == Some(ValueType::Boolean)
                        && self.right.evaluate_value_to_boolean(ctx) == Some(false)
                    {
                        Some(ConstantValue::Boolean(false))
                    } else {
                        None
                    }
                }
            },
            LogicalOperator::Or => match self.left.evaluate_value_to_boolean(ctx) {
                Some(true) => self.left.evaluate_value(ctx),
                Some(false) => self.right.evaluate_value(ctx),
                None => {
                    // ToBoolean(a || true) -> true
                    if target_ty == Some(ValueType::Boolean)
                        && self.right.evaluate_value_to_boolean(ctx) == Some(true)
                    {
                        Some(ConstantValue::Boolean(true))
                    } else {
                        None
                    }
                }
            },
            LogicalOperator::Coalesce => None,
        }
    }
}

impl<'a> ConstantEvaluation<'a> for UnaryExpression<'a> {
    fn evaluate_value_to(
        &self,
        ctx: &impl ConstantEvaluationCtx<'a>,
        _target_ty: Option<ValueType>,
    ) -> Option<ConstantValue<'a>> {
        match self.operator {
            UnaryOperator::Typeof => {
                let arg_ty = self.argument.value_type(ctx);
                let s = match arg_ty {
                    ValueType::BigInt => "bigint",
                    ValueType::Number => "number",
                    ValueType::String => "string",
                    ValueType::Boolean => "boolean",
                    ValueType::Undefined => "undefined",
                    ValueType::Null => "object",
                    _ => match &self.argument {
                        Expression::ObjectExpression(_) | Expression::ArrayExpression(_) => {
                            "object"
                        }
                        Expression::ClassExpression(_)
                        | Expression::FunctionExpression(_)
                        | Expression::ArrowFunctionExpression(_) => "function",
                        _ => return None,
                    },
                };
                Some(ConstantValue::String(JSStr::from(s)))
            }
            UnaryOperator::Void => Some(ConstantValue::Undefined),
            UnaryOperator::LogicalNot => {
                self.argument.evaluate_value_to_boolean(ctx).map(|b| !b).map(ConstantValue::Boolean)
            }
            UnaryOperator::UnaryPlus => {
                self.argument.evaluate_value_to_number(ctx).map(ConstantValue::Number)
            }
            UnaryOperator::UnaryNegation => match self.argument.value_type(ctx) {
                ValueType::BigInt => self
                    .argument
                    .evaluate_value_to_bigint(ctx)
                    .map(|v| -v)
                    .map(ConstantValue::BigInt),
                ValueType::Number => self
                    .argument
                    .evaluate_value_to_number(ctx)
                    .map(|v| if v.is_nan() { v } else { -v })
                    .map(ConstantValue::Number),
                ValueType::Undefined => Some(ConstantValue::Number(f64::NAN)),
                ValueType::Null => Some(ConstantValue::Number(-0.0)),
                _ => None,
            },
            UnaryOperator::BitwiseNot => match self.argument.value_type(ctx) {
                ValueType::BigInt => self
                    .argument
                    .evaluate_value_to_bigint(ctx)
                    .map(|v| !v)
                    .map(ConstantValue::BigInt),
                #[expect(clippy::cast_lossless)]
                _ => self
                    .argument
                    .evaluate_value_to_number(ctx)
                    .map(|v| (!v.to_int_32()) as f64)
                    .map(ConstantValue::Number),
            },
            UnaryOperator::Delete => None,
        }
    }
}

impl<'a> ConstantEvaluation<'a> for StaticMemberExpression<'a> {
    fn evaluate_value_to(
        &self,
        ctx: &impl ConstantEvaluationCtx<'a>,
        _target_ty: Option<ValueType>,
    ) -> Option<ConstantValue<'a>> {
        match self.property.name.as_str() {
            "length" => evaluate_value_length(&self.object, ctx),
            _ => None,
        }
    }
}

impl<'a> ConstantEvaluation<'a> for ComputedMemberExpression<'a> {
    fn evaluate_value_to(
        &self,
        ctx: &impl ConstantEvaluationCtx<'a>,
        _target_ty: Option<ValueType>,
    ) -> Option<ConstantValue<'a>> {
        match &self.expression {
            Expression::StringLiteral(s) if s.value == "length" => {
                evaluate_value_length(&self.object, ctx)
            }
            _ => None,
        }
    }
}

fn evaluate_value_length<'a>(
    object: &Expression<'a>,
    ctx: &impl ConstantEvaluationCtx<'a>,
) -> Option<ConstantValue<'a>> {
    if let Some(ConstantValue::String(s)) = object.evaluate_value(ctx) {
        Some(ConstantValue::Number(s.len_utf16().to_f64().unwrap()))
    } else if let Expression::ArrayExpression(arr) = object {
        if arr.elements.iter().any(|e| matches!(e, ArrayExpressionElement::SpreadElement(_))) {
            None
        } else {
            Some(ConstantValue::Number(arr.elements.len().to_f64().unwrap()))
        }
    } else {
        None
    }
}

impl<'a> ConstantEvaluation<'a> for CallExpression<'a> {
    fn evaluate_value_to(
        &self,
        ctx: &impl ConstantEvaluationCtx<'a>,
        _target_ty: Option<ValueType>,
    ) -> Option<ConstantValue<'a>> {
        call_expr::try_fold_known_global_methods(&self.callee, &self.arguments, ctx)
    }
}

#[cfg(test)]
pub(super) mod tests {
    use oxc_allocator::{Allocator, GetAllocator};
    use oxc_ast::builder::{DummyAstBuilder, GetAstBuilder};
    use oxc_span::SPAN;

    use super::*;
    use crate::{
        GlobalContext,
        side_effects::{MayHaveSideEffectsContext, PropertyReadSideEffects},
    };

    pub(super) struct TestContext<'a>(pub(super) DummyAstBuilder<'a>);

    impl<'a> GetAllocator<'a> for TestContext<'a> {
        fn allocator(&self) -> &'a Allocator {
            self.0.allocator()
        }
    }

    impl<'a> GetAstBuilder<'a> for TestContext<'a> {
        type Builder = DummyAstBuilder<'a>;

        fn builder(&self) -> &DummyAstBuilder<'a> {
            &self.0
        }
    }

    impl<'a> GlobalContext<'a> for TestContext<'a> {
        fn is_global_reference(&self, _: &IdentifierReference<'a>) -> bool {
            false
        }
    }

    impl<'a> MayHaveSideEffectsContext<'a> for TestContext<'a> {
        fn annotations(&self) -> bool {
            false
        }

        fn manual_pure_functions(&self, _: &Expression) -> bool {
            false
        }

        fn property_read_side_effects(&self) -> PropertyReadSideEffects {
            PropertyReadSideEffects::All
        }

        fn unknown_global_side_effects(&self) -> bool {
            true
        }
    }

    impl<'a> ConstantEvaluationCtx<'a> for TestContext<'a> {}

    #[test]
    fn left_nested_string_chain_allocations() {
        let chunk = "x".repeat(256);
        let allocator = Allocator::new();
        let ctx = TestContext(DummyAstBuilder::new(&allocator));
        let add = |left, right| {
            Expression::new_binary_expression(SPAN, left, BinaryOperator::Addition, right, &ctx)
        };
        let str_lit = |value| Expression::new_string_literal(SPAN, value, None, &ctx);
        let chain = |count| {
            (1..count).fold(str_lit(JSStr::from(chunk.as_str())), |acc, _| {
                add(acc, str_lit(JSStr::from(chunk.as_str())))
            })
        };

        // Full constant chain allocates once for the final joined string rather than
        // allocating quadratic intermediate prefixes at each `+` node.
        let expr = chain(256);
        let before = allocator.used_bytes();
        let result = expr.evaluate_value(&ctx).unwrap().into_string().unwrap();
        assert_eq!(result.len(), 256 * chunk.len());
        assert_eq!(allocator.used_bytes() - before, 256 * chunk.len());

        // Chains containing an unknown operand (at the end or in the middle) bail before
        // allocating anything in the arena.
        let unknown_rhs = add(chain(256), Expression::new_identifier(SPAN, "unknown", &ctx));
        let unknown_mid = add(
            add(chain(256), Expression::new_identifier(SPAN, "unknown", &ctx)),
            str_lit(JSStr::from("tail")),
        );
        for expr in [unknown_rhs, unknown_mid] {
            let before = allocator.used_bytes();
            assert!(expr.evaluate_value(&ctx).is_none());
            assert_eq!(allocator.used_bytes() - before, 0);
        }

        // A chain with only one non-empty segment (`"" + chunk + ""`) reuses it without allocating.
        let single = add(
            add(str_lit(JSStr::empty()), str_lit(JSStr::from(chunk.as_str()))),
            str_lit(JSStr::empty()),
        );
        let before = allocator.used_bytes();
        let result = single.evaluate_value(&ctx).unwrap().into_string().unwrap();
        assert_eq!(allocator.used_bytes() - before, 0);
        assert_eq!(result.as_str(), Some(chunk.as_str()));
    }

    #[test]
    fn large_negative_exponential_is_not_folded() {
        let allocator = Allocator::new();
        let ctx = TestContext(DummyAstBuilder::new(&allocator));
        let num = |n: f64| Expression::new_numeric_literal(SPAN, n, None, &ctx);
        let neg = |n: f64| {
            Expression::new_unary_expression(SPAN, UnaryOperator::UnaryNegation, num(n), &ctx)
        };
        let pow = |left, right| {
            Expression::new_binary_expression(SPAN, left, BinaryOperator::Exponential, right, &ctx)
        };

        // Positive large results (`10 ** 5 = 100_000`) are skipped to avoid larger output.
        assert!(pow(num(10.0), num(5.0)).evaluate_value(&ctx).is_none());
        // Negative bases with odd exponents must follow the same magnitude limit.
        assert!(pow(neg(10.0), num(5.0)).evaluate_value(&ctx).is_none());
        assert!(pow(neg(2.0), num(53.0)).evaluate_value(&ctx).is_none());
        assert!(pow(neg(10_001.0), num(1.0)).evaluate_value(&ctx).is_none());
        // Small negative results (`(-10) ** 3 = -1000`) and boundary (`-10_000`, `10_000`) still fold.
        assert_eq!(
            pow(neg(10.0), num(3.0)).evaluate_value(&ctx).unwrap().into_number(),
            Some(-1000.0)
        );
        assert_eq!(
            pow(neg(10_000.0), num(1.0)).evaluate_value(&ctx).unwrap().into_number(),
            Some(-10_000.0)
        );
        assert_eq!(
            pow(neg(10.0), num(4.0)).evaluate_value(&ctx).unwrap().into_number(),
            Some(10_000.0)
        );
    }
}
