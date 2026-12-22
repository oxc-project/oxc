use crate::{
    TraverseCtx,
    state::{MinifierState, Mode},
    traverse_context::as_direct_eval_call,
};
use oxc_allocator::{ArenaVec, TakeIn};
use oxc_ast::ast::*;
use oxc_compat::ESFeature;
use oxc_ecmascript::{
    constant_evaluation::{ConstantEvaluation, ConstantValue, DetermineValueType},
    side_effects::MayHaveSideEffects,
};
use oxc_span::{ContentEq, GetSpan};
use oxc_syntax::{precedence::Precedence, symbol::SymbolFlags};

use super::{FindVarOrTaggedTemplate, PeepholeOptimizations};

impl<'a, M: Mode> PeepholeOptimizations<M> {
    pub fn minimize_conditional(
        span: Span,
        test: Expression<'a>,
        consequent: Expression<'a>,
        alternate: Expression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> Expression<'a> {
        // "(a, b) ? c : d" => "a, b ? c : d"
        if let Expression::SequenceExpression(mut sequence_expr) = test {
            if let Some(test) = sequence_expr.expressions.pop() {
                sequence_expr
                    .expressions
                    .push(Self::minimize_conditional(span, test, consequent, alternate, ctx));
            }
            return Expression::SequenceExpression(sequence_expr);
        }

        let mut expr =
            Expression::new_conditional_expression(span, test, consequent, alternate, ctx);
        Self::minimize_conditional_expression(&mut expr, ctx);
        expr
    }

    /// `MangleIfExpr`: <https://github.com/evanw/esbuild/blob/v0.24.2/internal/js_ast/js_ast_helpers.go#L2745>
    pub fn minimize_conditional_expression(
        slot: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let Expression::ConditionalExpression(expr) = slot else { unreachable!() };
        let expr = expr.as_mut();
        match &mut expr.test {
            // `(a, b) ? c : d` => `a, b ? c : d`
            Expression::SequenceExpression(sequence_expr)
                if sequence_expr.expressions.len() > 1 =>
            {
                ctx.replace_conditional_with(slot, |cond, ctx| {
                    Self::minimize_conditional(
                        cond.span,
                        cond.test,
                        cond.consequent,
                        cond.alternate,
                        ctx,
                    )
                });
                return;
            }
            // "!a ? b : c" => "a ? c : b"
            Expression::UnaryExpression(test_expr) if test_expr.operator.is_not() => {
                std::mem::swap(&mut expr.consequent, &mut expr.alternate);
                ctx.replace_expression_with(&mut expr.test, Self::unwrap_unary);
                return Self::minimize_conditional_expression(slot, ctx);
            }
            Expression::Identifier(id) => {
                // "a ? a : b" => "a || b"
                if let Expression::Identifier(id2) = &expr.consequent
                    && id.name == id2.name
                    && !id.may_have_side_effects(ctx)
                {
                    ctx.replace_conditional_with(slot, |cond, ctx| {
                        ctx.drop_expression(&cond.consequent);
                        Self::join_with_left_associative_op(
                            cond.span,
                            LogicalOperator::Or,
                            cond.test,
                            cond.alternate,
                            ctx,
                        )
                    });
                    return;
                }
                // "a ? b : a" => "a && b"
                if let Expression::Identifier(id2) = &expr.alternate
                    && id.name == id2.name
                    && !id.may_have_side_effects(ctx)
                {
                    ctx.replace_conditional_with(slot, |cond, ctx| {
                        ctx.drop_expression(&cond.alternate);
                        Self::join_with_left_associative_op(
                            cond.span,
                            LogicalOperator::And,
                            cond.test,
                            cond.consequent,
                            ctx,
                        )
                    });
                    return;
                }
            }
            // `x != y ? b : c` -> `x == y ? c : b`
            Expression::BinaryExpression(test_expr)
                if matches!(
                    test_expr.operator,
                    BinaryOperator::Inequality | BinaryOperator::StrictInequality
                ) =>
            {
                test_expr.operator = test_expr.operator.equality_inverse_operator().unwrap();
                std::mem::swap(&mut expr.consequent, &mut expr.alternate);
                ctx.notice_change();
                return Self::minimize_conditional_expression(slot, ctx);
            }
            _ => {}
        }

        // `a ? b ? c : d : d` => `a && b ? c : d`
        // `a ? b : c ? b : d` => `a || c ? b : d`
        let nested = match (&mut expr.consequent, &mut expr.alternate) {
            (Expression::ConditionalExpression(inner), other)
                if ctx.expr_eq(&inner.alternate, other) =>
            {
                Some((&mut expr.consequent, LogicalOperator::And))
            }
            (other, Expression::ConditionalExpression(inner))
                if ctx.expr_eq(&inner.consequent, other) =>
            {
                Some((&mut expr.alternate, LogicalOperator::Or))
            }
            _ => None,
        };
        if let Some((branch, operator)) = nested {
            ctx.replace_conditional_with(branch, |inner, ctx| {
                let (keep, discard) = if operator.is_and() {
                    (inner.consequent, inner.alternate)
                } else {
                    (inner.alternate, inner.consequent)
                };
                ctx.drop_expression(&discard);
                ctx.replace_expression_with(&mut expr.test, |left, ctx| {
                    Self::join_with_left_associative_op(
                        left.span(),
                        operator,
                        left,
                        inner.test,
                        ctx,
                    )
                });
                keep
            });
            return Self::minimize_conditional_expression(slot, ctx);
        }

        if let Some(folded) = Self::fold_sequence_branches(expr, ctx) {
            ctx.replace_expression(slot, folded);
            return;
        }

        // `a ? b || c : c` => `(a && b) || c`
        // `a ? c : b && c` => `(a || b) && c`
        let logical = match (&mut expr.consequent, &mut expr.alternate) {
            (Expression::LogicalExpression(inner), other)
                if inner.operator.is_or() && ctx.expr_eq(&inner.right, other) =>
            {
                Some(LogicalOperator::And)
            }
            (other, Expression::LogicalExpression(inner))
                if inner.operator.is_and() && ctx.expr_eq(&inner.right, other) =>
            {
                Some(LogicalOperator::Or)
            }
            _ => None,
        };
        if let Some(operator) = logical {
            ctx.replace_conditional_with(slot, |cond, ctx| {
                let (branch, discard) = if operator.is_and() {
                    (cond.consequent, cond.alternate)
                } else {
                    (cond.alternate, cond.consequent)
                };
                let Expression::LogicalExpression(mut logical) = branch else { unreachable!() };
                logical.span = cond.span;
                ctx.replace_expression_with(&mut logical.left, |left, ctx| {
                    Self::join_with_left_associative_op(
                        cond.test.span(),
                        operator,
                        cond.test,
                        left,
                        ctx,
                    )
                });
                ctx.drop_expression(&discard);
                Expression::LogicalExpression(logical)
            });
            return;
        }

        // `a ? b(c, d) : b(e, d)` -> `b(a ? c : e, d)`, also for `new`.
        let merge = match (&expr.consequent, &expr.alternate) {
            (Expression::CallExpression(a), Expression::CallExpression(b)) => {
                if ctx.state.is_no_inline(a.span) != ctx.state.is_no_inline(b.span) {
                    return;
                }
                Self::can_merge_conditional_arguments(
                    &expr.test,
                    &a.callee,
                    &b.callee,
                    &a.arguments,
                    &b.arguments,
                    ctx,
                )
            }
            (Expression::NewExpression(a), Expression::NewExpression(b)) => {
                Self::can_merge_conditional_arguments(
                    &expr.test,
                    &a.callee,
                    &b.callee,
                    &a.arguments,
                    &b.arguments,
                    ctx,
                )
            }
            _ => false,
        };
        if merge {
            ctx.replace_conditional_with(slot, Self::merge_conditional_arguments);
            return;
        }

        if Self::can_merge_conditional_assignment(expr, ctx) {
            ctx.replace_conditional_with(slot, |cond, ctx| {
                let Expression::AssignmentExpression(a) = cond.consequent else { unreachable!() };
                let Expression::AssignmentExpression(b) = cond.alternate else { unreachable!() };
                let (a, b) = (a.unbox(), b.unbox());
                let value = Self::minimize_conditional(cond.span, cond.test, a.right, b.right, ctx);
                let result = ctx.new_assignment_expression(cond.span, a.operator, b.left, value);
                ctx.drop_assignment_target(&a.left);
                result
            });
            return;
        }

        // Try using the "??" or "?." operators.
        // `!=` was already normalized to `==` with swapped branches above.
        if (ctx.supports_feature(ESFeature::ES2020NullishCoalescingOperator)
            || ctx.supports_feature(ESFeature::ES2020OptionalChaining))
            && let Expression::BinaryExpression(test_binary) = &mut expr.test
            && test_binary.operator == BinaryOperator::Equality
            && let Some(value_expr) = Self::extract_null_comparison_operand(test_binary)
            && let Some(id) = Self::extract_id_or_assign_to_id(value_expr)
            && let Some(symbol) = ctx.scoping().get_reference(id.reference_id()).symbol_id()
            // In sloppy mode, assigning to a named function expression's inner
            // binding yields the RHS but leaves the binding unchanged.
            && !(matches!(value_expr, Expression::AssignmentExpression(_))
                && ctx.scoping().symbol_flags(symbol).contains(SymbolFlags::FunctionExpression))
        {
            let target_id_name = id.name;
            if ctx.supports_feature(ESFeature::ES2020NullishCoalescingOperator)
                && expr.alternate.is_specific_id(target_id_name)
            {
                // `a == null ? b : a` -> `a ?? b`
                // `(a = foo) == null ? b : a` -> `(a = foo) ?? b`
                ctx.replace_conditional_with(slot, |cond, ctx| {
                    ctx.drop_expression(&cond.alternate);
                    Expression::new_logical_expression(
                        cond.span,
                        Self::into_null_comparison_operand(cond.test),
                        LogicalOperator::Coalesce,
                        cond.consequent,
                        ctx,
                    )
                });
                return;
            }
            if ctx.supports_feature(ESFeature::ES2020OptionalChaining)
                && ctx.is_expression_undefined(&expr.consequent)
                && Self::inject_optional_chaining_if_matched(
                    target_id_name,
                    value_expr,
                    &mut expr.alternate,
                    ctx,
                )
            {
                // "a == null ? undefined : a.b.c[d](e)" => "a?.b.c[d](e)"
                // "(a = foo) == null ? undefined : a.b.c[d](e)" => "(a = foo)?.b.c[d](e)"
                ctx.replace_conditional_with(slot, |cond, ctx| {
                    let chain =
                        Self::preserve_indirect_access_if_needed(cond.span, cond.alternate, ctx);
                    ctx.drop_expression(&cond.test);
                    ctx.drop_expression(&cond.consequent);
                    chain
                });
                return;
            }
        }

        if let Some(folded) = Self::fold_constant_branches(expr, ctx) {
            ctx.replace_expression(slot, folded);
            return;
        }

        if ctx.expr_eq(&expr.alternate, &expr.consequent) {
            ctx.replace_conditional_with(slot, |cond, ctx| {
                let result = if cond.test.may_have_side_effects(ctx) {
                    Self::join_sequence(cond.span, cond.test, cond.consequent, ctx)
                } else {
                    // A bare branch in callee position could form a direct eval or rebind this.
                    let value =
                        Self::preserve_indirect_access_if_needed(cond.span, cond.consequent, ctx);
                    ctx.drop_expression(&cond.test);
                    value
                };
                ctx.drop_expression(&cond.alternate);
                result
            });
        }
    }

    fn can_merge_conditional_arguments(
        test: &Expression<'a>,
        callee: &Expression<'a>,
        other_callee: &Expression<'a>,
        args: &[Argument<'a>],
        other_args: &[Argument<'a>],
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        let ([first, rest @ ..], [other, tail @ ..]) = (args, other_args) else {
            return false;
        };
        // Moving the test into the first argument evaluates the callee before the test.
        if rest.len() != tail.len()
            || first.is_spread() != other.is_spread()
            || test.may_have_side_effects(ctx)
            || callee.may_have_side_effects(ctx)
            || !ctx.expr_eq(callee, other_callee)
        {
            return false;
        }

        rest.iter().zip(tail).all(|(left, right)| left.content_eq(right))
    }

    fn merge_conditional_arguments(
        mut cond: ConditionalExpression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> Expression<'a> {
        let (args, other_args) = match (&mut cond.consequent, &mut cond.alternate) {
            (Expression::CallExpression(a), Expression::CallExpression(b)) => {
                if !ctx.state.is_no_inline(a.span) {
                    a.span = cond.span;
                }
                a.pure &= b.pure;
                (&mut a.arguments, &mut b.arguments)
            }
            (Expression::NewExpression(a), Expression::NewExpression(b)) => {
                a.span = cond.span;
                a.pure &= b.pure;
                (&mut a.arguments, &mut b.arguments)
            }
            _ => unreachable!(),
        };
        let left = match &mut args[0] {
            Argument::SpreadElement(spread) => &mut spread.argument,
            arg => arg.to_expression_mut(),
        };
        let right = match other_args.swap_remove(0) {
            Argument::SpreadElement(spread) => spread.unbox().argument,
            arg => arg.into_expression(),
        };
        ctx.replace_expression_with(left, |left, ctx| {
            Self::minimize_conditional(cond.test.span(), cond.test, left, right, ctx)
        });
        ctx.drop_expression(&cond.alternate);
        cond.consequent
    }

    fn fold_sequence_branches(
        expr: &mut ConditionalExpression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> Option<Expression<'a>> {
        let can_share = |a: &Expression<'a>,
                         b: &Expression<'a>,
                         ctx: &TraverseCtx<'a, MinifierState<'a, M>>| {
            ctx.expr_eq(a, b)
                && ctx.state.is_no_inline(a.span()) == ctx.state.is_no_inline(b.span())
                && !FindVarOrTaggedTemplate::in_expression(a)
        };
        let take_prefix = |branch: &mut Expression<'a>,
                           ctx: &TraverseCtx<'a, MinifierState<'a, M>>| {
            if let Expression::SequenceExpression(seq) = branch
                && seq.expressions.len() == 1
            {
                return seq.expressions.pop().unwrap();
            }
            branch.take_in(ctx)
        };

        // `x ? (a(), finish(), y) : (b(), finish(), y)` => `x ? a() : b(), finish(), y`
        if let (Expression::SequenceExpression(left), Expression::SequenceExpression(right)) =
            (&mut expr.consequent, &mut expr.alternate)
        {
            let mut suffix = ArenaVec::new_in(ctx);
            // Leave a prefix on each side. The one-sided folds below handle the
            // remaining match when one branch is a suffix of the other.
            while left.expressions.len() > 1
                && right.expressions.len() > 1
                && let Some(a) = Self::last_expression_in_sequence(left)
                && let Some(b) = Self::last_expression_in_sequence(right)
                && can_share(a, b, ctx)
                && let Some(last) = Self::pop_expression_from_sequence(left)
            {
                suffix.push(last);
                ctx.drop_expression(&Self::pop_expression_from_sequence(right).unwrap());
            }
            if !suffix.is_empty() {
                let consequent = take_prefix(&mut expr.consequent, ctx);
                let alternate = take_prefix(&mut expr.alternate, ctx);
                suffix.push(Self::minimize_conditional(
                    expr.span,
                    expr.test.take_in(ctx),
                    consequent,
                    alternate,
                    ctx,
                ));
                suffix.reverse();
                return Some(Expression::new_sequence_expression(expr.span, suffix, ctx));
            }
        }

        let mut fold_sequence = |branch: &mut Expression<'a>, other: &Expression<'a>, operator| {
            let Expression::SequenceExpression(sequence) = branch else { return None };
            if sequence.expressions.len() < 2
                || !can_share(Self::last_expression_in_sequence(sequence)?, other, ctx)
            {
                return None;
            }
            let last = Self::pop_expression_from_sequence(sequence)?;
            let prefix = take_prefix(branch, ctx);
            let test = expr.test.take_in(ctx);
            let left =
                Self::join_with_left_associative_op(test.span(), operator, test, prefix, ctx);
            Some(Self::join_sequence(expr.span, left, last, ctx))
        };

        // `a ? c : (b, c)` => `(a || b), c`
        // `a ? d : (b, c, d)` => `(a || (b, c)), d`
        if let Some(folded) =
            fold_sequence(&mut expr.alternate, &expr.consequent, LogicalOperator::Or)
        {
            return Some(folded);
        }

        // `a ? (b, c) : c` => `(a && b), c`
        // `a ? (b, c, d) : d` => `(a && (b, c)), d`
        fold_sequence(&mut expr.consequent, &expr.alternate, LogicalOperator::And)
    }

    fn fold_constant_branches(
        expr: &mut ConditionalExpression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> Option<Expression<'a>> {
        use ConstantValue::{Boolean, Number};

        let constant = |branch: &Expression<'a>| {
            branch.evaluate_value(ctx).filter(|value| {
                matches!(value, Boolean(_) | Number(_)) && !branch.may_have_side_effects(ctx)
            })
        };
        let (operator, negate, right) =
            match (constant(&expr.consequent), constant(&expr.alternate)) {
                // "a ? true : false" => "!!a"
                // "a ? false : true" => "!a"
                (Some(Boolean(yes)), Some(Boolean(no))) => {
                    if yes == no {
                        return None;
                    }
                    let test = Self::minimize_not(expr.span, expr.test.take_in(ctx), ctx, false);
                    return Some(if yes {
                        Self::minimize_not(expr.span, test, ctx, false)
                    } else {
                        test
                    });
                }
                // The `0` must be `+0`: `a ? 1 : -0` would become `+a`, which yields `+0` (not `-0`)
                // when the test is falsy. `-0.0` matches the `0.0` pattern (`-0.0 == 0.0`), so guard it.
                (Some(Number(yes)), Some(Number(no))) => {
                    let test = match (yes, no) {
                        (1.0, zero @ 0.0) if !zero.is_sign_negative() => {
                            if expr.test.value_type(ctx).is_boolean() {
                                expr.test.take_in(ctx)
                            } else if !Self::test_needs_parens(&expr.test) {
                                let test = Self::minimize_not(
                                    expr.span,
                                    expr.test.take_in(ctx),
                                    ctx,
                                    false,
                                );
                                Self::minimize_not(expr.span, test, ctx, false)
                            } else {
                                return None;
                            }
                        }
                        (zero @ 0.0, 1.0)
                            if !zero.is_sign_negative() && !Self::test_needs_parens(&expr.test) =>
                        {
                            Self::minimize_not(expr.span, expr.test.take_in(ctx), ctx, false)
                        }
                        _ => return None,
                    };
                    return Some(Expression::new_unary_expression(
                        expr.span,
                        UnaryOperator::UnaryPlus,
                        test,
                        ctx,
                    ));
                }
                // "c ? false : x" => "!c && x" (exact for any `c`)
                (Some(Boolean(false)), _) => (LogicalOperator::And, true, &mut expr.alternate),
                // "c ? x : true" => "!c || x" (exact for any `c`)
                (_, Some(Boolean(true))) => (LogicalOperator::Or, true, &mut expr.consequent),
                // "c ? true : x" => "c || x" (only when `c` is boolean-typed; a
                // non-boolean truthy `c` would be returned instead of `true`)
                (Some(Boolean(true)), _) => (LogicalOperator::Or, false, &mut expr.alternate),
                // "c ? x : false" => "c && x" (only when `c` is boolean-typed; a
                // non-boolean falsy `c` would be returned instead of `false`)
                (_, Some(Boolean(false))) => (LogicalOperator::And, false, &mut expr.consequent),
                _ => return None,
            };
        if Self::logical_operand_adds_parens(right, operator, Precedence::Yield) {
            return None;
        }
        let test = if negate {
            if !Self::can_fold_negated_test(&expr.test) {
                return None;
            }
            Self::minimize_not(expr.span, expr.test.take_in(ctx), ctx, false)
        } else {
            if !expr.test.value_type(ctx).is_boolean()
                || Self::logical_operand_adds_parens(&expr.test, operator, Precedence::Conditional)
            {
                return None;
            }
            expr.test.take_in(ctx)
        };
        Some(Self::join_with_left_associative_op(
            expr.span,
            operator,
            test,
            right.take_in(ctx),
            ctx,
        ))
    }

    /// Merge `consequent` and `alternate` of `ConditionalExpression` inside.
    ///
    /// - `x ? a = 0 : a = 1` -> `a = x ? 0 : 1`
    /// - `x ? a.b = 0 : a.b = 1` -> `a.b = x ? 0 : 1`
    /// - `x ? a += 0 : a += 1` -> `a += x ? 0 : 1`
    fn can_merge_conditional_assignment(
        expr: &ConditionalExpression<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        let (
            Expression::AssignmentExpression(consequent),
            Expression::AssignmentExpression(alternate),
        ) = (&expr.consequent, &expr.alternate)
        else {
            return false;
        };

        if consequent.operator != alternate.operator || consequent.left.content_ne(&alternate.left)
        {
            return false;
        }

        // `f = () => {}` names the function `f`, but `f = x ? () => {} : ...` does not,
        // because name inference does not apply through a conditional.
        // Keep the assignments separate when that name must be preserved.
        if matches!(consequent.left, AssignmentTarget::AssignmentTargetIdentifier(_))
            && (consequent.operator.is_assign() || consequent.operator.is_logical())
            && (ctx.is_expression_whose_name_needs_to_be_kept(&consequent.right)
                || ctx.is_expression_whose_name_needs_to_be_kept(&alternate.right))
        {
            return false;
        }

        if consequent.operator == AssignmentOperator::Assign {
            match &consequent.left {
                AssignmentTarget::AssignmentTargetIdentifier(_) => true,
                // Merging moves the object and computed key before the condition.
                // Both reads must be side-effect-free and stable across the condition,
                // including any initialization that can run during `await` or `yield`.
                match_member_expression!(AssignmentTarget) => {
                    let member = consequent.left.to_member_expression();
                    !Self::member_part_blocks_reorder(member.object(), ctx)
                        && match member {
                            MemberExpression::ComputedMemberExpression(member) => {
                                !Self::computed_key_blocks_reorder(&member.expression, ctx)
                            }
                            _ => true,
                        }
                }
                _ => false,
            }
        } else {
            // For the other operators, this transform additionally moves the read of the
            // target's current value before `x` (`x ? a += 1 : a += 2` -> `a += x ? 1 : 2`
            // reads `a` before evaluating `x`), and for logical operators (`a &&= b` etc.)
            // the merged form skips evaluating `x` entirely when the assignment
            // short-circuits. Both are unobservable only when evaluating `x` has no side
            // effects (it then cannot change the target's value, throw, or suspend at an
            // `await` that would alter TDZ state) and reading the target's value has none
            // either (no globalThis getter for the identifier, no property getter and no
            // side effects from the object/key evaluation for a member expression).
            !expr.test.may_have_side_effects(ctx)
                && match &consequent.left {
                    AssignmentTarget::AssignmentTargetIdentifier(id) => {
                        !id.may_have_side_effects(ctx)
                    }
                    match_member_expression!(AssignmentTarget) => {
                        !consequent.left.to_member_expression().may_have_side_effects(ctx)
                    }
                    _ => false,
                }
        }
    }

    /// Modify `expr` if that has `target_expr` as a parent, and returns true if modified.
    ///
    /// For `target_expr` = `a`, `expr` = `a.b`, this function changes `expr` to `a?.b` and returns true.
    pub fn inject_optional_chaining_if_matched(
        target_id_name: Ident<'a>,
        expr_to_inject: &mut Expression<'a>,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        if Self::inject_optional_chaining_if_matched_inner(
            target_id_name,
            expr_to_inject,
            expr,
            ctx,
        ) {
            if !matches!(expr, Expression::ChainExpression(_)) {
                ctx.replace_expression_with(expr, |e, ctx| {
                    Expression::new_chain_expression(e.span(), e.into_chain_element().unwrap(), ctx)
                });
            }
            true
        } else {
            false
        }
    }

    /// See [`Self::inject_optional_chaining_if_matched`]
    fn inject_optional_chaining_if_matched_inner(
        target_id_name: Ident<'a>,
        expr_to_inject: &mut Expression<'a>,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        let (optional, base) = match expr {
            Expression::StaticMemberExpression(e) => {
                let e = &mut **e;
                (&mut e.optional, &mut e.object)
            }
            Expression::ComputedMemberExpression(e) => {
                let e = &mut **e;
                (&mut e.optional, &mut e.object)
            }
            Expression::CallExpression(e) => {
                // A local binding can hold the intrinsic eval. Making the call
                // optional would turn direct eval into indirect eval.
                if as_direct_eval_call(e).is_some() {
                    return false;
                }
                let e = &mut **e;
                (&mut e.optional, &mut e.callee)
            }
            Expression::ChainExpression(e) => match &mut e.expression {
                ChainElement::StaticMemberExpression(e) => {
                    let e = &mut **e;
                    (&mut e.optional, &mut e.object)
                }
                ChainElement::ComputedMemberExpression(e) => {
                    let e = &mut **e;
                    (&mut e.optional, &mut e.object)
                }
                ChainElement::CallExpression(e) => {
                    let e = &mut **e;
                    (&mut e.optional, &mut e.callee)
                }
                _ => return false,
            },
            _ => return false,
        };
        if base.is_specific_id(target_id_name) {
            *optional = true;
            let new_base = expr_to_inject.take_in(ctx);
            ctx.replace_expression(base, new_base);
            return true;
        }
        // In `(x.y?.z)[key()]`, a nullish `y` must still evaluate the key and throw.
        // Extending the inner chain through a non-optional step would skip both.
        if !*optional && matches!(base, Expression::ChainExpression(_)) {
            return false;
        }
        Self::inject_optional_chaining_if_matched_inner(target_id_name, expr_to_inject, base, ctx)
    }

    /// Returns `true` when negating `test` does not add parentheses compared to
    /// its original position as a conditional test. Equality comparisons invert
    /// their operator in place (`a === b` -> `a !== b`); low-precedence tests
    /// already need parentheses in a conditional, and other accepted expressions
    /// negate to a bare `!test`.
    fn can_fold_negated_test(test: &Expression<'_>) -> bool {
        match test {
            Expression::BinaryExpression(e) => e.operator.is_equality(),
            Expression::LogicalExpression(_) => false,
            _ => true,
        }
    }

    /// Returns `true` if using `expr` as an operand of the logical operator `op`
    /// (`&&` or `||`) adds parentheses compared to its original conditional position.
    /// Sequences return `false` because both conditional tests and branches already
    /// require parentheses around them.
    fn logical_operand_adds_parens(
        expr: &Expression<'_>,
        op: LogicalOperator,
        old_parent_precedence: Precedence,
    ) -> bool {
        match expr {
            Expression::AssignmentExpression(_)
            | Expression::YieldExpression(_)
            | Expression::ArrowFunctionExpression(_) => old_parent_precedence < Precedence::Assign,
            Expression::ConditionalExpression(_) => old_parent_precedence < Precedence::Conditional,
            // `??` cannot be mixed with `&&`/`||` without parens, and `||` needs
            // parens as an operand of `&&`. `&&` under `||`, and same-operator
            // nesting (flattened by `join_with_left_associative_op`), do not.
            Expression::LogicalExpression(e) => {
                matches!(e.operator, LogicalOperator::Coalesce)
                    || matches!((e.operator, op), (LogicalOperator::Or, LogicalOperator::And))
            }
            _ => false,
        }
    }

    /// Returns `true` if the expression would need parentheses when used as a unary operand.
    /// Binary and conditional expressions need wrapping; identifiers, calls, unary, etc. do not.
    fn test_needs_parens(expr: &Expression<'_>) -> bool {
        matches!(
            expr,
            Expression::BinaryExpression(_)
                | Expression::LogicalExpression(_)
                | Expression::ConditionalExpression(_)
                | Expression::AssignmentExpression(_)
                | Expression::SequenceExpression(_)
                | Expression::YieldExpression(_)
        )
    }
}
