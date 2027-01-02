use oxc_allocator::{ArenaHashMap, ArenaVec, CloneIn, GetAllocator, TakeIn};
use oxc_ast::ast::*;
use oxc_ast_visit::{VisitJs, VisitJsMut, walk_js, walk_js_mut};
use oxc_compat::ESFeature;
use oxc_ecmascript::{
    IsSimpleParameterList,
    constant_evaluation::{ConstantEvaluation, ConstantValue, DetermineValueType, ValueType},
    side_effects::{MayHaveSideEffects, MayHaveSideEffectsContext},
};
use oxc_semantic::{ScopeId, Scoping};
use oxc_span::{GetSpan, Span};
use oxc_str::Ident;
use oxc_syntax::{
    operator::UnaryOperator, reference::ReferenceId, scope::ScopeFlags, symbol::SymbolId,
};

use crate::{
    TraverseCtx,
    generated::ancestor::Ancestor,
    symbol_value::{FreshValueKind, InitializedValue, ValueOrigin},
};

use super::{PeepholeOptimizations, inline_call::InlineCost};

mod exits;

use exits::{BlockResult, Initializer};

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
            || params.rest.is_some()
            || params.items.iter().any(|p| !p.pattern.is_binding_identifier())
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
            // A selected default can be substituted even when the argument has
            // effects: the argument stays at the call site, before the initializer.
            let (value, origin) = match (value, &param.initializer) {
                (Some(ConstantValue::Undefined), Some(init)) => {
                    (init.evaluate_value(ctx), ValueOrigin::Other)
                }
                (value, _) => (value, ValueOrigin::IifeArgument),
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
                    origin,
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
        let [argument] = call.arguments.as_mut_slice() else { return };
        let Some(IifeCallee { scope_id, params, async_or_generator, mut body }) =
            Self::iife_callee(&mut call.callee, ctx)
        else {
            return;
        };
        let scoping = ctx.scoping();
        let flags = scoping.scope_flags(scope_id);
        let block = matches!(body, IifeBody::Block(_));
        if flags.is_arrow() && !matches!(body, IifeBody::Return(_) | IifeBody::Block(_)) {
            return;
        }
        if async_or_generator
            || ctx.is_tree_shake_only()
            || ctx.state.is_no_inline(call.span)
            || call.optional
            || (call.pure && ctx.annotations())
            || argument.is_spread()
            || argument.to_expression().is_anonymous_function_definition()
            || !params.is_simple_parameter_list()
            || !ctx.options().treeshake.manual_pure_functions.is_empty()
        {
            return;
        }
        let [param] = params.items.as_slice() else { return };
        let BindingPattern::BindingIdentifier(id) = &param.pattern else { return };
        let symbol_id = id.symbol_id();
        let dest = ctx.state.body_frames.last().scope_id;
        let dest_flags = scoping.scope_flags(dest);
        let reads = scoping.get_resolved_reference_ids(symbol_id).len();
        let mut has_member_write = false;
        let can_promote = dest_flags.is_function()
            && flags.is_strict_mode()
            && (dest == ctx.current_scope_id()
                || (dest == ctx.current_hoist_scope_id()
                    && dest_flags.is_strict_mode()
                    && ctx
                        .ancestors()
                        .take_while(|parent| {
                            !parent.is_function_body()
                                && !parent.is_arrow_function_expression()
                                && !parent.is_class()
                        })
                        .any(|parent| matches!(parent, Ancestor::ForStatementBody(_)))));
        // A compound assignment reads its target before the RHS. Save even a
        // single-use argument so its effects still precede that read.
        let needs_snapshot = !matches!(
            ctx.parent(),
            Ancestor::ReturnStatementArgument(_) | Ancestor::ExpressionStatementExpression(_)
        ) && matches!(&body, IifeBody::Return(Expression::AssignmentExpression(assign))
            if !assign.operator.is_assign()
                && matches!(&assign.left, AssignmentTarget::AssignmentTargetIdentifier(_))
                && Self::is_sole_iife_parameter_read(&assign.right, param, scoping));
        if (!can_promote && (!flags.is_arrow() || block))
            || dest_flags.contains_direct_eval()
            || flags.contains_direct_eval()
            || !scoping.symbol_redeclarations(symbol_id).is_empty()
            || reads == 0
            || (reads == 1 && !block && !needs_snapshot)
            || scoping.get_resolved_references(symbol_id).any(|reference| {
                has_member_write |= reference.flags().is_member_write_target();
                !reference.is_read()
                    || reference.is_write()
                    || Self::read_crosses_function_boundary(reference.scope_id(), scope_id, ctx)
            })
            || (!block && argument.to_expression().evaluate_value(ctx).is_some())
        {
            return;
        }
        let span = call.span;
        let reusable = if !has_member_write && can_promote {
            Self::stable_iife_argument(argument, ctx)
        } else {
            None
        };
        if reusable.is_none()
            && reads == 2
            && let IifeBody::Return(result) = &mut body
            && let Some(result) =
                Self::inline_consecutive_iife_argument(result, flags.is_arrow(), id, argument, ctx)
        {
            ctx.dissolve_iife_scope(scope_id);
            ctx.replace_expression(expr, result);
            return;
        }
        // A standalone var declaration costs more than removing a short arrow.
        let mut scratch = None;
        if flags.is_arrow() && !block {
            if let Some((name, binding)) = reusable {
                if !Self::should_reuse_iife_argument(id, name, binding, reads, ctx) {
                    return;
                }
            } else if !can_promote
                || !matches!(
                    argument,
                    Argument::CallExpression(_)
                        | Argument::StaticMemberExpression(_)
                        | Argument::ComputedMemberExpression(_)
                )
            {
                return;
            } else if !ctx.state.body_frames.last().can_share_var
                && ctx.state.body_frames.last().iife_vars.is_none()
            {
                let Some(slot) = Self::scratch_parameter(None, ctx) else { return };
                if slot.0.len() > id.name.len() {
                    return;
                }
                scratch = Some(slot);
            }
        }
        let body = match body {
            IifeBody::Empty => return,
            IifeBody::Effect(effect, stmt_span) => {
                if !has_member_write
                    || ctx.state.symbols.references(symbol_id).has_only_member_write_target_reads()
                    || ctx.state.symbols.member_write_effect(symbol_id).is_hazardous()
                {
                    return;
                }
                let Some((name, binding)) = Self::stable_iife_argument(argument, ctx) else {
                    return;
                };
                let mut check =
                    IifeScopeCheck { reject_classes: true, ..IifeScopeCheck::default() };
                check.visit_expression(effect);
                if check.unsafe_to_move {
                    return;
                }
                IifeBindingRenamer { symbol_id, name, binding: Some(binding), locals: &[], ctx }
                    .visit_expression(effect);
                let replacement = Self::join_sequence(
                    stmt_span,
                    effect.take_in(ctx),
                    Expression::new_void_0(span, ctx),
                    ctx,
                );
                ctx.dissolve_iife_scope(scope_id);
                ctx.replace_expression(expr, replacement);
                return;
            }
            IifeBody::Block(block) => {
                let Some(body) = Self::promotable_iife_body(block, scope_id, ctx) else { return };
                body
            }
            IifeBody::Return(result) => {
                let mut check = IifeScopeCheck {
                    is_arrow: flags.is_arrow(),
                    reject_classes: true,
                    ..IifeScopeCheck::default()
                };
                check.visit_expression(result);
                if check.unsafe_to_move {
                    return;
                }
                PromotableBody { locals: &mut [], effect: None, result }
            }
        };
        let (name, binding, assignment) = if let Some((name, binding)) = reusable {
            (name, Some(binding), None)
        } else {
            let (name, target) = scratch
                .unwrap_or_else(|| (ctx.promote_iife_binding(id, id.name.as_str()), symbol_id));
            let value = argument.to_expression_mut().take_in(ctx);
            (
                name,
                scratch.map(|(_, symbol)| symbol),
                Some(ctx.new_local_assignment(id.span, name, target, value)),
            )
        };
        let mut effects = ArenaVec::new_in(ctx);
        for local in &mut *body.locals {
            let BindingPattern::BindingIdentifier(id) = &mut local.id else { unreachable!() };
            id.name = ctx.promote_iife_binding(id, id.name.as_str());
            if let Some(init) = local.init.take() {
                effects.push(ctx.new_local_assignment(id.span, id.name, id.symbol_id(), init));
            } else if dest != ctx.current_scope_id() {
                // The promoted var survives the loop backedge, unlike the original local.
                let init = Expression::new_void_0(id.span, ctx);
                effects.push(ctx.new_local_assignment(id.span, id.name, id.symbol_id(), init));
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

    // Strict functions have no mapped arguments object. A parameter is private
    // scratch after its sole read, even if the invocation is re-entered.
    fn scratch_parameter(
        consumed: Option<ReferenceId>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<(Ident<'a>, SymbolId)> {
        let params = ctx.ancestors().find_map(|ancestor| match ancestor {
            Ancestor::FunctionBody(function) => Some(function.params()),
            Ancestor::ArrowFunctionExpressionBody(arrow) => Some(arrow.params()),
            _ => None,
        })?;
        if !ctx.current_scope_flags().is_strict_mode() || !params.is_simple_parameter_list() {
            return None;
        }
        let scoping = ctx.scoping();
        params.items.iter().rev().find_map(|param| {
            let id = param.pattern.get_binding_identifier()?;
            let symbol = id.symbol_id();
            (scoping.symbol_scope_id(symbol) == ctx.current_scope_id()
                && scoping.symbol_redeclarations(symbol).is_empty()
                && (scoping.get_resolved_reference_ids(symbol).is_empty()
                    || consumed
                        .is_some_and(|id| scoping.get_resolved_reference_ids(symbol) == [id]))
                && !ctx.state.symbols.is_implicitly_observable(symbol))
            .then_some((id.name, symbol))
        })
    }

    fn promotable_iife_body<'b>(
        statements: &'b mut [Statement<'a>],
        scope_id: ScopeId,
        ctx: &TraverseCtx<'a>,
    ) -> Option<PromotableBody<'a, 'b>> {
        const MAX_LOCALS: usize = 3;
        let (Statement::ReturnStatement(ret), prefix) = statements.split_last_mut()? else {
            return None;
        };
        let result = ret.argument.as_mut()?;
        let (decl, effect) = match prefix {
            [Statement::VariableDeclaration(decl)] => (decl, None),
            [Statement::VariableDeclaration(decl), Statement::ExpressionStatement(stmt)] => {
                (decl, Some(&mut stmt.expression))
            }
            _ => return None,
        };
        if decl.kind.is_using() || decl.declarations.len() > MAX_LOCALS {
            return None;
        }
        if ctx.current_scope_id() == ctx.state.body_frames.last().scope_id
            && decl.declarations.iter().any(|local| local.init.is_none())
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
        let mut check = IifeScopeCheck { reject_classes: true, ..IifeScopeCheck::default() };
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
        (!check.unsafe_to_move).then_some(PromotableBody {
            locals: &mut decl.declarations,
            effect,
            result,
        })
    }

    /// Both operands are read before coercion. Keep any effects on the left,
    /// then read the resulting binding again. `(a => a * a)(x = f())` becomes
    /// `(x = f()) * x`.
    fn inline_consecutive_iife_argument(
        result: &mut Expression<'a>,
        is_arrow: bool,
        param: &BindingIdentifier<'a>,
        argument: &mut Argument<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let Expression::BinaryExpression(binary) = result else { return None };
        let binary = binary.as_mut();
        let (Expression::Identifier(left), Expression::Identifier(right)) =
            (&binary.left, &mut binary.right)
        else {
            return None;
        };
        let scoping = ctx.scoping();
        if scoping.get_reference(left.reference_id()).symbol_id() != Some(param.symbol_id())
            || scoping.get_reference(right.reference_id()).symbol_id() != Some(param.symbol_id())
        {
            return None;
        }

        let value = match argument.to_expression() {
            Expression::SequenceExpression(seq) => Self::last_expression_in_sequence(seq)?,
            value => value,
        };
        if let Expression::ThisExpression(this) = value {
            let this = Expression::new_this_expression(this.span, ctx);
            ctx.replace_expression(&mut binary.right, this);
        } else {
            let ident = match value {
                Expression::Identifier(ident) => ident,
                Expression::AssignmentExpression(assign) if assign.operator.is_assign() => {
                    let AssignmentTarget::AssignmentTargetIdentifier(ident) = &assign.left else {
                        return None;
                    };
                    ident
                }
                _ => return None,
            };
            let binding = Self::collapsible_local(ident, ctx)?;
            if is_arrow {
                if !Self::should_reuse_iife_argument(param, ident.name, binding, 2, ctx) {
                    return None;
                }
            } else if ident.name.len() > "var t=;".len() + 2 {
                // A temporary costs a declaration and two reads of its mangled name.
                return None;
            }
            ctx.replace_identifier_read(right, ident.name, binding);
        }
        ctx.replace_expression(&mut binary.left, argument.to_expression_mut().take_in(ctx));
        Some(result.take_in(ctx))
    }

    fn should_reuse_iife_argument(
        param: &BindingIdentifier<'a>,
        name: Ident<'a>,
        binding: SymbolId,
        reads: usize,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        let mut cost = InlineCost::default();
        cost.add_binding(param.name.len(), name.len(), reads);
        cost.shrinks_iife(true) && !Self::keep_single_use_initializer(binding, ctx)
    }

    /// Leave a single-use initializer available for statement-level inlining.
    fn keep_single_use_initializer(binding: SymbolId, ctx: &TraverseCtx<'a>) -> bool {
        let references = ctx.state.symbols.references(binding);
        references.has_single_read()
            && !references.has_writes()
            && ctx.scoping().symbol_scope_id(binding) == ctx.current_scope_id()
            && !ctx.state.symbols.is_implicitly_observable(binding)
            && ctx.state.symbols.value(binding).is_some()
    }

    fn stable_iife_argument(
        argument: &Argument<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<(Ident<'a>, SymbolId)> {
        let (name, symbol) = Self::stable_argument_binding(argument, ctx)?;
        (ctx.scoping().symbol_scope_id(symbol) == ctx.current_scope_id()).then_some((name, symbol))
    }

    // A loop counter updated only in the for-header is stable through
    // calls in the body, including getters invoked before an argument read.
    fn is_loop_counter(symbol: SymbolId, ctx: &TraverseCtx<'a>) -> bool {
        let scoping = ctx.scoping();
        let scope = scoping.symbol_scope_id(symbol);
        if !scoping.symbol_flags(symbol).is_block_scoped()
            || scoping.scope_flags(scope).contains_direct_eval()
            || !scoping.symbol_redeclarations(symbol).is_empty()
        {
            return false;
        }
        let Some(Ancestor::ForStatementBody(parent)) = ctx.ancestors().find(|parent| {
            parent.is_function_body()
                || parent.is_arrow_function_expression()
                || matches!(parent, Ancestor::ForStatementBody(_))
        }) else {
            return false;
        };
        let Some(Expression::UpdateExpression(update)) = parent.update() else { return false };
        let SimpleAssignmentTarget::AssignmentTargetIdentifier(index) = &update.argument else {
            return false;
        };
        parent.scope_id().get() == Some(scope)
            && scoping.get_reference(index.reference_id()).symbol_id() == Some(symbol)
            && scoping
                .get_resolved_reference_ids(symbol)
                .iter()
                .all(|&id| id == index.reference_id() || !scoping.get_reference(id).is_write())
    }

    fn stable_repeated_argument(
        argument: &Argument<'a>,
        multiple: bool,
        ctx: &TraverseCtx<'a>,
    ) -> Option<(Ident<'a>, SymbolId)> {
        if multiple && let Some(binding) = Self::stable_block_argument(argument, true, ctx) {
            return Some(binding);
        }
        let Argument::Identifier(id) = argument else { return None };
        let scoping = ctx.scoping();
        let symbol = scoping.get_reference(id.reference_id()).symbol_id()?;
        if !Self::is_stable_binding(symbol, ctx) {
            return None;
        }
        // An enclosing parameter is initialized before its body runs. A captured
        // var shares its symbol flags but can still change at its initializer.
        (Self::is_initialized_local(symbol, ctx)
            || (scoping.symbol_flags(symbol).is_function_scoped_declaration()
                && ctx
                    .ancestors()
                    .filter_map(|ancestor| match ancestor {
                        Ancestor::FunctionBody(f) => Some(f.params()),
                        Ancestor::ArrowFunctionExpressionBody(f) => Some(f.params()),
                        _ => None,
                    })
                    .flat_map(|params| params.iter_bindings())
                    .any(|p| p.any_binding_identifiers(&mut |id| id.symbol_id() == symbol))))
        .then_some((id.name, symbol))
    }

    fn stable_block_argument(
        argument: &Argument<'a>,
        multiple: bool,
        ctx: &TraverseCtx<'a>,
    ) -> Option<(Ident<'a>, SymbolId)> {
        let body = ctx.state.body_frames.last().scope_id;
        if body == ctx.current_scope_id() {
            let (name, symbol) = Self::stable_iife_argument(argument, ctx)?;
            return (multiple
                || (ctx.current_scope_flags().is_strict_mode()
                    && Self::is_initialized_local(symbol, ctx)))
            .then_some((name, symbol));
        }
        let Argument::Identifier(id) = argument else { return None };
        let scoping = ctx.scoping();
        let symbol = scoping.get_reference(id.reference_id()).symbol_id()?;
        if !ctx.current_scope_flags().is_strict_mode() {
            return None;
        }
        if Self::is_loop_counter(symbol, ctx) {
            return (multiple || Self::is_initialized_local(symbol, ctx))
                .then_some((id.name, symbol));
        }
        if !Self::is_stable_binding(symbol, ctx) {
            return None;
        }
        // A single read can reuse a var from the executing function even
        // when its initializer is inside a block. Field initializers may run later.
        (Self::is_initialized_local(symbol, ctx)
            || (!multiple
                && scoping.symbol_flags(symbol).is_function_scoped_declaration()
                && scoping.symbol_scope_id(symbol) == body
                && scoping.scope_flags(body).is_function()
                && body == ctx.current_hoist_scope_id()
                && !ctx.ancestors().take_while(|a| !a.is_function_body()).any(Ancestor::is_class)))
        .then_some((id.name, symbol))
    }

    // A fresh function inherits the built-in bind and call. Combining the two
    // argument lists preserves their evaluation order, including the receiver.
    fn fold_immediate_bind(call: &mut CallExpression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::CallExpression(bind) = &mut call.callee else { return };
        let bind = &mut **bind;
        let Expression::StaticMemberExpression(member) = &mut bind.callee else { return };
        if member.property.name != "bind"
            || !matches!(
                member.object,
                Expression::FunctionExpression(_) | Expression::ArrowFunctionExpression(_)
            )
            || member.optional
            || bind.optional
            || call.optional
            || bind.arguments.is_empty()
            || bind.arguments.iter().chain(&call.arguments).any(Argument::is_spread)
            || ctx.is_tree_shake_only()
            || ctx.state.is_no_inline(bind.span)
            || ctx.state.is_no_inline(call.span)
            || ((bind.pure || call.pure) && ctx.annotations())
            || !ctx.options().treeshake.manual_pure_functions.is_empty()
        {
            return;
        }
        member.property.name = oxc_str::static_ident!("call");
        bind.arguments.append(&mut call.arguments);
        call.arguments = bind.arguments.take_in(ctx);
        let callee = bind.callee.take_in(ctx);
        ctx.replace_expression(&mut call.callee, callee);
    }

    fn take_explicit_receiver_result(
        call: &mut CallExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        const MAX_ARGUMENTS: usize = 16;
        let Expression::StaticMemberExpression(member) = &mut call.callee else { return None };
        if member.property.name != "call"
            || member.optional
            || call.optional
            || !matches!(member.object, Expression::FunctionExpression(_))
            || ctx.is_tree_shake_only()
            || ctx.state.is_no_inline(call.span)
            || (call.pure && ctx.annotations())
            || !ctx.options().treeshake.manual_pure_functions.is_empty()
        {
            return None;
        }
        let IifeCallee {
            params,
            scope_id,
            async_or_generator: false,
            body: IifeBody::Return(body),
        } = Self::iife_callee(&mut member.object, ctx)?
        else {
            return None;
        };
        let flags = ctx.scoping().scope_flags(scope_id);
        // Sloppy calls can box or replace the receiver, and mapped arguments
        // can change a parameter without an explicit write to its binding.
        if !flags.is_strict_mode()
            || flags.contains_direct_eval()
            || !ctx.current_scope_flags().is_strict_mode()
            || ctx.current_scope_flags().contains_direct_eval()
            || ctx.state.body_frames.last().scope_id != ctx.current_scope_id()
            || !params.is_simple_parameter_list()
            || params.items.len() + 1 != call.arguments.len()
            || Self::is_script_root_scope(ctx)
            || call.arguments.len() > MAX_ARGUMENTS
            || !call.arguments.iter().all(|arg| {
                !arg.is_spread()
                    && (Self::is_reorderable_literal(arg)
                        || Self::stable_iife_argument(arg, ctx).is_some())
            })
        {
            return None;
        }

        // Plan every move before editing. Only accept reads, so no substitution
        // crosses a scope or creates a write, direct eval or method call.
        let mut slots = [const { None }; MAX_ARGUMENTS];
        collect_call_reads(body, params, &mut slots, ctx)?;
        for (slot, arg) in slots.into_iter().zip(&mut call.arguments) {
            if let Some(slot) = slot {
                ctx.replace_expression(slot, arg.to_expression_mut().take_in(ctx));
            }
        }
        ctx.dissolve_iife_scope(scope_id);
        Some(body.take_in(ctx))
    }

    pub(super) fn substitute_iife_call(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::CallExpression(call) = expr else { return };
        Self::fold_immediate_bind(call, ctx);
        let result = if matches!(call.callee, Expression::StaticMemberExpression(_)) {
            Self::take_explicit_receiver_result(call, ctx)
        } else {
            Self::take_iife_result(call, ctx)
        };
        let Some(result) = result else { return };
        let replacement = Self::prepend_iife_argument_effects(call, result, ctx);
        ctx.replace_expression(expr, replacement);
    }

    /// Take the result only after checking that the wrapper can be removed.
    /// The caller preserves the effects of any arguments we leave behind.
    fn take_iife_result(
        call: &mut CallExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let IifeCallee { params, scope_id, async_or_generator, body } =
            Self::iife_callee(&mut call.callee, ctx)?;
        let span = call.span;
        if ctx.state.is_no_inline(span) {
            return None;
        }
        let (body_expr, expr_stmt_span) = match body {
            IifeBody::Return(result) => (result, None),
            IifeBody::Effect(effect, span) => (effect, Some(span)),
            IifeBody::Block([Statement::IfStatement(guard)]) => {
                let guard = &mut **guard;
                let Statement::ReturnStatement(ret) = &mut guard.consequent else { return None };
                let value = ret.argument.as_mut()?;
                let flags = ctx.scoping().scope_flags(scope_id);
                if !matches!(ctx.parent(), Ancestor::VariableDeclaratorInit(_))
                    || guard.alternate.is_some()
                    || async_or_generator
                    || flags.contains_direct_eval()
                    || ctx.is_tree_shake_only()
                    || (call.pure && ctx.annotations())
                    || !params.is_simple_parameter_list()
                    || call.arguments.iter().any(Argument::is_spread)
                {
                    return None;
                }
                if !flags.is_arrow() {
                    let mut check = IifeScopeCheck::default();
                    check.visit_expression(&guard.test);
                    check.visit_expression(value);
                    if check.unsafe_to_move {
                        return None;
                    }
                }
                // Falling through returns undefined even when the test is another falsy value.
                let mut result = Expression::new_conditional_expression(
                    guard.span,
                    guard.test.take_in(ctx),
                    value.take_in(ctx),
                    Expression::new_void_0(span, ctx),
                    ctx,
                );
                if !Self::inline_iife_arguments(
                    params,
                    &mut call.arguments,
                    &mut result,
                    flags,
                    false,
                    ctx,
                ) {
                    let Expression::ConditionalExpression(mut cond) = result else {
                        unreachable!()
                    };
                    guard.test = cond.test.take_in(ctx);
                    *value = cond.consequent.take_in(ctx);
                    return None;
                }
                ctx.dissolve_iife_scope(scope_id);
                return Some(result);
            }
            IifeBody::Block(_) => return None,
            IifeBody::Empty => {
                // Even an empty body can run parameter initializers or destructuring.
                if params
                    .rest
                    .as_ref()
                    .is_some_and(|rest| !rest.rest.argument.is_binding_identifier())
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
            }
        };

        let is_pure = call.pure && ctx.annotations();
        if is_pure && Self::is_expression_result_unused(ctx) {
            return Some(Expression::new_void_0(span, ctx));
        }

        if ctx.is_tree_shake_only()
            || async_or_generator
            || call.arguments.iter().any(Argument::is_spread)
        {
            return None;
        }
        if let Some(rest) = &params.rest {
            // Rest creates a fresh array after evaluating every argument. Its
            // length needs no allocation when parameter binding runs no code.
            let BindingPattern::BindingIdentifier(id) = &rest.rest.argument else { return None };
            let Expression::StaticMemberExpression(member) = body_expr else { return None };
            let Expression::Identifier(object) = &member.object else { return None };
            if expr_stmt_span.is_some()
                || member.property.name != "length"
                || ctx.scoping().get_reference(object.reference_id()).symbol_id()
                    != Some(id.symbol_id())
                || params
                    .items
                    .iter()
                    .any(|p| !p.pattern.is_binding_identifier() || p.initializer.is_some())
            {
                return None;
            }
            let len =
                u32::try_from(call.arguments.len().saturating_sub(params.items.len())).ok()?;
            return Some(Expression::new_numeric_literal(span, f64::from(len), None, ctx));
        }
        let flags = ctx.scoping().scope_flags(scope_id);
        // Sloppy eval can declare `var` in the arrow's own scope. Moving it to
        // the caller could conflict with a lexical binding there.
        if flags.contains_direct_eval()
            && (!flags.is_arrow()
                || !flags.is_strict_mode()
                || params.has_parameter()
                || !call.arguments.is_empty())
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
            if !params.is_simple_parameter_list() {
                if !flags.is_arrow() && !flags.is_strict_mode() {
                    return None;
                }
                if expr_stmt_span.is_none()
                    && let [param] = params.items.as_mut_slice()
                    && param.pattern.is_binding_identifier()
                    && Self::is_sole_iife_parameter_read(body_expr, param, ctx.scoping())
                    && let Some(init) = &mut param.initializer
                    && !init.is_anonymous_function_definition()
                    && args
                        .first()
                        .is_none_or(|arg| arg.to_expression().value_type(ctx).is_undefined())
                {
                    let mut check =
                        IifeScopeCheck { is_arrow: flags.is_arrow(), ..IifeScopeCheck::default() };
                    check.visit_expression(init);
                    if !check.unsafe_to_move {
                        ctx.dissolve_iife_scope(scope_id);
                        return Some(init.as_mut().take_in(ctx));
                    }
                }
                if !Self::can_drop_iife_defaults(params, args, ctx) {
                    return None;
                }
                // A skipped initializer may be the last read of an earlier parameter.
                for param in &mut params.items {
                    if let Some(init) = param.initializer.take() {
                        ctx.drop_expression(&init);
                    }
                }
                ctx.notice_change();
            }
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
            match &mut body {
                Expression::CallExpression(inner) if !inner.pure => {
                    inner.pure = true;
                    inner.set_node_id(call.node_id());
                }
                Expression::NewExpression(new) if !new.pure => {
                    new.pure = true;
                    new.set_node_id(call.node_id());
                }
                _ => {}
            }
        }
        ctx.dissolve_iife_scope(scope_id);
        Some(if let Some(span) = expr_stmt_span {
            Self::join_sequence(span, body, Expression::new_void_0(call.span, ctx), ctx)
        } else {
            body
        })
    }

    fn can_drop_iife_defaults(
        params: &FormalParameters<'a>,
        args: &[Argument<'a>],
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        params.items.iter().enumerate().all(|(index, param)| {
            let BindingPattern::BindingIdentifier(id) = &param.pattern else { return false };
            let Some(init) = &param.initializer else { return true };
            // A defined argument skips the initializer. Otherwise its value must
            // already have been propagated and its evaluation must be dispensable.
            args.get(index).is_some_and(|arg| {
                !matches!(
                    arg.to_expression().value_type(ctx),
                    ValueType::Undetermined | ValueType::Undefined
                )
            }) || (ctx.symbol_has_no_live_references(id.symbol_id())
                && !init.may_have_side_effects(ctx))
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

    fn is_sole_iife_parameter_read(
        expr: &Expression<'a>,
        param: &FormalParameter<'a>,
        scoping: &Scoping,
    ) -> bool {
        let Expression::Identifier(ident) = expr else { return false };
        let BindingPattern::BindingIdentifier(id) = &param.pattern else { unreachable!() };
        scoping.get_resolved_reference_ids(id.symbol_id()) == [ident.reference_id()]
            && scoping.symbol_redeclarations(id.symbol_id()).is_empty()
    }

    fn inline_iife_arguments(
        params: &FormalParameters<'a>,
        arguments: &mut [Argument<'a>],
        body: &mut Expression<'a>,
        flags: ScopeFlags,
        is_pure: bool,
        ctx: &mut TraverseCtx<'a>,
    ) -> bool {
        let scoping = ctx.scoping();
        if let Expression::AssignmentExpression(assign) = body
            && assign.operator.is_assign()
            && !is_pure
            && (flags.is_arrow() || flags.is_strict_mode())
            && let [target, value] = params.items.as_slice()
            && let [object_arg, value_arg] = arguments
            && Self::is_sole_iife_parameter_read(&assign.right, value, scoping)
            && let AssignmentTarget::StaticMemberExpression(member) = &mut assign.left
            && Self::is_sole_iife_parameter_read(&member.object, target, scoping)
        {
            ctx.replace_static_write_object(member, object_arg.to_expression_mut().take_in(ctx));
            ctx.replace_expression(&mut assign.right, value_arg.to_expression_mut().take_in(ctx));
            return true;
        }

        let multiple = params.items.len() > 1 || arguments.len() > 1;
        let mut cost = InlineCost::default();
        let mut reads = ArenaVec::new_in(ctx);
        let mut planned = false;
        let mut nested = false;
        let mut live_params = params
            .items
            .iter()
            .enumerate()
            .filter_map(|(index, param)| {
                let BindingPattern::BindingIdentifier(id) = &param.pattern else { unreachable!() };
                let symbol_id = id.symbol_id();
                (!ctx.symbol_has_no_live_references(symbol_id)).then_some((index, id))
            })
            .peekable();
        while let Some((index, id)) = live_params.next() {
            let symbol_id = id.symbol_id();
            if (!flags.is_arrow() && !flags.is_strict_mode())
                || !scoping.symbol_redeclarations(symbol_id).is_empty()
            {
                return false;
            }
            let ids = scoping.get_resolved_reference_ids(symbol_id);
            let argument = arguments.get(index);
            if !multiple && argument.is_none() {
                return false;
            }
            // Stable bindings can be read after the other arguments have run.
            // Leave unused arguments in place for prepend_iife_argument_effects.
            if let Some(argument @ Argument::Identifier(_)) = argument
                && flags.is_strict_mode()
                && !is_pure
                && ctx.options().treeshake.manual_pure_functions.is_empty()
                && !scoping.scope_flags(ctx.current_scope_id()).contains_direct_eval()
                && let Some((name, binding)) = (if ids.len() > 1 {
                    Self::stable_repeated_argument(argument, multiple, ctx)
                } else {
                    Self::stable_block_argument(argument, multiple, ctx)
                })
                && (ids.len() == 1 || !Self::keep_single_use_initializer(binding, ctx))
                && scoping.get_resolved_references(symbol_id).all(|reference| {
                    reference.is_read()
                        && !reference.is_write()
                        && !reference.flags().is_member_write_target()
                        && !Self::read_crosses_function_boundary(
                            reference.scope_id(),
                            scoping.symbol_scope_id(symbol_id),
                            ctx,
                        )
                })
            {
                cost.add_binding(id.name.len(), name.len(), ids.len());
                reads.extend(ids.iter().map(|&id| (id, index)));
                continue;
            }
            let &[reference_id] = ids else {
                return false;
            };
            let reference = scoping.get_reference(reference_id);
            if !reference.is_read() || reference.is_write() {
                return false;
            }
            if Self::read_crosses_function_boundary(
                reference.scope_id(),
                scoping.symbol_scope_id(symbol_id),
                ctx,
            ) {
                // A primitive literal has no binding to shadow and no evaluation
                // effects to defer until the closure runs.
                if !argument.is_some_and(Self::is_reorderable_literal)
                    || !matches!(
                        body,
                        Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_)
                    )
                    || Self::would_infer_argument_name(body, ctx)
                {
                    return false;
                }
                nested = true;
            }
            if planned || argument.is_none_or(Self::is_reorderable_literal) {
                reads.push((reference_id, index));
                continue;
            }

            if is_pure {
                return false;
            }
            if !reads.is_empty() || live_params.peek().is_some() {
                if !flags.is_strict_mode()
                    || !ctx.options().treeshake.manual_pure_functions.is_empty()
                    || !Self::can_move_iife_arguments(params, arguments, body, ctx)
                {
                    return false;
                }
                planned = true;
                reads.push((reference_id, index));
                continue;
            }
            if !arguments[index + 1..].iter().all(Self::is_reorderable_literal) {
                return false;
            }
            let Some(slot) = Self::first_iife_read_mut(body, reference_id, &arguments[index], ctx)
            else {
                return false;
            };
            ctx.replace_expression(slot, arguments[index].to_expression_mut().take_in(ctx));
            return true;
        }

        if reads.is_empty() {
            return true;
        }
        if cost.has_bindings() {
            if !cost.shrinks_iife(flags.is_arrow()) {
                return false;
            }
            // A class can shadow the argument name or defer a read to instance creation.
            let mut check = IifeScopeCheck {
                is_arrow: flags.is_arrow(),
                reject_classes: true,
                ..IifeScopeCheck::default()
            };
            check.visit_expression(body);
            if check.unsafe_to_move {
                return false;
            }
        }
        reads.sort_unstable_by_key(|&(reference_id, _)| reference_id);
        let mut visit_reads = |arguments: Option<&mut [Argument<'a>]>| {
            let mut inliner = IifeArgumentInliner {
                nested,
                reads: &reads,
                remaining: reads.len(),
                arguments,
                ctx,
            };
            inliner.visit_expression(body);
            inliner.remaining == 0
        };
        // Check all slots before changing any of them.
        (reads.len() == 1 || visit_reads(None)) && visit_reads(Some(arguments))
    }

    fn first_iife_read_mut<'b>(
        mut expr: &'b mut Expression<'a>,
        reference_id: ReferenceId,
        argument: &Argument<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<&'b mut Expression<'a>> {
        loop {
            expr = match expr {
                Expression::ClassExpression(class)
                    if class.id.is_none()
                        && class.decorators.is_empty()
                        && class.body.body.is_empty()
                        && ctx.current_scope_flags().is_strict_mode()
                        && class
                            .heritage
                            .as_ref()
                            .is_some_and(|h| h.expression.is_identifier_reference()) =>
                {
                    &mut class.heritage.as_mut()?.expression
                }
                Expression::ObjectExpression(object) => {
                    let mut properties = object.properties.iter_mut();
                    loop {
                        let ObjectPropertyKind::ObjectProperty(prop) = properties.next()? else {
                            return None;
                        };
                        if prop.key.is_computed() {
                            return None;
                        }
                        // Even a side-effect-free read can observe a write by the argument.
                        if Self::is_pure_primitive_literal(&prop.value)
                            || prop.value.is_no_substitution_template()
                        {
                            continue;
                        }
                        if let Expression::Identifier(id) = &prop.value {
                            // A property initializer would give an anonymous function a name.
                            if id.reference_id() != reference_id
                                || argument.to_expression().is_anonymous_function_definition()
                            {
                                return None;
                            }
                            Self::expand_object_shorthand(prop, ctx);
                            return Some(&mut prop.value);
                        }
                        break &mut prop.value;
                    }
                }
                Expression::BinaryExpression(binary) => &mut binary.left,
                Expression::LogicalExpression(logical) => &mut logical.left,
                Expression::ConditionalExpression(conditional) => &mut conditional.test,
                Expression::SequenceExpression(sequence) => sequence.expressions.first_mut()?,
                Expression::UnaryExpression(unary) if !unary.operator.is_delete() => {
                    if unary.operator.is_typeof() {
                        // Moving an unresolved name under typeof would suppress a ReferenceError.
                        if !unary.argument.is_identifier_reference()
                            || ctx
                                .ancestor_scopes()
                                .any(|scope| ctx.scoping().scope_flags(scope).is_with())
                        {
                            return None;
                        }
                        Self::stable_argument_binding(argument, ctx)?;
                    }
                    &mut unary.argument
                }
                Expression::StaticMemberExpression(member) => &mut member.object,
                Expression::ComputedMemberExpression(member) => &mut member.object,
                Expression::PrivateFieldExpression(member) => &mut member.object,
                Expression::CallExpression(call)
                    if !(call.pure && ctx.annotations())
                        && ctx.options().treeshake.manual_pure_functions.is_empty() =>
                {
                    if !call.callee.is_identifier_reference() {
                        &mut call.callee
                    } else if !call.optional && Self::is_stable_callee(&call.callee, ctx) {
                        // A stable binding lookup cannot observe argument effects.
                        call.arguments.first_mut()?.as_expression_mut()?
                    } else {
                        return None;
                    }
                }
                _ => return None,
            };
            if let Expression::Identifier(ident) = expr {
                return (ident.reference_id() == reference_id).then_some(expr);
            }
        }
    }

    pub(super) fn take_iife_block(
        stmt: &mut Statement<'a>,
        destination: ScopeId,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Statement<'a>> {
        let (expr, returned) = match stmt {
            Statement::ExpressionStatement(stmt) => (&mut stmt.expression, false),
            Statement::ReturnStatement(stmt) => (stmt.argument.as_mut()?, true),
            _ => return None,
        };
        if returned && let Expression::LogicalExpression(logical) = expr {
            // On the short-circuit path the result is the left value itself. A local
            // can be read again because ToBoolean cannot run user code.
            let logical = &mut **logical;
            let Expression::Identifier(id) = &logical.left else { return None };
            if !matches!(logical.right, Expression::CallExpression(_))
                || logical.operator.is_coalesce()
                || !ctx.current_scope_flags().is_strict_mode()
            {
                return None;
            }
            let symbol = ctx.scoping().get_reference(id.reference_id()).symbol_id()?;
            if ctx.scoping().symbol_scope_id(symbol) != destination {
                return None;
            }
            let block = Self::take_return_arm(&mut logical.right, destination, ctx)?;
            let value = ctx.new_read_identifier(id.span, id.name, Some(symbol));
            let short = Statement::new_return_statement(id.span, Some(value), ctx);
            let mut test = logical.left.take_in(ctx);
            if logical.operator.is_and() {
                test = Expression::new_unary_expression(
                    test.span(),
                    UnaryOperator::LogicalNot,
                    test,
                    ctx,
                );
            }
            return Some(Statement::new_if_statement(logical.span, test, short, Some(block), ctx));
        }
        if returned && let Expression::ConditionalExpression(cond) = expr {
            // Only the selected arm runs. Both arms must still exit the caller.
            let consequent = Self::take_return_arm(&mut cond.consequent, destination, ctx);
            let alternate = Self::take_return_arm(&mut cond.alternate, destination, ctx);
            if consequent.is_none() && alternate.is_none() {
                return None;
            }
            let return_value = |expr: &mut Expression<'a>| {
                Statement::new_return_statement(expr.span(), Some(expr.take_in(ctx)), ctx)
            };
            let consequent = consequent.unwrap_or_else(|| return_value(&mut cond.consequent));
            let alternate = alternate.unwrap_or_else(|| return_value(&mut cond.alternate));
            return Some(Statement::new_if_statement(
                cond.span,
                cond.test.take_in(ctx),
                consequent,
                Some(alternate),
                ctx,
            ));
        }
        if returned
            && matches!(expr, Expression::CallExpression(call) if call.callee.is_identifier_reference())
        {
            return Self::take_wrapped_result(expr, destination, ctx);
        }
        if (returned
            && matches!(expr, Expression::ArrayExpression(_) | Expression::BinaryExpression(_)))
            || (!returned && matches!(expr, Expression::AssignmentExpression(_)))
        {
            return Self::take_wrapped_result(expr, destination, ctx);
        }
        Self::take_call_block(
            expr,
            if returned { BlockResult::Return } else { BlockResult::Discard },
            destination,
            ctx,
        )
    }

    fn delayed_assignment_value<'b>(
        assign: &'b mut AssignmentExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<&'b mut Expression<'a>> {
        let Expression::CallExpression(call) = &assign.right else { return None };
        let Expression::FunctionExpression(function) = &call.callee else { return None };
        let AssignmentTarget::ComputedMemberExpression(member) = &assign.left else {
            return None;
        };
        let (Expression::Identifier(base), Expression::Identifier(key)) =
            (&member.object, &member.expression)
        else {
            return None;
        };
        let scoping = ctx.scoping();
        let array = scoping.get_reference(base.reference_id()).symbol_id()?;
        let counter = scoping.get_reference(key.reference_id()).symbol_id()?;
        // Delay the reference only when both reads are inert and stable.
        // The update runs after the assignment on every iteration.
        if !ctx.current_scope_flags().is_strict_mode()
            || ctx.current_scope_flags().contains_direct_eval()
            || !Self::is_stable_binding(array, ctx)
            || !Self::is_initialized_local(array, ctx)
            || scoping.symbol_scope_id(counter) != ctx.current_scope_id()
            || !Self::is_loop_counter(counter, ctx)
            || scoping.get_binding(function.scope_id(), base.name).is_some()
            || scoping.get_binding(function.scope_id(), key.name).is_some()
        {
            return None;
        }
        Some(&mut assign.right)
    }

    fn can_move_into_helper(expr: &Expression<'a>, scope: ScopeId, ctx: &TraverseCtx<'a>) -> bool {
        let simple = |expr: &Expression<'a>| match expr {
            Expression::Identifier(id) => !ctx.scoping().scope_has_binding(scope, id.name),
            Expression::NumericLiteral(n) if n.value.is_nan() => false,
            _ => expr.is_literal(),
        };
        if let Expression::CallExpression(call) = expr {
            call.callee.is_identifier_reference()
                && simple(&call.callee)
                && call.arguments.iter().all(|arg| arg.as_expression().is_some_and(simple))
        } else {
            simple(expr)
        }
    }

    fn save_operand(
        expr: &mut Expression<'a>,
        scope: ScopeId,
        ctx: &mut TraverseCtx<'a>,
    ) -> VariableDeclarator<'a> {
        let span = expr.span();
        let (name, symbol) = ctx.new_block_temporary(span, scope);
        let value = expr.take_in(ctx);
        *expr = ctx.new_read_identifier(span, name, Some(symbol));
        let binding =
            BindingPattern::new_binding_identifier_with_symbol_id(span, name, symbol, ctx);
        VariableDeclarator::new(span, binding, None, Some(value), false, ctx)
    }

    // A context evaluated entirely after the call can travel with the final
    // return. Reject early exits: they would bypass the surrounding expression.
    fn take_wrapped_result(
        expr: &mut Expression<'a>,
        destination: ScopeId,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Statement<'a>> {
        let returned = !matches!(expr, Expression::AssignmentExpression(_));
        let mut saved_prefix = None;
        let mut save = None;
        let (slot, right) = match expr {
            Expression::CallExpression(call) => {
                let call = &mut **call;
                let Expression::Identifier(callee) = &call.callee else { return None };
                if call.optional
                    || callee.name == "eval"
                    || (call.pure && ctx.annotations())
                    || ctx.state.is_no_inline(call.span)
                    || !ctx.current_scope_flags().is_strict_mode()
                    || ctx.current_scope_flags().contains_direct_eval()
                {
                    return None;
                }
                let [first, Argument::CallExpression(inner), tail @ ..] = call.arguments.as_slice()
                else {
                    return None;
                };
                let Expression::FunctionExpression(helper) = &inner.callee else { return None };
                let scope = helper.scope_id();
                if !Self::can_move_into_helper(&call.callee, scope, ctx)
                    || !Self::can_move_into_helper(first.as_expression()?, scope, ctx)
                    || tail.iter().any(|arg| {
                        !arg.as_expression()
                            .is_some_and(|e| Self::can_move_into_helper(e, scope, ctx))
                    })
                {
                    return None;
                }
                let (first, rest) = call.arguments.split_first_mut()?;
                saved_prefix = Some((&mut call.callee, Some(first.to_expression_mut())));
                (rest[0].to_expression_mut(), None)
            }
            Expression::AssignmentExpression(assign) if assign.operator.is_assign() => {
                (Self::delayed_assignment_value(assign, ctx)?, None)
            }
            Expression::ArrayExpression(array) => {
                let [item] = array.elements.as_mut_slice() else { return None };
                (item.as_expression_mut()?, None)
            }
            Expression::BinaryExpression(binary) => {
                let binary = &mut **binary;
                if matches!(&binary.right, Expression::CallExpression(call) if matches!(call.callee, Expression::FunctionExpression(_)))
                    && ctx.parent().is_function_body()
                    && !ctx.current_scope_flags().contains_direct_eval()
                    && !binary.left.is_anonymous_function_definition()
                {
                    // A direct argument read is complete once the prefix call returns.
                    let consumed = match &binary.left {
                        Expression::CallExpression(call) => call.arguments.iter().find_map(|arg| {
                            if let Argument::Identifier(id) = arg {
                                Some(id.reference_id())
                            } else {
                                None
                            }
                        }),
                        _ => None,
                    };
                    if let Some((name, symbol)) = Self::scratch_parameter(consumed, ctx) {
                        save = Some((&mut binary.left, name, symbol));
                    } else {
                        let Expression::CallExpression(call) = &binary.right else {
                            unreachable!()
                        };
                        let Expression::FunctionExpression(helper) = &call.callee else {
                            unreachable!()
                        };
                        if !ctx.current_scope_flags().is_strict_mode()
                            || !Self::can_move_into_helper(&binary.left, helper.scope_id(), ctx)
                        {
                            return None;
                        }
                        saved_prefix = Some((&mut binary.left, None));
                    }
                    (&mut binary.right, None)
                } else {
                    (&mut binary.left, Some(&binary.right))
                }
            }
            _ => return None,
        };
        let Expression::CallExpression(call) = slot else { return None };
        let Expression::FunctionExpression(function) = &call.callee else { return None };
        if saved_prefix.is_some()
            && (!ctx.supports_feature(ESFeature::ES2015BlockScoping)
                || !ctx.options().treeshake.manual_pure_functions.is_empty())
        {
            return None;
        }
        let (last_stmt, prefix) = function.body.as_ref()?.statements.split_last()?;
        let saved_result = match last_stmt {
            Statement::TryStatement(stmt) if prefix.is_empty() => {
                Some(Self::finally_result_parameter(function, stmt, ctx)?)
            }
            Statement::ReturnStatement(ret)
                if matches!(ret.argument.as_ref()?, Expression::ConditionalExpression(_))
                    || prefix.iter().any(|stmt| {
                        stmt.is_iteration_statement() || matches!(stmt, Statement::IfStatement(_))
                    }) =>
            {
                None
            }
            _ => return None,
        };
        if let Some(right) = right {
            if let Expression::Identifier(id) = right {
                if ctx.scoping().get_binding(function.scope_id(), id.name).is_some() {
                    return None;
                }
            } else if !right.is_literal() {
                return None;
            }
        }
        if let Some((_, name, _)) = &save
            && ctx.scoping().get_binding(function.scope_id(), *name).is_some()
        {
            return None;
        }
        let mut block = Self::take_call_block(
            slot,
            if saved_result.is_some() { BlockResult::Return } else { BlockResult::Discard },
            destination,
            ctx,
        )?;
        let Statement::BlockStatement(outer) = &mut block else { unreachable!() };
        let parameter_scope = outer.scope_id();
        let mut body = &mut **outer;
        if matches!(body.body.last(), Some(Statement::BlockStatement(_))) {
            let Some(Statement::BlockStatement(inner)) = body.body.last_mut() else {
                unreachable!()
            };
            body = inner;
        }
        let body_scope = body.scope_id();
        let (last, preceding) = body.body.split_last_mut().unwrap();
        let result = if let Some(symbol) = saved_result {
            Self::save_finally_result(preceding, symbol, body_scope, ctx)
        } else {
            let Statement::ExpressionStatement(value) = last else { unreachable!() };
            value.expression.take_in(ctx)
        };
        ctx.replace_expression(slot, result);
        // Snapshot the callee before the first argument, even for a global
        // identifier. Either argument can replace it before the final call.
        let declarations = saved_prefix.map(|(first, second)| {
            let old = ctx.current_scope_id();
            ctx.set_current_scope_id(body_scope);
            let mut vars = ArenaVec::with_capacity_in(1 + usize::from(second.is_some()), ctx);
            vars.push(Self::save_operand(first, parameter_scope, ctx));
            if let Some(second) = second {
                vars.push(Self::save_operand(second, parameter_scope, ctx));
            }
            ctx.set_current_scope_id(old);
            vars
        });
        let before = save.map(|(left, name, symbol)| {
            let span = left.span();
            let value = left.take_in(ctx);
            *left = ctx.new_read_identifier(span, name, Some(symbol));
            let store = ctx.new_local_assignment(span, name, symbol, value);
            Statement::new_expression_statement(span, store, ctx)
        });
        if returned {
            *last = Statement::new_return_statement(expr.span(), Some(expr.take_in(ctx)), ctx);
        } else {
            *last = Statement::new_expression_statement(expr.span(), expr.take_in(ctx), ctx);
        }
        if let Some(vars) = declarations {
            let decl = Statement::new_variable_declaration(
                outer.span,
                VariableDeclarationKind::Let,
                vars,
                false,
                ctx,
            );
            outer.body.insert(0, decl);
        }
        if let Some(before) = before {
            let span = block.span();
            let stmts = ArenaVec::from_array_in([before, block], ctx);
            let scope = ctx.insert_scope_below_statements(&stmts, ScopeFlags::empty());
            return Some(Statement::new_block_statement_with_scope_id(span, stmts, scope, ctx));
        }
        Some(block)
    }

    fn save_finally_result(
        preceding: &mut [Statement<'a>],
        symbol: SymbolId,
        body_scope: ScopeId,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        // The fallthrough return appended by take_call_block is the continuation.
        let Some(Statement::TryStatement(stmt)) = preceding.last_mut() else { unreachable!() };
        let try_scope = stmt.block.scope_id();
        let [exit] = stmt.block.body.as_mut_slice() else { unreachable!() };
        let name = ctx.scoping().symbol_ident(symbol).clone_in(ctx.allocator());
        let span = exit.span();
        let scope = ctx.current_scope_id();
        ctx.set_current_scope_id(try_scope);
        exits::store_return(exit, name, symbol, exits::ExitAction::Store, ctx);
        ctx.set_current_scope_id(body_scope);
        let read = ctx.new_read_identifier(span, name, Some(symbol));
        ctx.set_current_scope_id(scope);
        read
    }

    // Reuse a parameter only if neither cleanup nor a closure can observe
    // the saved return value. A throwing finalizer skips the continuation.
    fn finally_result_parameter(
        function: &Function<'a>,
        stmt: &TryStatement<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<SymbolId> {
        let [Statement::ReturnStatement(ret)] = stmt.block.body.as_slice() else { return None };
        if stmt.handler.is_some() || ret.argument.as_ref()?.is_anonymous_function_definition() {
            return None;
        }
        let mut check = IifeScopeCheck { check_statements: true, ..IifeScopeCheck::default() };
        check.visit_statements(&stmt.finalizer.as_ref()?.body);
        if check.unsafe_to_move {
            return None;
        }
        function.params.items.iter().find_map(|param| {
            let symbol = param.pattern.get_binding_identifier()?.symbol_id();
            ctx.scoping()
                .get_resolved_reference_ids(symbol)
                .iter()
                .all(|&id| ctx.scoping().get_reference(id).scope_id() == stmt.block.scope_id())
                .then_some(symbol)
        })
    }

    fn take_return_arm(
        expr: &mut Expression<'a>,
        destination: ScopeId,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Statement<'a>> {
        // Splitting a conditional costs another return. Short arrows and
        // fallthrough bodies can grow when they also need a parameter binding.
        let Expression::CallExpression(call) = expr else { return None };
        let Expression::FunctionExpression(function) = &call.callee else { return None };
        let (last, prefix) = function.body.as_ref()?.statements.split_last()?;
        match last {
            Statement::TryStatement(_) | Statement::SwitchStatement(_) => {}
            Statement::ReturnStatement(_) | Statement::ThrowStatement(_)
                if prefix.iter().any(Statement::is_iteration_statement)
                    || (!prefix.is_empty()
                        && prefix.iter().all(|stmt| {
                            matches!(
                                stmt,
                                Statement::IfStatement(_) | Statement::ExpressionStatement(_)
                            )
                        })) => {}
            _ => return None,
        }
        Self::take_call_block(expr, BlockResult::Return, destination, ctx)
    }

    pub(super) fn inline_iife_initializer(
        decl: &mut VariableDeclarator<'a>,
        kind: VariableDeclarationKind,
        output: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Statement<'a>> {
        let init = decl.init.as_mut()?;
        let Expression::CallExpression(call) = init else { return None };
        if !matches!(
            call.callee,
            Expression::FunctionExpression(_) | Expression::ArrowFunctionExpression(_)
        ) || ctx.is_tree_shake_only()
            || !ctx.current_scope_flags().is_strict_mode()
            || ctx.current_scope_flags().contains_direct_eval()
            || !ctx.current_scope_flags().is_function()
            || !ctx.supports_feature(ESFeature::ES2015BlockScoping)
            || !ctx.options().treeshake.manual_pure_functions.is_empty()
        {
            return None;
        }
        let destination = ctx.current_scope_id();
        if kind == VariableDeclarationKind::Let
            && let BindingPattern::BindingIdentifier(id) = &decl.id
        {
            let block = Self::take_call_block(
                init,
                BlockResult::Initialize(Initializer::Binding(id.name, id.symbol_id())),
                destination,
                ctx,
            )?;
            ctx.drop_expression(init);
            decl.init = None;
            return Some(block);
        }
        Self::take_call_block(
            init,
            BlockResult::Initialize(Initializer::Temporary(output)),
            destination,
            ctx,
        )
    }

    fn take_call_block(
        expr: &mut Expression<'a>,
        result: BlockResult<'a, '_>,
        destination: ScopeId,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Statement<'a>> {
        let Expression::CallExpression(call) = expr else { return None };
        let call = &mut **call;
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
        let flags = ctx.scoping().scope_flags(scope_id);
        if !body.directives.is_empty()
            || flags.contains_direct_eval()
            || !params.is_simple_parameter_list()
        {
            return None;
        }
        let allow_returns = !matches!(result, BlockResult::Discard);
        let rewrite = result.plan(&mut body.statements, scope_id, ctx)?;
        let (last, preceding) = body.statements.split_last()?;
        let mut check = IifeScopeCheck {
            is_arrow: flags.is_arrow(),
            check_statements: true,
            allow_returns,
            ..IifeScopeCheck::default()
        };
        for stmt in preceding {
            check.visit_statement(stmt);
            if check.unsafe_to_move {
                return None;
            }
        }
        if let Statement::ReturnStatement(ret) = last {
            walk_js::walk_return_statement(&mut check, ret);
        } else {
            check.visit_statement(last);
        }
        if check.unsafe_to_move {
            return None;
        }

        let parameter_scope = if params.is_empty() && call.arguments.is_empty() {
            scope_id
        } else {
            Self::bind_iife_parameters(params, &call.arguments, body, scope_id, destination, ctx)?
        };
        let read = rewrite.apply(body, scope_id, call.span, destination, ctx);
        let mut statements = body.statements.take_in(ctx);
        ctx.dissolve_iife_scope(scope_id);
        let block = |statements, scope| {
            Statement::new_block_statement_with_scope_id(body.span, statements, scope, ctx)
        };
        if parameter_scope != scope_id {
            // Evaluate all arguments outside the body's shadowing bindings.
            statements = ArenaVec::from_array_in([block(statements, scope_id)], ctx);
        }
        // Extra arguments run between parameter initialization and the first body statement.
        if call.arguments.len() > params.items.len() {
            let extra = call.arguments.drain(params.items.len()..).map(|arg| {
                Statement::new_expression_statement(arg.span(), arg.into_expression(), ctx)
            });
            statements.splice(0..0, extra);
        }
        if !params.is_empty() {
            let mut arguments = call.arguments.drain(..);
            // A bare `let` initializes an omitted parameter to undefined on every invocation.
            let declarations = params.items.take_in(ctx).into_iter().map(|param| {
                VariableDeclarator::new(
                    param.span,
                    param.pattern,
                    None,
                    arguments.next().map(Argument::into_expression),
                    false,
                    ctx,
                )
            });
            if ctx.options().join_vars
                && let Some(Statement::VariableDeclaration(first)) = statements.first_mut()
                && first.kind == VariableDeclarationKind::Let
            {
                first.declarations.reserve_exact(declarations.len());
                first.declarations.splice(0..0, declarations);
                first.span = params.span;
            } else {
                let declaration = Statement::new_variable_declaration(
                    params.span,
                    VariableDeclarationKind::Let,
                    ArenaVec::from_iter_in(declarations, ctx),
                    false,
                    ctx,
                );
                statements.insert(0, declaration);
            }
        }
        let block = block(statements, parameter_scope);
        if let Some(read) = read {
            ctx.replace_expression(expr, read);
        }
        Some(block)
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
        if (!flags.is_arrow() && !flags.is_strict_mode())
            || scoping.scope_flags(destination).contains_direct_eval()
            || (!flags.is_strict_mode()
                && scoping
                    .scope_ancestors(destination)
                    .any(|scope| scoping.scope_flags(scope).is_with()))
            || !ctx.supports_feature(ESFeature::ES2015BlockScoping)
            || !ctx.options().treeshake.manual_pure_functions.is_empty()
            || arguments.iter().any(|arg| {
                arg.is_spread() || arg.to_expression().is_anonymous_function_definition()
            })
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
                || (check.conflicts.contains_key(&id.symbol_id())
                    && (!flags.is_strict_mode()
                        || ctx.state.symbols.references(id.symbol_id()).has_writes()))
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
                id.name = ctx.rename_local_binding(symbol_id, id.name.as_str());
                *name = id.name;
            }
            ctx.make_iife_parameter_lexical(symbol_id, parameter_scope);
        }
        Self::rename_local_references(&conflicts, &mut body.statements, ctx);
        Some(parameter_scope)
    }

    pub(super) fn rename_local_references(
        names: &ArenaHashMap<'a, SymbolId, Ident<'a>>,
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if !names.is_empty() {
            LocalReferenceRenamer { names, ctx }.visit_statements(stmts);
        }
    }

    fn iife_callee<'b>(
        callee: &'b mut Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<IifeCallee<'a, 'b>> {
        match callee {
            Expression::FunctionExpression(function) => {
                let function = &mut **function;
                let scope_id = function.scope_id();
                let block = function.body.as_deref_mut()?;
                if !block.is_empty() && !Self::is_iife_name_unused(function.id.as_ref(), ctx) {
                    return None;
                }
                let body = IifeBody::from_block(block)?;
                Some(IifeCallee {
                    params: &mut function.params,
                    scope_id,
                    async_or_generator: function.r#async || function.generator,
                    body,
                })
            }
            Expression::ArrowFunctionExpression(arrow) => {
                let arrow = &mut **arrow;
                let scope_id = arrow.scope_id();
                let body = IifeBody::from_arrow(&mut arrow.body)?;
                Some(IifeCallee {
                    params: &mut arrow.params,
                    scope_id,
                    async_or_generator: arrow.r#async,
                    body,
                })
            }
            _ => None,
        }
    }

    fn is_iife_name_unused(id: Option<&BindingIdentifier<'a>>, ctx: &TraverseCtx<'a>) -> bool {
        id.is_none_or(|id| ctx.symbol_has_no_live_references(id.symbol_id()))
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

fn collect_call_reads<'a, 'b>(
    expr: &'b mut Expression<'a>,
    params: &FormalParameters<'a>,
    slots: &mut [Option<&'b mut Expression<'a>>],
    ctx: &TraverseCtx<'a>,
) -> Option<()> {
    let index = match expr {
        Expression::ThisExpression(_) => 0,
        Expression::Identifier(id) => {
            let symbol = ctx.scoping().get_reference(id.reference_id()).symbol_id()?;
            1 + params.items.iter().position(|param| {
                param.pattern.get_binding_identifier().is_some_and(|id| id.symbol_id() == symbol)
            })?
        }
        Expression::BinaryExpression(binary) => {
            let binary = &mut **binary;
            collect_call_reads(&mut binary.left, params, slots, ctx)?;
            return collect_call_reads(&mut binary.right, params, slots, ctx);
        }
        Expression::StaticMemberExpression(member) => {
            return collect_call_reads(&mut member.object, params, slots, ctx);
        }
        _ if PeepholeOptimizations::is_pure_primitive_literal(expr) => return Some(()),
        _ => return None,
    };
    slots[index].replace(expr).is_none().then_some(())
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

struct IifeCallee<'a, 'b> {
    params: &'b mut FormalParameters<'a>,
    scope_id: ScopeId,
    async_or_generator: bool,
    body: IifeBody<'a, 'b>,
}

enum IifeBody<'a, 'b> {
    Empty,
    Return(&'b mut Expression<'a>),
    Effect(&'b mut Expression<'a>, Span),
    Block(&'b mut [Statement<'a>]),
}

impl<'a, 'b> IifeBody<'a, 'b> {
    fn from_arrow(body: &'b mut ArrowFunctionBody<'a>) -> Option<Self> {
        match body {
            ArrowFunctionBody::FunctionBody(block) => Self::from_block(block),
            body => Some(Self::Return(body.to_expression_mut())),
        }
    }

    fn from_block(body: &'b mut FunctionBody<'a>) -> Option<Self> {
        if !body.directives.is_empty() {
            return None;
        }
        match body.statements.as_mut_slice() {
            [] => Some(Self::Empty),
            statements @ ([_, _, ..] | [Statement::IfStatement(_)]) => {
                Some(Self::Block(statements))
            }
            [Statement::ExpressionStatement(stmt)] => {
                let span = stmt.span;
                Some(Self::Effect(&mut stmt.expression, span))
            }
            [Statement::ReturnStatement(stmt)] => Some(Self::Return(stmt.argument.as_mut()?)),
            _ => None,
        }
    }
}

struct PromotableBody<'a, 'b> {
    locals: &'b mut [VariableDeclarator<'a>],
    effect: Option<&'b mut Expression<'a>>,
    result: &'b mut Expression<'a>,
}

struct LocalReferenceRenamer<'a, 'b> {
    names: &'b ArenaHashMap<'a, SymbolId, Ident<'a>>,
    ctx: &'b mut TraverseCtx<'a>,
}

impl<'a> VisitJsMut<'a> for LocalReferenceRenamer<'a, '_> {
    fn visit_identifier_reference(&mut self, ident: &mut IdentifierReference<'a>) {
        if let Some(symbol_id) = self.ctx.scoping().get_reference(ident.reference_id()).symbol_id()
            && let Some(&name) = self.names.get(&symbol_id)
        {
            ident.name = name;
        }
    }

    fn visit_object_property(&mut self, property: &mut ObjectProperty<'a>) {
        walk_js_mut::walk_object_property(self, property);
        expand_renamed_shorthand(property, self.ctx);
    }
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
                self.ctx.replace_identifier_read(ident, self.name, binding);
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
        expand_renamed_shorthand(property, self.ctx);
    }
}

