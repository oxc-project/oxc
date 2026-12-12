use oxc_allocator::{ArenaVec, TakeIn};
use oxc_ast::ast::*;
use oxc_ast_visit::{VisitJs, VisitJsMut, walk_js, walk_js_mut};
use oxc_ecmascript::{
    IsSimpleParameterList, constant_evaluation::ConstantEvaluation,
    side_effects::MayHaveSideEffectsContext,
};
use oxc_span::Span;
use oxc_str::Ident;
use oxc_syntax::{reference::ReferenceId, scope::ScopeFlags, symbol::SymbolId};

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

    pub(super) fn unwrap_iife_with_local(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::CallExpression(call) = expr else { return };
        let call = &mut **call;
        let Expression::FunctionExpression(function) = &mut call.callee else { return };
        let function = &mut **function;
        let [argument] = call.arguments.as_mut_slice() else { return };
        if ctx.is_tree_shake_only()
            || function.r#async
            || function.generator
            || call.optional
            || (call.pure && ctx.annotations())
            || argument.is_spread()
            || argument.to_expression().is_anonymous_function_definition()
            || !function.params.is_simple_parameter_list()
            || !ctx.options().treeshake.manual_pure_functions.is_empty()
        {
            return;
        }
        let [param] = function.params.items.as_slice() else { return };
        let BindingPattern::BindingIdentifier(id) = &param.pattern else { return };
        let symbol_id = id.symbol_id();
        let scope_id = function.scope_id();
        let dest = ctx.state.body_frames.last().scope_id;
        let scoping = ctx.scoping();
        let flags = scoping.scope_flags(dest);
        let mut has_member_write = false;
        if dest != ctx.current_scope_id()
            || !flags.is_function()
            || flags.contains_direct_eval()
            || !scoping.scope_flags(scope_id).is_strict_mode()
            || !scoping.symbol_redeclarations(symbol_id).is_empty()
            || scoping.get_resolved_reference_ids(symbol_id).len() < 2
            || scoping.get_resolved_references(symbol_id).any(|reference| {
                has_member_write |= reference.flags().is_member_write_target();
                !reference.is_read()
                    || reference.is_write()
                    || Self::read_crosses_function_boundary(reference.scope_id(), scope_id, ctx)
            })
            || !Self::can_unwrap_iife_function(function, ctx)
            || argument.to_expression().evaluate_value(ctx).is_some()
        {
            return;
        }
        let Some(block) = function.body.as_mut() else { return };
        let Some((body, None)) = Self::iife_block_expression(block) else { return };
        let mut check = IifeScopeCheck { reject_classes: true, ..IifeScopeCheck::default() };
        check.visit_expression(body);
        if check.unsafe_to_move {
            return;
        }
        let span = call.span;
        let replacement = if !has_member_write
            && let Some((name, binding)) = Self::stable_iife_argument(argument, ctx)
        {
            IifeParameterRenamer { symbol_id, name, binding: Some(binding), ctx }
                .visit_expression(body);
            Self::preserve_indirect_access_if_needed(span, body.take_in(ctx), ctx)
        } else {
            let (name, target) = ctx.promote_iife_parameter(id);
            IifeParameterRenamer { symbol_id, name, binding: None, ctx }.visit_expression(body);
            let value = argument.to_expression_mut().take_in(ctx);
            let assignment =
                ctx.new_assignment_expression(span, AssignmentOperator::Assign, target, value);
            Self::join_sequence(span, assignment, body.take_in(ctx), ctx)
        };
        ctx.dissolve_iife_scope(scope_id);
        ctx.replace_expression(expr, replacement);
    }

    fn stable_iife_argument(
        argument: &Argument<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<(Ident<'a>, SymbolId)> {
        let Argument::Identifier(ident) = argument else { return None };
        let scoping = ctx.scoping();
        let symbol_id = scoping.get_reference(ident.reference_id()).symbol_id()?;
        let flags = scoping.symbol_flags(symbol_id);
        if scoping.symbol_scope_id(symbol_id) != ctx.current_scope_id()
            || !flags.is_variable()
            || (flags.is_block_scoped() && ctx.state.symbols.value(symbol_id).is_none())
            || !scoping.symbol_redeclarations(symbol_id).is_empty()
            || ctx.state.symbols.is_implicitly_observable(symbol_id)
            || ctx.state.symbols.references(symbol_id).has_writes()
        {
            return None;
        }
        Some((ident.name, symbol_id))
    }

    pub(super) fn substitute_iife_call(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::CallExpression(call) = expr else { return };
        let call = &mut **call;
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

        if async_or_generator
            || !params.is_simple_parameter_list()
            || call.arguments.iter().any(Argument::is_spread)
        {
            return;
        }
        let flags = ctx.scoping().scope_flags(scope_id);
        if (params.has_parameter() || !call.arguments.is_empty())
            && (ctx.is_tree_shake_only() || flags.contains_direct_eval())
        {
            return;
        }
        let is_pure = call.pure && ctx.annotations();
        let Some((params, body_expr, expr_stmt_span)) =
            Self::iife_expression(&mut call.callee, ctx)
        else {
            return;
        };

        if !params.is_empty()
            && expr_stmt_span.is_none()
            && let Some(result) =
                Self::take_returned_iife_argument(params, &mut call.arguments, body_expr, ctx)
        {
            let replacement = Self::prepend_iife_argument_effects(call, result, ctx);
            ctx.replace_expression(expr, replacement);
            return;
        }

        if !params.is_empty()
            && !Self::inline_iife_arguments(
                params,
                &mut call.arguments,
                body_expr,
                flags,
                is_pure,
                ctx,
            )
        {
            return;
        }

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

    fn take_returned_iife_argument(
        params: &FormalParameters<'a>,
        arguments: &mut ArenaVec<'a, Argument<'a>>,
        body: &Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let Expression::Identifier(ident) = body else { return None };
        let scoping = ctx.scoping();
        let symbol_id = scoping.get_reference(ident.reference_id()).symbol_id()?;
        let index = params.items.iter().position(|param| {
            matches!(&param.pattern, BindingPattern::BindingIdentifier(id) if id.symbol_id() == symbol_id)
        })?;
        if !scoping.symbol_redeclarations(symbol_id).is_empty() {
            return None;
        }
        if index >= arguments.len() {
            return Some(Expression::new_void_0(ident.span, ctx));
        }
        if index + 1 != arguments.len()
            || (arguments[index].to_expression().is_identifier_reference()
                && ctx.ancestor_scopes().any(|scope| scoping.scope_flags(scope).is_with()))
        {
            return None;
        }
        arguments.pop().map(Argument::into_expression)
    }

    fn is_reorderable_iife_argument(argument: &Argument<'a>) -> bool {
        let expr = argument.to_expression();
        Self::is_pure_primitive_literal(expr) || expr.is_no_substitution_template()
    }

    fn inline_iife_arguments(
        params: &FormalParameters<'a>,
        arguments: &mut [Argument<'a>],
        body: &mut Expression<'a>,
        flags: ScopeFlags,
        is_pure: bool,
        ctx: &mut TraverseCtx<'a>,
    ) -> bool {
        let mut reads = ArenaVec::new_in(ctx);
        let mut first_read = None;
        let scoping = ctx.scoping();
        for (index, param) in params.items.iter().enumerate() {
            let BindingPattern::BindingIdentifier(id) = &param.pattern else { unreachable!() };
            let symbol_id = id.symbol_id();
            if ctx.symbol_has_no_live_references(symbol_id) {
                continue;
            }
            let Some(argument) = arguments.get(index) else { return false };
            if (!flags.is_arrow() && !flags.is_strict_mode()) || first_read.is_some() {
                return false;
            }
            let &[reference_id] = scoping.get_resolved_reference_ids(symbol_id) else {
                return false;
            };
            let reference = scoping.get_reference(reference_id);
            if !reference.is_read()
                || reference.is_write()
                || !scoping.symbol_redeclarations(symbol_id).is_empty()
                || Self::read_crosses_function_boundary(
                    reference.scope_id(),
                    scoping.symbol_scope_id(symbol_id),
                    ctx,
                )
            {
                return false;
            }
            if Self::is_reorderable_iife_argument(argument) {
                reads.push((reference_id, index));
            } else if !is_pure
                && reads.is_empty()
                && arguments[index + 1..].iter().all(Self::is_reorderable_iife_argument)
            {
                first_read = Some((reference_id, index));
            } else {
                return false;
            }
        }
        if let Some((reference_id, index)) = first_read {
            let Some(slot) = Self::first_iife_read_mut(body, reference_id, ctx) else {
                return false;
            };
            let argument = arguments[index].to_expression_mut().take_in(ctx);
            ctx.replace_expression(slot, argument);
            return true;
        }
        if reads.is_empty() {
            return true;
        }
        reads.sort_unstable_by_key(|&(reference_id, _)| reference_id);
        let mut inliner =
            IifeArgumentInliner { reads: &reads, arguments, remaining: reads.len(), ctx };
        inliner.visit_expression(body);
        inliner.remaining == 0
    }

    fn first_iife_read_mut<'b>(
        mut expr: &'b mut Expression<'a>,
        reference_id: ReferenceId,
        ctx: &TraverseCtx<'a>,
    ) -> Option<&'b mut Expression<'a>> {
        loop {
            expr = match expr {
                Expression::BinaryExpression(binary) => &mut binary.left,
                Expression::LogicalExpression(logical) => &mut logical.left,
                Expression::ConditionalExpression(conditional) => &mut conditional.test,
                Expression::SequenceExpression(sequence) => sequence.expressions.first_mut()?,
                Expression::UnaryExpression(unary)
                    if !unary.operator.is_delete() && !unary.operator.is_typeof() =>
                {
                    &mut unary.argument
                }
                Expression::StaticMemberExpression(member) => &mut member.object,
                Expression::ComputedMemberExpression(member) => &mut member.object,
                Expression::PrivateFieldExpression(member) => &mut member.object,
                Expression::CallExpression(call)
                    if !(call.callee.is_identifier_reference()
                        || (call.pure && ctx.annotations()))
                        && ctx.options().treeshake.manual_pure_functions.is_empty() =>
                {
                    &mut call.callee
                }
                _ => return None,
            };
            if let Expression::Identifier(ident) = expr {
                return (ident.reference_id() == reference_id).then_some(expr);
            }
        }
    }

    pub(super) fn take_iife_block(
        call: &mut CallExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Statement<'a>> {
        if call.optional || (call.pure && ctx.annotations()) {
            return None;
        }
        let (scope_id, body) = match &mut call.callee {
            Expression::ArrowFunctionExpression(arrow)
                if !arrow.r#async && !arrow.params.has_parameter() =>
            {
                (arrow.scope_id(), arrow.body.as_function_body_mut()?)
            }
            Expression::FunctionExpression(function)
                if !function.r#async
                    && !function.generator
                    && !function.params.has_parameter()
                    && Self::can_unwrap_iife_function(function, ctx) =>
            {
                (function.scope_id(), function.body.as_deref_mut()?)
            }
            _ => return None,
        };
        let flags = ctx.scoping().scope_flags(scope_id);
        if !body.directives.is_empty() || flags.contains_direct_eval() {
            return None;
        }
        if !call.arguments.is_empty()
            && (!ctx.scoping().get_bindings(scope_id).is_empty()
                || call.arguments.iter().any(Argument::is_spread))
        {
            return None;
        }
        let (last, preceding) = body.statements.split_last()?;
        if !preceding.iter().all(Self::is_iife_block_statement)
            || !(Self::is_iife_block_statement(last)
                || matches!(last, Statement::ReturnStatement(_) | Statement::ThrowStatement(_)))
        {
            return None;
        }
        let mut check = IifeScopeCheck { is_arrow: flags.is_arrow(), ..IifeScopeCheck::default() };
        check.visit_statements(&body.statements);
        if check.unsafe_to_move {
            return None;
        }

        let mut statements = body.statements.take_in(ctx);
        if !call.arguments.is_empty() {
            let effects = Self::fold_arguments_into_needed_expressions(&mut call.arguments, ctx);
            statements.splice(
                0..0,
                effects
                    .into_iter()
                    .map(|expr| Statement::new_expression_statement(call.span, expr, ctx)),
            );
        }
        if let Some(Statement::ReturnStatement(ret)) = statements.last_mut() {
            let span = ret.span;
            let argument = ret.argument.take();
            statements.pop();
            if let Some(argument) = argument {
                statements.push(Statement::new_expression_statement(span, argument, ctx));
            }
        }
        ctx.dissolve_iife_scope(scope_id);
        Some(Statement::new_block_statement_with_scope_id(body.span, statements, scope_id, ctx))
    }

    fn is_iife_block_statement(stmt: &Statement<'a>) -> bool {
        let is_loop_body = |body: &Statement<'a>| {
            matches!(body, Statement::EmptyStatement(_) | Statement::ExpressionStatement(_))
        };
        match stmt {
            Statement::ExpressionStatement(_) => true,
            Statement::DoWhileStatement(stmt) => is_loop_body(&stmt.body),
            Statement::WhileStatement(stmt) => is_loop_body(&stmt.body),
            Statement::ForStatement(stmt) => stmt.init.is_none() && is_loop_body(&stmt.body),
            Statement::VariableDeclaration(decl) => {
                matches!(decl.kind, VariableDeclarationKind::Let | VariableDeclarationKind::Const)
            }
            _ => false,
        }
    }

    fn can_unwrap_iife_function(function: &Function<'a>, ctx: &TraverseCtx<'a>) -> bool {
        !ctx.scoping().scope_flags(function.scope_id()).contains_direct_eval()
            && function
                .id
                .as_ref()
                .is_none_or(|id| ctx.symbol_has_no_live_references(id.symbol_id()))
    }

    fn iife_expression<'b>(
        callee: &'b mut Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<(&'b FormalParameters<'a>, &'b mut Expression<'a>, Option<Span>)> {
        match callee {
            Expression::ArrowFunctionExpression(arrow) => {
                let arrow = &mut **arrow;
                let (expr, span) = match &mut arrow.body {
                    ArrowFunctionBody::FunctionBody(body) => Self::iife_block_expression(body)?,
                    body => (body.to_expression_mut(), None),
                };
                Some((&arrow.params, expr, span))
            }
            Expression::FunctionExpression(function) => {
                let function = &mut **function;
                if ctx.is_tree_shake_only() || !Self::can_unwrap_iife_function(function, ctx) {
                    return None;
                }
                let (expr, span) = Self::iife_block_expression(function.body.as_mut()?)?;
                let mut check = IifeScopeCheck::default();
                check.visit_expression(expr);
                (!check.unsafe_to_move).then_some((&function.params, expr, span))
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

struct IifeParameterRenamer<'a, 'b> {
    symbol_id: SymbolId,
    name: Ident<'a>,
    binding: Option<SymbolId>,
    ctx: &'b mut TraverseCtx<'a>,
}

impl<'a> VisitJsMut<'a> for IifeParameterRenamer<'a, '_> {
    fn visit_identifier_reference(&mut self, ident: &mut IdentifierReference<'a>) {
        if self.ctx.scoping().get_reference(ident.reference_id()).symbol_id()
            == Some(self.symbol_id)
        {
            if let Some(binding) = self.binding {
                self.ctx.replace_identifier_read(ident, self.name, binding);
            } else {
                ident.name = self.name;
            }
        }
    }

    fn visit_object_property(&mut self, property: &mut ObjectProperty<'a>) {
        walk_js_mut::walk_object_property(self, property);
        if property.shorthand
            && property.value.is_specific_id(self.name.as_str())
            && !property.key.is_specific_id(self.name.as_str())
        {
            PeepholeOptimizations::expand_object_shorthand(property, self.ctx);
        }
    }

    fn visit_function(&mut self, _: &mut Function<'a>, _: ScopeFlags) {}

    fn visit_arrow_function_expression(&mut self, _: &mut ArrowFunctionExpression<'a>) {}
}

struct IifeArgumentInliner<'a, 'b> {
    reads: &'b [(ReferenceId, usize)],
    arguments: &'b mut [Argument<'a>],
    remaining: usize,
    ctx: &'b mut TraverseCtx<'a>,
}

impl<'a> VisitJsMut<'a> for IifeArgumentInliner<'a, '_> {
    fn visit_expression(&mut self, expr: &mut Expression<'a>) {
        if self.remaining == 0 {
            return;
        }
        if let Expression::Identifier(ident) = expr {
            if let Ok(position) =
                self.reads.binary_search_by_key(&ident.reference_id(), |&(id, _)| id)
            {
                let index = self.reads[position].1;
                let argument = self.arguments[index].to_expression_mut().take_in(self.ctx);
                self.ctx.replace_expression(expr, argument);
                self.remaining -= 1;
            }
            return;
        }
        walk_js_mut::walk_expression(self, expr);
    }

    fn visit_unary_expression(&mut self, expr: &mut UnaryExpression<'a>) {
        if !expr.operator.is_delete() || !expr.argument.is_identifier_reference() {
            self.visit_expression(&mut expr.argument);
        }
    }

    fn visit_object_property(&mut self, property: &mut ObjectProperty<'a>) {
        let before = self.remaining;
        walk_js_mut::walk_object_property(self, property);
        if property.shorthand && before != self.remaining {
            PeepholeOptimizations::expand_object_shorthand(property, self.ctx);
        }
    }

    fn visit_function(&mut self, _: &mut Function<'a>, _: ScopeFlags) {}

    fn visit_arrow_function_expression(&mut self, _: &mut ArrowFunctionExpression<'a>) {}

    fn visit_class(&mut self, _: &mut Class<'a>) {}
}

#[derive(Default)]
struct IifeScopeCheck {
    is_arrow: bool,
    reject_classes: bool,
    unsafe_to_move: bool,
}

impl<'a> VisitJs<'a> for IifeScopeCheck {
    fn visit_expression(&mut self, expr: &Expression<'a>) {
        if !self.unsafe_to_move {
            walk_js::walk_expression(self, expr);
        }
    }

    fn visit_this_expression(&mut self, _: &ThisExpression) {
        self.unsafe_to_move |= !self.is_arrow;
    }

    fn visit_new_target(&mut self, _: &NewTarget) {
        self.unsafe_to_move |= !self.is_arrow;
    }

    fn visit_identifier_reference(&mut self, ident: &IdentifierReference<'a>) {
        self.unsafe_to_move |= matches!(ident.name.as_str(), "await" | "yield")
            || (!self.is_arrow && ident.name == "arguments");
    }

    fn visit_binding_identifier(&mut self, ident: &BindingIdentifier<'a>) {
        self.unsafe_to_move |= matches!(ident.name.as_str(), "await" | "yield");
    }

    fn visit_function(&mut self, _: &Function<'a>, _: ScopeFlags) {}

    fn visit_class(&mut self, class: &Class<'a>) {
        if self.reject_classes {
            self.unsafe_to_move = true;
        } else {
            walk_js::walk_class(self, class);
        }
    }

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
