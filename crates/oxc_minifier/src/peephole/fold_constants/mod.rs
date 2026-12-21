mod addition;
mod binary;
mod chain;
mod logical;
mod template;

use oxc_allocator::ArenaVec;
use oxc_ast::ast::*;
use oxc_ecmascript::{
    ContainsSuper, GlobalContext,
    constant_evaluation::{ConstantEvaluation, ConstantValue},
    side_effects::MayHaveSideEffects,
};
use oxc_span::GetSpan;

use super::PeepholeOptimizations;
use crate::{TraverseCtx, generated::ancestor::Ancestor};

pub(super) use logical::is_cjs_module_exports_hint;

/// Constant Folding
///
/// <https://github.com/google/closure-compiler/blob/v20240609/src/com/google/javascript/jscomp/PeepholeFoldConstants.java>
impl<'a> PeepholeOptimizations {
    #[expect(clippy::float_cmp)]
    pub fn fold_unary_expr(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::UnaryExpression(e) = expr else { return };
        match e.operator {
            // Do not fold `void 0` back to `undefined`.
            UnaryOperator::Void if e.argument.is_number_0() => {}
            // Do not fold `true` and `false` back to `!0` and `!1`
            UnaryOperator::LogicalNot if matches!(&e.argument, Expression::NumericLiteral(lit) if lit.value == 0.0 || lit.value == 1.0) =>
                {}
            // Do not fold big int.
            UnaryOperator::UnaryNegation if e.argument.is_big_int_literal() => {}
            UnaryOperator::Delete => {
                let new_value = match &e.argument {
                    Expression::Identifier(ident)
                        if matches!(ident.name.as_str(), "undefined" | "Infinity" | "NaN")
                            && ctx.is_global_reference(ident) =>
                    {
                        false
                    }
                    Expression::SequenceExpression(seq) if seq.expressions.len() > 1 => true,
                    Expression::ComputedMemberExpression(_)
                    | Expression::ChainExpression(_)
                    | Expression::PrivateFieldExpression(_)
                    | Expression::StaticMemberExpression(_)
                    | Expression::Identifier(_)
                    | Expression::SequenceExpression(_) => {
                        return;
                    }
                    _ => true,
                };
                let new_expr = Expression::new_boolean_literal(e.span, new_value, ctx);
                if Self::remove_unused_expression(&mut e.argument, ctx) {
                    ctx.drop_expression(&e.argument);
                    ctx.replace_expression(expr, new_expr);
                } else {
                    ctx.replace_expression_with(expr, |e, ctx| {
                        let e = Self::unwrap_unary(e, ctx);
                        Self::join_sequence(e.span(), e, new_expr, ctx)
                    });
                }
            }
            _ if e.may_have_side_effects(ctx) => {}
            _ => {
                if let Some(changed) = e.evaluate_value(ctx).map(|v| ctx.value_to_expr(e.span, v)) {
                    ctx.replace_expression(expr, changed);
                }
            }
        }
    }

    /// Whether the current node is the operand of `delete`. `delete "a".length` deletes a
    /// non-configurable property, so it is false (or throws in strict mode), while deleting the
    /// folded value would be true.
    pub(super) fn is_delete_argument(ctx: &TraverseCtx<'a>) -> bool {
        matches!(ctx.parent(), Ancestor::UnaryExpressionArgument(unary) if unary.operator().is_delete())
    }

    pub fn fold_static_member_expr(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::StaticMemberExpression(e) = expr else { return };
        if Self::is_delete_argument(ctx) {
            return;
        }
        // `evaluate_value` only folds a narrow set of member accesses (currently
        // `.length` on constant strings/arrays) and bails cheaply otherwise.
        // Evaluate it first so the overwhelmingly common non-foldable access
        // (e.g. `a.b.c.prop`) skips the recursive `may_have_side_effects` walk
        // over the object's member chain.
        let Some(value) = e.evaluate_value(ctx) else { return };
        if e.object.may_have_side_effects(ctx) {
            return;
        }
        let changed = ctx.value_to_expr(e.span, value);
        ctx.replace_expression(expr, changed);
    }

    pub fn fold_computed_member_expr(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::ComputedMemberExpression(e) = expr else { return };
        if Self::is_delete_argument(ctx) {
            return;
        }
        // See `fold_static_member_expr`: bail via the cheap `evaluate_value`
        // check before walking the object and key for side effects.
        let Some(value) = e.evaluate_value(ctx) else { return };
        if e.object.may_have_side_effects(ctx) || e.expression.may_have_side_effects(ctx) {
            return;
        }
        let changed = ctx.value_to_expr(e.span, value);
        ctx.replace_expression(expr, changed);
    }

    pub fn fold_call_expression(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::CallExpression(e) = expr else { return };
        if !ctx.is_global_expr("Number", &e.callee) {
            return;
        }
        if e.arguments.len() != 1 {
            return;
        }
        let Some(arg) = e.arguments[0].as_expression() else { return };
        let value = ConstantValue::Number(match arg {
            // `Number(null)` -> `0`
            Expression::NullLiteral(_) => 0.0,
            // `Number(true)` -> `1` `Number(false)` -> `0`
            Expression::BooleanLiteral(b) => f64::from(b.value),
            // `Number(100)` -> `100`
            Expression::NumericLiteral(n) => n.value,
            // `Number("a")` -> `+"a"` -> `NaN`
            // `Number("1")` -> `+"1"` -> `1`
            Expression::StringLiteral(n) => {
                if let Some(n) = arg.evaluate_value_to_number(ctx) {
                    n
                } else {
                    let new_expr = Expression::new_unary_expression(
                        e.span,
                        UnaryOperator::UnaryPlus,
                        Expression::new_string_literal(n.span, n.value, n.raw, ctx),
                        ctx,
                    );
                    ctx.replace_expression(expr, new_expr);
                    return;
                }
            }
            // `Number(undefined)` / `Number(void 0)` -> `NaN`
            _ if ctx.is_expression_undefined(arg) => f64::NAN,
            _ => return,
        });
        let new_expr = ctx.value_to_expr(e.span, value);
        ctx.replace_expression(expr, new_expr);
    }

    pub fn fold_object_exp(e: &mut ObjectExpression<'a>, ctx: &mut TraverseCtx<'a>) {
        fn should_fold_spread_element<'a>(e: &Expression<'a>, ctx: &TraverseCtx<'a>) -> bool {
            match e {
                Expression::ArrayExpression(o) if o.elements.is_empty() => true,
                Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_) => true,
                e if e.is_literal() && !e.is_string_literal() => true,
                e if e.evaluate_value(ctx).is_some_and(|v| !v.is_string())
                    && !e.may_have_side_effects(ctx) =>
                {
                    true
                }
                _ => false,
            }
        }
        let (new_size, should_fold) =
            e.properties.iter().fold((0, false), |(new_size, should_fold), p| {
                let ObjectPropertyKind::SpreadProperty(spread_element) = p else {
                    return (new_size + 1, should_fold);
                };
                match &spread_element.argument {
                    Expression::ObjectExpression(o)
                        if Self::is_spread_inlineable_object_literal(o, ctx) =>
                    {
                        (new_size + o.properties.len(), true)
                    }
                    e if should_fold_spread_element(e, ctx) => (new_size, true),
                    _ => (new_size + 1, should_fold),
                }
            });
        if !should_fold {
            return;
        }

        let mut new_properties = ArenaVec::<ObjectPropertyKind>::with_capacity_in(new_size, ctx);
        for p in e.properties.drain(..) {
            if let ObjectPropertyKind::SpreadProperty(mut spread_element) = p {
                match &mut spread_element.argument {
                    Expression::ObjectExpression(o)
                        if Self::is_spread_inlineable_object_literal(o, ctx) =>
                    {
                        for prop in o.properties.drain(..) {
                            match &prop {
                                ObjectPropertyKind::ObjectProperty(p)
                                    if Self::is_proto_setter_property(p) =>
                                {
                                    // Non-computed `__proto__` is being elided
                                    // because it would set the prototype rather
                                    // than become a regular property. The key is
                                    // a static name with no refs, but the value
                                    // subtree must be walked to drop its refs.
                                    ctx.drop_expression(&p.value);
                                }
                                _ => {
                                    new_properties.push(prop);
                                }
                            }
                        }
                    }
                    e if should_fold_spread_element(e, ctx) => {
                        // The spread argument is being folded away (e.g.
                        // `...function(){}`); walk it so refs inside don't
                        // leak past this pass.
                        ctx.drop_expression(&spread_element.argument);
                    }
                    _ => {
                        new_properties.push(ObjectPropertyKind::SpreadProperty(spread_element));
                    }
                }
            } else {
                new_properties.push(p);
            }
        }

        e.properties = new_properties;
        ctx.notice_change();
    }

    /// Whether this property is the Annex B.3.1 prototype-setter form: a
    /// non-computed, non-shorthand `__proto__: value`. Such a property sets the
    /// object's `[[Prototype]]` instead of creating an own property, so it is
    /// invisible to spread. The shorthand `{ __proto__ }` does NOT trigger the
    /// setter — it creates a regular own data property which spread must copy.
    fn is_proto_setter_property(p: &ObjectProperty<'a>) -> bool {
        !p.shorthand && p.key.is_specific_literal_name("__proto__")
    }

    fn is_spread_inlineable_object_literal(
        e: &ObjectExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        e.properties.iter().all(|p| match p {
            ObjectPropertyKind::SpreadProperty(_) => true,
            // A non-computed non-shorthand `__proto__` property sets the
            // prototype of the object instead of creating an own property, so
            // it is dropped when inlined; its value must be side-effect-free.
            ObjectPropertyKind::ObjectProperty(p) => {
                !Self::is_proto_setter_property(p) || !p.value.may_have_side_effects(ctx)
            }
            // getters are evaluated when spreading
            // A method's `super` is bound to the object literal it was defined in, so moving a
            // method that uses `super` into another object would change what `super` refers to.
            ObjectPropertyKind::MethodProperty(p) => {
                matches!(p.kind, ObjectMethodKind::Method) && !p.value.contains_super()
            }
        })
    }
}
