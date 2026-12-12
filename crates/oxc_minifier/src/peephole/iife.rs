use oxc_allocator::TakeIn;
use oxc_ast::ast::*;
use oxc_ast_visit::{VisitJs, walk_js};
use oxc_ecmascript::{
    IsSimpleParameterList, constant_evaluation::ConstantEvaluation,
    side_effects::MayHaveSideEffectsContext,
};
use oxc_span::Span;
use oxc_syntax::scope::ScopeFlags;

use crate::{
    TraverseCtx,
    generated::ancestor::Ancestor,
    symbol_value::{FreshValueKind, ValueOrigin},
};

use super::PeepholeOptimizations;

impl<'a> PeepholeOptimizations {
    /// Seed parameter constants before traversing an immediately invoked function.
    /// The arguments stay at the call site, preserving their evaluation order.
    pub(super) fn init_iife_parameter_values(call: &CallExpression<'a>, ctx: &mut TraverseCtx<'a>) {
        let params = match &call.callee {
            Expression::ArrowFunctionExpression(arrow) => &arrow.params,
            Expression::FunctionExpression(function) => {
                // Sloppy functions expose mapped arguments and caller introspection.
                // A referenced function name can escape or recurse with other arguments.
                if !ctx.scoping().scope_flags(function.scope_id()).is_strict_mode()
                    || function
                        .id
                        .as_ref()
                        .is_some_and(|id| !ctx.scoping().symbol_is_unused(id.symbol_id()))
                {
                    return;
                }
                &function.params
            }
            _ => return,
        };
        if params.is_empty()
            || !params.is_simple_parameter_list()
            || call.arguments.iter().any(Argument::is_spread)
        {
            return;
        }
        for (param, argument) in params.items.iter().zip(&call.arguments) {
            let BindingPattern::BindingIdentifier(id) = &param.pattern else { unreachable!() };
            let symbol_id = id.symbol_id();
            // A body declaration can replace a parameter before its first read.
            if !ctx.scoping().symbol_redeclarations(symbol_id).is_empty() {
                continue;
            }
            if let Some(value) = argument.to_expression().evaluate_value(ctx) {
                // `init_value` and its consumers reject direct eval and writes,
                // including writes from nested closures.
                ctx.init_value(
                    symbol_id,
                    Some(value),
                    FreshValueKind::None,
                    false,
                    false,
                    ValueOrigin::IifeArgument,
                );
            }
        }
    }

    /// Whether the expression's result will be discarded — bare expression
    /// statement, or the init of a `var`/`let`/`const` whose binding is unused
    /// by count. Used by the IIFE inliner to short-circuit
    /// pure-annotated IIFEs to `void 0` so they drop regardless of body shape,
    /// and to allow `(async () => {})()` / `(function* () {})()` (whose return
    /// value isn't a meaningful result) to collapse in those positions too.
    /// Fixes <https://github.com/oxc-project/oxc/issues/17480>.
    fn is_expression_result_unused(ctx: &TraverseCtx<'a>) -> bool {
        match ctx.parent() {
            Ancestor::ExpressionStatementExpression(_) => true,
            Ancestor::VariableDeclaratorInit(decl) => {
                if !Self::can_remove_unused_declarators(ctx) {
                    return false;
                }
                // `using` runs `[Symbol.dispose]` at scope exit.
                let Ancestor::VariableDeclarationDeclarations(declaration) = ctx.ancestor(1) else {
                    unreachable!();
                };
                if declaration.kind().is_using() {
                    return false;
                }
                let BindingPattern::BindingIdentifier(ident) = decl.id() else {
                    return false;
                };
                Self::symbol_is_unused_by_count(ident.symbol_id(), ctx)
            }
            _ => false,
        }
    }

    pub(super) fn substitute_iife_call(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::CallExpression(call) = expr else { return };
        let (params, empty_body, async_or_generator, scope_id) = match &call.callee {
            Expression::FunctionExpression(function) => (
                &function.params,
                function.body.as_ref().is_some_and(|body| body.is_empty()),
                function.r#async || function.generator,
                function.scope_id(),
            ),
            Expression::ArrowFunctionExpression(arrow) => {
                (&arrow.params, arrow.body.is_empty(), arrow.r#async, arrow.scope_id())
            }
            _ => return,
        };

        let span = call.span;
        if empty_body {
            if params.rest.as_ref().is_some_and(|rest| !rest.rest.argument.is_binding_identifier())
            {
                return;
            }
            let replacement = if call.arguments.is_empty() {
                if !params.is_empty()
                    || (async_or_generator && !Self::is_expression_result_unused(ctx))
                {
                    return;
                }
                Expression::new_void_0(span, ctx)
            } else {
                if async_or_generator
                    || params.items.iter().any(|param| {
                        !param.pattern.is_binding_identifier() || param.initializer.is_some()
                    })
                {
                    return;
                }
                Self::prepend_iife_argument_effects(call, Expression::new_void_0(span, ctx), ctx)
            };
            ctx.replace_expression(expr, replacement);
            return;
        }

        if async_or_generator || call.arguments.iter().any(Argument::is_spread) {
            return;
        }
        if params.has_parameter() && !Self::can_drop_iife_parameters(params, ctx) {
            return;
        }
        if (params.has_parameter() || !call.arguments.is_empty())
            && (ctx.is_tree_shake_only()
                || ctx.scoping().scope_flags(scope_id).contains_direct_eval())
        {
            return;
        }
        let is_pure = call.pure && ctx.annotations();
        let Some((body_expr, expr_stmt_span)) = Self::iife_expression(&mut call.callee, ctx) else {
            return;
        };

        let replacement = if is_pure && Self::is_expression_result_unused(ctx) {
            Expression::new_void_0(span, ctx)
        } else if let Some(taken) = Self::try_take_iife_body(body_expr, is_pure, ctx) {
            ctx.dissolve_iife_scope(scope_id);
            if let Some(expr_stmt_span) = expr_stmt_span {
                Self::join_sequence(expr_stmt_span, taken, Expression::new_void_0(span, ctx), ctx)
            } else {
                taken
            }
        } else {
            return;
        };
        let replacement = Self::prepend_iife_argument_effects(call, replacement, ctx);
        ctx.replace_expression(expr, replacement);
    }

    fn can_drop_iife_parameters(params: &FormalParameters<'a>, ctx: &TraverseCtx<'a>) -> bool {
        params.rest.is_none()
            && params.items.iter().all(|param| {
                let BindingPattern::BindingIdentifier(id) = &param.pattern else { return false };
                param.initializer.is_none() && ctx.symbol_has_no_live_references(id.symbol_id())
            })
    }

    fn iife_expression<'b>(
        callee: &'b mut Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<(&'b mut Expression<'a>, Option<Span>)> {
        match callee {
            Expression::ArrowFunctionExpression(arrow) => match &mut arrow.body {
                ArrowFunctionBody::FunctionBody(body) => Self::iife_block_expression(body),
                body => Some((body.to_expression_mut(), None)),
            },
            Expression::FunctionExpression(function) => {
                if ctx.is_tree_shake_only()
                    || ctx.scoping().scope_flags(function.scope_id()).contains_direct_eval()
                    || function
                        .id
                        .as_ref()
                        .is_some_and(|id| !ctx.symbol_has_no_live_references(id.symbol_id()))
                {
                    return None;
                }
                let (expr, span) = Self::iife_block_expression(function.body.as_mut()?)?;
                let mut check = IifeScopeCheck::default();
                check.visit_expression(expr);
                (!check.unsafe_to_move).then_some((expr, span))
            }
            _ => None,
        }
    }

    fn iife_block_expression<'b>(
        body: &'b mut FunctionBody<'a>,
    ) -> Option<(&'b mut Expression<'a>, Option<Span>)> {
        if !body.directives.is_empty() {
            return None;
        }
        match body.statements.as_mut_slice() {
            [Statement::ExpressionStatement(stmt)] => {
                let span = stmt.span;
                Some((&mut stmt.expression, Some(span)))
            }
            [Statement::ReturnStatement(stmt)] => Some((stmt.argument.as_mut()?, None)),
            _ => None,
        }
    }

    fn prepend_iife_argument_effects(
        call: &mut CallExpression<'a>,
        result: Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let span = call.span;
        if !call.arguments.is_empty() {
            let mut effects =
                Self::fold_arguments_into_needed_expressions(&mut call.arguments, ctx);
            if !effects.is_empty() {
                effects.push(result);
                return Expression::new_sequence_expression(span, effects, ctx);
            }
        }
        Self::preserve_indirect_access_if_needed(span, result, ctx)
    }

    /// Take the IIFE body out for inlining and propagate `pure` onto a
    /// call/new body. Bails in tree-shake-only mode — see the
    /// `preserve_iife_in_dce_mode` test.
    /// Returns `None` to signal the caller should leave the IIFE intact.
    fn try_take_iife_body(
        body: &mut Expression<'a>,
        is_pure: bool,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        if ctx.is_tree_shake_only() {
            return None;
        }
        let mut taken = body.take_in(ctx);
        if is_pure {
            match &mut taken {
                Expression::CallExpression(c) => c.pure = true,
                Expression::NewExpression(n) => n.pure = true,
                _ => {}
            }
        }
        Some(taken)
    }
}

