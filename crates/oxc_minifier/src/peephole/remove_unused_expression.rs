use std::{iter, mem};

use crate::{
    CompressOptionsUnused, TraverseCtx,
    generated::ancestor::Ancestor,
    symbol_value::{FreshValueKind, ValueOrigin},
    traverse_context::as_direct_eval_call,
};
use oxc_allocator::{ArenaVec, TakeIn};
use oxc_ast::ast::*;
use oxc_ast_visit::{VisitJs, walk_js};
use oxc_compat::ESFeature;
use oxc_ecmascript::{
    ToPrimitive,
    side_effects::{MayHaveSideEffects, MayHaveSideEffectsContext},
};
use oxc_span::{GetSpan, Span};
use oxc_syntax::{
    scope::{ScopeFlags, ScopeId},
    symbol::{SymbolFlags, SymbolId},
};

use super::PeepholeOptimizations;
use super::fold_constants::is_cjs_module_exports_hint;

impl<'a> PeepholeOptimizations {
    /// `SimplifyUnusedExpr`: <https://github.com/evanw/esbuild/blob/v0.24.2/internal/js_ast/js_ast_helpers.go#L534>
    pub fn remove_unused_expression(e: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) -> bool {
        match e {
            Expression::ArrayExpression(_) => Self::remove_unused_array_expr(e, ctx),
            Expression::AssignmentExpression(_) => Self::remove_unused_assignment_expr(e, ctx),
            Expression::BinaryExpression(_) => Self::remove_unused_binary_expr(e, ctx),
            Expression::CallExpression(_) => Self::remove_unused_call_expr(e, ctx),
            Expression::ClassExpression(_) => Self::remove_unused_class_expr(e, ctx),
            Expression::ConditionalExpression(_) => Self::remove_unused_conditional_expr(e, ctx),
            Expression::LogicalExpression(_) => Self::remove_unused_logical_expr(e, ctx),
            Expression::NewExpression(_) => Self::remove_unused_new_expr(e, ctx),
            Expression::ObjectExpression(_) => Self::remove_unused_object_expr(e, ctx),
            Expression::SequenceExpression(_) => Self::remove_unused_sequence_expr(e, ctx),
            Expression::TemplateLiteral(_) => Self::remove_unused_template_literal(e, ctx),
            Expression::UnaryExpression(_) => Self::remove_unused_unary_expr(e, ctx),
            // In a derived class constructor, accessing `this` before `super()` throws
            // a `ReferenceError`, so we must keep it. In all other positions (including
            // non-derived constructors) `this` is always initialized and can be dropped.
            Expression::ThisExpression(_) => Self::derived_constructor_this_scope(ctx).is_none(),
            _ => !e.may_have_side_effects(ctx),
        }
    }

    /// Scope of the derived constructor whose `this` is used at the current position.
    /// Only derived constructors have the TDZ for `this` before `super()`.
    pub(crate) fn derived_constructor_this_scope(ctx: &TraverseCtx<'a>) -> Option<ScopeId> {
        for scope_id in ctx.ancestor_scopes() {
            let flags = ctx.scoping().scope_flags(scope_id);
            if flags.is_block() || flags.is_arrow() {
                continue;
            }
            if !flags.is_constructor() {
                return None;
            }
            // Found a constructor — check if the class containing that constructor has
            // `extends`. The nearest class is not necessarily the right one: computed keys
            // and decorators of a nested class still use the outer lexical `this`.
            let mut found_constructor_method = false;
            for ancestor in ctx.ancestors() {
                match ancestor {
                    // Field initializers have their own `this`, even though they do not
                    // introduce a function scope.
                    Ancestor::PropertyDefinitionValue(_) | Ancestor::AccessorPropertyValue(_) => {
                        return None;
                    }
                    Ancestor::MethodDefinitionValue(method) if method.kind().is_constructor() => {
                        found_constructor_method = true;
                    }
                    Ancestor::ClassBody(class) if found_constructor_method => {
                        return class.heritage().is_some().then_some(scope_id);
                    }
                    _ => {}
                }
            }
            return None;
        }
        None
    }

    fn remove_unused_unary_expr(e: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) -> bool {
        let Expression::UnaryExpression(unary_expr) = e else { return false };
        match unary_expr.operator {
            UnaryOperator::Void | UnaryOperator::LogicalNot => {
                ctx.replace_expression_with(e, Self::unwrap_unary);
                Self::remove_unused_expression(e, ctx)
            }
            UnaryOperator::Typeof => {
                if unary_expr.argument.is_identifier_reference() {
                    true
                } else {
                    ctx.replace_expression_with(e, Self::unwrap_unary);
                    Self::remove_unused_expression(e, ctx)
                }
            }
            _ => !e.may_have_side_effects(ctx),
        }
    }

    fn remove_unused_sequence_expr(e: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) -> bool {
        let Expression::SequenceExpression(sequence_expr) = e else { return false };
        sequence_expr.expressions.retain_mut(|e| {
            if Self::remove_unused_expression(e, ctx) {
                ctx.drop_expression(e);
                false
            } else {
                true
            }
        });
        sequence_expr.expressions.is_empty()
    }

    fn remove_unused_logical_expr(e: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) -> bool {
        // Preserve `0 && (module.exports = { ... })` — see
        // `is_cjs_module_exports_hint` in `fold_constants/logical.rs`. esbuild emits
        // this shape on Node platform as a `cjs-module-lexer` hint
        // (https://github.com/evanw/esbuild/blob/v0.28.0/internal/linker/linker.go#L5127-L5138).
        // Without this guard, callers that disable
        // `treeshake.property_write_side_effects` (e.g. rolldown / vite)
        // reach the `!may_have_side_effects` branch below and silently drop
        // the hint.
        if let Expression::LogicalExpression(logical_expr) = e
            && is_cjs_module_exports_hint(&logical_expr.right)
        {
            return false;
        }
        if !e.may_have_side_effects(ctx) {
            return true;
        }
        let Expression::LogicalExpression(logical_expr) = e else { return false };
        if !logical_expr.operator.is_coalesce() {
            Self::minimize_expression_in_boolean_context(&mut logical_expr.left, ctx);
        }
        if Self::remove_unused_expression(&mut logical_expr.right, ctx) {
            Self::remove_unused_expression(&mut logical_expr.left, ctx);
            let new_expr = logical_expr.left.take_in(ctx);
            ctx.replace_expression(e, new_expr);
            return false;
        }

        // try optional chaining and nullish coalescing
        if ctx.supports_feature(ESFeature::ES2020OptionalChaining)
            || ctx.supports_feature(ESFeature::ES2020NullishCoalescingOperator)
        {
            let LogicalExpression {
                span: logical_span,
                left: logical_left,
                right: logical_right,
                operator: logical_op,
                ..
            } = logical_expr.as_mut();
            if let Expression::BinaryExpression(binary_expr) = logical_left {
                match (logical_op, binary_expr.operator) {
                    // "a != null && a.b()" => "a?.b()"
                    // "a == null || a.b()" => "a?.b()"
                    (LogicalOperator::And, BinaryOperator::Inequality)
                    | (LogicalOperator::Or, BinaryOperator::Equality)
                        if ctx.supports_feature(ESFeature::ES2020OptionalChaining) =>
                    {
                        if let Some(value_expr) = Self::extract_null_comparison_operand(binary_expr)
                            && let Some(name) = match value_expr {
                                Expression::Identifier(id) if !ctx.is_global_reference(id) => {
                                    Some(id.name)
                                }
                                _ => None,
                            }
                            && Self::inject_optional_chaining_if_matched(
                                name,
                                value_expr,
                                logical_right,
                                ctx,
                            )
                        {
                            let new_expr = logical_right.take_in(ctx);
                            ctx.replace_expression(e, new_expr);
                            return false;
                        }
                    }
                    // "a == null && b" => "a ?? b"
                    // "a != null || b" => "a ?? b"
                    // "a == null && (a = b)" => "a ??= b"
                    // "a != null || (a = b)" => "a ??= b"
                    (LogicalOperator::And, BinaryOperator::Equality)
                    | (LogicalOperator::Or, BinaryOperator::Inequality)
                        if ctx.supports_feature(ESFeature::ES2020NullishCoalescingOperator) =>
                    {
                        if let Some(new_left_hand_expr) =
                            Self::extract_null_comparison_operand(binary_expr)
                        {
                            if ctx.supports_feature(ESFeature::ES2021LogicalAssignmentOperators)
                                && let Expression::AssignmentExpression(assignment_expr) =
                                    logical_right
                                && assignment_expr.operator == AssignmentOperator::Assign
                                && Self::can_compress_to_logical_assignment(
                                    &assignment_expr.left,
                                    new_left_hand_expr,
                                    ctx,
                                )
                            {
                                assignment_expr.span = *logical_span;
                                // `??=` reads the LHS to check for nullish, so this
                                // also adds `Read` to it.
                                ctx.set_assignment_operator(
                                    assignment_expr,
                                    AssignmentOperator::LogicalNullish,
                                );
                                let new_expr = logical_right.take_in(ctx);
                                ctx.replace_expression(e, new_expr);
                                return false;
                            }

                            let new_expr = Expression::new_logical_expression(
                                *logical_span,
                                new_left_hand_expr.take_in(ctx),
                                LogicalOperator::Coalesce,
                                logical_right.take_in(ctx),
                                ctx,
                            );
                            ctx.replace_expression(e, new_expr);
                            return false;
                        }
                    }
                    _ => {}
                }
            }
        }

        if !ctx.is_tree_shake_only() {
            Self::de_morgan_for_void_expr(logical_expr, ctx);
        }
        false
    }

    // `([1,2,3, foo()])` -> `foo()`
    fn remove_unused_array_expr(e: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) -> bool {
        let Expression::ArrayExpression(array_expr) = e else {
            return false;
        };
        if array_expr.elements.is_empty() {
            return true;
        }

        let old_len = array_expr.elements.len();
        array_expr.elements.retain_mut(|el| match el {
            // `Elision` carries no subtree, so it can be dropped through the
            // outer `notice_change` accounting below.
            ArrayExpressionElement::Elision(_) => false,
            ArrayExpressionElement::SpreadElement(_) => {
                // Use the `ArrayExpressionElement` `may_have_side_effects`
                // impl (NOT `spread.argument.may_have_side_effects`) so that
                // the iterator-protocol invocation of `[...ident]` is
                // counted as a side effect and the spread is kept.
                if el.may_have_side_effects(ctx) {
                    return true;
                }
                // The spread is being elided — walk its argument so any
                // identifier refs inside are marked removed in `PassChanges`
                // and don't leak across passes.
                let ArrayExpressionElement::SpreadElement(spread) = el else { unreachable!() };
                ctx.drop_expression(&spread.argument);
                false
            }
            match_expression!(ArrayExpressionElement) => {
                let el_expr = el.to_expression_mut();
                if Self::remove_unused_expression(el_expr, ctx) {
                    ctx.drop_expression(el_expr);
                    false
                } else {
                    true
                }
            }
        });
        if array_expr.elements.len() != old_len {
            ctx.notice_change();
        }

        if array_expr.elements.is_empty() {
            return true;
        }

        // try removing the brackets "[]", if the array does not contain spread elements
        // `a(), b()` is shorter than `[a(), b()]`,
        // but `[...a], [...b]` is not shorter than `[...a, ...b]`
        let keep_as_array = array_expr
            .elements
            .iter()
            .any(|el| matches!(el, ArrayExpressionElement::SpreadElement(_)));
        if keep_as_array {
            return false;
        }

        let span = array_expr.span;
        let expressions = ArenaVec::from_iter_in(
            array_expr.elements.drain(..).map(ArrayExpressionElement::into_expression),
            ctx,
        );
        Self::replace_with_expressions(e, span, expressions, ctx)
    }

    fn keep_side_effects(
        mut expr: Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        if Self::remove_unused_expression(&mut expr, ctx) {
            ctx.drop_expression(&expr);
            None
        } else {
            Some(expr)
        }
    }

    fn replace_with_expressions(
        e: &mut Expression<'a>,
        span: Span,
        mut exprs: ArenaVec<'a, Expression<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) -> bool {
        match exprs.len() {
            0 => true,
            1 => {
                ctx.replace_expression(e, exprs.pop().unwrap());
                false
            }
            _ => {
                let new_expr = Expression::new_sequence_expression(span, exprs, ctx);
                ctx.replace_expression(e, new_expr);
                false
            }
        }
    }

    fn remove_unused_new_expr(e: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) -> bool {
        let Expression::NewExpression(new_expr) = e else { return false };
        if (new_expr.pure && ctx.annotations()) || ctx.manual_pure_functions(&new_expr.callee) {
            let span = new_expr.span;
            let exprs = Self::fold_arguments_into_needed_expressions(&mut new_expr.arguments, ctx);
            return Self::replace_with_expressions(e, span, exprs, ctx);
        }
        let Expression::ClassExpression(class) = &new_expr.callee else { return false };
        new_expr.arguments.is_empty() && Self::class_construction_is_inert(class, ctx)
    }

    /// Check both definition-time effects and the work done by the default constructor.
    pub(super) fn class_construction_is_inert(class: &Class<'a>, ctx: &TraverseCtx<'a>) -> bool {
        class.decorators.is_empty()
            && class.heritage_expression().is_none_or(|heritage| {
                let Expression::Identifier(ident) = heritage else { return false };
                Self::heritage_has_inert_constructor(ident, ctx)
            })
            && class.body.body.iter().all(|element| {
                if element.r#static() || element.computed() || element.has_decorator() {
                    return false;
                }
                match element {
                    ClassElement::MethodDefinition(method) => !method.kind.is_constructor(),
                    ClassElement::PropertyDefinition(field) => {
                        field.value.as_ref().is_none_or(|value| {
                            value.is_literal() || value.is_no_substitution_template()
                        })
                    }
                    _ => false,
                }
            })
    }

    fn heritage_has_inert_constructor(
        ident: &IdentifierReference<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        let scoping = ctx.scoping();
        let Some(reference_id) = ident.reference_id.get() else { return false };
        let Some(symbol_id) = scoping.get_reference(reference_id).symbol_id() else {
            // Oxc assumes built-ins have their standard behavior. A `with` environment
            // or sloppy direct eval can shadow `Error` without a resolved binding.
            // Direct eval propagates to the root scope (`refresh_direct_eval_flags`).
            return ident.name == "Error"
                && !scoping.root_scope_flags().contains_direct_eval()
                && !ctx.ancestor_scopes().any(|scope_id| scoping.scope_flags(scope_id).is_with());
        };
        if ctx.state.reprocessing_statements {
            return false;
        }
        let Some(ValueOrigin::InertClass { derived }) =
            ctx.state.symbols.value(symbol_id).map(|value| value.origin)
        else {
            return false;
        };
        // A class has a fixed own `prototype` data property. A derived default constructor,
        // however, calls its *current* [[Prototype]]. Require its only reference to be this
        // heritage read, so the constructor cannot escape and have its parent changed.
        if derived
            && (scoping.get_resolved_reference_ids(symbol_id) != [reference_id]
                || ctx.state.symbols.is_implicitly_observable(symbol_id))
        {
            return false;
        }
        // Recording the fact required the declarator to be in its own binding scope.
        let body_scope = scoping.symbol_scope_id(symbol_id);
        if ctx.state.body_frames.last().scope_id != body_scope {
            return false;
        }
        // Source order is execution order only within one straight-line body: a nested
        // function can run at any time, and a `with` can redirect this binding's lookup.
        !ctx.ancestor_scopes().take_while(|&scope_id| scope_id != body_scope).any(|scope_id| {
            let flags = scoping.scope_flags(scope_id);
            flags.is_function() || flags.is_with()
        })
    }

    // "`${1}2${foo()}3`" -> "`${foo()}`"
    fn remove_unused_template_literal(e: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) -> bool {
        let Expression::TemplateLiteral(temp_lit) = e else { return false };
        if temp_lit.expressions.is_empty() {
            return true;
        }
        if temp_lit.expressions.iter().all(|e| e.to_primitive(ctx).is_symbol() != Some(false))
            && temp_lit.quasis.iter().all(|q| q.value.raw.is_empty())
        {
            return false;
        }

        let span = temp_lit.span;
        let mut transformed_elements = ArenaVec::new_in(ctx);
        let mut pending_to_string_required_exprs = ArenaVec::new_in(ctx);

        for e in temp_lit.expressions.drain(..) {
            if e.to_primitive(ctx).is_symbol() != Some(false) {
                pending_to_string_required_exprs.push(e);
            } else if let Some(e) = Self::keep_side_effects(e, ctx) {
                Self::flush_pending_template_expressions(
                    &mut pending_to_string_required_exprs,
                    &mut transformed_elements,
                    e.span(),
                    ctx,
                );
                transformed_elements.push(e);
            }
        }

        Self::flush_pending_template_expressions(
            &mut pending_to_string_required_exprs,
            &mut transformed_elements,
            span,
            ctx,
        );

        Self::replace_with_expressions(e, span, transformed_elements, ctx)
    }

    fn flush_pending_template_expressions(
        pending: &mut ArenaVec<'a, Expression<'a>>,
        out: &mut ArenaVec<'a, Expression<'a>>,
        span: Span,
        ctx: &TraverseCtx<'a>,
    ) {
        if pending.is_empty() {
            return;
        }
        let expressions = mem::replace(pending, ArenaVec::new_in(ctx));
        let mut quasis = ArenaVec::from_iter_in(
            iter::repeat_with(|| {
                TemplateElement::new(
                    span,
                    TemplateElementValue { raw: "".into(), cooked: Some("".into()) },
                    false,
                    ctx,
                )
            })
            .take(expressions.len() + 1),
            ctx,
        );
        quasis.last_mut().expect("template literal must have at least one quasi").tail = true;
        out.push(Expression::new_template_literal(span, quasis, expressions, ctx));
    }

    // `({ 1: 1, [foo()]: bar() })` -> `foo(), bar()`
    fn remove_unused_object_expr(e: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) -> bool {
        let Expression::ObjectExpression(object_expr) = e else {
            return false;
        };
        if object_expr.properties.is_empty() {
            return true;
        }
        if object_expr.properties.iter().all(ObjectPropertyKind::is_spread) {
            // All-spread objects like `({...x})` can only be removed if
            // the spread arguments themselves have no side effects.
            return !object_expr
                .properties
                .iter()
                .any(|property| property.may_have_side_effects(ctx));
        }

        let span = object_expr.span;
        let mut out = ArenaVec::new_in(ctx);
        let mut spreads = ArenaVec::new_in(ctx);
        for prop in object_expr.properties.drain(..) {
            let (prop_span, key, value) = match prop {
                ObjectPropertyKind::SpreadProperty(_) => {
                    spreads.push(prop);
                    continue;
                }
                ObjectPropertyKind::ObjectProperty(prop) => {
                    let ObjectProperty { span, key, value, .. } = prop.unbox();
                    (span, key, value)
                }
                ObjectPropertyKind::MethodProperty(prop) => {
                    let ObjectMethodProperty { span, key, value, .. } = prop.unbox();
                    (span, key, Expression::FunctionExpression(value))
                }
            };
            Self::flush_pending_spreads(&mut spreads, &mut out, prop_span, ctx);
            // ToPropertyKey(key) throws an error when ToPrimitive(key) throws an Error
            // But we can ignore that by using the assumption.
            if let Ok(key) = Expression::try_from(key) {
                out.extend(Self::keep_side_effects(key, ctx));
            }
            out.extend(Self::keep_side_effects(value, ctx));
        }
        Self::flush_pending_spreads(&mut spreads, &mut out, span, ctx);
        Self::replace_with_expressions(e, span, out, ctx)
    }

    fn flush_pending_spreads(
        pending: &mut ArenaVec<'a, ObjectPropertyKind<'a>>,
        out: &mut ArenaVec<'a, Expression<'a>>,
        span: Span,
        ctx: &TraverseCtx<'a>,
    ) {
        if !pending.is_empty() {
            out.push(Expression::new_object_expression(span, pending.take_in(ctx), ctx));
        }
    }

    fn remove_unused_conditional_expr(e: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) -> bool {
        if !e.may_have_side_effects(ctx) {
            return true;
        }
        let Expression::ConditionalExpression(conditional_expr) = e else {
            return false;
        };

        let consequent = Self::remove_unused_expression(&mut conditional_expr.consequent, ctx);
        let alternate = Self::remove_unused_expression(&mut conditional_expr.alternate, ctx);

        // "foo() ? 1 : 2" => "foo()"
        if consequent && alternate {
            let test = Self::remove_unused_expression(&mut conditional_expr.test, ctx);
            if test {
                return true;
            }
            let new_expr = conditional_expr.test.take_in(ctx);
            ctx.replace_expression(e, new_expr);
            return false;
        }

        // "foo() ? 1 : bar()" => "foo() || bar()"
        if consequent {
            let new_expr = Self::join_with_left_associative_op(
                conditional_expr.span,
                LogicalOperator::Or,
                conditional_expr.test.take_in(ctx),
                conditional_expr.alternate.take_in(ctx),
                ctx,
            );
            ctx.replace_expression(e, new_expr);
            return false;
        }

        // "foo() ? bar() : 2" => "foo() && bar()"
        if alternate {
            let new_expr = Self::join_with_left_associative_op(
                conditional_expr.span,
                LogicalOperator::And,
                conditional_expr.test.take_in(ctx),
                conditional_expr.consequent.take_in(ctx),
                ctx,
            );
            ctx.replace_expression(e, new_expr);
            return false;
        }

        false
    }

    fn remove_unused_binary_expr(e: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) -> bool {
        let Expression::BinaryExpression(binary_expr) = e else {
            return false;
        };

        match binary_expr.operator {
            BinaryOperator::Equality
            | BinaryOperator::Inequality
            | BinaryOperator::StrictEquality
            | BinaryOperator::StrictInequality
            | BinaryOperator::LessThan
            | BinaryOperator::LessEqualThan
            | BinaryOperator::GreaterThan
            | BinaryOperator::GreaterEqualThan => {
                let left = Self::remove_unused_expression(&mut binary_expr.left, ctx);
                let right = Self::remove_unused_expression(&mut binary_expr.right, ctx);
                match (left, right) {
                    (true, true) => true,
                    (true, false) => {
                        let new_expr = binary_expr.right.take_in(ctx);
                        ctx.replace_expression(e, new_expr);
                        false
                    }
                    (false, true) => {
                        let new_expr = binary_expr.left.take_in(ctx);
                        ctx.replace_expression(e, new_expr);
                        false
                    }
                    (false, false) => {
                        let new_expr = Self::join_sequence(
                            binary_expr.span,
                            binary_expr.left.take_in(ctx),
                            binary_expr.right.take_in(ctx),
                            ctx,
                        );
                        ctx.replace_expression(e, new_expr);
                        false
                    }
                }
            }
            BinaryOperator::Addition => {
                if !e.may_have_side_effects(ctx) {
                    return true;
                }
                Self::fold_string_addition_chain(e, ctx);
                matches!(e, Expression::StringLiteral(_))
            }
            _ => !e.may_have_side_effects(ctx),
        }
    }

    /// returns whether the passed expression is a string
    fn fold_string_addition_chain(e: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) -> bool {
        let Expression::BinaryExpression(binary_expr) = e else {
            return e.to_primitive(ctx).is_string() == Some(true);
        };
        if binary_expr.operator != BinaryOperator::Addition {
            return e.to_primitive(ctx).is_string() == Some(true);
        }

        let left_is_string = Self::fold_string_addition_chain(&mut binary_expr.left, ctx);
        if left_is_string {
            if !binary_expr.left.may_have_side_effects(ctx)
                && !binary_expr.left.is_specific_string_literal("")
            {
                let left_span = binary_expr.left.span();
                let new_left = Expression::new_string_literal(left_span, "", None, ctx);
                ctx.replace_expression(&mut binary_expr.left, new_left);
            }

            let right_as_primitive = binary_expr.right.to_primitive(ctx);
            if right_as_primitive.is_symbol() == Some(false)
                && !binary_expr.right.may_have_side_effects(ctx)
            {
                let new_expr = binary_expr.left.take_in(ctx);
                ctx.replace_expression(e, new_expr);
                return true;
            }
            return true;
        }

        let right_as_primitive = binary_expr.right.to_primitive(ctx);
        if right_as_primitive.is_string() == Some(true) {
            if !binary_expr.right.may_have_side_effects(ctx)
                && !binary_expr.right.is_specific_string_literal("")
            {
                let right_span = binary_expr.right.span();
                let new_right = Expression::new_string_literal(right_span, "", None, ctx);
                ctx.replace_expression(&mut binary_expr.right, new_right);
            }
            return true;
        }
        false
    }

    fn remove_unused_call_expr(e: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) -> bool {
        let Expression::CallExpression(call_expr) = e else { return false };

        let is_pure = {
            (call_expr.pure && ctx.annotations())
                || ctx.manual_pure_functions(&call_expr.callee)
                || match &call_expr.callee {
                    Expression::Identifier(id) => {
                        ctx.scoping().get_reference(id.reference_id()).symbol_id().is_some_and(
                            |symbol_id| {
                                ctx.state.symbols.function_summary(symbol_id).is_side_effect_free()
                            },
                        )
                    }
                    Expression::FunctionExpression(f) if !ctx.is_tree_shake_only() => {
                        Self::classify_function_expression_summary(f, ctx).is_side_effect_free()
                    }
                    _ => false,
                }
        };

        if is_pure {
            let span = call_expr.span;
            let exprs = Self::fold_arguments_into_needed_expressions(&mut call_expr.arguments, ctx);
            return Self::replace_with_expressions(e, span, exprs, ctx);
        }

        !Self::has_side_effects_or_preserved_iife(e, ctx)
    }

    /// `Expression::may_have_side_effects`, except that in tree-shake-only mode
    /// an IIFE call (`(function () {...})()` / `(() => {...})()`) is reported as
    /// effectful so its structure survives — matching Rollup / esbuild
    /// tree-shaking (see `preserve_iife_in_dce_mode`). Full minification still
    /// drops a pure-bodied IIFE, just as it inlines IIFE bodies. Every
    /// unused-removal site that can face an IIFE call routes through here, so
    /// the policy lives in one place.
    pub(super) fn has_side_effects_or_preserved_iife(
        e: &Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        // Check the cheap preservation case first: in tree-shake-only mode an
        // IIFE call is always kept, so its (potentially deep) body walk is skipped.
        if ctx.is_tree_shake_only()
            && matches!(e, Expression::CallExpression(call) if call.callee.is_function())
        {
            return true;
        }
        e.may_have_side_effects(ctx)
    }

    pub fn fold_arguments_into_needed_expressions(
        args: &mut ArenaVec<'a, Argument<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) -> ArenaVec<'a, Expression<'a>> {
        let mut out: ArenaVec<'a, Expression<'a>> = ArenaVec::with_capacity_in(args.len(), ctx);
        for arg in args.drain(..) {
            let expr = match arg {
                Argument::SpreadElement(e) => Expression::new_array_expression(
                    e.span,
                    [ArrayExpressionElement::SpreadElement(e)],
                    ctx,
                ),
                match_expression!(Argument) => arg.into_expression(),
            };
            out.extend(Self::keep_side_effects(expr, ctx));
        }
        out
    }

    pub fn remove_unused_assignment_expr(
        e: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> bool {
        let Expression::AssignmentExpression(assign_expr) = e else { return false };
        if matches!(
            ctx.options().unused,
            CompressOptionsUnused::Keep | CompressOptionsUnused::KeepAssign
        ) {
            return false;
        }
        // Member expression assignments (e.g. `A.from = () => {}`) use a different path.
        let Some(SimpleAssignmentTarget::AssignmentTargetIdentifier(ident)) =
            assign_expr.left.as_simple_assignment_target()
        else {
            return Self::remove_unused_member_assignment(e, ctx);
        };
        // Identifier assignments (e.g. `A = expr`).
        if Self::is_script_root_scope(ctx) {
            return false;
        }
        let reference_id = ident.reference_id();
        let Some(symbol_id) = ctx.scoping().get_reference(reference_id).symbol_id() else {
            return false;
        };
        // Keep error for assigning to `const foo = 1; foo = 2`.
        if ctx.scoping().symbol_flags(symbol_id).is_const_variable() {
            return false;
        }
        // Cannot remove writes to implicitly observable bindings, for example
        // `export let foo; foo = 1;`.
        if ctx.state.symbols.is_implicitly_observable(symbol_id) {
            return false;
        }
        ctx.debug_assert_reference_counts_current(symbol_id);
        if ctx.state.symbols.value(symbol_id).is_none() {
            return false;
        }
        if ctx.state.symbols.references(symbol_id).has_reads() {
            return false;
        }
        // Eval in the binding's scope can read writes from a nested block or function,
        // even when that nested scope has no direct eval or resolved reads of its own.
        // This also covers eval in the current scope: the flag propagates to enclosing scopes.
        let scope_id = ctx.scoping().symbol_scope_id(symbol_id);
        if ctx.scoping().scope_flags(scope_id).contains_direct_eval() {
            return false;
        }
        // `(a = () => {}).name` is `"a"`: the assignment names the function, so
        // unwrapping it to `(() => {}).name` would print `""`.
        if ctx.is_expression_whose_name_needs_to_be_kept(&assign_expr.right) {
            // Pure RHS: the statement-position caller drops the whole thing.
            return !assign_expr.right.may_have_side_effects(ctx);
        }
        let span = assign_expr.span;
        let new_expr = assign_expr.right.take_in(ctx);
        // `(a = o.f)()` => `(0, o.f)()`
        let new_expr = Self::preserve_indirect_access_if_needed(span, new_expr, ctx);
        ctx.replace_expression(e, new_expr);
        false
    }

    /// Try to remove a member expression assignment (e.g. `A.from = () => {}`)
    /// whose root object is an unused local binding.
    ///
    /// Two paths:
    /// - Opt-in (`property_write_side_effects: false`): the whole assignment is
    ///   side-effect free, so `is_member_assign_to_unused_binding` alone decides.
    /// - Default: property writes count as side effects in general, but a plain
    ///   `=` write to a safe single-level member of a provably-unused fresh
    ///   local is unobservable (terser parity) — unless the symbol carries a
    ///   member-write hazard (compound/update/chained ops, potential
    ///   `__proto__` setters) — the persistent member-write effect in the
    ///   symbol metadata. See `docs/ASSUMPTIONS.md`.
    fn remove_unused_member_assignment(e: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) -> bool {
        if Self::is_script_root_scope(ctx) {
            return false;
        }
        let Expression::AssignmentExpression(assign_expr) = e else { unreachable!() };

        let Some(symbol_id) = Self::resolve_member_assign_object_symbol(assign_expr, ctx) else {
            return false;
        };

        if !assign_expr.may_have_side_effects(ctx) {
            // Opt-in path (`property_write_side_effects: false`) — with a pure
            // RHS the whole assignment is free; only the binding check remains.
            return Self::is_member_assign_to_unused_binding(symbol_id, ctx);
        }

        // Default path. Full-minify only: in tree-shake-only mode rolldown owns
        // `property_write_side_effects` as its opt-in knob.
        if ctx.is_tree_shake_only() {
            return false;
        }
        if ctx.current_scope_flags().contains_direct_eval() {
            return false;
        }
        // Compound / logical assignments READ the property (getters, coercion).
        if assign_expr.operator != AssignmentOperator::Assign {
            return false;
        }
        // Single-level member with a key that provably isn't `__proto__`.
        if !Self::member_write_shape_is_safe(&assign_expr.left) {
            return false;
        }
        if !Self::is_member_assign_to_unused_binding(symbol_id, ctx) {
            return false;
        }
        // Kind-aware key denylist: writing certain keys on a fresh
        // function/class/array throws a strict-mode `TypeError` or has an
        // observable value-domain effect (see `member_write_key_denied`), so the
        // write is not dead even though the binding is otherwise unused.
        let kind = ctx.state.symbols.value(symbol_id).map_or(FreshValueKind::None, |sv| sv.kind);
        if Self::member_write_key_denied(&assign_expr.left, kind) {
            return false;
        }
        // Program-wide, execution-order-independent hazards: another member op
        // on this symbol reads the property or may install setters.
        if ctx.state.symbols.member_write_effect(symbol_id).is_hazardous() {
            return false;
        }
        if !assign_expr.right.may_have_side_effects(ctx) {
            // Pure RHS: the statement-position caller drops the whole thing.
            return true;
        }
        // Impure RHS: hoist it in place (take FIRST so surviving RHS refs stay
        // live; `replace_expression`'s `DroppedSubtreeCollector` walk then marks only the LHS
        // refs dead). Safe in value positions too — a plain `=` assignment's
        // value IS the RHS value.
        let span = assign_expr.span;
        let new_expr = assign_expr.right.take_in(ctx);
        // `(b.x = o.f)()` => `(0, o.f)()`
        let new_expr = Self::preserve_indirect_access_if_needed(span, new_expr, ctx);
        ctx.replace_expression(e, new_expr);
        false
    }

    /// Whether a member assignment target is a single-level member write
    /// (`o.x`, `o["x"]`, `o[0]` — object is an identifier) whose key provably
    /// isn't `"__proto__"` (which would swap the prototype chain and could
    /// install setters). Non-literal computed keys (`o[k]`, `o[k()]`) are unsafe:
    /// they may evaluate to `"__proto__"`.
    ///
    /// Private-field writes (`o.#x = 1`) are NOT safe: they are a brand check
    /// that throws a `TypeError` unless `o` is an instance of the class that
    /// declares `#x`, which a fresh object / function / class / array literal
    /// never is — so the write always throws and must be kept.
    fn member_write_shape_is_safe(target: &AssignmentTarget<'a>) -> bool {
        match target {
            AssignmentTarget::StaticMemberExpression(e) => {
                matches!(e.object, Expression::Identifier(_)) && e.property.name != "__proto__"
            }
            AssignmentTarget::ComputedMemberExpression(e) => {
                matches!(e.object, Expression::Identifier(_))
                    && Self::member_key_is_safe(&e.expression)
            }
            _ => false,
        }
    }

    /// The property key name a safe-shaped member write targets, when it is a
    /// static identifier (`o.length`) or a computed string literal (`o["length"]`).
    /// `None` for a numeric computed key (`o[0]`), whose `ToString` can never
    /// equal one of the denied names. Used by the kind-aware key denylist.
    fn member_write_key_name<'k>(target: &'k AssignmentTarget<'a>) -> Option<&'k str> {
        match target {
            AssignmentTarget::StaticMemberExpression(e) => Some(e.property.name.as_str()),
            AssignmentTarget::ComputedMemberExpression(e) => match &e.expression {
                Expression::StringLiteral(s) => s.value.as_str(),
                _ => None,
            },
            _ => None,
        }
    }

    /// Whether writing `key` on a fresh value of `kind` throws a strict-mode
    /// `TypeError` or has an observable value-domain effect, so the write is NOT
    /// dead even on an otherwise-unused binding:
    /// - `Function` / `Class`: `caller` / `arguments` (the `%ThrowTypeError%`
    ///   poison) and the non-writable own `name` / `length` all throw on write;
    /// - `Class` additionally: `prototype` is non-writable (a plain function's
    ///   `prototype` IS writable, so it stays droppable);
    /// - `Array`: `length` can throw a `RangeError` (`a.length = -1`) or run a
    ///   `valueOf` coercion (`a.length = { valueOf() {...} }`).
    ///
    /// `Object` literals have ordinary writable properties, so nothing is denied.
    fn member_write_key_denied(target: &AssignmentTarget<'a>, kind: FreshValueKind) -> bool {
        let Some(key) = Self::member_write_key_name(target) else { return false };
        match kind {
            FreshValueKind::Function => {
                matches!(key, "caller" | "arguments" | "name" | "length")
            }
            FreshValueKind::Class => {
                matches!(key, "caller" | "arguments" | "name" | "length" | "prototype")
            }
            FreshValueKind::Array => key == "length",
            FreshValueKind::Object | FreshValueKind::None => false,
        }
    }

    /// Whether a computed member key provably isn't `"__proto__"`:
    /// a string literal other than `"__proto__"`, or a number (whose string
    /// coercion can never be `"__proto__"`).
    pub(crate) fn member_key_is_safe(key: &Expression<'a>) -> bool {
        match key {
            Expression::StringLiteral(s) => s.value != "__proto__",
            Expression::NumericLiteral(_) => true,
            _ => false,
        }
    }

    /// Resolve the symbol ID of a member assignment's base object identifier.
    /// Returns `None` for chained access (`a.b.c`), non-identifier bases, or
    /// non-member assignment targets.
    fn resolve_member_assign_object_symbol(
        assign_expr: &AssignmentExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<SymbolId> {
        // Only handle single-level member expressions (A.foo, not a.b.c).
        let object = match &assign_expr.left {
            AssignmentTarget::StaticMemberExpression(e) => &e.object,
            AssignmentTarget::ComputedMemberExpression(e) => &e.object,
            AssignmentTarget::PrivateFieldExpression(e) => &e.object,
            _ => return None,
        };
        let Expression::Identifier(ident) = object else { return None };
        ctx.scoping().get_reference(ident.reference_id()).symbol_id()
    }

    /// Check if a member expression assignment (e.g. `A.from = () => {}`) targets
    /// a local binding whose only references are property-write targets.
    /// `symbol_id` is the resolved base-object symbol
    /// (`resolve_member_assign_object_symbol`).
    ///
    /// Four conditions must hold:
    /// 1. The target is a single-level member expression (`A.foo`, not `a.b.c`)
    /// 2. ALL references to the symbol are member write targets
    /// 3. The symbol creates a fresh value and is not otherwise observable
    /// 4. No `__proto__` write may have installed a setter that another
    ///    reference could trigger
    fn is_member_assign_to_unused_binding(symbol_id: SymbolId, ctx: &TraverseCtx<'a>) -> bool {
        // A potential `__proto__` write anywhere in the program is recorded by
        // Normalize, so traversal order does not matter. It may have installed
        // a setter that a sibling property write triggers. Bail while
        // any OTHER reference exists; when the candidate is the symbol's only
        // remaining reference, it either is the proto write itself or the proto
        // write is already gone, so no setter can ever fire.
        if ctx.state.symbols.member_write_effect(symbol_id).may_mutate_prototype()
            && ctx.scoping().get_resolved_reference_ids(symbol_id).len() > 1
        {
            return false;
        }

        // Check: symbol creates a fresh value and is not implicitly observable.
        if ctx.state.symbols.is_implicitly_observable(symbol_id) {
            return false;
        }
        ctx.debug_assert_reference_counts_current(symbol_id);
        let Some(sv) = ctx.state.symbols.value(symbol_id) else {
            return false;
        };
        if sv.kind == FreshValueKind::None {
            return false;
        }
        // Check: all references are member write targets (O(1) via pre-computed count).
        ctx.state.symbols.references(symbol_id).has_only_member_write_target_reads()
    }

    fn remove_unused_class_expr(e: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) -> bool {
        let Expression::ClassExpression(c) = e else { return false };
        if let Some(exprs) = Self::remove_unused_class(c, ctx) {
            let span = c.span;
            return Self::replace_with_expressions(e, span, exprs, ctx);
        }
        false
    }

    pub fn remove_unused_class(
        c: &mut Class<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<ArenaVec<'a, Expression<'a>>> {
        match Self::classify_class_removability(c, &*ctx) {
            ClassRemovability::Keep => return None,
            // Nothing to extract by construction: `RemovesClean` means pure
            // heritage, no present static values, pure computed keys — so
            // the extraction walk (which would re-run the classifier's
            // purity checks to extract nothing) is skipped.
            ClassRemovability::RemovesClean => {}
            ClassRemovability::Extracts => {
                // Extract the evaluation-time expressions. The heritage and
                // computed-key purity checks below repeat the classifier's:
                // the classifier is shared with callers that never extract,
                // so it reports no extraction plan. Cold path — it only runs
                // when an `Extracts` class is actually removed.
                let mut exprs = ArenaVec::new_in(ctx);

                if c.heritage_expression()
                    .is_some_and(|expression| expression.may_have_side_effects(ctx))
                {
                    exprs.push(c.heritage.take().unwrap().expression);
                }

                for e in &mut c.body.body {
                    // Save computed key.
                    if e.computed()
                        && let Some(key) = match e {
                            ClassElement::TSIndexSignature(_) | ClassElement::StaticBlock(_) => {
                                None
                            }
                            ClassElement::MethodDefinition(def) => Some(&mut def.key),
                            ClassElement::PropertyDefinition(def) => Some(&mut def.key),
                            ClassElement::AccessorProperty(def) => Some(&mut def.key),
                        }
                        && let Some(expr) = key.as_expression_mut()
                        && expr.may_have_side_effects(ctx)
                    {
                        exprs.push(expr.take_in(ctx));
                    }
                    // Save static initializer.
                    if e.r#static()
                        && let Some(init) = match e {
                            ClassElement::TSIndexSignature(_)
                            | ClassElement::StaticBlock(_)
                            | ClassElement::MethodDefinition(_) => None,
                            ClassElement::PropertyDefinition(def) => def.value.take(),
                            ClassElement::AccessorProperty(def) => def.value.take(),
                        }
                    {
                        // Already checked side effects above.
                        exprs.push(init);
                    }
                }

                ctx.notice_change();
                return Some(exprs);
            }
        }

        ctx.notice_change();
        Some(ArenaVec::new_in(ctx))
    }

    /// How `remove_unused_class` treats an unused class. The classifier is
    /// the single source of truth for its bail-outs; the extraction loop in
    /// `remove_unused_class` keys off it.
    ///
    /// The current scope must be the one around the class, where the extracted
    /// expressions would go.
    pub(crate) fn classify_class_removability(
        c: &Class<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> ClassRemovability {
        // Don't remove classes with decorators - they may have side effects.
        if !c.decorators.is_empty() {
            return ClassRemovability::Keep;
        }
        if let Some(super_class) = c.heritage_expression() {
            // Unwrap parens and sequence tails — `(0, x)` — so the
            // classification does not change when a later fold surfaces
            // the inner expression.
            let mut e = super_class;
            if let Expression::SequenceExpression(seq) = e {
                e = Self::last_expression_in_sequence(seq).unwrap_or(e);
            }
            // Keep the existing statically-provable TypeError for literal
            // arrow heritage: `class C extends (() => {}) {}`.
            if matches!(e, Expression::ArrowFunctionExpression(_)) {
                return ClassRemovability::Keep;
            }
        }
        let mut extracts = false;
        for e in &c.body.body {
            // Cheap structural bail-outs first; purity walks after.
            if e.has_decorator() {
                return ClassRemovability::Keep;
            }
            match e {
                ClassElement::TSIndexSignature(_) => return ClassRemovability::Keep,
                ClassElement::StaticBlock(block) if !block.body.is_empty() => {
                    return ClassRemovability::Keep;
                }
                _ => {}
            }
            // `static ["prototype"]` throws a `TypeError` when the class is evaluated:
            // the constructor's own `prototype` is non-writable and non-configurable.
            if e.r#static()
                && e.computed()
                && e.property_key().is_some_and(|key| key.is_specific_static_name("prototype"))
            {
                return ClassRemovability::Keep;
            }
            if e.r#static() {
                let value = match e {
                    ClassElement::PropertyDefinition(prop) => prop.value.as_ref(),
                    ClassElement::AccessorProperty(prop) => prop.value.as_ref(),
                    _ => None,
                };
                if let Some(value) = value {
                    if value.may_have_side_effects(ctx) {
                        return ClassRemovability::Keep;
                    }
                    // Every PRESENT static value is extracted, pure or not.
                    extracts = true;
                }
            }
            if e.computed()
                && let Some(key) = e.property_key()
                && let Some(expr) = key.as_expression()
                && expr.may_have_side_effects(ctx)
            {
                let mut visitor = PrivateNameDependency { body: &c.body, found: false };
                visitor.visit_expression(expr);
                if visitor.found || StrictModeDependency::is_lost_by_extracting(expr, ctx) {
                    return ClassRemovability::Keep;
                }
                extracts = true;
            }
        }
        if let Some(heritage) = c.heritage_expression()
            && heritage.may_have_side_effects(ctx)
        {
            if StrictModeDependency::is_lost_by_extracting(heritage, ctx) {
                return ClassRemovability::Keep;
            }
            extracts = true;
        }
        if extracts { ClassRemovability::Extracts } else { ClassRemovability::RemovesClean }
    }
}

struct PrivateNameDependency<'body, 'a> {
    body: &'body ClassBody<'a>,
    found: bool,
}

impl<'a> VisitJs<'a> for PrivateNameDependency<'_, 'a> {
    fn visit_private_identifier(&mut self, id: &PrivateIdentifier<'a>) {
        self.found |= PeepholeOptimizations::declared_private_member_names(self.body)
            .any(|name| name == id.name);
    }
}

/// Finds code that can behave differently in sloppy mode than in strict mode.
///
/// All parts of a class are strict mode code (<https://tc39.es/ecma262/#sec-strict-mode-code>), so
/// an expression extracted into sloppy mode code changes mode. The differences are listed in
/// <https://tc39.es/ecma262/#sec-strict-mode-of-ecmascript>, and
/// <https://tc39.es/ecma262/#sec-block-level-function-declarations-web-legacy-compatibility-semantics>
/// describes the hoisting of functions in blocks.
struct StrictModeDependency<'ctx, 'a> {
    ctx: &'ctx TraverseCtx<'a>,
    /// Whether the current node is in a non-arrow function that changes mode. Outside of one,
    /// `this`, `super` and `arguments` belong to the surrounding code, which does not change.
    in_function: bool,
    found: bool,
}

impl<'ctx, 'a> StrictModeDependency<'ctx, 'a> {
    /// Whether moving `expr` out of a class into the current scope can change its behavior.
    fn is_lost_by_extracting(expr: &Expression<'a>, ctx: &'ctx TraverseCtx<'a>) -> bool {
        if ctx.current_scope_flags().is_strict_mode() {
            return false;
        }
        let mut visitor = Self { ctx, in_function: false, found: false };
        visitor.visit_expression(expr);
        visitor.found
    }

    /// Functions in blocks are also bound in the enclosing function in sloppy mode.
    fn check_block_functions(&mut self, stmts: &[Statement<'a>]) {
        self.found |= stmts.iter().any(
            |stmt| matches!(stmt, Statement::FunctionDeclaration(f) if !f.r#async && !f.generator),
        );
    }
}

impl<'a> VisitJs<'a> for StrictModeDependency<'_, 'a> {
    fn visit_expression(&mut self, it: &Expression<'a>) {
        if !self.found {
            walk_js::walk_expression(self, it);
        }
    }

    fn visit_statement(&mut self, it: &Statement<'a>) {
        if !self.found {
            walk_js::walk_statement(self, it);
        }
    }

    fn visit_function(&mut self, it: &Function<'a>, flags: ScopeFlags) {
        if it.has_use_strict_directive() {
            return;
        }
        let in_function = mem::replace(&mut self.in_function, true);
        walk_js::walk_function(self, it, flags);
        self.in_function = in_function;
    }

    fn visit_arrow_function_expression(&mut self, it: &ArrowFunctionExpression<'a>) {
        if !it.has_use_strict_directive() {
            walk_js::walk_arrow_function_expression(self, it);
        }
    }

    /// A nested class stays strict. Only its heritage and computed keys can be extracted later,
    /// when the scope flags around it still say that the code is strict.
    fn visit_class(&mut self, it: &Class<'a>) {
        if let Some(heritage) = it.heritage_expression() {
            self.visit_expression(heritage);
        }
        for element in &it.body.body {
            if element.computed()
                && let Some(key) = element.property_key().and_then(PropertyKey::as_expression)
            {
                self.visit_expression(key);
            }
        }
    }

    // `this` is not converted to an object, and is `undefined` in a plain call.
    fn visit_this_expression(&mut self, _it: &ThisExpression) {
        self.found |= self.in_function;
    }

    // `super.x` passes `this` to a getter, and `super.x()` to the method.
    fn visit_super(&mut self, _it: &Super) {
        self.found |= self.in_function;
    }

    fn visit_identifier_reference(&mut self, it: &IdentifierReference<'a>) {
        // `arguments` is not linked to the parameters, and `arguments.callee` throws.
        if self.in_function && it.name == "arguments" {
            self.found = true;
            return;
        }
        let scoping = self.ctx.scoping();
        let reference = scoping.get_reference(it.reference_id());
        if !reference.is_write() {
            return;
        }
        self.found |= match reference.symbol_id() {
            // Writing to an undeclared variable or a read-only global throws.
            None => true,
            Some(symbol_id) => {
                // Writing to the own name of a function expression throws.
                scoping.symbol_flags(symbol_id).contains(SymbolFlags::FunctionExpression)
                    // A `var` in a script can be a read-only property of the global object.
                    || (self.ctx.source_type().is_script()
                        && scoping.symbol_scope_id(symbol_id) == scoping.root_scope_id())
            }
        };
    }

    // Writing to a read-only property throws. This covers assignments, updates, destructuring and
    // loop heads. A write to a private member throws in the same cases in both modes.
    fn visit_simple_assignment_target(&mut self, it: &SimpleAssignmentTarget<'a>) {
        if matches!(
            it,
            SimpleAssignmentTarget::AssignmentTargetIdentifier(_)
                | SimpleAssignmentTarget::PrivateFieldExpression(_)
        ) {
            walk_js::walk_simple_assignment_target(self, it);
        } else {
            self.found = true;
        }
    }

    // Deleting a non-configurable property throws.
    fn visit_unary_expression(&mut self, it: &UnaryExpression<'a>) {
        if it.operator.is_delete() {
            self.found = true;
        } else {
            walk_js::walk_unary_expression(self, it);
        }
    }

    // A direct `eval` inherits strict mode.
    fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
        if as_direct_eval_call(it).is_some() {
            self.found = true;
        } else {
            walk_js::walk_call_expression(self, it);
        }
    }

    // `f.caller` and `f.arguments` throw for a strict function.
    fn visit_member_expression(&mut self, it: &MemberExpression<'a>) {
        if it.static_property_name().is_some_and(|name| name == "caller" || name == "arguments") {
            self.found = true;
        } else {
            walk_js::walk_member_expression(self, it);
        }
    }

    fn visit_block_statement(&mut self, it: &BlockStatement<'a>) {
        self.check_block_functions(&it.body);
        walk_js::walk_block_statement(self, it);
    }

    fn visit_switch_case(&mut self, it: &SwitchCase<'a>) {
        self.check_block_functions(&it.consequent);
        walk_js::walk_switch_case(self, it);
    }
}

/// See [`PeepholeOptimizations::classify_class_removability`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ClassRemovability {
    /// Removal must bail (`remove_unused_class` returns `None`).
    Keep,
    /// Removable, but evaluation-time expressions (side-effectful heritage
    /// or computed keys, any present static value) are extracted into the
    /// surrounding code.
    Extracts,
    /// Removable with nothing extracted.
    RemovesClean,
}
