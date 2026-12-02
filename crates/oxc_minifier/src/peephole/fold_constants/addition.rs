use smallvec::SmallVec;

use oxc_allocator::TakeIn;
use oxc_ast::ast::*;
use oxc_ecmascript::{
    ToJsString, ToNumber, ToPrimitive,
    constant_evaluation::{ConstantEvaluation, ConstantValue, DetermineValueType, IsInt32OrUint32},
    side_effects::MayHaveSideEffects,
};
use oxc_span::{GetSpan, SPAN};
use oxc_str::{JSStr, JSStrBuilder};
use oxc_syntax::operator::BinaryOperator;

use super::super::PeepholeOptimizations;
use crate::{TraverseCtx, generated::ancestor::Ancestor};

struct NonStringPrefixPlan<'a> {
    best_const_fold: Option<(usize, ConstantValue<'a>)>,
    full_const: Option<ConstantValue<'a>>,
    can_fold_int32: bool,
    first_eval_string_idx: Option<usize>,
}

#[derive(Clone, Copy)]
enum StringChainSlot {
    StringRun { parts_start: usize, parts_end: usize, first_item: usize, last_item: usize },
    Expr { item_idx: usize },
}

#[derive(Clone, Copy)]
struct SmallNonInlineableCandidate<'a> {
    slot_idx: usize,
    ident_len: usize,
    value: JSStr<'a>,
}

#[derive(Clone, Copy)]
enum PendingRunStart {
    Prefix,
    Expr { item_idx: usize, op_idx: usize },
}