fn expand_renamed_shorthand<'a>(property: &mut ObjectProperty<'a>, ctx: &mut TraverseCtx<'a>) {
    if property.shorthand
        && let Expression::Identifier(ident) = &property.value
        && !property.key.is_specific_id(ident.name)
    {
        PeepholeOptimizations::expand_object_shorthand(property, ctx);
    }
}

struct IifeArgumentInliner<'a, 'b> {
    reads: &'b [(ReferenceId, usize)],
    arguments: Option<&'b mut [Argument<'a>]>,
    nested: bool,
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
                if let Some(arguments) = &mut self.arguments {
                    let index = self.reads[position].1;
                    if let Some(arg) = arguments.get_mut(index) {
                        if let Argument::Identifier(id) = arg
                            && let Some(binding) =
                                self.ctx.scoping().get_reference(id.reference_id()).symbol_id()
                        {
                            self.ctx.replace_identifier_read(ident, id.name, binding);
                        } else {
                            let value = arg.to_expression_mut().take_in(self.ctx);
                            self.ctx.replace_expression(expr, value);
                        }
                    } else {
                        let value = Expression::new_void_0(ident.span, self.ctx);
                        self.ctx.replace_expression(expr, value);
                    }
                }
                self.remaining -= 1;
            }
            return;
        }
        walk_js_mut::walk_expression(self, expr);
    }

    fn visit_call_expression(&mut self, call: &mut CallExpression<'a>) {
        let parameter = call.callee.is_identifier_reference();
        let before = self.remaining;
        self.visit_expression(&mut call.callee);
        if parameter
            && before != self.remaining
            && self.arguments.is_some()
            && PeepholeOptimizations::needs_indirect_call(&call.callee)
        {
            call.callee = PeepholeOptimizations::preserve_indirect_access(
                call.span,
                call.callee.take_in(self.ctx),
                self.ctx,
            );
        }
        self.visit_arguments(&mut call.arguments);
    }

    fn visit_unary_expression(&mut self, expr: &mut UnaryExpression<'a>) {
        if !expr.operator.is_delete() || !expr.argument.is_identifier_reference() {
            self.visit_expression(&mut expr.argument);
        }
    }

    fn visit_object_property(&mut self, property: &mut ObjectProperty<'a>) {
        let before = self.remaining;
        walk_js_mut::walk_object_property(self, property);
        if self.arguments.is_some() && property.shorthand && before != self.remaining {
            PeepholeOptimizations::expand_object_shorthand(property, self.ctx);
        }
    }

    fn visit_function(&mut self, function: &mut Function<'a>, flags: ScopeFlags) {
        if self.nested {
            walk_js_mut::walk_function(self, function, flags);
        }
    }

    fn visit_arrow_function_expression(&mut self, arrow: &mut ArrowFunctionExpression<'a>) {
        if self.nested {
            walk_js_mut::walk_arrow_function_expression(self, arrow);
        }
    }
}

#[derive(Default)]
struct IifeScopeCheck<'a, 'b> {
    pending_locals: Option<&'b [VariableDeclarator<'a>]>,
    is_arrow: bool,
    reject_classes: bool,
    check_statements: bool,
    allow_returns: bool,
    unsafe_to_move: bool,
}

impl<'a> VisitJs<'a> for IifeScopeCheck<'a, '_> {
    fn visit_statement(&mut self, stmt: &Statement<'a>) {
        if self.unsafe_to_move {
            return;
        }
        if self.check_statements
            && ((!self.allow_returns && matches!(stmt, Statement::ReturnStatement(_)))
                || matches!(
                    stmt,
                    Statement::FunctionDeclaration(_)
                        | Statement::LabeledStatement(_)
                        | Statement::WithStatement(_)
                ))
        {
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
