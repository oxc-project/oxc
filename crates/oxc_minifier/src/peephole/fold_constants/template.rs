use std::{borrow::Cow, mem};

use oxc_allocator::ArenaVec;
use oxc_ast::ast::*;
use oxc_ecmascript::{
    constant_evaluation::evaluate_to_js_string, side_effects::MayHaveSideEffects,
};
use oxc_str::{JSStr, JSStrBuilder, Str};

use super::super::PeepholeOptimizations;
use crate::TraverseCtx;

impl<'a> PeepholeOptimizations {
    /// Inline constant values in template literals
    ///
    /// - `foo${1}bar${i}` => `foo1bar${i}`
    pub fn inline_template_literal(t: &mut TemplateLiteral<'a>, ctx: &mut TraverseCtx<'a>) {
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
        Self::apply_inline_template_literal(t, &inline_exprs, ctx);
    }

    #[inline(never)]
    fn apply_inline_template_literal(
        t: &mut TemplateLiteral<'a>,
        inline_exprs: &[(usize, JSStr<'a>)],
        ctx: &mut TraverseCtx<'a>,
    ) {
        let mut inline_pos = 0usize;
        let mut write = 0usize;
        for read in 0..t.expressions.len() {
            if inline_pos < inline_exprs.len() && inline_exprs[inline_pos].0 == read {
                ctx.drop_expression(&t.expressions[read]);
                inline_pos += 1;
            } else {
                if write != read {
                    t.expressions.swap(write, read);
                }
                write += 1;
            }
        }
        t.expressions.truncate(write);

        let quasis_len = t.quasis.len();
        let mut raw_parts: Vec<Cow<'a, str>> = Vec::new();
        let mut inline_pos = 0usize;
        let mut read = 0usize;
        let mut write = 0usize;

        while read < quasis_len {
            if inline_pos < inline_exprs.len() && inline_exprs[inline_pos].0 == read {
                let run_start = inline_pos;
                let mut run_end_quasi = read;
                while inline_pos < inline_exprs.len() && inline_exprs[inline_pos].0 == run_end_quasi
                {
                    inline_pos += 1;
                    run_end_quasi += 1;
                }
                let run = &inline_exprs[run_start..inline_pos];
                let last_quasi_idx = run_end_quasi.min(quasis_len - 1);

                let (new_raw, new_cooked, new_tail) = if run.len() == 1 {
                    let (_, value) = run[0];
                    let escaped = Self::escape_string_for_template_literal(value);
                    let q0 = &t.quasis[read];
                    let next_quasi = t.quasis.get(run_end_quasi);
                    let next_raw = next_quasi.map_or_default(|q| q.value.raw.as_str());
                    let new_raw = Self::concat_template_literal_raw(
                        [q0.value.raw.as_str(), &escaped, next_raw],
                        ctx,
                    );
                    let new_cooked =
                        match (q0.value.cooked, next_quasi.and_then(|q| q.value.cooked)) {
                            (Some(c1), Some(c2)) => {
                                Some(JSStr::from_js_strs_array_in([c1, value, c2], ctx))
                            }
                            _ => None,
                        };
                    let new_tail = q0.tail || next_quasi.is_some_and(|q| q.tail);
                    (new_raw, new_cooked, new_tail)
                } else {
                    Self::merge_inline_run(&t.quasis, read, run, &mut raw_parts, ctx)
                };

                let quasi = &mut t.quasis[read];
                quasi.value.raw = new_raw;
                quasi.value.cooked = new_cooked;
                quasi.tail = new_tail;
                if write != read {
                    t.quasis.swap(write, read);
                }
                write += 1;
                read = last_quasi_idx + 1;
            } else {
                if write != read {
                    t.quasis.swap(write, read);
                }
                write += 1;
                read += 1;
            }
        }
        t.quasis.truncate(write);
    }

    #[inline(never)]
    fn merge_inline_run(
        quasis: &[TemplateElement<'a>],
        start_quasi: usize,
        run: &[(usize, JSStr<'a>)],
        raw_parts: &mut Vec<Cow<'a, str>>,
        ctx: &TraverseCtx<'a>,
    ) -> (Str<'a>, Option<JSStr<'a>>, bool) {
        const STACK_RAW_MAX_RUN: usize = 7;
        const STACK_RAW_CAP: usize = 2 * STACK_RAW_MAX_RUN + 1;

        fn collect_run_parts<'a>(
            quasis: &[TemplateElement<'a>],
            q0: &TemplateElement<'a>,
            run: &[(usize, JSStr<'a>)],
            cooked_cap: &mut Option<usize>,
            new_tail: &mut bool,
            mut push_raw: impl FnMut(Cow<'a, str>),
        ) {
            push_raw(Cow::Borrowed(q0.value.raw.as_str()));
            for &(expr_idx, value) in run {
                push_raw(PeepholeOptimizations::escape_string_for_template_literal(value));
                if let Some(cap) = cooked_cap {
                    *cap =
                        cap.checked_add(value.len()).expect("JavaScript string capacity overflow");
                }
                if let Some(next) = quasis.get(expr_idx + 1) {
                    push_raw(Cow::Borrowed(next.value.raw.as_str()));
                    if let Some(cap) = cooked_cap {
                        if let Some(c) = next.value.cooked {
                            *cap = cap
                                .checked_add(c.len())
                                .expect("JavaScript string capacity overflow");
                        } else {
                            *cooked_cap = None;
                        }
                    }
                    if next.tail {
                        *new_tail = true;
                    }
                } else {
                    *cooked_cap = None;
                }
            }
        }

        let q0 = &quasis[start_quasi];
        let mut cooked_cap = q0.value.cooked.map(JSStr::len);
        let mut new_tail = q0.tail;

        let new_raw = if run.len() <= STACK_RAW_MAX_RUN {
            let mut stack_parts: [Cow<'a, str>; STACK_RAW_CAP] =
                [const { Cow::Borrowed("") }; STACK_RAW_CAP];
            let mut len = 0usize;
            collect_run_parts(quasis, q0, run, &mut cooked_cap, &mut new_tail, |part| {
                stack_parts[len] = part;
                len += 1;
            });
            Self::concat_template_literal_raw_slice(&stack_parts[..len], ctx)
        } else {
            raw_parts.clear();
            raw_parts.reserve(2 * run.len() + 1);
            collect_run_parts(quasis, q0, run, &mut cooked_cap, &mut new_tail, |part| {
                raw_parts.push(part);
            });
            Self::concat_template_literal_raw_slice(raw_parts, ctx)
        };

        let new_cooked = cooked_cap.map(|capacity| {
            let mut builder = JSStrBuilder::with_capacity_in(capacity, ctx);
            if let Some(c0) = q0.value.cooked {
                builder.push_js_str(c0);
            }
            for &(expr_idx, value) in run {
                builder.push_js_str(value);
                if let Some(next) = quasis.get(expr_idx + 1)
                    && let Some(c) = next.value.cooked
                {
                    builder.push_js_str(c);
                }
            }
            builder.into_js_str()
        });
        (new_raw, new_cooked, new_tail)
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
                    (true, expression_count + nested.expressions.len())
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
            let nested = &mut *nested;
            let mut nested_quasis = nested.quasis.drain(..);
            let first_nested_quasi =
                nested_quasis.next().expect("template literal must have at least one quasi");
            Self::append_template_element(&mut quasi, &first_nested_quasi, ctx);
            for (nested_expr, nested_quasi) in nested.expressions.drain(..).zip(nested_quasis) {
                quasis.push(mem::replace(&mut quasi, nested_quasi));
                expressions.push(nested_expr);
            }
            Self::append_template_element(&mut quasi, &next_quasi, ctx);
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