impl<'a> PeepholeOptimizations {
    /// Lower bound for the minified size of a string addition operand, along with
    /// whether folding it would materialize a non-inlineable tracked constant or a call
    /// that `replace_known_global_methods` kept because its value prints longer.
    fn string_expression_size_lower_bound(
        expr: &Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<(usize, bool)> {
        let result = match expr {
            Expression::StringLiteral(lit) => (lit.value.len() + 2, false),
            Expression::NumericLiteral(lit) => (Self::number_literal_source_len(lit.value)?, false),
            Expression::BooleanLiteral(_) => (2, false),
            Expression::NullLiteral(_) => (4, false),
            Expression::Identifier(ident) => {
                (ident.name.len(), Self::non_inlineable_constant_info(expr, ctx).is_some())
            }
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

    // Simplified version of `tryFoldAdd` from closure compiler.
    pub(super) fn try_fold_add(
        e: &mut BinaryExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        debug_assert_eq!(e.operator, BinaryOperator::Addition);

        // Defer interior left-nested `+` nodes to the chain root to avoid quadratic re-folding.
        if matches!(
            ctx.parent(),
            Ancestor::BinaryExpressionLeft(parent) if *parent.operator() == BinaryOperator::Addition
        ) {
            return None;
        }

        if matches!(&e.left, Expression::BinaryExpression(left) if left.operator == BinaryOperator::Addition)
        {
            return Self::try_fold_add_chain(e, ctx);
        }

        Self::try_fold_add_pair(e, ctx)
    }

    fn try_fold_add_pair(
        e: &mut BinaryExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        if !e.may_have_side_effects(ctx)
            && let Some(v) = e.evaluate_value(ctx)
        {
            if let ConstantValue::Number(result) = &v
                && Self::folded_numeric_expression_is_shorter(e, *result) == Some(false)
            {
                return Self::try_fold_int32_add_sub(e, ctx);
            }
            if let ConstantValue::String(result) = &v
                && let Some((left_size, left_has_non_inlineable)) =
                    Self::string_expression_size_lower_bound(&e.left, ctx)
                && let Some((right_size, right_has_non_inlineable)) =
                    Self::string_expression_size_lower_bound(&e.right, ctx)
                && result.len() + 2 > left_size + 1 + right_size
                && (left_has_non_inlineable || right_has_non_inlineable)
            {
                return None;
            }
            return Some(ctx.value_to_expr(e.span, v));
        }

        if let Some(expr) = Self::try_fold_add_op(
            &mut e.left,
            &mut e.right,
            e.span,
            !Self::is_delete_argument(ctx),
            ctx,
        ) {
            return Some(expr);
        }

        Self::try_fold_int32_add_sub(e, ctx)
    }

    fn non_inlineable_constant_info<'b>(
        expr: &Expression<'a>,
        ctx: &'b TraverseCtx<'a>,
    ) -> Option<(usize, &'b ConstantValue<'a>)> {
        let Expression::Identifier(ident) = expr else { return None };
        let symbol_id = ident
            .reference_id
            .get()
            .and_then(|reference_id| ctx.scoping().get_reference(reference_id).symbol_id())?;
        let value = ctx.state.symbols.value(symbol_id)?;
        if value.references.has_writes() {
            return None;
        }
        let constant = value.initialized_constant.as_ref()?;
        (!value.can_inline_initialized_constant()).then_some((ident.name.len(), constant))
    }

    fn kept_call_string_info(expr: &Expression<'a>, value: JSStr<'a>) -> Option<usize> {
        let Expression::CallExpression(ce) = expr else { return None };
        let call_size = Self::call_size_lower_bound(ce);
        (value.len() + 2 > call_size).then_some(call_size)
    }

    fn contains_non_inlineable_constant(mut expr: &Expression<'a>, ctx: &TraverseCtx<'a>) -> bool {
        loop {
            match expr {
                Expression::Identifier(_) => {
                    return Self::non_inlineable_constant_info(expr, ctx).is_some();
                }
                Expression::CallExpression(ce) => {
                    return !expr.may_have_side_effects(ctx)
                        && ce
                            .evaluate_value_to_string(ctx)
                            .is_some_and(|s| s.len() + 2 > Self::call_size_lower_bound(ce));
                }
                Expression::BinaryExpression(bin) if bin.operator == BinaryOperator::Addition => {
                    if Self::contains_non_inlineable_constant(&bin.right, ctx) {
                        return true;
                    }
                    expr = &bin.left;
                }
                _ => return false,
            }
        }
    }

    fn is_non_inlineable_constant_growing(
        expr: &Expression<'a>,
        max_extra_len: usize,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        if matches!(
            expr,
            Expression::BinaryExpression(bin) if bin.operator == BinaryOperator::Addition
        ) {
            return Self::contains_non_inlineable_constant(expr, ctx);
        }
        if let Expression::CallExpression(ce) = expr {
            return !expr.may_have_side_effects(ctx)
                && ce
                    .evaluate_value_to_string(ctx)
                    .is_some_and(|s| s.len() > Self::call_size_lower_bound(ce) + max_extra_len);
        }
        let Some((ident_len, constant)) = Self::non_inlineable_constant_info(expr, ctx) else {
            return false;
        };
        let str_len = match constant {
            ConstantValue::String(s) => s.len(),
            ConstantValue::Boolean(b) => {
                if *b {
                    4
                } else {
                    5
                }
            }
            ConstantValue::Null => 4,
            ConstantValue::Undefined => 9,
            ConstantValue::Number(_) | ConstantValue::BigInt(_) => {
                let Some(s) = constant.to_js_string(ctx) else { return false };
                s.len()
            }
        };
        str_len > ident_len + max_extra_len
    }

    fn add_non_string_constants(
        left: ConstantValue<'a>,
        right: ConstantValue<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<ConstantValue<'a>> {
        match (left, right) {
            (ConstantValue::BigInt(l), ConstantValue::BigInt(r)) => {
                Some(ConstantValue::BigInt(l + r))
            }
            (ConstantValue::BigInt(_) | ConstantValue::String(_), _)
            | (_, ConstantValue::BigInt(_) | ConstantValue::String(_)) => None,
            (l, r) => Some(ConstantValue::Number(l.to_number(ctx)? + r.to_number(ctx)?)),
        }
    }

    fn concat_js_strs_in(parts: &[JSStr<'a>], ctx: &TraverseCtx<'a>) -> JSStr<'a> {
        let mut non_empty = None;
        let mut non_empty_count = 0usize;
        let mut capacity = 0usize;
        for &part in parts {
            if !part.is_empty() {
                non_empty = Some(part);
                non_empty_count += 1;
                capacity =
                    capacity.checked_add(part.len()).expect("JavaScript string capacity overflow");
            }
        }
        if non_empty_count == 0 {
            return JSStr::empty();
        }
        if non_empty_count == 1 {
            return non_empty.unwrap();
        }
        let mut builder = JSStrBuilder::with_capacity_in(capacity, ctx);
        for &part in parts {
            if !part.is_empty() {
                builder.push_js_str(part);
            }
        }
        builder.into_js_str()
    }

    fn plan_non_string_prefix(
        operands: &[&Expression<'a>],
        ctx: &TraverseCtx<'a>,
    ) -> NonStringPrefixPlan<'a> {
        let mut acc_const: Option<ConstantValue<'a>> = None;
        let mut acc_size_lb: Option<usize> = None;
        let mut best_const_fold: Option<(usize, ConstantValue<'a>)> = None;
        let mut all_const = true;
        let mut first_eval_string_idx = None;

        for (idx, &op) in operands.iter().enumerate() {
            if op.may_have_side_effects(ctx) {
                all_const = false;
                break;
            }
            let Some(val) = op.evaluate_value(ctx) else {
                all_const = false;
                break;
            };
            if matches!(val, ConstantValue::String(_)) {
                first_eval_string_idx = Some(idx);
                all_const = false;
                break;
            }
            if idx == 0 {
                acc_size_lb = Self::numeric_expression_size_lower_bound(op);
                acc_const = Some(val);
            } else {
                let Some(sum) = Self::add_non_string_constants(acc_const.take().unwrap(), val, ctx)
                else {
                    all_const = false;
                    break;
                };
                acc_size_lb = acc_size_lb.and_then(|left_len| {
                    Self::numeric_expression_size_lower_bound(op)
                        .map(|right_len| left_len + 1 + right_len)
                });
                let is_longer_number = matches!(
                    &sum,
                    ConstantValue::Number(n)
                        if acc_size_lb.is_some_and(|orig| {
                            Self::number_literal_source_len(*n)
                                .is_some_and(|folded| folded > orig)
                        })
                );
                if !is_longer_number {
                    best_const_fold = Some((idx, sum.clone()));
                }
                acc_const = Some(sum);
            }
        }

        let full_const = if all_const { acc_const } else { None };

        let can_fold_int32 = best_const_fold.is_none()
            && operands.len() >= 2
            && ((operands[0].is_number_0() && operands[1].is_int32_or_uint32(ctx))
                || (operands[1].is_number_0() && operands[0].is_int32_or_uint32(ctx))
                || (Self::safe_int_literal(operands[1]).is_some_and(|c2| {
                    matches!(
                        operands[0],
                        Expression::BinaryExpression(left_bin)
                            if matches!(
                                left_bin.operator,
                                BinaryOperator::Addition | BinaryOperator::Subtraction
                            )
                            && left_bin.left.is_int32_or_uint32(ctx)
                            && Self::safe_int_literal(&left_bin.right).is_some_and(|c1| {
                                Self::combine_int32_offsets(
                                    left_bin.operator,
                                    c1,
                                    BinaryOperator::Addition,
                                    c2,
                                )
                                .is_some()
                            })
                    )
                }))
                || (operands.len() >= 3
                    && operands[0].is_int32_or_uint32(ctx)
                    && Self::safe_int_literal(operands[1]).is_some_and(|c1| {
                        Self::safe_int_literal(operands[2]).is_some_and(|c2| {
                            Self::combine_int32_offsets(
                                BinaryOperator::Addition,
                                c1,
                                BinaryOperator::Addition,
                                c2,
                            )
                            .is_some()
                        })
                    })));

        NonStringPrefixPlan { best_const_fold, full_const, can_fold_int32, first_eval_string_idx }
    }

    fn fold_non_string_operands(
        mut operands: SmallVec<[Expression<'a>; 16]>,
        plan: NonStringPrefixPlan<'a>,
        root_span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let mut iter = operands.drain(..);
        let mut acc = if let Some((end_idx, val)) = plan.best_const_fold {
            let first = iter.next().expect("non-empty operands");
            let mut last_span = first.span();
            ctx.drop_expression(&first);
            for _ in 0..end_idx {
                let dropped = iter.next().expect("valid end_idx");
                last_span = dropped.span();
                ctx.drop_expression(&dropped);
            }
            let span = if iter.len() == 0 {
                root_span
            } else {
                first.span().merge_within(last_span, root_span).unwrap_or(SPAN)
            };
            ctx.value_to_expr(span, val)
        } else {
            iter.next().expect("non-empty operands")
        };

        let remaining = iter.len();
        for (idx, right) in iter.enumerate() {
            let span = if idx + 1 == remaining {
                root_span
            } else {
                acc.span().merge_within(right.span(), root_span).unwrap_or(SPAN)
            };
            let mut bin =
                Expression::new_binary_expression(span, acc, BinaryOperator::Addition, right, ctx);
            if let Expression::BinaryExpression(b) = &mut bin
                && let Some(folded) = Self::try_fold_int32_add_sub(b, ctx)
            {
                ctx.drop_expression(&bin);
                acc = folded;
            } else {
                acc = bin;
            }
        }
        acc
    }

    fn unwind_add_chain_prefix(
        e: &mut BinaryExpression<'a>,
        stop_after_rights: usize,
        ctx: &TraverseCtx<'a>,
    ) -> SmallVec<[Expression<'a>; 16]> {
        debug_assert!(stop_after_rights > 0);
        let mut reversed: SmallVec<[Expression<'a>; 16]> =
            SmallVec::with_capacity(stop_after_rights + 1);
        reversed.push(e.right.take_in(ctx));
        let mut current = e.left.take_in(ctx);
        for _ in 1..stop_after_rights {
            let Expression::BinaryExpression(mut bin) = current else {
                unreachable!("spine depth already validated")
            };
            reversed.push(bin.right.take_in(ctx));
            current = bin.left.take_in(ctx);
        }
        reversed.push(current);
        reversed.reverse();
        reversed
    }

    fn try_fold_add_chain(
        e: &mut BinaryExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let mut spine: SmallVec<[&BinaryExpression<'a>; 32]> = SmallVec::new();
        spine.push(e);
        let mut leftmost = &e.left;
        while let Expression::BinaryExpression(bin) = leftmost
            && bin.operator == BinaryOperator::Addition
        {
            spine.push(bin);
            leftmost = &bin.left;
        }

        let total_ops = spine.len();
        let mut operands: SmallVec<[&Expression<'a>; 32]> = SmallVec::with_capacity(total_ops + 1);
        operands.push(leftmost);
        for bin in spine.iter().rev() {
            operands.push(&bin.right);
        }

        let first_string =
            operands.iter().position(|op| op.to_primitive(ctx).is_string() == Some(true));

        let (s_idx, prefix_plan) = if let Some(mut s_idx) = first_string {
            let mut prefix_plan = if s_idx >= 2 {
                Some(Self::plan_non_string_prefix(&operands[..s_idx], ctx))
            } else {
                None
            };
            if let Some(earlier) = prefix_plan.as_ref().and_then(|plan| plan.first_eval_string_idx)
            {
                s_idx = earlier;
                prefix_plan = if s_idx >= 2 {
                    Some(Self::plan_non_string_prefix(&operands[..s_idx], ctx))
                } else {
                    None
                };
            }
            (s_idx, prefix_plan)
        } else {
            let plan = Self::plan_non_string_prefix(&operands, ctx);
            if let Some(eval_s_idx) = plan.first_eval_string_idx {
                let prefix_plan = if eval_s_idx >= 2 {
                    Some(Self::plan_non_string_prefix(&operands[..eval_s_idx], ctx))
                } else {
                    None
                };
                (eval_s_idx, prefix_plan)
            } else {
                if plan.best_const_fold.is_none() && !plan.can_fold_int32 {
                    return None;
                }
                drop(operands);
                drop(spine);
                let owned = Self::unwind_add_chain_prefix(e, total_ops, ctx);
                return Some(Self::fold_non_string_operands(owned, plan, e.span, ctx));
            }
        };

        let suffix_start = if s_idx >= 2 { s_idx } else { 0 };
        let item_count = if s_idx >= 2 { 1 + (operands.len() - s_idx) } else { operands.len() };

        let mut slots: SmallVec<[StringChainSlot; 32]> = SmallVec::with_capacity(item_count);
        let mut small_non_inlineables: SmallVec<[SmallNonInlineableCandidate<'a>; 4]> =
            SmallVec::new();
        let mut run_parts: SmallVec<[JSStr<'a>; 16]> = SmallVec::new();
        let mut changed = false;
        let mut prefix_folded_into_run = false;
        let mut in_run = false;
        let mut pending_run_start: Option<PendingRunStart> = None;

        for item_idx in 0..item_count {
            if s_idx >= 2 && item_idx == 0 {
                slots.push(StringChainSlot::Expr { item_idx: 0 });
                if prefix_plan.as_ref().is_some_and(|plan| plan.full_const.is_some()) {
                    pending_run_start = Some(PendingRunStart::Prefix);
                }
                in_run = false;
                continue;
            }

            let op_idx = if s_idx >= 2 { suffix_start + item_idx - 1 } else { item_idx };
            let expr = operands[op_idx];

            if let Some((ident_len, constant)) = Self::non_inlineable_constant_info(expr, ctx) {
                in_run = false;
                pending_run_start = None;
                let slot_idx = slots.len();
                slots.push(StringChainSlot::Expr { item_idx });
                if let ConstantValue::String(s) = constant
                    && s.len() <= ident_len + 4
                    && !expr.may_have_side_effects(ctx)
                {
                    small_non_inlineables.push(SmallNonInlineableCandidate {
                        slot_idx,
                        ident_len,
                        value: *s,
                    });
                }
                continue;
            }
            if matches!(
                expr,
                Expression::BinaryExpression(bin) if bin.operator == BinaryOperator::Addition
            ) && Self::contains_non_inlineable_constant(expr, ctx)
            {
                in_run = false;
                pending_run_start = None;
                slots.push(StringChainSlot::Expr { item_idx });
                continue;
            }

            if in_run {
                let next_str = match expr {
                    Expression::StringLiteral(lit) => Some(lit.value),
                    _ if !expr.may_have_side_effects(ctx) => expr.evaluate_value_to_string(ctx),
                    _ => None,
                };
                if let Some(s) = next_str {
                    if let Some(call_size) = Self::kept_call_string_info(expr, s) {
                        in_run = false;
                        let slot_idx = slots.len();
                        slots.push(StringChainSlot::Expr { item_idx });
                        if s.len() <= call_size + 4 {
                            small_non_inlineables.push(SmallNonInlineableCandidate {
                                slot_idx,
                                ident_len: call_size,
                                value: s,
                            });
                        }
                        continue;
                    }
                    run_parts.push(s);
                    if let Some(StringChainSlot::StringRun { parts_end, last_item, .. }) =
                        slots.last_mut()
                    {
                        *parts_end = run_parts.len();
                        *last_item = item_idx;
                    }
                    changed = true;
                    continue;
                }
                in_run = false;
            } else if let Some(pending) = pending_run_start.take() {
                let next_str = match expr {
                    Expression::StringLiteral(lit) => Some(lit.value),
                    _ if !expr.may_have_side_effects(ctx) => expr.evaluate_value_to_string(ctx),
                    _ => None,
                };
                if let Some(curr_s) = next_str {
                    if let Some(call_size) = Self::kept_call_string_info(expr, curr_s) {
                        let slot_idx = slots.len();
                        slots.push(StringChainSlot::Expr { item_idx });
                        if curr_s.len() <= call_size + 4 {
                            small_non_inlineables.push(SmallNonInlineableCandidate {
                                slot_idx,
                                ident_len: call_size,
                                value: curr_s,
                            });
                        }
                        continue;
                    }
                    let prev = match pending {
                        PendingRunStart::Prefix => prefix_plan
                            .as_ref()
                            .and_then(|plan| plan.full_const.as_ref())
                            .and_then(|val| val.clone().into_js_str(ctx))
                            .map(|s| (0usize, s, true)),
                        PendingRunStart::Expr { item_idx: prev_item, op_idx: prev_op_idx } => {
                            let prev_expr = operands[prev_op_idx];
                            (!prev_expr.may_have_side_effects(ctx))
                                .then(|| prev_expr.evaluate_value_to_string(ctx))
                                .flatten()
                                .and_then(|s| {
                                    if let Some(call_size) =
                                        Self::kept_call_string_info(prev_expr, s)
                                    {
                                        if s.len() <= call_size + 4 {
                                            small_non_inlineables.push(
                                                SmallNonInlineableCandidate {
                                                    slot_idx: slots.len() - 1,
                                                    ident_len: call_size,
                                                    value: s,
                                                },
                                            );
                                        }
                                        None
                                    } else {
                                        Some((prev_item, s, false))
                                    }
                                })
                        }
                    };
                    if let Some((prev_item, prev_s, is_prefix)) = prev {
                        let parts_start = run_parts.len();
                        run_parts.push(prev_s);
                        run_parts.push(curr_s);
                        *slots.last_mut().expect("pending_run_start implies non-empty slots") =
                            StringChainSlot::StringRun {
                                parts_start,
                                parts_end: run_parts.len(),
                                first_item: prev_item,
                                last_item: item_idx,
                            };
                        if is_prefix {
                            prefix_folded_into_run = true;
                        }
                        in_run = true;
                        changed = true;
                        continue;
                    }
                    if matches!(expr, Expression::StringLiteral(_))
                        || expr.value_type(ctx).is_string()
                    {
                        let parts_start = run_parts.len();
                        run_parts.push(curr_s);
                        slots.push(StringChainSlot::StringRun {
                            parts_start,
                            parts_end: run_parts.len(),
                            first_item: item_idx,
                            last_item: item_idx,
                        });
                        in_run = true;
                        continue;
                    }
                }
            }

            if let Expression::StringLiteral(lit) = expr {
                let parts_start = run_parts.len();
                run_parts.push(lit.value);
                slots.push(StringChainSlot::StringRun {
                    parts_start,
                    parts_end: run_parts.len(),
                    first_item: item_idx,
                    last_item: item_idx,
                });
                in_run = true;
            } else {
                let can_start_run = item_idx == 0 || expr.value_type(ctx).is_string();
                if can_start_run {
                    pending_run_start = Some(PendingRunStart::Expr { item_idx, op_idx });
                }
                slots.push(StringChainSlot::Expr { item_idx });
            }
        }

        let prefix_sub_folds = !prefix_folded_into_run
            && prefix_plan
                .as_ref()
                .is_some_and(|plan| plan.best_const_fold.is_some() || plan.can_fold_int32);
        changed |= prefix_sub_folds;

        if !small_non_inlineables.is_empty() {
            let (merged_slots, merged_parts, absorbed) = Self::absorb_small_non_inlineables(
                &slots,
                &small_non_inlineables,
                &run_parts,
                &operands,
                s_idx,
                suffix_start,
            );
            if absorbed {
                slots = merged_slots;
                run_parts = merged_parts;
                changed = true;
            }
        }

        if !changed {
            let is_delete = Self::is_delete_argument(ctx);
            let mut can_fold_op = false;
            for idx in 1..item_count {
                let left_expr = if s_idx >= 2 && idx == 1 {
                    None
                } else {
                    let op_idx = if s_idx >= 2 { suffix_start + idx - 2 } else { idx - 1 };
                    Some(operands[op_idx])
                };
                let right_op_idx = if s_idx >= 2 { suffix_start + idx - 1 } else { idx };
                let right_expr = operands[right_op_idx];

                if idx >= 2 {
                    if Self::evaluates_to_empty_string(right_expr) {
                        can_fold_op = true;
                        break;
                    }
                    if let Some(left) = left_expr
                        && left.value_type(ctx).is_string()
                        && Self::can_fold_add_op(left, right_expr, true, ctx)
                    {
                        can_fold_op = true;
                        break;
                    }
                } else {
                    let allow_empty = item_count > 2 || !is_delete;
                    if let Some(left) = left_expr
                        && Self::can_fold_add_op(left, right_expr, allow_empty, ctx)
                    {
                        can_fold_op = true;
                        break;
                    }
                }
            }
            if !can_fold_op {
                return None;
            }
        }

        let mut keep_slots = 0usize;
        if !prefix_sub_folds && !prefix_folded_into_run {
            while keep_slots < slots.len() {
                let is_unchanged_single = match slots[keep_slots] {
                    StringChainSlot::StringRun { first_item, last_item, .. } => {
                        first_item == last_item
                    }
                    StringChainSlot::Expr { .. } => true,
                };
                if !is_unchanged_single {
                    break;
                }
                if s_idx >= 2 && keep_slots == 0 {
                    keep_slots += 1;
                    continue;
                }
                let op_idx = if s_idx >= 2 { suffix_start + keep_slots - 1 } else { keep_slots };
                let expr = operands[op_idx];
                if matches!(expr, Expression::TemplateLiteral(_))
                    || Self::evaluates_to_empty_string(expr)
                {
                    break;
                }
                keep_slots += 1;
            }
            if keep_slots < slots.len() {
                let next_first_item = match slots[keep_slots] {
                    StringChainSlot::StringRun { first_item, last_item, .. }
                        if first_item == last_item =>
                    {
                        Some(first_item)
                    }
                    StringChainSlot::Expr { item_idx } => Some(item_idx),
                    StringChainSlot::StringRun { .. } => None,
                };
                if let Some(item_idx) = next_first_item
                    && (s_idx < 2 || item_idx > 0)
                {
                    let op_idx = if s_idx >= 2 { suffix_start + item_idx - 1 } else { item_idx };
                    if matches!(operands[op_idx], Expression::TemplateLiteral(_)) {
                        keep_slots = keep_slots.saturating_sub(1);
                    }
                }
            }
        }
        if keep_slots == slots.len() {
            return None;
        }
        let effective_keep_slots = if s_idx >= 2 || keep_slots >= 2 { keep_slots } else { 0 };

        let operand_count = operands.len();
        let prefix_span = if s_idx >= 2 { spine[total_ops - s_idx].span } else { SPAN };
        drop(operands);
        drop(spine);

        let (mut owned_items, item_offset, kept_prefix_has_multiple) = if effective_keep_slots > 0 {
            let kept_operands =
                if s_idx >= 2 { s_idx + effective_keep_slots - 1 } else { effective_keep_slots };
            let tail = Self::unwind_add_chain_prefix(e, operand_count - kept_operands, ctx);
            (tail, effective_keep_slots - 1, effective_keep_slots >= 2)
        } else if s_idx >= 2 {
            if prefix_sub_folds {
                let mut all = Self::unwind_add_chain_prefix(e, total_ops, ctx);
                let suffix: SmallVec<[Expression<'a>; 16]> = all.drain(s_idx..).collect();
                let folded_prefix =
                    Self::fold_non_string_operands(all, prefix_plan.unwrap(), prefix_span, ctx);
                let mut items = SmallVec::with_capacity(1 + suffix.len());
                items.push(folded_prefix);
                items.extend(suffix);
                (items, 0, false)
            } else {
                (Self::unwind_add_chain_prefix(e, operand_count - s_idx, ctx), 0, false)
            }
        } else {
            (Self::unwind_add_chain_prefix(e, total_ops, ctx), 0, false)
        };

        let mut reduced: SmallVec<[Expression<'a>; 16]> =
            SmallVec::with_capacity(slots.len() - item_offset);
        let is_delete = Self::is_delete_argument(ctx);
        let only_one_slot = slots.len() == 1;

        let start_slot = if effective_keep_slots > 0 {
            reduced.push(owned_items[0].take_in(ctx));
            effective_keep_slots
        } else {
            0
        };

        let total_slots = slots.len();
        for (slot_idx, slot) in slots.into_iter().enumerate().skip(start_slot) {
            let mut expr = match slot {
                StringChainSlot::StringRun { parts_start, parts_end, first_item, last_item } => {
                    if first_item == last_item {
                        owned_items[first_item - item_offset].take_in(ctx)
                    } else {
                        let span = if only_one_slot {
                            e.span
                        } else {
                            owned_items[first_item - item_offset]
                                .span()
                                .merge_within(owned_items[last_item - item_offset].span(), e.span)
                                .unwrap_or(SPAN)
                        };
                        let value =
                            Self::concat_js_strs_in(&run_parts[parts_start..parts_end], ctx);
                        Expression::new_string_literal(span, value, None, ctx)
                    }
                }
                StringChainSlot::Expr { item_idx } => {
                    owned_items[item_idx - item_offset].take_in(ctx)
                }
            };

            let remaining_after = total_slots - 1 - slot_idx;
            let has_multi_prefix =
                reduced.len() >= 2 || (kept_prefix_has_multiple && !reduced.is_empty());
            if let Some(prev) = reduced.last_mut() {
                if has_multi_prefix {
                    if Self::evaluates_to_empty_string(&expr) {
                        ctx.drop_expression(&expr);
                        continue;
                    }
                    if prev.value_type(ctx).is_string()
                        && let Some(merged) =
                            Self::try_fold_add_op(prev, &mut expr, e.span, true, ctx)
                    {
                        ctx.drop_expression(prev);
                        ctx.drop_expression(&expr);
                        *prev = merged;
                        continue;
                    }
                } else {
                    let allow_empty = remaining_after > 0 || !is_delete;
                    if let Some(merged) =
                        Self::try_fold_add_op(prev, &mut expr, e.span, allow_empty, ctx)
                    {
                        ctx.drop_expression(prev);
                        ctx.drop_expression(&expr);
                        *prev = merged;
                        continue;
                    }
                }
            }
            reduced.push(expr);
        }

        for dropped in &owned_items {
            if !matches!(dropped, Expression::NullLiteral(_)) {
                ctx.drop_expression(dropped);
            }
        }

        let mut iter = reduced.into_iter();
        let mut acc = iter.next().expect("chain has at least one operand");
        let remaining = iter.len();
        for (idx, right) in iter.enumerate() {
            let span = if idx + 1 == remaining {
                e.span
            } else {
                acc.span().merge_within(right.span(), e.span).unwrap_or(SPAN)
            };
            acc =
                Expression::new_binary_expression(span, acc, BinaryOperator::Addition, right, ctx);
        }
        Some(acc)
    }

    fn absorb_small_non_inlineables(
        slots: &[StringChainSlot],
        small_non_inlineables: &[SmallNonInlineableCandidate<'a>],
        run_parts: &[JSStr<'a>],
        operands: &[&Expression<'a>],
        s_idx: usize,
        suffix_start: usize,
    ) -> (SmallVec<[StringChainSlot; 32]>, SmallVec<[JSStr<'a>; 16]>, bool) {
        let is_string_lit_slot = |slot: &StringChainSlot| match *slot {
            StringChainSlot::StringRun { first_item, last_item, .. } => {
                first_item < last_item
                    || matches!(
                        operands
                            [if s_idx >= 2 { suffix_start + first_item - 1 } else { first_item }],
                        Expression::StringLiteral(_)
                    )
            }
            StringChainSlot::Expr { .. } => false,
        };

        let mut merged_slots: SmallVec<[StringChainSlot; 32]> =
            SmallVec::with_capacity(slots.len());
        let mut merged_parts: SmallVec<[JSStr<'a>; 16]> = SmallVec::with_capacity(run_parts.len());
        let mut absorbed = false;
        let mut idx = 0;
        let mut small_idx = 0;

        while idx < slots.len() {
            match slots[idx] {
                StringChainSlot::StringRun { parts_start, parts_end, first_item, last_item } => {
                    let new_start = merged_parts.len();
                    merged_parts.extend_from_slice(&run_parts[parts_start..parts_end]);
                    merged_slots.push(StringChainSlot::StringRun {
                        parts_start: new_start,
                        parts_end: merged_parts.len(),
                        first_item,
                        last_item,
                    });
                    idx += 1;
                }
                StringChainSlot::Expr { item_idx } => {
                    if let Some(&candidate) = small_non_inlineables.get(small_idx)
                        && candidate.slot_idx == idx
                    {
                        small_idx += 1;
                        let ident_len = candidate.ident_len;
                        let value = candidate.value;
                        let left_is_str = merged_slots.last().is_some_and(is_string_lit_slot);
                        let right_is_str = slots.get(idx + 1).is_some_and(is_string_lit_slot);

                        if left_is_str
                            && right_is_str
                            && value.len() <= ident_len + 4
                            && let StringChainSlot::StringRun {
                                parts_start,
                                parts_end,
                                last_item: right_last,
                                ..
                            } = slots[idx + 1]
                        {
                            merged_parts.push(value);
                            merged_parts.extend_from_slice(&run_parts[parts_start..parts_end]);
                            if let Some(StringChainSlot::StringRun {
                                parts_end: prev_end,
                                last_item: prev_last,
                                ..
                            }) = merged_slots.last_mut()
                            {
                                *prev_end = merged_parts.len();
                                *prev_last = right_last;
                            }
                            absorbed = true;
                            idx += 2;
                            continue;
                        }
                        if left_is_str && value.len() <= ident_len + 1 {
                            merged_parts.push(value);
                            if let Some(StringChainSlot::StringRun {
                                parts_end: prev_end,
                                last_item: prev_last,
                                ..
                            }) = merged_slots.last_mut()
                            {
                                *prev_end = merged_parts.len();
                                *prev_last = item_idx;
                            }
                            absorbed = true;
                            idx += 1;
                            continue;
                        }
                        if right_is_str
                            && value.len() <= ident_len + 1
                            && let StringChainSlot::StringRun {
                                parts_start,
                                parts_end,
                                last_item: right_last,
                                ..
                            } = slots[idx + 1]
                        {
                            let new_start = merged_parts.len();
                            merged_parts.push(value);
                            merged_parts.extend_from_slice(&run_parts[parts_start..parts_end]);
                            merged_slots.push(StringChainSlot::StringRun {
                                parts_start: new_start,
                                parts_end: merged_parts.len(),
                                first_item: item_idx,
                                last_item: right_last,
                            });
                            absorbed = true;
                            idx += 2;
                            continue;
                        }
                    }
                    merged_slots.push(StringChainSlot::Expr { item_idx });
                    idx += 1;
                }
            }
        }

        (merged_slots, merged_parts, absorbed)
    }

    fn can_fold_add_op(
        left_expr: &Expression<'a>,
        right_expr: &Expression<'a>,
        allow_empty_removal: bool,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        if matches!(left_expr, Expression::TemplateLiteral(_)) {
            if matches!(right_expr, Expression::TemplateLiteral(_)) {
                return true;
            }
            if !Self::is_non_inlineable_constant_growing(right_expr, 1, ctx)
                && right_expr.get_side_free_string_value(ctx).is_some()
            {
                return true;
            }
        } else if matches!(right_expr, Expression::TemplateLiteral(_))
            && !Self::is_non_inlineable_constant_growing(left_expr, 1, ctx)
            && left_expr.get_side_free_string_value(ctx).is_some()
        {
            return true;
        }

        allow_empty_removal
            && ((Self::evaluates_to_empty_string(left_expr)
                && right_expr.value_type(ctx).is_string())
                || (Self::evaluates_to_empty_string(right_expr)
                    && left_expr.value_type(ctx).is_string()))
    }

    fn try_fold_add_op(
        left_expr: &mut Expression<'a>,
        right_expr: &mut Expression<'a>,
        parent_span: Span,
        allow_empty_removal: bool,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        if let Expression::TemplateLiteral(left) = left_expr {
            // "`${a}b` + `x${y}`" => "`${a}bx${y}`"
            if let Expression::TemplateLiteral(right) = right_expr {
                left.span = left.span.merge_within(right.span, parent_span).unwrap_or(SPAN);
                let left_last_quasi =
                    left.quasis.last_mut().expect("template literal must have at least one quasi");
                let mut right_quasis = right.quasis.drain(..);
                let right_first_quasi =
                    right_quasis.next().expect("template literal must have at least one quasi");
                Self::append_template_element(left_last_quasi, &right_first_quasi, ctx);
                left.quasis.extend(right_quasis);
                left.expressions.extend(right.expressions.drain(..));
                return Some(left_expr.take_in(ctx));
            }

            // "`${x}y` + 'z'" => "`${x}yz`"
            if !Self::is_non_inlineable_constant_growing(right_expr, 1, ctx)
                && let Some(right_str) = right_expr.get_side_free_string_value(ctx)
            {
                if right_str.is_empty() {
                    return Some(left_expr.take_in(ctx));
                }
                left.span = left.span.merge_within(right_expr.span(), parent_span).unwrap_or(SPAN);
                let last_quasi =
                    left.quasis.last_mut().expect("template literal must have at least one quasi");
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
            // "'x' + `y${z}`" => "`xy${z}`"
            if !Self::is_non_inlineable_constant_growing(left_expr, 1, ctx)
                && let Some(left_str) = left_expr.get_side_free_string_value(ctx)
            {
                if left_str.is_empty() {
                    return Some(right_expr.take_in(ctx));
                }
                right.span = right.span.merge_within(left_expr.span(), parent_span).unwrap_or(SPAN);
                let first_quasi = right
                    .quasis
                    .first_mut()
                    .expect("template literal must have at least one quasi");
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
        if allow_empty_removal {
            if Self::evaluates_to_empty_string(left_expr) && right_expr.value_type(ctx).is_string()
            {
                return Some(right_expr.take_in(ctx));
            } else if Self::evaluates_to_empty_string(right_expr)
                && left_expr.value_type(ctx).is_string()
            {
                return Some(left_expr.take_in(ctx));
            }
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
