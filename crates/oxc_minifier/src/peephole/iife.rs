use oxc_allocator::{ArenaHashMap, ArenaVec, GetAllocator, TakeIn};
use oxc_ast::ast::*;
use oxc_ast_visit::{VisitJs, VisitJsMut, walk_js, walk_js_mut};
use oxc_compat::ESFeature;
use oxc_ecmascript::{
    IsSimpleParameterList,
    constant_evaluation::{ConstantEvaluation, ConstantValue},
    side_effects::{MayHaveSideEffects, MayHaveSideEffectsContext},
};
use oxc_semantic::{NodeId, ScopeId, Scoping};
use oxc_span::Span;
use oxc_str::Ident;
use oxc_syntax::{scope::ScopeFlags, symbol::SymbolId};

use crate::{
    TraverseCtx,
    generated::ancestor::Ancestor,
    is_terminated::IsTerminated,
    symbol_value::{FreshValueKind, InitializedValue, ValueOrigin},
};

use super::{
    PeepholeOptimizations,
    inline_call::{CallArgument, CallArgumentCheck, CallArgumentKind},
    rename_bindings::BindingRenamer,
    splice_iife::ResultUse,
};

impl<'a> PeepholeOptimizations {
    /// Seed parameter constants before traversing an immediately invoked function.
    /// The arguments stay at the call site, preserving their evaluation order.
    #[inline(never)]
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
        for (index, param) in params.items.iter().enumerate() {
            let BindingPattern::BindingIdentifier(id) = &param.pattern else { unreachable!() };
            let symbol_id = id.symbol_id();
            // A body declaration can replace a parameter before its first read.
            if !ctx.scoping().symbol_redeclarations(symbol_id).is_empty() {
                continue;
            }
            let value = match call.arguments.get(index) {
                Some(argument) => argument.to_expression().evaluate_value(ctx),
                None => Some(ConstantValue::Undefined),
            };
            if let Some(value) = value {
                // `init_value` and its consumers reject direct eval and writes,
                // including writes from nested closures.
                ctx.init_value(
                    symbol_id,
                    Some(InitializedValue::Constant(value)),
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
            // `using` runs [Symbol.dispose] at scope exit even for unused bindings.
            Ancestor::VariableDeclaratorInit(decl)
                if Self::can_remove_unused_declarators(ctx)
                    && let Ancestor::VariableDeclarationDeclarations(declaration) =
                        ctx.ancestor(1)
                    && !declaration.kind().is_using()
                    && let BindingPattern::BindingIdentifier(ident) = decl.id() =>
            {
                Self::symbol_is_unused_by_count(ident.symbol_id(), ctx)
            }
            _ => false,
        }
    }

    #[inline(never)]
    pub(super) fn unwrap_iife_with_local(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::CallExpression(call) = expr else { return };
        let call = &mut **call;
        let Expression::FunctionExpression(function) = &mut call.callee else { return };
        let function = &mut **function;
        let [argument] = call.arguments.as_mut_slice() else { return };
        if ctx.is_tree_shake_only()
            || ctx.state.is_no_inline(call.span)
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
        let dest_flags = scoping.scope_flags(dest);
        let flags = scoping.scope_flags(scope_id);
        let mut has_member_write = false;
        if dest != ctx.current_scope_id()
            || !dest_flags.is_function()
            || dest_flags.contains_direct_eval()
            || !flags.is_strict_mode()
            || flags.contains_direct_eval()
            || !scoping.symbol_redeclarations(symbol_id).is_empty()
            || scoping.get_resolved_reference_ids(symbol_id).len() < 2
            || scoping.get_resolved_references(symbol_id).any(|reference| {
                has_member_write |= reference.flags().is_member_write_target();
                !reference.is_read()
                    || reference.is_write()
                    || Self::read_crosses_function_boundary(reference.scope_id(), scope_id, ctx)
            })
            || !Self::is_iife_name_unused(function.id.as_ref(), ctx)
            || argument.to_expression().evaluate_value(ctx).is_some()
        {
            return;
        }
        let Some(block) = function.body.as_mut() else { return };
        let span = call.span;
        let Some(body) = Self::promotable_iife_body(block, scope_id, ctx) else { return };
        let (name, binding, assignment) = if !has_member_write
            && let Some((name, binding)) = Self::stable_iife_argument(argument, ctx)
        {
            (name, Some(binding), None)
        } else {
            let name = ctx.promote_iife_binding(id);
            let value = argument.to_expression_mut().take_in(ctx);
            (name, None, Some(ctx.new_binding_assignment(id.span, name, symbol_id, value)))
        };
        let mut effects = ArenaVec::new_in(ctx);
        for local in &mut *body.locals {
            let BindingPattern::BindingIdentifier(id) = &mut local.id else { unreachable!() };
            id.name = ctx.promote_iife_binding(id);
            if let Some(init) = local.init.take() {
                effects.push(ctx.new_binding_assignment(id.span, id.name, id.symbol_id(), init));
            }
        }
        if let Some(effect) = body.effect {
            effects.push(effect.take_in(ctx));
        }
        let mut renamer = IifeBindingRenamer { symbol_id, name, binding, locals: body.locals, ctx };
        renamer.visit_expressions(&mut effects);
        renamer.visit_expression(body.result);
        let result = body.result.take_in(ctx);
        let replacement = if effects.is_empty() {
            if let Some(assignment) = assignment {
                Self::join_sequence(span, assignment, result, ctx)
            } else {
                Self::preserve_indirect_access_if_needed(span, result, ctx)
            }
        } else {
            if let Some(assignment) = assignment {
                effects.insert(0, assignment);
            }
            effects.push(result);
            Expression::new_sequence_expression(span, effects, ctx)
        };
        ctx.dissolve_iife_scope(scope_id);
        ctx.replace_expression(expr, replacement);
    }

    fn promotable_iife_body<'b>(
        block: &'b mut FunctionBody<'a>,
        scope_id: ScopeId,
        ctx: &TraverseCtx<'a>,
    ) -> Option<IifeBody<'a, 'b>> {
        const MAX_LOCALS: usize = 3;
        if !block.directives.is_empty() {
            return None;
        }
        let (Statement::ReturnStatement(ret), prefix) = block.statements.split_last_mut()? else {
            return None;
        };
        let result = ret.argument.as_mut()?;
        let mut check = IifeScopeCheck { reject_classes: true, ..IifeScopeCheck::default() };
        let (decl, effect) = match prefix {
            [] => {
                check.visit_expression(result);
                return (!check.unsafe_to_move).then_some(IifeBody {
                    locals: &mut [],
                    effect: None,
                    result,
                });
            }
            [Statement::VariableDeclaration(decl)] => (decl, None),
            [Statement::VariableDeclaration(decl), Statement::ExpressionStatement(stmt)] => {
                (decl, Some(&mut stmt.expression))
            }
            _ => return None,
        };
        let returned = match &*result {
            Expression::SequenceExpression(seq) => Self::last_expression_in_sequence(seq)?,
            expr => expr,
        };
        if !matches!(
            returned,
            Expression::ObjectExpression(_)
                | Expression::ArrayExpression(_)
                | Expression::Identifier(_)
        ) || !matches!(decl.kind, VariableDeclarationKind::Let | VariableDeclarationKind::Const)
            || decl.declarations.len() > MAX_LOCALS
        {
            return None;
        }
        if decl.declarations.iter().any(|local| local.init.is_none())
            && ctx
                .ancestors()
                .take_while(|parent| {
                    !parent.is_function_body() && !parent.is_arrow_function_expression()
                })
                .any(|parent| {
                    parent.is_while_statement()
                        || parent.is_do_while_statement()
                        || parent.is_for_statement()
                        || parent.is_for_in_statement()
                        || parent.is_for_of_statement()
                })
        {
            return None;
        }
        let scoping = ctx.scoping();
        for (index, local) in decl.declarations.iter().enumerate() {
            let BindingPattern::BindingIdentifier(id) = &local.id else { return None };
            let symbol_id = id.symbol_id();
            if scoping.symbol_scope_id(symbol_id) != scope_id
                || !scoping.symbol_redeclarations(symbol_id).is_empty()
                || scoping.get_resolved_reference_ids(symbol_id).len() < 2
                || (decl.kind.is_const() && ctx.state.symbols.references(symbol_id).has_writes())
                || scoping.get_resolved_references(symbol_id).any(|reference| {
                    Self::read_crosses_function_boundary(reference.scope_id(), scope_id, ctx)
                })
            {
                return None;
            }
            if let Some(init) = &local.init {
                if init.is_anonymous_function_definition() {
                    return None;
                }
                check.pending_locals = Some(&decl.declarations[index..]);
                check.visit_expression(init);
            }
        }
        check.pending_locals = Some(&[]);
        if let Some(effect) = &effect {
            check.visit_expression(effect);
        }
        check.visit_expression(result);
        (!check.unsafe_to_move).then_some(IifeBody {
            locals: &mut decl.declarations,
            effect,
            result,
        })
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
        let Some(result) = Self::take_iife_result(call, ctx) else { return };
        let replacement = Self::prepend_iife_argument_effects(call, result, ctx);
        ctx.replace_expression(expr, replacement);
    }

    /// Take the result only after checking that the wrapper can be removed.
    /// The caller preserves the effects of any arguments we leave behind.
    fn take_iife_result(
        call: &mut CallExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let (params, scope_id, async_or_generator, body) = match &mut call.callee {
            Expression::FunctionExpression(function) => {
                let function = &mut **function;
                let scope_id = function.scope_id();
                let block = function.body.as_mut()?;
                let body = if block.is_empty() {
                    None
                } else {
                    if !Self::is_iife_name_unused(function.id.as_ref(), ctx) {
                        return None;
                    }
                    Some(Self::iife_block_expression(block)?)
                };
                (&function.params, scope_id, function.r#async || function.generator, body)
            }
            Expression::ArrowFunctionExpression(arrow) => {
                let arrow = &mut **arrow;
                let scope_id = arrow.scope_id();
                let body = match &mut arrow.body {
                    ArrowFunctionBody::FunctionBody(block) if block.is_empty() => None,
                    ArrowFunctionBody::FunctionBody(block) => {
                        Some(Self::iife_block_expression(block)?)
                    }
                    body => Some((body.to_expression_mut(), None)),
                };
                (&arrow.params, scope_id, arrow.r#async, body)
            }
            _ => return None,
        };

        let span = call.span;
        if ctx.state.is_no_inline(span) {
            return None;
        }
        let Some((body_expr, expr_stmt_span)) = body else {
            // Even an empty body can run parameter initializers or destructuring.
            if params.rest.as_ref().is_some_and(|rest| !rest.rest.argument.is_binding_identifier())
                || params.items.iter().any(|param| {
                    !param.pattern.is_binding_identifier() || param.initializer.is_some()
                })
                || (async_or_generator
                    && (!call.arguments.is_empty()
                        || !params.is_empty()
                        || !Self::is_expression_result_unused(ctx)))
            {
                return None;
            }
            return Some(Expression::new_void_0(span, ctx));
        };

        let is_pure = call.pure && ctx.annotations();
        if is_pure && Self::is_expression_result_unused(ctx) {
            return Some(Expression::new_void_0(span, ctx));
        }

        if ctx.is_tree_shake_only()
            || async_or_generator
            || !params.is_simple_parameter_list()
            || call.arguments.iter().any(Argument::is_spread)
        {
            return None;
        }
        let flags = ctx.scoping().scope_flags(scope_id);
        if flags.contains_direct_eval()
            && (!flags.is_arrow() || params.has_parameter() || !call.arguments.is_empty())
        {
            return None;
        }
        if !flags.is_arrow() {
            let mut check = IifeScopeCheck::default();
            check.visit_expression(body_expr);
            if check.unsafe_to_move {
                return None;
            }
        }

        if !params.is_empty() {
            let args = &mut call.arguments;
            if expr_stmt_span.is_none()
                && let Some(result) =
                    Self::take_returned_iife_argument(params, args, body_expr, ctx)
            {
                return Some(result);
            }
            if !Self::inline_iife_arguments(params, args, body_expr, flags, is_pure, ctx) {
                return None;
            }
        }

        let mut body = body_expr.take_in(ctx);
        if is_pure {
            Self::mark_pure(&mut body, call.node_id());
        }
        ctx.dissolve_iife_scope(scope_id);
        Some(if let Some(span) = expr_stmt_span {
            Self::join_sequence(span, body, Expression::new_void_0(call.span, ctx), ctx)
        } else {
            body
        })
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

    /// Move the arguments that the body reads into it. The caller keeps the effects of the rest.
    fn inline_iife_arguments(
        params: &FormalParameters<'a>,
        arguments: &mut [Argument<'a>],
        body: &mut Expression<'a>,
        flags: ScopeFlags,
        is_pure: bool,
        ctx: &mut TraverseCtx<'a>,
    ) -> bool {
        // In `with`, a name can resolve to a different value each time, and calling it can pass
        // the object as `this`.
        if arguments.iter().any(|argument| argument.to_expression().is_identifier_reference())
            && ctx.ancestor_scopes().any(|scope| ctx.scoping().scope_flags(scope).is_with())
        {
            return false;
        }
        let params = ArenaVec::from_iter_in(
            params.items.iter().map(|param| {
                let BindingPattern::BindingIdentifier(id) = &param.pattern else { unreachable!() };
                id.symbol_id()
            }),
            ctx,
        );
        let in_field_initializer = ctx
            .ancestors()
            .take_while(|parent| {
                !parent.is_function_body() && !parent.is_arrow_function_expression()
            })
            .any(|parent| parent.is_property_definition() || parent.is_accessor_property());
        let call_arguments = ArenaVec::from_iter_in(
            arguments.iter().map(|argument| {
                CallArgument::new(
                    argument.to_expression(),
                    ctx.current_scope_id(),
                    in_field_initializer,
                    ctx,
                )
            }),
            ctx,
        );
        let Some(reads) =
            CallArgumentCheck::reads(&params, &call_arguments, body, in_field_initializer, ctx)
        else {
            return false;
        };
        for (index, &reads) in reads.iter().enumerate() {
            if reads == 0 {
                continue;
            }
            // A sloppy function can reach its parameters through `arguments`.
            if !flags.is_arrow() && !flags.is_strict_mode() {
                return false;
            }
            match call_arguments.get(index).map(|argument| argument.kind) {
                // Copying a long literal could cost more than the wrapper does.
                None | Some(CallArgumentKind::Constant) if reads > 1 => return false,
                Some(CallArgumentKind::Ordered { .. }) if is_pure => return false,
                _ => {}
            }
        }
        Self::inline_call_arguments(&params, &reads, arguments, body, ctx);
        true
    }

    /// Whether the statements of a function can run in place of a call to it, apart from conflicts
    /// between names.
    pub(super) fn can_splice_call(
        scope_id: ScopeId,
        params: &FormalParameters<'a>,
        body: &FunctionBody<'a>,
        arguments: &[Argument<'a>],
        result: ResultUse<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        let flags = ctx.scoping().scope_flags(scope_id);
        if flags.contains_direct_eval()
            || !body.directives.is_empty()
            || !params.is_simple_parameter_list()
            // The parameters become `let` declarations. A sloppy function can also reach them through
            // `arguments`.
            || (!params.is_empty()
                && ((!flags.is_arrow() && !flags.is_strict_mode())
                    || !ctx.supports_feature(ESFeature::ES2015BlockScoping)
                    || !ctx.options().treeshake.manual_pure_functions.is_empty()))
        {
            return false;
        }
        let can_move_arguments = arguments.iter().enumerate().all(|(index, argument)| {
            argument.as_expression().is_some_and(|argument| {
                if index < params.items.len() {
                    !argument.is_anonymous_function_definition()
                } else {
                    !argument.may_have_side_effects(ctx)
                }
            })
        });
        let Some((last, preceding)) = body.statements.split_last() else { return false };
        if !can_move_arguments
            // `return` also awaits the value, which `try` in the body would catch.
            || (matches!(result, ResultUse::Returned)
                && ctx.is_closest_function_scope_an_async_generator())
        {
            return false;
        }
        let mut check = IifeScopeCheck {
            is_arrow: flags.is_arrow(),
            check_statements: true,
            // Otherwise, `return` must be the last statement.
            allow_return: matches!(result, ResultUse::Returned),
            ..IifeScopeCheck::default()
        };
        for stmt in preceding {
            check.visit_statement(stmt);
        }
        if let Statement::ReturnStatement(ret) = last {
            walk_js::walk_return_statement(&mut check, ret);
        } else {
            check.visit_statement(last);
        }
        !check.unsafe_to_move
    }

    /// Take the statements of an immediately invoked function, followed by one that passes the
    /// returned value on to `result`.
    pub(super) fn take_iife_block(
        call: &mut CallExpression<'a>,
        result: ResultUse<'a>,
        destination: ScopeId,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Statement<'a>> {
        if call.optional || (call.pure && ctx.annotations()) || ctx.state.is_no_inline(call.span) {
            return None;
        }
        let (scope_id, params, body) = match &mut call.callee {
            Expression::ArrowFunctionExpression(arrow) if !arrow.r#async => {
                let arrow = &mut **arrow;
                (arrow.scope_id(), &mut arrow.params, arrow.body.as_function_body_mut()?)
            }
            Expression::FunctionExpression(function)
                if !function.r#async
                    && !function.generator
                    && Self::is_iife_name_unused(function.id.as_ref(), ctx) =>
            {
                let function = &mut **function;
                (function.scope_id(), &mut function.params, function.body.as_deref_mut()?)
            }
            _ => return None,
        };
        if !Self::can_splice_call(scope_id, params, body, &call.arguments, result, ctx) {
            return None;
        }
        // The body would assign the result to a variable of its own.
        if let ResultUse::Assigned(name, _) = result
            && let Some(local) = ctx.scoping().get_binding(scope_id, name)
        {
            if ctx.options().keep_names.any() {
                return None;
            }
            let mut names = ArenaHashMap::new_in(ctx.allocator());
            names.insert(local, ctx.rename_local_binding(local));
            let mut renamer = BindingRenamer { names: &names, ctx };
            renamer.visit_formal_parameters(params);
            renamer.visit_function_body(body);
        }

        let parameter_scope = if params.is_empty() {
            scope_id
        } else {
            Self::bind_iife_parameters(params, &call.arguments, body, scope_id, destination, ctx)?
        };
        let call_scope = ctx.current_scope_id();
        ctx.set_current_scope_id(parameter_scope);
        ArgumentScopeMover { ctx }.visit_arguments(&mut call.arguments);
        ctx.set_current_scope_id(scope_id);
        let mut statements = body.statements.take_in(ctx);
        match result {
            ResultUse::Returned => {
                if !statements.last().is_some_and(Statement::is_terminated) {
                    statements.push(Statement::new_return_statement(body.span, None, ctx));
                }
            }
            ResultUse::Discarded | ResultUse::Assigned(..) => {
                let mut value = None;
                if let Some(Statement::ReturnStatement(ret)) = statements.last_mut() {
                    value = ret.argument.take();
                    statements.pop();
                }
                if value.is_none()
                    && matches!(result, ResultUse::Assigned(..))
                    && !statements.last().is_some_and(Statement::is_terminated)
                {
                    value = Some(Expression::new_void_0(body.span, ctx));
                }
                if let Some(value) = value {
                    statements.push(result.new_statement(value, ctx));
                }
            }
        }
        ctx.set_current_scope_id(call_scope);
        // The check above made sure that these have no effect.
        while call.arguments.len() > params.items.len() {
            let argument = call.arguments.pop().unwrap().into_expression();
            ctx.drop_expression(&argument);
        }
        ctx.dissolve_iife_scope(scope_id);
        let block = |statements, scope| {
            Statement::new_block_statement_with_scope_id(body.span, statements, scope, ctx)
        };
        if !params.is_empty() {
            let leading_let = if parameter_scope == scope_id
                && ctx.options().join_vars
                && let Some(Statement::VariableDeclaration(first)) = statements.first_mut()
                && first.kind == VariableDeclarationKind::Let
            {
                Some(first)
            } else {
                None
            };
            let capacity = params.items.len()
                + leading_let.as_ref().map_or(0, |first| first.declarations.len());
            let mut declarations = ArenaVec::with_capacity_in(capacity, ctx);
            let mut arguments = call.arguments.drain(..);
            for param in params.items.drain(..) {
                declarations.push(VariableDeclarator::new(
                    param.span,
                    param.pattern,
                    None,
                    arguments.next().map(Argument::into_expression),
                    false,
                    ctx,
                ));
            }
            if let Some(first) = leading_let {
                declarations.append(&mut first.declarations);
                first.declarations = declarations;
                first.span = params.span;
            } else {
                let declaration = Statement::new_variable_declaration(
                    params.span,
                    VariableDeclarationKind::Let,
                    declarations,
                    false,
                    ctx,
                );
                if parameter_scope == scope_id {
                    statements.insert(0, declaration);
                } else {
                    // Keep argument evaluation outside the body's shadowing bindings.
                    statements =
                        ArenaVec::from_array_in([declaration, block(statements, scope_id)], ctx);
                }
            }
        }
        Some(block(statements, parameter_scope))
    }

    fn bind_iife_parameters(
        params: &mut FormalParameters<'a>,
        arguments: &ArenaVec<'a, Argument<'a>>,
        body: &mut FunctionBody<'a>,
        scope_id: ScopeId,
        destination: ScopeId,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<ScopeId> {
        let scoping = ctx.scoping();
        let flags = scoping.scope_flags(scope_id);
        if scoping.scope_flags(destination).contains_direct_eval()
            || (!flags.is_strict_mode()
                && scoping
                    .scope_ancestors(destination)
                    .any(|scope| scoping.scope_flags(scope).is_with()))
        {
            return None;
        }
        let mut check = IifeArgumentCheck {
            scoping,
            scope_id,
            conflicts: ArenaHashMap::new_in(ctx.allocator()),
            needs_outer_scope: false,
            rejected: false,
        };
        check.visit_arguments(arguments);
        if check.rejected {
            return None;
        }
        for param in &params.items {
            let BindingPattern::BindingIdentifier(id) = &param.pattern else { unreachable!() };
            if matches!(id.name.as_str(), "let" | "await" | "yield")
                || !scoping.symbol_redeclarations(id.symbol_id()).is_empty()
                || (check.conflicts.contains_key(&id.symbol_id()) && !flags.is_strict_mode())
            {
                return None;
            }
        }

        let mut conflicts = check.conflicts;
        let parameter_scope = if check.needs_outer_scope {
            let outer = ctx.scoping.create_child_scope(destination, ScopeFlags::empty());
            ctx.reparent_scope(scope_id, outer);
            outer
        } else {
            scope_id
        };
        for param in &mut params.items {
            let BindingPattern::BindingIdentifier(id) = &mut param.pattern else { unreachable!() };
            let symbol_id = id.symbol_id();
            if let Some(name) = conflicts.get_mut(&symbol_id) {
                id.name = ctx.rename_local_binding(symbol_id);
                *name = id.name;
            }
            ctx.make_binding_let(symbol_id, parameter_scope);
        }
        if !conflicts.is_empty() {
            BindingRenamer { names: &conflicts, ctx }.visit_function_body(body);
        }
        Some(parameter_scope)
    }

    /// Whether an expression that replaces a pure call can still be dropped, if it gets the same
    /// annotation from [`Self::mark_pure`].
    pub(super) fn can_stay_pure(expr: &Expression<'a>, ctx: &TraverseCtx<'a>) -> bool {
        let (callee, arguments) = match expr {
            Expression::CallExpression(call) => (&call.callee, &call.arguments),
            Expression::NewExpression(new) => (&new.callee, &new.arguments),
            _ => return !expr.may_have_side_effects(ctx),
        };
        !callee.may_have_side_effects(ctx)
            && !arguments.iter().any(|argument| argument.may_have_side_effects(ctx))
    }

    /// Make the call that replaces another one pure if that was, together with its comment.
    pub(super) fn mark_pure(expr: &mut Expression<'a>, node_id: NodeId) {
        match expr {
            Expression::CallExpression(call) if !call.pure => {
                call.pure = true;
                call.set_node_id(node_id);
            }
            Expression::NewExpression(new) if !new.pure => {
                new.pure = true;
                new.set_node_id(node_id);
            }
            _ => {}
        }
    }

    /// Write out the key of `{ name }` after the binding was renamed or replaced.
    pub(super) fn expand_renamed_shorthand(
        property: &mut ObjectProperty<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if property.shorthand
            && !matches!(&property.value, Expression::Identifier(ident)
                if property.key.is_specific_id(ident.name))
        {
            Self::expand_object_shorthand(property, ctx);
        }
    }

    fn is_iife_name_unused(id: Option<&BindingIdentifier<'a>>, ctx: &TraverseCtx<'a>) -> bool {
        id.is_none_or(|id| ctx.symbol_has_no_live_references(id.symbol_id()))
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
}

struct IifeArgumentCheck<'a, 's> {
    scoping: &'s Scoping,
    scope_id: ScopeId,
    conflicts: ArenaHashMap<'a, SymbolId, Ident<'a>>,
    needs_outer_scope: bool,
    rejected: bool,
}

impl<'a> VisitJs<'a> for IifeArgumentCheck<'a, '_> {
    fn visit_identifier_reference(&mut self, ident: &IdentifierReference<'a>) {
        if let Some(symbol_id) = self.scoping.get_binding(self.scope_id, ident.name) {
            if self.scoping.symbol_flags(symbol_id).is_function_scoped_declaration() {
                self.conflicts.insert(symbol_id, ident.name);
            } else {
                self.needs_outer_scope = true;
            }
        }
    }

    fn visit_numeric_literal(&mut self, literal: &NumericLiteral<'a>) {
        self.rejected |=
            literal.value.is_nan() && self.scoping.scope_has_binding(self.scope_id, "NaN".into());
    }
}

/// Moves arguments to the current scope.
struct ArgumentScopeMover<'a, 'b> {
    ctx: &'b mut TraverseCtx<'a>,
}

impl<'a> VisitJsMut<'a> for ArgumentScopeMover<'a, '_> {
    fn visit_identifier_reference(&mut self, ident: &mut IdentifierReference<'a>) {
        let reference = self.ctx.scoping().get_reference(ident.reference_id());
        if let Some(symbol_id) = reference.symbol_id() {
            self.ctx.replace_identifier(ident, ident.name, symbol_id);
        }
    }

    fn visit_function(&mut self, function: &mut Function<'a>, _: ScopeFlags) {
        self.ctx.reparent_scope(function.scope_id(), self.ctx.current_scope_id());
    }

    fn visit_arrow_function_expression(&mut self, arrow: &mut ArrowFunctionExpression<'a>) {
        self.ctx.reparent_scope(arrow.scope_id(), self.ctx.current_scope_id());
    }

    fn visit_class(&mut self, class: &mut Class<'a>) {
        self.ctx.reparent_scope(class.scope_id(), self.ctx.current_scope_id());
    }
}

struct IifeBody<'a, 'b> {
    locals: &'b mut [VariableDeclarator<'a>],
    effect: Option<&'b mut Expression<'a>>,
    result: &'b mut Expression<'a>,
}

struct IifeBindingRenamer<'a, 'b> {
    symbol_id: SymbolId,
    name: Ident<'a>,
    binding: Option<SymbolId>,
    locals: &'b [VariableDeclarator<'a>],
    ctx: &'b mut TraverseCtx<'a>,
}

impl<'a> VisitJsMut<'a> for IifeBindingRenamer<'a, '_> {
    fn visit_identifier_reference(&mut self, ident: &mut IdentifierReference<'a>) {
        let Some(symbol_id) = self.ctx.scoping().get_reference(ident.reference_id()).symbol_id()
        else {
            return;
        };
        if symbol_id == self.symbol_id {
            if let Some(binding) = self.binding {
                self.ctx.replace_identifier(ident, self.name, binding);
            } else {
                ident.name = self.name;
            }
        } else if let Some(local) = self.locals.iter().find_map(|local| {
            let id = local.id.get_binding_identifier()?;
            (id.symbol_id() == symbol_id).then_some(id)
        }) {
            ident.name = local.name;
        }
    }

    fn visit_object_property(&mut self, property: &mut ObjectProperty<'a>) {
        walk_js_mut::walk_object_property(self, property);
        PeepholeOptimizations::expand_renamed_shorthand(property, self.ctx);
    }
}

#[derive(Default)]
struct IifeScopeCheck<'a, 'b> {
    pending_locals: Option<&'b [VariableDeclarator<'a>]>,
    is_arrow: bool,
    reject_classes: bool,
    check_statements: bool,
    allow_return: bool,
    unsafe_to_move: bool,
}

impl<'a> VisitJs<'a> for IifeScopeCheck<'a, '_> {
    fn visit_statement(&mut self, stmt: &Statement<'a>) {
        if self.unsafe_to_move {
            return;
        }
        let is_rejected = match stmt {
            Statement::FunctionDeclaration(_)
            | Statement::LabeledStatement(_)
            | Statement::WithStatement(_) => true,
            Statement::ReturnStatement(_) => !self.allow_return,
            _ => false,
        };
        if self.check_statements && is_rejected {
            self.unsafe_to_move = true;
        } else {
            walk_js::walk_statement(self, stmt);
        }
    }

    fn visit_variable_declaration(&mut self, decl: &VariableDeclaration<'a>) {
        if self.check_statements
            && !matches!(decl.kind, VariableDeclarationKind::Let | VariableDeclarationKind::Const)
        {
            self.unsafe_to_move = true;
        } else {
            walk_js::walk_variable_declaration(self, decl);
        }
    }

    fn visit_arrow_function_expression(&mut self, arrow: &ArrowFunctionExpression<'a>) {
        let check_statements = self.check_statements;
        self.check_statements = false;
        walk_js::walk_arrow_function_expression(self, arrow);
        self.check_statements = check_statements;
    }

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
            || (!self.is_arrow && ident.name == "arguments")
            || self.pending_locals.is_some_and(|pending| {
                pending.iter().any(|local| local.id.get_identifier_name() == Some(ident.name))
            });
    }

    fn visit_assignment_expression(&mut self, expr: &AssignmentExpression<'a>) {
        if self.pending_locals.is_some()
            && (expr.left.is_assignment_target_pattern()
                || expr.right.is_anonymous_function_definition())
        {
            self.unsafe_to_move = true;
        } else {
            walk_js::walk_assignment_expression(self, expr);
        }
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
