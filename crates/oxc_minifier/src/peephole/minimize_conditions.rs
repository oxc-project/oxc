use oxc_allocator::ReplaceWith;
use oxc_ast::ast::*;
use oxc_compat::ESFeature;
use oxc_ecmascript::{
    constant_evaluation::{ConstantEvaluation, ConstantValue, DetermineValueType, IsInt32OrUint32},
    side_effects::MayHaveSideEffects,
};
use oxc_span::GetSpan;
use oxc_syntax::precedence::GetPrecedence;

use crate::{CompressOptionsUnused, TraverseCtx, generated::ancestor::Ancestor};

use super::PeepholeOptimizations;

/// Minimize Conditions
///
/// <https://github.com/google/closure-compiler/blob/v20240609/src/com/google/javascript/jscomp/PeepholeMinimizeConditions.java>
impl<'a> PeepholeOptimizations {
    // The goal of this function is to "rotate" the AST if it's possible to use the
    // left-associative property of the operator to avoid unnecessary parentheses.
    //
    // When using this, make absolutely sure that the operator is actually
    // associative. For example, the "+" operator is not associative for
    // floating-point numbers.
    pub fn join_with_left_associative_op(
        span: Span,
        op: LogicalOperator,
        a: Expression<'a>,
        b: Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        // "(a, b) op c" => "a, b op c"
        if let Expression::SequenceExpression(mut sequence_expr) = a {
            if let Some(right) = sequence_expr.expressions.pop() {
                sequence_expr
                    .expressions
                    .push(Self::join_with_left_associative_op(span, op, right, b, ctx));
            }
            return Expression::SequenceExpression(sequence_expr);
        }
        let mut a = a;
        let mut b = b;
        // "a op (b op c)" => "(a op b) op c"
        // "a op (b op (c op d))" => "((a op b) op c) op d"
        let mut logic_expr = loop {
            match b {
                Expression::LogicalExpression(mut chain) if chain.operator == op => {
                    // Rebuilding the left spine on every prepend takes quadratic arena space.
                    chain.left.replace_with(|left| {
                        Self::join_with_left_associative_op(span, op, a, left, ctx)
                    });
                    if matches!(&chain.right, Expression::LogicalExpression(e) if e.operator == op)
                        || matches!(chain.right, Expression::SequenceExpression(_))
                    {
                        // The right operand may need further rotation.
                        let LogicalExpression { left, right, .. } = chain.unbox();
                        a = left;
                        b = right;
                        continue;
                    }
                    chain.span = span;
                    break Expression::LogicalExpression(chain);
                }
                // "a op (b, c op d)" => "a op (b, c) op d" when `c` needs parentheses
                // as the left operand of `op`, which the sequence's own parentheses
                // then cover: "a && (b, (c || d) && e)" => "a && (b, c || d) && e"
                Expression::SequenceExpression(mut sequence_expr)
                    if matches!(
                        sequence_expr.expressions.last(),
                        Some(Expression::LogicalExpression(last))
                            if last.operator == op && Self::binds_looser_than_logical(&last.left, op)
                    ) =>
                {
                    let Some(Expression::LogicalExpression(last)) = sequence_expr.expressions.pop()
                    else {
                        unreachable!()
                    };
                    let LogicalExpression { left, right, .. } = last.unbox();
                    sequence_expr.expressions.push(left);
                    a = Self::join_with_left_associative_op(
                        span,
                        op,
                        a,
                        Expression::SequenceExpression(sequence_expr),
                        ctx,
                    );
                    b = right;
                }
                b => break Expression::new_logical_expression(span, a, op, b, ctx),
            }
        };
        Self::minimize_logical_expression(&mut logic_expr, ctx);
        logic_expr
    }

    /// Whether `expr` needs parentheses as the left operand of a logical `op`.
    fn binds_looser_than_logical(expr: &Expression<'a>, op: LogicalOperator) -> bool {
        match expr {
            Expression::LogicalExpression(e) => e.operator != op,
            Expression::AssignmentExpression(_)
            | Expression::ConditionalExpression(_)
            | Expression::ArrowFunctionExpression(_)
            | Expression::YieldExpression(_)
            | Expression::SequenceExpression(_) => true,
            _ => false,
        }
    }

    // `typeof foo === 'number'` -> `typeof foo == 'number'`
    //  ^^^^^^^^^^ `ctx.expression_value_type(&e.left).is_string()` is `true`.
    // `a instanceof b === true` -> `a instanceof b`
    // `a instanceof b === false` -> `!(a instanceof b)`
    //  ^^^^^^^^^^^^^^ `ctx.expression_value_type(&e.left).is_boolean()` is `true`.
    // `x >> +y !== 0` -> `!!(x >> +y)`
    //  ^^^^^^^ `e.left.is_int32_or_uint32(ctx)` is `true`.
    pub fn minimize_binary(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::BinaryExpression(e) = expr else { return };
        if !e.operator.is_equality() {
            return;
        }
        // `NaN == 0` and `!NaN` differ, so require proof that the left side is a non-NaN Number.
        if e.right.is_number_0() && e.left.is_int32_or_uint32(ctx) {
            let inequal =
                matches!(e.operator, BinaryOperator::Inequality | BinaryOperator::StrictInequality);
            ctx.replace_expression_with(expr, |old, ctx| {
                let Expression::BinaryExpression(e) = old else { unreachable!() };
                let e = e.unbox();
                let value =
                    if inequal { Self::minimize_not(e.span, e.left, ctx, true) } else { e.left };
                Expression::new_unary_expression(e.span, UnaryOperator::LogicalNot, value, ctx)
            });
            return;
        }
        let left = e.left.value_type(ctx);
        if left.is_undetermined() {
            return;
        }
        let right = e.right.value_type(ctx);
        if right.is_undetermined() {
            return;
        }
        if left == right {
            match e.operator {
                BinaryOperator::StrictInequality => {
                    e.operator = BinaryOperator::Inequality;
                    ctx.notice_change();
                }
                BinaryOperator::StrictEquality => {
                    e.operator = BinaryOperator::Equality;
                    ctx.notice_change();
                }
                _ => {}
            }
        }
        if !left.is_boolean() || e.right.may_have_side_effects(ctx) {
            return;
        }
        let Some(mut b) = e.right.evaluate_value(ctx).and_then(ConstantValue::into_boolean) else {
            return;
        };
        if matches!(e.operator, BinaryOperator::Inequality) {
            b = !b;
        }

        ctx.drop_expression(&e.right);
        ctx.replace_expression_with(expr, |old, ctx| {
            let Expression::BinaryExpression(e) = old else { unreachable!() };
            let e = e.unbox();
            if b { e.left } else { Self::minimize_not(e.span, e.left, ctx, false) }
        });
    }

    /// Compress `foo == true` into `foo == 1`.
    ///
    /// - `foo == true` => `foo == 1`
    /// - `foo != false` => `foo != 0`
    ///
    /// In `IsLooselyEqual`, `true` and `false` are converted to `1` and `0` first.
    /// <https://tc39.es/ecma262/multipage/abstract-operations.html#sec-islooselyequal>
    pub fn minimize_loose_boolean(e: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::BinaryExpression(e) = e else { return };
        if !matches!(e.operator, BinaryOperator::Equality | BinaryOperator::Inequality) {
            return;
        }
        let e = e.as_mut();
        for operand in [&mut e.left, &mut e.right] {
            if let Some(ConstantValue::Boolean(value)) = operand.evaluate_value(ctx)
                && !operand.may_have_side_effects(ctx)
            {
                let new_expr = Expression::new_numeric_literal(
                    operand.span(),
                    if value { 1.0 } else { 0.0 },
                    None,
                    ctx,
                );
                ctx.replace_expression(operand, new_expr);
                return;
            }
        }
    }

    /// Returns the identifier or the assignment target's identifier of the given expression.
    pub fn extract_id_or_assign_to_id<'b>(
        expr: &'b Expression<'a>,
    ) -> Option<&'b IdentifierReference<'a>> {
        match expr {
            Expression::Identifier(id) => Some(id),
            Expression::AssignmentExpression(assign_expr) => {
                if assign_expr.operator.is_assign()
                    && let AssignmentTarget::AssignmentTargetIdentifier(id) = &assign_expr.left
                {
                    return Some(id);
                }
                None
            }
            _ => None,
        }
    }

    /// Compress `a = a || b` to `a ||= b`
    ///
    /// This can only be done for resolved identifiers as this would avoid setting `a` when `a` is truthy.
    pub fn minimize_normal_assignment_to_combined_logical_assignment(
        expr: &mut AssignmentExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if !ctx.supports_feature(ESFeature::ES2021LogicalAssignmentOperators)
            || !matches!(expr.operator, AssignmentOperator::Assign)
        {
            return;
        }

        let Expression::LogicalExpression(logical_expr) = &mut expr.right else { return };
        // NOTE: if the right hand side is an anonymous function, applying this compression will
        // set the `name` property of that function.
        // Since codes relying on the fact that function's name is undefined should be rare,
        // we do this compression even if `keep_names` is enabled.

        let (
            AssignmentTarget::AssignmentTargetIdentifier(write_id_ref),
            Expression::Identifier(read_id_ref),
        ) = (&expr.left, &logical_expr.left)
        else {
            return;
        };
        // It should also early return when the reference might refer to a reference value created by a with statement
        // when the minifier supports with statements
        if write_id_ref.name != read_id_ref.name || ctx.is_global_reference(write_id_ref) {
            return;
        }

        let operator = logical_expr.operator.to_assignment_operator();
        ctx.drop_expression(&logical_expr.left);
        ctx.replace_expression_with(&mut expr.right, |e, _ctx| {
            let Expression::LogicalExpression(e) = e else { unreachable!() };
            e.unbox().right
        });
        ctx.set_assignment_operator(expr, operator);
    }

    /// Compress `a = a + b` to `a += b`
    pub fn minimize_normal_assignment_to_combined_assignment(
        expr: &mut AssignmentExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if !matches!(expr.operator, AssignmentOperator::Assign) {
            return;
        }
        let Expression::BinaryExpression(binary_expr) = &expr.right else { return };
        let Some(new_op) = binary_expr.operator.to_assignment_operator() else { return };
        if !Self::has_no_side_effect_for_evaluation_same_target(&expr.left, &binary_expr.left, ctx)
        {
            return;
        }

        ctx.drop_expression(&binary_expr.left);
        ctx.replace_expression_with(&mut expr.right, |e, _ctx| {
            let Expression::BinaryExpression(e) = e else { unreachable!() };
            e.unbox().right
        });
        ctx.set_assignment_operator(expr, new_op);
    }

    /// `return x += y` → `return x + y` when the assignment is the only read of a local.
    pub fn minimize_returned_assignment(
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> bool {
        let Expression::AssignmentExpression(assign) = expr else { unreachable!() };
        if !matches!(
            ctx.parent(),
            Ancestor::ReturnStatementArgument(_) | Ancestor::ArrowFunctionExpressionBody(_)
        ) || ctx.options().unused != CompressOptionsUnused::Remove
        {
            return false;
        }
        let Some(op) = assign.operator.to_binary_operator() else { return false };
        let AssignmentTarget::AssignmentTargetIdentifier(id) = &assign.left else { return false };
        let scoping = ctx.scoping();
        let Some(symbol) = scoping.get_reference(id.reference_id()).symbol_id() else {
            return false;
        };
        let flags = scoping.symbol_flags(symbol);
        let scope = scoping.symbol_scope_id(symbol);
        if !flags.is_variable()
            || flags.is_const_variable()
            || ctx.state.symbols.is_implicitly_observable(symbol)
            || !ctx.state.symbols.references(symbol).has_single_read()
            || scoping.scope_flags(scope).contains_direct_eval()
            || Self::read_crosses_function_boundary(ctx.current_scope_id(), scope, ctx)
        {
            return false;
        }
        // A finally block can cancel the return and let a loop repeat the same read.
        for ancestor in ctx.ancestors() {
            match ancestor {
                Ancestor::FunctionBody(_) | Ancestor::ArrowFunctionExpressionBody(_) => break,
                Ancestor::WithStatementBody(_)
                | Ancestor::TryStatementBlock(_)
                | Ancestor::TryStatementHandler(_) => return false,
                _ => {}
            }
        }
        // Extra parentheses around the right operand would cost more than the saved `=`.
        match &assign.right {
            Expression::BinaryExpression(rhs) if rhs.operator.precedence() <= op.precedence() => {
                return false;
            }
            Expression::LogicalExpression(_)
            | Expression::ConditionalExpression(_)
            | Expression::AssignmentExpression(_)
            | Expression::ArrowFunctionExpression(_)
            | Expression::YieldExpression(_)
            | Expression::PrivateInExpression(_) => return false,
            _ => {}
        }
        let left = ctx.new_read_identifier(id.span, id.name, Some(symbol));
        ctx.replace_expression_with(expr, |old, ctx| {
            let Expression::AssignmentExpression(assign) = old else { unreachable!() };
            let assign = assign.unbox();
            ctx.drop_assignment_target(&assign.left);
            Expression::new_binary_expression(assign.span, left, op, assign.right, ctx)
        });
        true
    }

    /// Compress `a -= 1` to `--a` and `a -= -1` to `++a`
    #[expect(clippy::float_cmp)]
    pub fn minimize_assignment_to_update_expression(
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let Expression::AssignmentExpression(e) = expr else { return };
        if e.operator != AssignmentOperator::Subtraction || !e.left.is_simple_assignment_target() {
            return;
        }
        let operator = if let Expression::NumericLiteral(num) = &e.right {
            if num.value == 1.0 {
                UpdateOperator::Decrement
            } else if num.value == -1.0 {
                UpdateOperator::Increment
            } else {
                return;
            }
        } else {
            return;
        };
        ctx.replace_expression_with(expr, |e, ctx| {
            let Expression::AssignmentExpression(e) = e else {
                unreachable!();
            };
            let e = e.unbox();
            let target = e.left.into_simple_assignment_target();
            Expression::new_update_expression(e.span, operator, true, target, ctx)
        });
    }
}
