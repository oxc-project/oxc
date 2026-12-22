use crate::generated::ancestor::Ancestor;
use oxc_allocator::{ArenaVec, ReplaceWith};
use oxc_ast::ast::*;
use oxc_ast_visit::VisitJs;
use oxc_ecmascript::{
    GlobalContext,
    constant_evaluation::ConstantValue,
    side_effects::{MayHaveSideEffects, is_pure_global_constructor},
};
use oxc_semantic::IsGlobalReference;
use oxc_span::GetSpan;
use oxc_syntax::scope::ScopeFlags;

use super::PeepholeOptimizations;
use crate::{
    ReusableTraverseCtx, Traverse, TraverseCtx,
    minifier_traverse::traverse_mut_with_ctx,
    state::{FullMode, MinifierState, Mode},
    symbol_liveness,
    symbol_metadata::MemberWriteEffect,
};

#[derive(Default)]
pub struct NormalizeOptions {
    pub convert_while_to_fors: bool,
    pub convert_const_to_let: bool,
    pub remove_unnecessary_use_strict: bool,
}

/// Normalize AST
///
/// Make subsequent AST passes easier to analyze:
///
/// * remove `Statement::EmptyStatement`
/// * remove `ParenthesizedExpression`
/// * convert whiles to fors
/// * convert `const` to `let` for non-exported variables
/// * convert `Infinity` to `f64::INFINITY`
/// * convert `NaN` and `Number.NaN` to `f64::NaN`
/// * convert `var x; void x` to `void 0`
/// * convert `undefined` to `void 0`
/// * apply `pure` to side-effect free global constructors (e.g. `new WeakMap()`)
/// * remove unnecessary 'use strict' directive
///
/// Also
///
/// * remove `debugger` and `console.log` (optional)
///
/// <https://github.com/google/closure-compiler/blob/v20240609/src/com/google/javascript/jscomp/Normalize.java>
pub struct Normalize<M = FullMode> {
    options: NormalizeOptions,
    marker: std::marker::PhantomData<M>,
}

impl<'a, M: Mode> Normalize<M> {
    pub fn build(
        &mut self,
        program: &mut Program<'a>,
        ctx: &mut ReusableTraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        // Debug-only: remember where every reference starts, so the semantic
        // oracle can still name the span of one dropped without a helper.
        #[cfg(debug_assertions)]
        crate::semantic_oracle::record_reference_spans(program, ctx.get_mut());
        traverse_mut_with_ctx(self, program, ctx);
        ctx.get_mut().state.preserved_comments.sort_lists();
    }
}