#[derive(Default)]
struct IifeScopeCheck {
    unsafe_to_move: bool,
}

impl<'a> VisitJs<'a> for IifeScopeCheck {
    fn visit_expression(&mut self, expr: &Expression<'a>) {
        if !self.unsafe_to_move {
            walk_js::walk_expression(self, expr);
        }
    }

    fn visit_this_expression(&mut self, _: &ThisExpression) {
        self.unsafe_to_move = true;
    }

    fn visit_new_target(&mut self, _: &NewTarget) {
        self.unsafe_to_move = true;
    }

    fn visit_identifier_reference(&mut self, ident: &IdentifierReference<'a>) {
        self.unsafe_to_move |= matches!(ident.name.as_str(), "arguments" | "await" | "yield");
    }

    fn visit_binding_identifier(&mut self, ident: &BindingIdentifier<'a>) {
        self.unsafe_to_move |= matches!(ident.name.as_str(), "await" | "yield");
    }

    fn visit_function(&mut self, _: &Function<'a>, _: ScopeFlags) {}

    fn visit_property_definition(&mut self, property: &PropertyDefinition<'a>) {
        self.visit_decorators(&property.decorators);
        self.visit_property_key(&property.key);
    }

    fn visit_accessor_property(&mut self, property: &AccessorProperty<'a>) {
        self.visit_decorators(&property.decorators);
        self.visit_property_key(&property.key);
    }

    fn visit_static_block(&mut self, _: &StaticBlock<'a>) {}
}
