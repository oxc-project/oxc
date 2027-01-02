use oxc_allocator::TakeIn;
use oxc_ast::ast::*;
use oxc_ecmascript::{
    constant_evaluation::{ConstantValue, DetermineValueType, ValueType},
    side_effects::MayHaveSideEffects,
};
use oxc_syntax::symbol::SymbolFlags;

use super::super::PeepholeOptimizations;
use crate::{
    TraverseCtx,
    symbol_value::{FreshValueKind, ValueOrigin},
};

impl<'a> PeepholeOptimizations {
    pub fn fold_chain_expr(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::ChainExpression(e) = expr else { return };
        let span = e.span;
        // Unwrapping the chain can lose the annotation on its outer span.
        if ctx.state.is_no_inline(span) {
            return;
        }
        match try_fold_chain_at_element(&mut e.expression, ctx) {
            ChainFold::Unfolded { .. } => {}
            ChainFold::Flipped { has_optional } => {
                // For `(known_obj)?.foo?.bar` the inner `?.` flips, but the
                // outer `?.bar` keeps the wrapper alive.
                if has_optional {
                    ctx.notice_change();
                } else {
                    ctx.replace_expression_with(expr, |e, _ctx| {
                        let Expression::ChainExpression(e) = e else { unreachable!() };
                        Expression::from(e.unbox().expression)
                    });
                }
            }
            ChainFold::Collapse { base, base_has_side_effects } => {
                let new_expr = if base_has_side_effects {
                    Self::join_sequence(span, base, Expression::new_void_0(span, ctx), ctx)
                } else {
                    // `base` was `take_in`'d out of the old chain into our
                    // local variable, so `replace_expression`'s walk over the
                    // old subtree won't see its references. Mark them dead
                    // explicitly before discarding `base`.
                    ctx.drop_expression(&base);
                    ctx.value_to_expr(span, ConstantValue::Undefined)
                };
                ctx.replace_expression(expr, new_expr);
            }
        }
    }
}

/// Outcome of folding an optional-chain at the deepest optional position.
///
/// `has_optional` carries the same notion in both `Unfolded` and `Flipped`:
/// whether any unresolved `?.` exists in the chain segment seen so far —
/// below the current level while still searching, above the fold point
/// after firing. It gates outer fold attempts and the wrapper unwrap.
enum ChainFold<'a> {
    Unfolded {
        has_optional: bool,
    },
    Flipped {
        has_optional: bool,
    },
    /// `base_has_side_effects` is computed here so the caller doesn't walk
    /// the base subtree a second time.
    Collapse {
        base: Expression<'a>,
        base_has_side_effects: bool,
    },
}

/// Try folding the *deepest* (= leftmost in source order) optional in a
/// chain. Recurses inward through `.object` / `.callee` first so the
/// short-circuit point is found before any outer access.
///
/// Nested `ChainExpression`s (e.g. `(a?.b)?.c`) are not descended into —
/// the compressor's separate flattening pass merges them into a single
/// chain on a later iteration, after which this fold fires.
fn try_fold_chain_at_element<'a>(
    elem: &mut ChainElement<'a>,
    ctx: &TraverseCtx<'a>,
) -> ChainFold<'a> {
    let (optional, base) = match elem {
        ChainElement::CallExpression(c) => {
            let c = &mut **c;
            (&mut c.optional, &mut c.callee)
        }
        match_member_expression!(ChainElement) => {
            member_expression_optional_and_object_mut(elem.to_member_expression_mut())
        }
        ChainElement::TSNonNullExpression(t) => {
            return try_fold_chain_at_expr(&mut t.expression, ctx);
        }
    };
    try_fold_chain_step(optional, base, ctx)
}

fn try_fold_chain_at_expr<'a>(expr: &mut Expression<'a>, ctx: &TraverseCtx<'a>) -> ChainFold<'a> {
    let (optional, base) = match expr {
        Expression::CallExpression(c) => {
            let c = &mut **c;
            (&mut c.optional, &mut c.callee)
        }
        match_member_expression!(Expression) => {
            member_expression_optional_and_object_mut(expr.to_member_expression_mut())
        }
        _ => return ChainFold::Unfolded { has_optional: false },
    };
    try_fold_chain_step(optional, base, ctx)
}

fn try_fold_chain_step<'a>(
    optional_mut: &mut bool,
    base: &mut Expression<'a>,
    ctx: &TraverseCtx<'a>,
) -> ChainFold<'a> {
    let optional = *optional_mut;
    match try_fold_chain_at_expr(base, ctx) {
        ChainFold::Flipped { has_optional } => {
            ChainFold::Flipped { has_optional: has_optional || optional }
        }
        collapse @ ChainFold::Collapse { .. } => collapse,
        ChainFold::Unfolded { has_optional } => {
            try_fold_at_optional(optional_mut, base, has_optional, ctx)
                .unwrap_or(ChainFold::Unfolded { has_optional: has_optional || optional })
        }
    }
}

fn member_expression_optional_and_object_mut<'a, 'b>(
    member: &'b mut MemberExpression<'a>,
) -> (&'b mut bool, &'b mut Expression<'a>) {
    match member {
        MemberExpression::StaticMemberExpression(m) => {
            let m = &mut **m;
            (&mut m.optional, &mut m.object)
        }
        MemberExpression::ComputedMemberExpression(m) => {
            let m = &mut **m;
            (&mut m.optional, &mut m.object)
        }
        MemberExpression::PrivateFieldExpression(m) => {
            let m = &mut **m;
            (&mut m.optional, &mut m.object)
        }
    }
}

fn try_fold_at_optional<'a>(
    optional: &mut bool,
    base: &mut Expression<'a>,
    has_optional: bool,
    ctx: &TraverseCtx<'a>,
) -> Option<ChainFold<'a>> {
    if !*optional || has_optional {
        return None;
    }
    match base.value_type(ctx) {
        ValueType::Null | ValueType::Undefined => {
            let base_has_side_effects = base.may_have_side_effects(ctx);
            let taken = base.take_in(ctx);
            Some(ChainFold::Collapse { base: taken, base_has_side_effects })
        }
        ValueType::Undetermined if !is_non_nullish_binding(base, ctx) => None,
        _ => {
            // Bool field flip on an existing AST node, not a slot replacement.
            *optional = false;
            Some(ChainFold::Flipped { has_optional: false })
        }
    }
}

fn is_non_nullish_binding<'a>(base: &Expression<'a>, ctx: &TraverseCtx<'a>) -> bool {
    let Expression::Identifier(id) = base else { return false };
    let scoping = ctx.scoping();
    let Some(symbol) = scoping.get_reference(id.reference_id()).symbol_id() else { return false };
    let binding = scoping.symbol_flags(symbol);
    // A hoisted `var` can still be undefined when a closure runs before its initializer.
    let fresh_lexical = binding.contains(SymbolFlags::BlockScopedVariable)
        && ctx.state.symbols.value(symbol).is_some_and(|value| {
            matches!(value.origin, ValueOrigin::InitializedLocal | ValueOrigin::InertClass { .. })
                && value.kind != FreshValueKind::None
        });
    (binding.is_function() || fresh_lexical)
        && PeepholeOptimizations::is_stable_binding(symbol, ctx)
}