impl<'a, M: Mode> Traverse<'a, MinifierState<'a, M>> for Normalize<M> {
    fn exit_program(
        &mut self,
        node: &mut Program<'a>,
        _ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if self.options.remove_unnecessary_use_strict && node.source_type.is_module() {
            node.directives.drain_filter(|d| d.is_use_strict());
        }
    }

    // Normalize is the only traversal that builds stable liveness metadata:
    // registered function declarations and implicitly observable bindings.
    // Each post-flush analysis derives ownership and reachability from the
    // current semantic references.
    fn enter_function(
        &mut self,
        node: &mut Function<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        symbol_liveness::register_function(node, ctx);
    }

    fn enter_variable_declaration(
        &mut self,
        node: &mut VariableDeclaration<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        symbol_liveness::register_using_declaration(node, ctx);
    }

    fn enter_export_named_declaration(
        &mut self,
        node: &mut ExportNamedDeclaration<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        symbol_liveness::register_named_export(node, ctx);
    }

    fn enter_export_declaration(
        &mut self,
        node: &mut ExportDeclaration<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        symbol_liveness::register_export_declaration(node, ctx);
    }

    fn enter_export_default_declaration(
        &mut self,
        node: &mut ExportDefaultDeclaration<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        symbol_liveness::register_default_export(node, ctx);
    }

    fn enter_statements(
        &mut self,
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        ctx.state.preserved_comments.record_list(ctx.ancestry.parent(), stmts);
    }

    fn exit_statements(
        &mut self,
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        _ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        // No console handling here: `exit_expression` has already rewritten
        // every console call (statement position included) to `void 0`.
        stmts.retain(|stmt| !matches!(stmt, Statement::EmptyStatement(_)));
    }

    fn exit_variable_declaration(
        &mut self,
        decl: &mut VariableDeclaration<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if self.options.convert_const_to_let {
            Self::convert_const_to_let(decl, ctx);
        }
    }

    fn exit_statement(
        &mut self,
        stmt: &mut Statement<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        match stmt {
            Statement::DebuggerStatement(debugger) if ctx.options().drop_debugger => {
                let new_stmt = Statement::new_empty_statement(debugger.span, ctx);
                ctx.replace_statement(stmt, new_stmt);
            }
            Statement::WhileStatement(_) if self.options.convert_while_to_fors => {
                Self::convert_while_to_for(stmt, ctx);
            }
            _ => {}
        }
    }

    fn exit_expression(
        &mut self,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if matches!(expr, Expression::ParenthesizedExpression(_)) {
            expr.replace_with(|expr| {
                let Expression::ParenthesizedExpression(paren_expr) = expr else { unreachable!() };
                ctx.state.move_comments(paren_expr.node_id(), paren_expr.expression.node_id());
                paren_expr.unbox().expression
            });
        }
        // Handled outside the match below so the replacement can go through
        // `ctx.replace_expression`, which walks the dropped call (its
        // argument subtrees may contain resolved references) into `PassChanges`.
        if ctx.options().drop_console
            && let Expression::CallExpression(call_expr) = &*expr
            && Self::is_console_call_expression(call_expr, ctx)
        {
            let new_expr = Expression::new_void_0(call_expr.span, ctx);
            ctx.replace_expression(expr, new_expr);
            return;
        }
        if ctx.options().drop_console
            && let Expression::CallExpression(call_expr) = &mut *expr
            && Self::replace_bound_console_method(call_expr, ctx)
        {
            return;
        }
        // Fold before inlining turns a binding into a value. Script globals
        // and names resolved through `with` can denote configurable properties.
        if let Expression::UnaryExpression(e) = expr
            && e.operator.is_delete()
            && let Expression::Identifier(id) = &e.argument
            && let Some(symbol) = ctx.scoping().get_reference(id.reference_id()).symbol_id()
            && ctx.scoping().symbol_scope_id(symbol) != ctx.scoping().root_scope_id()
            && !ctx
                .scoping()
                .scope_ancestors(ctx.current_scope_id())
                .any(|scope| ctx.scoping().scope_flags(scope).is_with())
        {
            let result = Expression::new_boolean_literal(e.span, false, ctx);
            ctx.replace_expression(expr, result);
            return;
        }
        if let Some(e) = match expr {
            Expression::Identifier(ident) => Self::try_compress_identifier(ident, ctx),
            Expression::UnaryExpression(e) if e.operator.is_void() => {
                Self::fold_void_ident(e, ctx);
                None
            }
            // `-1` parses as unary negation of `1`. Collapsing it into a negative
            // literal does not change the output, so do it here instead of letting
            // the loop count it as compression progress on every run.
            Expression::UnaryExpression(e)
                if e.operator == UnaryOperator::UnaryNegation
                    && let Expression::NumericLiteral(lit) = &e.argument =>
            {
                Some(ctx.value_to_expr(e.span, ConstantValue::Number(-lit.value)))
            }
            Expression::StaticMemberExpression(e) => Self::fold_number_nan_to_nan(e, ctx),
            _ => None,
        } {
            e.set_node_id(expr.node_id());
            *expr = e;
        }
    }

    fn exit_call_expression(
        &mut self,
        e: &mut CallExpression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        Self::set_no_side_effects_to_call_expr(e, ctx);
    }

    // The three hooks below seed persistent metadata with a program-wide,
    // execution-order-independent view of member writes before the fixed-point
    // loop runs. `MinifierState::should_track_member_write_effects` says when
    // any consumer is live.

    /// Covers `=` / compound / logical assignment lefts, destructuring member
    /// targets (`[o.x] = arr`), and for-in/of lefts (`for (o.x in y)`).
    fn exit_assignment_target(
        &mut self,
        node: &mut AssignmentTarget<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if !ctx.should_track_member_write_effects() {
            return;
        }
        let Some(target) = node.as_simple_assignment_target() else { return };
        // Compound and logical assignments (`o.x += 1`, `o.y ||= 2`) READ the
        // property before writing; every other position is a plain write.
        let is_read_modify = matches!(
            ctx.parent(),
            Ancestor::AssignmentExpressionLeft(e) if *e.operator() != AssignmentOperator::Assign
        );
        Self::record_simple_target_member_write_hazard(target, is_read_modify, ctx);
    }

    /// `o.x++` / `--o.x` read the property before writing.
    fn exit_update_expression(
        &mut self,
        e: &mut UpdateExpression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if !ctx.should_track_member_write_effects() {
            return;
        }
        Self::record_simple_target_member_write_hazard(
            &e.argument,
            /* is_read_modify */ true,
            ctx,
        );
    }

    /// `delete o.x` neither reads the property nor can trigger setters, so a
    /// single-level delete is harmless — but a CHAINED delete (`delete a.b.c`)
    /// reads the intermediate object `a.b`, hazarding the base `a`.
    fn exit_unary_expression(
        &mut self,
        e: &mut UnaryExpression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if !ctx.should_track_member_write_effects() {
            return;
        }
        if e.operator.is_delete()
            && let Some(member) = e.argument.get_member_expr()
        {
            // Both flags false: `delete` installs no setter, so the hazard applies
            // only when depth > 1 (the chained intermediate object).
            Self::record_member_write_hazard(
                member.object(),
                /* key_is_unsafe */ false,
                /* is_read_modify */ false,
                ctx,
            );
        }
    }

    fn exit_new_expression(
        &mut self,
        e: &mut NewExpression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        Self::set_pure_or_no_side_effects_to_new_expr(e, ctx);
    }

    fn exit_function_body(
        &mut self,
        body: &mut FunctionBody<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if self.options.remove_unnecessary_use_strict {
            Self::remove_unused_use_strict_directive(body, ctx);
        }
    }
}

