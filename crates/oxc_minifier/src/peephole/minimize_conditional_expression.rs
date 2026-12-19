use crate::TraverseCtx;
use oxc_allocator::{ArenaVec, TakeIn};
use oxc_ast::ast::*;
use oxc_compat::ESFeature;
use oxc_ecmascript::{
    constant_evaluation::{ConstantEvaluation, ConstantValue, DetermineValueType},
    side_effects::MayHaveSideEffects,
};
use oxc_span::{ContentEq, GetSpan};
use oxc_syntax::precedence::Precedence;

use super::{FindVarOrTaggedTemplate, PeepholeOptimizations};

impl<'a> PeepholeOptimizations {
    pub fn minimize_conditional(
        span: Span,
        test: Expression<'a>,
        consequent: Expression<'a>,
        alternate: Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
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

        // Wrap the fresh conditional in an `Expression` slot so that, if the
        // fold returns a replacement, `ctx.replace_expression` can walk the
        // mutated transient conditional and mark its leaked refs dead. Without
        // the slot wrapping, refs left in untouched slots of the discarded
        // transient `ConditionalExpression` (e.g. the leftover `b` in
        // `b == null ? c : b` -> `b ?? c`) would never reach `PassChanges`.
        let mut as_expr =
            Expression::new_conditional_expression(span, test, consequent, alternate, ctx);
        let Expression::ConditionalExpression(cond_box) = &mut as_expr else { unreachable!() };
        let folded = Self::minimize_conditional_expression(cond_box, ctx);
        if let Some(new_expr) = folded {
            ctx.replace_expression(&mut as_expr, new_expr);
        }
        as_expr
    }

    /// `MangleIfExpr`: <https://github.com/evanw/esbuild/blob/v0.24.2/internal/js_ast/js_ast_helpers.go#L2745>
    pub fn minimize_conditional_expression(
        expr: &mut ConditionalExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        match &mut expr.test {
            // `(a, b) ? c : d` => `a, b ? c : d`
            Expression::SequenceExpression(sequence_expr)
                if sequence_expr.expressions.len() > 1 =>
            {
                let ConditionalExpression { test, consequent, alternate, span, .. } =
                    expr.take_in(ctx);
                return Some(Self::minimize_conditional(span, test, consequent, alternate, ctx));
            }
            // "!a ? b : c" => "a ? c : b"
            Expression::UnaryExpression(test_expr) if test_expr.operator.is_not() => {
                std::mem::swap(&mut expr.consequent, &mut expr.alternate);
                ctx.replace_expression_with(&mut expr.test, Self::unwrap_unary);
                return Self::minimize_conditional_expression(expr, ctx);
            }
            Expression::Identifier(id) => {
                // "a ? a : b" => "a || b"
                if let Expression::Identifier(id2) = &expr.consequent
                    && id.name == id2.name
                {
                    return Some(Self::join_with_left_associative_op(
                        expr.span,
                        LogicalOperator::Or,
                        expr.test.take_in(ctx),
                        expr.alternate.take_in(ctx),
                        ctx,
                    ));
                }
                // "a ? b : a" => "a && b"
                if let Expression::Identifier(id2) = &expr.alternate
                    && id.name == id2.name
                {
                    return Some(Self::join_with_left_associative_op(
                        expr.span,
                        LogicalOperator::And,
                        expr.test.take_in(ctx),
                        expr.consequent.take_in(ctx),
                        ctx,
                    ));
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
                return Self::minimize_conditional_expression(expr, ctx);
            }
            _ => {}
        }

        // `a ? b ? c : d : d` => `a && b ? c : d`
        // `a ? b : c ? b : d` => `a || c ? b : d`
        let nested = match (&mut expr.consequent, &mut expr.alternate) {
            (Expression::ConditionalExpression(inner), other)
                if ctx.expr_eq(&inner.alternate, other) =>
            {
                let inner = inner.take_in(ctx);
                ctx.replace_expression(&mut expr.consequent, inner.consequent);
                ctx.drop_expression(&inner.alternate);
                Some((LogicalOperator::And, inner.test))
            }
            (other, Expression::ConditionalExpression(inner))
                if ctx.expr_eq(&inner.consequent, other) =>
            {
                let inner = inner.take_in(ctx);
                ctx.replace_expression(&mut expr.alternate, inner.alternate);
                ctx.drop_expression(&inner.consequent);
                Some((LogicalOperator::Or, inner.test))
            }
            _ => None,
        };
        if let Some((operator, test)) = nested {
            ctx.replace_expression_with(&mut expr.test, |left, ctx| {
                Self::join_with_left_associative_op(left.span(), operator, left, test, ctx)
            });
            return Self::minimize_conditional_expression(expr, ctx);
        }

        if let Some(folded) = Self::fold_sequence_branches(expr, ctx) {
            return Some(folded);
        }

        // `a ? b || c : c` => `(a && b) || c`
        // `a ? c : b && c` => `(a || b) && c`
        let logical = match (&mut expr.consequent, &mut expr.alternate) {
            (Expression::LogicalExpression(inner), other)
                if inner.operator.is_or() && ctx.expr_eq(&inner.right, other) =>
            {
                Some((inner, LogicalOperator::And))
            }
            (other, Expression::LogicalExpression(inner))
                if inner.operator.is_and() && ctx.expr_eq(&inner.right, other) =>
            {
                Some((inner, LogicalOperator::Or))
            }
            _ => None,
        };
        if let Some((inner, operator)) = logical {
            let mut logical = inner.take_in_box(ctx);
            logical.span = expr.span;
            let test = expr.test.take_in(ctx);
            ctx.replace_expression_with(&mut logical.left, |left, ctx| {
                Self::join_with_left_associative_op(test.span(), operator, test, left, ctx)
            });
            return Some(Expression::LogicalExpression(logical));
        }

        // `a ? b(c, d) : b(e, d)` -> `b(a ? c : e, d)`
        // `a ? new b(c, d) : new b(e, d)` -> `new b(a ? c : e, d)`
        match (&mut expr.consequent, &mut expr.alternate) {
            (Expression::CallExpression(a), Expression::CallExpression(b)) => {
                let no_inline = ctx.state.is_no_inline(a.span);
                if no_inline != ctx.state.is_no_inline(b.span) {
                    return None;
                }
                let (a, b) = (a.as_mut(), b.as_mut());
                if Self::merge_conditional_arguments(
                    &mut expr.test,
                    &a.callee,
                    &b.callee,
                    &mut a.arguments,
                    &mut b.arguments,
                    ctx,
                ) {
                    if !no_inline {
                        a.span = expr.span;
                    }
                    a.pure &= b.pure;
                    return Some(expr.consequent.take_in(ctx));
                }
            }
            (Expression::NewExpression(a), Expression::NewExpression(b)) => {
                let (a, b) = (a.as_mut(), b.as_mut());
                if Self::merge_conditional_arguments(
                    &mut expr.test,
                    &a.callee,
                    &b.callee,
                    &mut a.arguments,
                    &mut b.arguments,
                    ctx,
                ) {
                    a.span = expr.span;
                    a.pure &= b.pure;
                    return Some(expr.consequent.take_in(ctx));
                }
            }
            _ => {}
        }

        // Not part of esbuild
        if let Some(e) = Self::try_merge_conditional_expression_inside(expr, ctx) {
            return Some(e);
        }

        // Try using the "??" or "?." operators.
        // `!=` was already normalized to `==` with swapped branches above.
        if ctx.supports_feature(ESFeature::ES2020NullishCoalescingOperator)
            && let Expression::BinaryExpression(test_binary) = &mut expr.test
            && test_binary.operator == BinaryOperator::Equality
            && let Some(value_expr @ Expression::ThisExpression(_)) =
                Self::extract_null_comparison_operand(test_binary)
            && matches!(expr.alternate, Expression::ThisExpression(_))
        {
            // `this == null ? b : this` -> `this ?? b`
            return Some(Expression::new_logical_expression(
                expr.span,
                value_expr.take_in(ctx),
                LogicalOperator::Coalesce,
                expr.consequent.take_in(ctx),
                ctx,
            ));
        }
        if (ctx.supports_feature(ESFeature::ES2020NullishCoalescingOperator)
            || ctx.supports_feature(ESFeature::ES2020OptionalChaining))
            && let Expression::BinaryExpression(test_binary) = &mut expr.test
            && test_binary.operator == BinaryOperator::Equality
            && let Some(value_expr) = Self::extract_null_comparison_operand(test_binary)
            && let Some(target_id_name) = Self::extract_id_or_assign_to_id(value_expr)
                .filter(|id| !ctx.is_global_reference(id))
                .map(|id| id.name)
        {
            if ctx.supports_feature(ESFeature::ES2020NullishCoalescingOperator)
                && expr.alternate.is_specific_id(target_id_name)
            {
                // `a == null ? b : a` -> `a ?? b`
                // `(a = foo) == null ? b : a` -> `(a = foo) ?? b`
                return Some(Expression::new_logical_expression(
                    expr.span,
                    value_expr.take_in(ctx),
                    LogicalOperator::Coalesce,
                    expr.consequent.take_in(ctx),
                    ctx,
                ));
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
                return Some(expr.alternate.take_in(ctx));
            }
        }

        if let Some(folded) = Self::fold_constant_branches(expr, ctx) {
            return Some(folded);
        }

        if ctx.expr_eq(&expr.alternate, &expr.consequent) {
            // "/* @__PURE__ */ a() ? b : b" => "b"
            if !expr.test.may_have_side_effects(ctx) {
                let result_expr = expr.consequent.take_in(ctx);
                // "(a ? eval : eval)(x)" => "(0, eval)(x)" — the bare branch
                // would form a direct eval call / rebind a member call's `this`.
                return Some(Self::preserve_indirect_access_if_needed(expr.span, result_expr, ctx));
            }

            // "a ? b : b" => "a, b"
            let test = expr.test.take_in(ctx);
            let consequent = expr.consequent.take_in(ctx);
            return Some(Self::join_sequence(expr.span, test, consequent, ctx));
        }

        None
    }

    fn merge_conditional_arguments(
        test: &mut Expression<'a>,
        callee: &Expression<'a>,
        other_callee: &Expression<'a>,
        args: &mut [Argument<'a>],
        other_args: &mut [Argument<'a>],
        ctx: &mut TraverseCtx<'a>,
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
            || !rest.iter().zip(tail).all(|(left, right)| left.content_eq(right))
        {
            return false;
        }

        let (left, right) = match (first, other) {
            // `a ? b(...c) : b(...e)` -> `b(...a ? c : e)`
            (Argument::SpreadElement(left), Argument::SpreadElement(right)) => {
                (&mut left.argument, &mut right.argument)
            }
            (left, right) => (left.to_expression_mut(), right.to_expression_mut()),
        };
        ctx.replace_expression_with(left, |left, ctx| {
            Self::minimize_conditional(
                test.span(),
                test.take_in(ctx),
                left,
                right.take_in(ctx),
                ctx,
            )
        });
        true
    }

    fn fold_sequence_branches(
        expr: &mut ConditionalExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let can_share = |a: &Expression<'a>, b: &Expression<'a>, ctx: &TraverseCtx<'a>| {
            ctx.expr_eq(a, b)
                && ctx.state.is_no_inline(a.span()) == ctx.state.is_no_inline(b.span())
                && !FindVarOrTaggedTemplate::in_expression(a)
        };
        let take_prefix = |branch: &mut Expression<'a>, ctx: &TraverseCtx<'a>| {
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
        ctx: &mut TraverseCtx<'a>,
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
    fn try_merge_conditional_expression_inside(
        expr: &mut ConditionalExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let (
            Expression::AssignmentExpression(consequent),
            Expression::AssignmentExpression(alternate),
        ) = (&mut expr.consequent, &mut expr.alternate)
        else {
            return None;
        };

        if consequent.operator != alternate.operator || consequent.left.content_ne(&alternate.left)
        {
            return None;
        }

        // `f = () => {}` names the function `f`, but `f = x ? () => {} : ...` does not,
        // because name inference does not apply through a conditional.
        // Keep the assignments separate when that name must be preserved.
        if matches!(consequent.left, AssignmentTarget::AssignmentTargetIdentifier(_))
            && (consequent.operator.is_assign() || consequent.operator.is_logical())
            && (ctx.is_expression_whose_name_needs_to_be_kept(&consequent.right)
                || ctx.is_expression_whose_name_needs_to_be_kept(&alternate.right))
        {
            return None;
        }

        let is_safe = if consequent.operator == AssignmentOperator::Assign {
            match &consequent.left {
                AssignmentTarget::AssignmentTargetIdentifier(_) => true,
                // For member expression targets, this transform moves the evaluation of the
                // object (and the computed key) before `x`. That reordering is unobservable
                // only when neither side can affect the other:
                // - the object/key evaluation must be side-effect-free (`a` may mutate `x`)
                //   and must not hit a TDZ that `x`'s evaluation would have resolved
                //   (e.g. `(await p) ? a.b = 0 : a.b = 1` where a closed-over `let a`
                //   is initialized during the suspension)
                // - `x` must not be able to change the object/key values
                //   (e.g. `f() ? a.b = 0 : a.b = 1` where `f` reassigns `a`)
                // All hold when the object/key are `this`, literals, or identifiers that
                // are never reassigned and cannot be read in their TDZ.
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
        };
        if !is_safe {
            return None;
        }
        let cond_expr = Self::minimize_conditional(
            expr.span,
            expr.test.take_in(ctx),
            consequent.right.take_in(ctx),
            alternate.right.take_in(ctx),
            ctx,
        );
        let left = alternate.left.take_in(ctx);
        Some(ctx.new_assignment_expression(expr.span, consequent.operator, left, cond_expr))
    }

    /// Modify `expr` if that has `target_expr` as a parent, and returns true if modified.
    ///
    /// For `target_expr` = `a`, `expr` = `a.b`, this function changes `expr` to `a?.b` and returns true.
    pub fn inject_optional_chaining_if_matched(
        target_id_name: Ident<'a>,
        expr_to_inject: &mut Expression<'a>,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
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
        ctx: &mut TraverseCtx<'a>,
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
