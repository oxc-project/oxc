use std::mem;

use oxc_allocator::ArenaVec;
use oxc_ast::ast::*;
use oxc_ecmascript::{
    constant_evaluation::evaluate_to_js_string, side_effects::MayHaveSideEffects,
};
use oxc_str::JSStr;

use super::super::PeepholeOptimizations;
use crate::TraverseCtx;

impl<'a> PeepholeOptimizations {
    /// Inline constant values in template literals
    ///
    /// - `foo${1}bar${i}` => `foo1bar${i}`
    pub fn inline_template_literal(t: &mut TemplateLiteral<'a>, ctx: &mut TraverseCtx<'a>) {
        // Single pass: compute the side-effect / `evaluate_to_js_string` checks once (previously they
        // ran in an `.any()` pre-scan and then again in the drain loop) and collect the inline-able
        // expressions as `(index, value)`. Bail out cheaply when there is nothing to inline, leaving
        // `t.expressions` untouched (no drain, no allocation — `inline_exprs` only allocates on push).
        let mut inline_exprs = Vec::new();
        for (idx, expr) in t.expressions.iter().enumerate() {
            if expr.may_have_side_effects(ctx) {
                continue;
            }
            let Some(value) = evaluate_to_js_string(expr, ctx) else {
                continue;
            };
            inline_exprs.push((idx, value));
        }
        if inline_exprs.is_empty() {
            return;
        }

        // Rebuild `expressions`, dropping the inline-able ones (their indices are in ascending order)
        // without recomputing the checks above.
        let mut kept = ArenaVec::with_capacity_in(t.expressions.len() - inline_exprs.len(), ctx);
        let mut inline_idxs = inline_exprs.iter().map(|(idx, _)| *idx).peekable();
        for (idx, expr) in t.expressions.drain(..).enumerate() {
            if inline_idxs.peek() == Some(&idx) {
                inline_idxs.next();
                ctx.drop_expression(&expr);
            } else {
                kept.push(expr);
            }
        }
        t.expressions = kept;

        // inline the extracted inline-able expressions into quasis
        // "current_quasis + extracted_value + next_quasis"
        for (i, (idx, value)) in inline_exprs.into_iter().enumerate() {
            let idx = idx - i;
            let next_quasi = (idx + 1 < t.quasis.len()).then(|| t.quasis.remove(idx + 1));
            let next_quasi = next_quasi.as_ref().map(|q| ctx.rows.read(q));
            let quasi = ctx.rows.write(&mut t.quasis[idx]);
            let escaped = Self::escape_string_for_template_literal(value);
            let next_raw = next_quasi.map_or_default(|q| q.value.raw.as_str());
            let raw = quasi.value.raw.as_str();
            quasi.value.raw = Self::concat_template_literal_raw([raw, &escaped, next_raw], ctx);
            let new_cooked = if let (Some(cooked1), Some(cooked2)) =
                (quasi.value.cooked, next_quasi.map(|q| q.value.cooked))
            {
                Some(JSStr::from_js_strs_array_in(
                    [cooked1, value, cooked2.unwrap_or(JSStr::empty())],
                    ctx,
                ))
            } else {
                None
            };
            quasi.value.cooked = new_cooked;
            if next_quasi.is_some_and(|q| q.tail) {
                quasi.tail = true;
            }
        }
    }

    /// Inline untagged template literals nested in template literal substitutions
    ///
    /// - `` `a${`b${c}d`}e` `` => `` `ab${c}de` ``
    ///
    /// The nested template evaluates and converts its substitutions in the same order, and its
    /// result is already a string.
    pub fn inline_nested_template_literals(t: &mut TemplateLiteral<'a>, ctx: &mut TraverseCtx<'a>) {
        let (has_nested_template, expression_count) = t.expressions.iter().fold(
            (false, 0),
            |(has_nested_template, expression_count), expr| {
                if let Expression::TemplateLiteral(nested) = expr {
                    (true, expression_count + ctx.rows.read(nested).expressions.len())
                } else {
                    (has_nested_template, expression_count + 1)
                }
            },
        );
        if !has_nested_template {
            return;
        }

        let mut quasis = ArenaVec::with_capacity_in(expression_count + 1, ctx);
        let mut expressions = ArenaVec::with_capacity_in(expression_count, ctx);
        let mut outer_quasis = t.quasis.drain(..);
        let mut quasi = outer_quasis.next().expect("template literal must have at least one quasi");
        for (expr, next_quasi) in t.expressions.drain(..).zip(outer_quasis) {
            let Expression::TemplateLiteral(mut nested) = expr else {
                quasis.push(mem::replace(&mut quasi, next_quasi));
                expressions.push(expr);
                continue;
            };
            let nested = ctx.rows.write(&mut nested);
            let mut nested_quasis = nested.quasis.drain(..);
            let first_nested_quasi =
                nested_quasis.next().expect("template literal must have at least one quasi");
            Self::append_template_element(
                ctx.rows.write(&mut quasi),
                ctx.rows.read(&first_nested_quasi),
                ctx,
            );
            for (nested_expr, nested_quasi) in nested.expressions.drain(..).zip(nested_quasis) {
                quasis.push(mem::replace(&mut quasi, nested_quasi));
                expressions.push(nested_expr);
            }
            Self::append_template_element(
                ctx.rows.write(&mut quasi),
                ctx.rows.read(&next_quasi),
                ctx,
            );
        }
        quasis.push(quasi);
        t.quasis = quasis;
        t.expressions = expressions;
        ctx.notice_change();
    }

    pub(super) fn append_template_element(
        left: &mut TemplateElement<'a>,
        right: &TemplateElement<'a>,
        ctx: &TraverseCtx<'a>,
    ) {
        left.tail = right.tail;
        if right.value.raw.is_empty() {
            return;
        }
        if left.value.raw.is_empty() {
            left.span = right.span;
            left.value = right.value.clone();
            return;
        }
        left.value.raw = Self::concat_template_literal_raw(
            [left.value.raw.as_str(), right.value.raw.as_str()],
            ctx,
        );
        left.value.cooked = if let (Some(left_cooked), Some(right_cooked)) =
            (left.value.cooked, right.value.cooked)
        {
            Some(JSStr::from_js_strs_array_in([left_cooked, right_cooked], ctx))
        } else {
            None
        };
    }
}