impl<'a, M: Mode> Normalize<M> {
    pub fn new(options: NormalizeOptions) -> Self {
        Self { options, marker: std::marker::PhantomData }
    }

    fn is_console_call_expression(
        call_expr: &CallExpression<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        call_expr
            .callee
            .as_member_expression()
            .is_some_and(|member_expr| ctx.is_global_expr("console", member_expr.object()))
    }

    fn replace_bound_console_method(
        call_expr: &mut CallExpression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        let Some(bind_member) = call_expr.callee.as_member_expression_mut() else {
            return false;
        };
        if !bind_member.static_property_name().is_some_and(|name| name == "bind") {
            return false;
        }
        let bound_method = bind_member.object_mut();
        let Some(console_member) = bound_method.as_member_expression() else {
            return false;
        };
        if !ctx.is_global_expr("console", console_member.object()) {
            return false;
        }

        let span = bound_method.span();
        let params = FormalParameters::boxed(
            span,
            FormalParameterKind::ArrowFormalParameters,
            [],
            None,
            ctx,
        );
        let body = ArrowFunctionBody::new_function_body(span, [], [], ctx);
        let scope_id = ctx.create_child_scope_of_current(ScopeFlags::Arrow | ScopeFlags::Function);
        let empty_function =
            Expression::new_arrow_function_expression_with_scope_id_and_pure_and_pife(
                span, false, None, params, None, body, scope_id, true, false, ctx,
            );
        ctx.replace_expression(bound_method, empty_function);
        true
    }

    fn convert_while_to_for(
        stmt: &mut Statement<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        // Caller (`exit_statement`) only calls this for a `WhileStatement`, so the `else` is dead.
        stmt.replace_with(|stmt| {
            let Statement::WhileStatement(while_stmt) = stmt else { unreachable!() };
            let while_stmt = while_stmt.unbox();
            Statement::new_for_statement_with_scope_id(
                while_stmt.span,
                None,
                Some(while_stmt.test),
                None,
                while_stmt.body,
                ctx.create_child_scope_of_current(ScopeFlags::empty()),
                ctx,
            )
        });
    }

    fn convert_const_to_let(
        decl: &mut VariableDeclaration<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        // checking whether the current scope is the root scope instead of
        // checking whether any variables are exposed to outside (e.g. `export` in ESM)
        if decl.kind.is_const()
            && ctx.current_scope_id() != ctx.scoping().root_scope_id()
            // direct eval may have a assignment inside
            && !ctx.current_scope_flags().contains_direct_eval()
        {
            let all_declarations_are_only_read = decl.declarations.iter().all(|d| {
                d.id.all_binding_identifiers(&mut |id| {
                    ctx.scoping()
                        .get_resolved_references(id.symbol_id())
                        .all(|reference| reference.flags().is_read_only())
                })
            });
            if all_declarations_are_only_read {
                // mark all declarations as `let`
                decl.kind = VariableDeclarationKind::Let;
            }
        }
    }

    /// Transforms `undefined` => `void 0`, `Infinity` => `f64::Infinity`, `NaN` -> `f64::NaN`.
    /// So subsequent passes don't need to look up whether these variables are shadowed or not.
    fn try_compress_identifier(
        ident: &IdentifierReference<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> Option<Expression<'a>> {
        let name = ident.name.as_str();
        if !matches!(name, "undefined" | "Infinity" | "NaN")
            || !ident.is_global_reference(ctx.scoping())
            // `delete undefined` / `delete Infinity` / `delete NaN` returns `false`,
            // whereas `delete void 0` / `delete (1/0)` / `delete (0/0)` returns `true`.
            || Self::is_unary_delete_ancestor(ctx.ancestors())
        {
            return None;
        }
        Some(match name {
            "undefined" => Expression::new_void_0(ident.span, ctx),
            "Infinity" => Expression::new_numeric_literal(ident.span, f64::INFINITY, None, ctx),
            "NaN" => Expression::new_nan(ident.span, ctx),
            _ => unreachable!(),
        })
    }

    fn is_unary_delete_ancestor<'t>(ancestors: impl Iterator<Item = Ancestor<'a, 't>>) -> bool {
        for ancestor in ancestors {
            match ancestor {
                Ancestor::UnaryExpressionArgument(e) if e.operator().is_delete() => {
                    return true;
                }
                Ancestor::ParenthesizedExpressionExpression(_)
                | Ancestor::SequenceExpressionExpressions(_) => {}
                _ => return false,
            }
        }
        false
    }

    fn fold_void_ident(
        e: &mut UnaryExpression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        debug_assert!(e.operator.is_void());
        let Expression::Identifier(ident) = &e.argument else { return };
        if ident.is_global_reference(ctx.scoping()) {
            return;
        }
        // `replace_expression` walks the dropped ident into `PassChanges`, so
        // its resolved reference is pruned by `finish_normalize_pass`,
        // before pass 1 — otherwise the symbol would look referenced forever.
        let new_arg = Expression::new_number_0(ident.span, ctx);
        ctx.replace_expression(&mut e.argument, new_arg);
    }

    fn fold_number_nan_to_nan(
        e: &StaticMemberExpression<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> Option<Expression<'a>> {
        if e.property.name != "NaN" || !ctx.is_global_expr("Number", &e.object) {
            return None;
        }
        // `delete Number.NaN` is false (or throws in strict mode), but `delete NaN` is true.
        if Self::is_unary_delete_ancestor(ctx.ancestors()) {
            return None;
        }
        Some(ctx.value_to_expr(e.object.span(), ConstantValue::Number(f64::NAN)))
    }

    pub(crate) fn set_no_side_effects_to_call_expr(
        call_expr: &mut CallExpression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let scoping = ctx.scoping();
        let no_side_effects = scoping.no_side_effects();
        // Apply `/* #__NO_SIDE_EFFECTS__ */`
        // The annotation only describes the function value at declaration, so a call
        // cannot be treated as pure when the binding is reassigned to another value.
        if !call_expr.pure
            && !no_side_effects.is_empty()
            && let Some(ident) = call_expr.callee.get_identifier_reference()
            && let Some(symbol_id) = scoping.get_reference(ident.reference_id()).symbol_id()
            && no_side_effects.contains(&symbol_id)
            && !ctx.symbol_is_mutated(symbol_id)
        {
            call_expr.pure = true;
            ctx.notice_change();
        }
    }

    /// Set `pure` on side effect free `new Expr()`s.
    /// `PC` or `PC_WITH_ARRAY` in <https://github.com/rollup/rollup/blob/v4.42.0/src/ast/nodes/shared/knownGlobals.ts>
    pub(crate) fn set_pure_or_no_side_effects_to_new_expr(
        new_expr: &mut NewExpression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if new_expr.pure {
            return;
        }
        let Some(ident) = new_expr.callee.get_identifier_reference() else {
            return;
        };
        let scoping = ctx.scoping();
        let pure = if let Some(symbol_id) = scoping.get_reference(ident.reference_id()).symbol_id()
        {
            scoping.no_side_effects().contains(&symbol_id) && !ctx.symbol_is_mutated(symbol_id)
        } else {
            let name = ident.name.as_str();
            let args = &new_expr.arguments;
            !matches!(ctx.parent(), Ancestor::ThrowStatementArgument(_))
                && is_pure_global_constructor(name, args, ctx)
                && (name != "ArrayBuffer" || !args.iter().any(|arg| arg.may_have_side_effects(ctx)))
        };
        if pure {
            new_expr.pure = true;
            ctx.notice_change();
        }
    }

    /// Extract the member-write parts of a (simple) assignment target and
    /// record a hazard for its base symbol when one applies.
    fn record_simple_target_member_write_hazard(
        target: &SimpleAssignmentTarget<'a>,
        is_read_modify: bool,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        // Direct member targets, or the inner member of TS wrappers
        // (`(o.x as any) = 1`); plain identifier targets have no member write.
        let Some(member) = target.as_member_expression().or_else(|| {
            target
                .get_expression()
                .map(Expression::get_inner_expression)
                .and_then(Expression::as_member_expression)
        }) else {
            return;
        };
        let key_is_unsafe = match member {
            MemberExpression::StaticMemberExpression(e) => e.property.name == "__proto__",
            MemberExpression::ComputedMemberExpression(e) => {
                !PeepholeOptimizations::<FullMode>::member_key_is_safe(&e.expression)
            }
            // Private fields can't be `__proto__` and aren't affected by the
            // prototype chain.
            MemberExpression::PrivateFieldExpression(_) => false,
        };
        Self::record_member_write_hazard(member.object(), key_is_unsafe, is_read_modify, ctx);
    }

    /// Record the base symbol of a hazardous member write in
    /// persistent symbol metadata. `object` is the member expression's object;
    /// walking it to the base identifier determines the chain depth.
    ///
    /// Records a member-write hazard iff the op reads the property
    /// (`is_read_modify`), the write is chained (`a.b.c = 1` — dropping the
    /// intermediate `a.b = {}` would throw), or the key may be `"__proto__"` or a
    /// non-literal computed value (`key_is_unsafe` — the write may install
    /// setters).
    ///
    /// Unsafe keys record the stronger `MayMutatePrototype` state — a purely
    /// syntactic effect. The sole-reference exemption is applied at the
    /// consumer (`is_member_assign_to_unused_binding`), where the reference
    /// count is current rather than frozen at seed time.
    fn record_member_write_hazard(
        object: &Expression<'a>,
        key_is_unsafe: bool,
        is_read_modify: bool,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        // In tree-shake-only mode only possible prototype mutation has a live
        // consumer (the opt-in drop); the default hazard reader is full-minify
        // only.
        // Skip hazard-only work (safe-key read-modify ops, chained writes,
        // chained deletes) before walking the chain.
        if ctx.is_tree_shake_only() && !key_is_unsafe {
            return;
        }
        let effect = if key_is_unsafe {
            MemberWriteEffect::MayMutatePrototype
        } else {
            MemberWriteEffect::Hazard
        };
        let mut depth = 1u32;
        let mut object = object;
        let base = loop {
            let inner = object.get_inner_expression();
            if let Expression::Identifier(ident) = inner {
                break ident;
            }
            let Some(member) = inner.as_member_expression() else {
                // In a complex receiver such as `o.read().x` or `(flag ? o : p).x`,
                // a MemberWriteTarget reference can still observe earlier writes.
                ComplexReceiver { ctx, effect }.visit_expression(inner);
                return;
            };
            object = member.object();
            depth += 1;
        };
        if !(is_read_modify || depth > 1 || key_is_unsafe) {
            return;
        }
        let Some(symbol_id) = ctx.scoping().get_reference(base.reference_id()).symbol_id() else {
            return;
        };
        ctx.state.symbols.record_member_write_effect(symbol_id, effect);
    }

    fn remove_unused_use_strict_directive(
        body: &mut FunctionBody<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if !body.directives.is_empty()
            && ctx
                .scoping()
                .scope_parent_id(ctx.current_scope_id())
                .map(|scope_id| ctx.scoping().scope_flags(scope_id))
                .is_some_and(ScopeFlags::is_strict_mode)
        {
            body.directives.drain_filter(|d| d.is_use_strict());
        }
    }
}

struct ComplexReceiver<'a, 'b, M: Mode> {
    ctx: &'b mut TraverseCtx<'a, MinifierState<'a, M>>,
    effect: MemberWriteEffect,
}

impl<'a, M: Mode> VisitJs<'a> for ComplexReceiver<'a, '_, M> {
    fn visit_identifier_reference(&mut self, ident: &IdentifierReference<'a>) {
        let reference = self.ctx.scoping().get_reference(ident.reference_id());
        if reference.flags().is_member_write_target()
            && let Some(symbol_id) = reference.symbol_id()
        {
            self.ctx.state.symbols.record_member_write_effect(symbol_id, self.effect);
        }
    }
}
