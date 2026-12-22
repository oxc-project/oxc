use std::mem;

use crate::generated::ancestor::Ancestor;
use oxc_allocator::{ArenaVec, TakeIn};
use oxc_ast::ast::*;
use oxc_ast_visit::{VisitJs, VisitJsMut, walk_js_mut};
use oxc_ecmascript::{constant_evaluation::ConstantEvaluation, side_effects::MayHaveSideEffects};
use oxc_semantic::ScopeFlags;
use oxc_span::GetSpan;
use oxc_str::Ident;

use crate::{
    TraverseCtx,
    keep_var::KeepVar,
    state::{MinifierState, Mode},
    symbol_metadata::FunctionSummary,
};

use super::{PeepholeOptimizations, minimize_statements::Jump};

/// Remove Dead Code from the AST.
///
/// Terser option: `dead_code: true`.
///
/// See `KeepVar` at the end of this file for `var` hoisting logic.
/// <https://github.com/google/closure-compiler/blob/v20240609/src/com/google/javascript/jscomp/PeepholeRemoveDeadCode.java>
impl<'a, M: Mode> PeepholeOptimizations<M> {
    /// Remove block from single line blocks
    /// `{ block } -> block`
    pub fn try_optimize_block(
        stmt: &mut Statement<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let Statement::BlockStatement(s) = stmt else { return };
        match s.body.len() {
            0 => {
                let parent = ctx.parent();
                if parent.is_while_statement()
                    || parent.is_do_while_statement()
                    || parent.is_for_statement()
                    || parent.is_for_in_statement()
                    || parent.is_for_of_statement()
                    || parent.is_block_statement()
                    || parent.is_program()
                {
                    // Remove the block if it is empty and the parent is a block statement.
                    let new_stmt = Statement::new_empty_statement(s.span, ctx);
                    ctx.replace_statement(stmt, new_stmt);
                }
            }
            1 => {
                let first = &s.body[0];
                if matches!(first, Statement::VariableDeclaration(decl) if !decl.kind.is_var())
                    || matches!(first, Statement::ClassDeclaration(_))
                    || matches!(first, Statement::FunctionDeclaration(_))
                    || (matches!(first, Statement::IfStatement(decl) if decl.alternate.is_some())
                        && matches!(ctx.parent(), Ancestor::IfStatementConsequent(_)))
                    || (first.is_iteration_statement() && ctx.parent().is_labeled_statement())
                {
                    return;
                }

                let new_stmt = s.body.remove(0);
                // The unwrap drops no references and preserves side effects,
                // and the enclosing nodes exit later in this pass, so it needs
                // no extra pass on its own. A direct body-list item is the
                // exception: `var` symbol values and the constructor `super()`
                // scan depend on that position, and a later pass sees it.
                if matches!(
                    ctx.parent(),
                    Ancestor::ProgramBody(_) | Ancestor::FunctionBodyStatements(_)
                ) {
                    ctx.replace_statement(stmt, new_stmt);
                } else {
                    ctx.replace_statement_settled(stmt, new_stmt);
                }
            }
            _ => {}
        }
    }

    #[expect(clippy::float_cmp)]
    pub fn try_fold_if(stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>) {
        let Statement::IfStatement(if_stmt) = stmt else { return };
        if if_stmt.alternate.as_ref().is_some_and(Self::is_statement_empty) {
            if_stmt.alternate = None;
            ctx.notice_change();
        }

        if if_stmt.alternate.is_none() && Self::is_statement_empty(&if_stmt.consequent) {
            Self::fold_empty_if(stmt, ctx);
            return;
        }

        let Some(boolean) = if_stmt.test.evaluate_value_to_boolean(ctx) else { return };
        let test_has_side_effects = if_stmt.test.may_have_side_effects(ctx);
        let value = f64::from(boolean);
        if !test_has_side_effects
            && !matches!(&if_stmt.test, Expression::NumericLiteral(n) if n.value == value)
        {
            let new_test = Expression::new_numeric_literal(if_stmt.test.span(), value, None, ctx);
            ctx.replace_expression(&mut if_stmt.test, new_test);
        }

        let if_stmt = &mut **if_stmt;
        let (live, mut dead) = if boolean {
            (Some(&if_stmt.consequent), if_stmt.alternate.as_mut())
        } else {
            (if_stmt.alternate.as_ref(), Some(&mut if_stmt.consequent))
        };
        // A live branch that cares about scope (a sloppy-mode function declaration) can't
        // share a block with other statements: `{ var f; function f() {} }` is a SyntaxError.
        let live_cares_about_scope = live.is_some_and(Self::statement_cares_about_scope);
        // `var`s declared in the dead branch still hoist, so their declarations are kept
        // (without initializers) next to the live branch: `if (0) var a; else b()` becomes
        // `var a; b()`.
        let mut var_stmt = None;
        if let Some(dead) = dead.as_deref_mut() {
            let mut keep_var = KeepVar::new();
            keep_var.visit_statement(dead);
            var_stmt = keep_var
                .get_variable_declaration_statement(ctx)
                .and_then(|stmt| Self::remove_unused_variable_declaration(stmt, ctx));
            if live_cares_about_scope && (test_has_side_effects || var_stmt.is_some()) {
                if let Some(var_stmt) = var_stmt
                    && !Self::is_keep_var_canonical(dead)
                {
                    ctx.replace_statement(dead, var_stmt);
                }
                return;
            }
        }
        if test_has_side_effects && live_cares_about_scope {
            return;
        }
        if let Some(dead) = dead {
            ctx.drop_statement(dead);
        }
        ctx.replace_statement_with(stmt, |stmt, ctx| {
            let Statement::IfStatement(if_stmt) = stmt else { unreachable!() };
            let IfStatement { span, mut test, consequent, alternate, .. } = if_stmt.unbox();
            let live = if boolean { Some(consequent) } else { alternate };
            let live = live.filter(|branch| !Self::is_statement_empty(branch));
            let effects =
                if !test_has_side_effects || Self::remove_unused_expression(&mut test, ctx) {
                    ctx.drop_expression(&test);
                    None
                } else {
                    Some(Statement::new_expression_statement(test.span(), test, ctx))
                };
            let body = match (effects, var_stmt, live) {
                (None, None, None) => return Statement::new_empty_statement(span, ctx),
                (Some(stmt), None, None) | (None, Some(stmt), None) | (None, None, Some(stmt)) => {
                    return stmt;
                }
                (Some(a), Some(b), None) | (Some(a), None, Some(b)) | (None, Some(a), Some(b)) => {
                    ArenaVec::from_array_in([a, b], ctx)
                }
                (Some(a), Some(b), Some(c)) => ArenaVec::from_array_in([a, b, c], ctx),
            };
            let scope_id = ctx.insert_scope_below_statements(&body, ScopeFlags::empty());
            Statement::new_block_statement_with_scope_id(span, body, scope_id, ctx)
        });
    }

    pub(super) fn fold_empty_if(
        stmt: &mut Statement<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        ctx.replace_statement_with(stmt, |stmt, ctx| {
            let Statement::IfStatement(if_stmt) = stmt else { unreachable!() };
            let IfStatement { mut test, span, .. } = if_stmt.unbox();
            if Self::remove_unused_expression(&mut test, ctx) {
                ctx.drop_expression(&test);
                Statement::new_empty_statement(span, ctx)
            } else {
                Statement::new_expression_statement(span, test, ctx)
            }
        });
    }

    pub(super) fn is_statement_empty(stmt: &Statement<'a>) -> bool {
        match stmt {
            Statement::BlockStatement(block_stmt) if block_stmt.body.is_empty() => true,
            Statement::EmptyStatement(_) => true,
            _ => false,
        }
    }

    /// True when `stmt` is already in the canonical shape produced by
    /// `KeepVar::get_variable_declaration_statement`: a single `var` declaration
    /// whose declarators all lack initializers. Used as an idempotency gate in
    /// `try_fold_if` so the var-hoisting rewrite doesn't re-fire across loop
    /// iterations when `KeepVar` would just re-emit the same shape.
    fn is_keep_var_canonical(stmt: &Statement<'a>) -> bool {
        matches!(
            stmt,
            Statement::VariableDeclaration(decl) if decl.kind.is_var() && !decl.has_init()
        )
    }

    pub fn try_fold_for(stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>) {
        let Statement::ForStatement(for_stmt) = stmt else { return };
        if let Some(init) = &mut for_stmt.init
            && let Some(init_expr) = init.as_expression_mut()
            && Self::remove_unused_expression(init_expr, ctx)
        {
            ctx.drop_expression(init_expr);
            for_stmt.init = None;
        }
        if let Some(update) = &mut for_stmt.update
            && Self::remove_unused_expression(update, ctx)
        {
            ctx.drop_expression(update);
            for_stmt.update = None;
        }

        let test_boolean =
            for_stmt.test.as_ref().and_then(|test| test.evaluate_value_to_boolean(ctx));
        if for_stmt.test.as_ref().is_some_and(|test| test.may_have_side_effects(ctx)) {
            return;
        }
        match test_boolean {
            Some(false) => match &for_stmt.init {
                Some(ForStatementInit::VariableDeclaration(decl)) if !decl.kind.is_var() => {
                    // The new block's list has no exit of its own in this pass.
                    ctx.state.request_late_rewrite();
                    ctx.replace_statement_with(stmt, |stmt, ctx| {
                        let Statement::ForStatement(for_stmt) = stmt else { unreachable!() };
                        let scope_id = for_stmt.scope_id();
                        let ForStatement { span, init, test, update, body, .. } = for_stmt.unbox();
                        let Some(ForStatementInit::VariableDeclaration(decl)) = init else {
                            unreachable!()
                        };
                        let mut keep_var = KeepVar::new();
                        keep_var.visit_statement(&body);
                        ctx.drop_statement(&body);
                        if let Some(test) = test {
                            ctx.drop_expression(&test);
                        }
                        if let Some(update) = update {
                            ctx.drop_expression(&update);
                        }
                        let mut statements =
                            ArenaVec::from_array_in([Statement::VariableDeclaration(decl)], ctx);
                        if let Some(var_stmt) = keep_var.get_variable_declaration_statement(ctx) {
                            statements.push(var_stmt);
                        }
                        // The initializer still runs, including destructuring effects and TDZ
                        // checks. Reuse the loop scope to keep its lexical bindings isolated.
                        Statement::new_block_statement_with_scope_id(
                            span, statements, scope_id, ctx,
                        )
                    });
                }
                Some(ForStatementInit::VariableDeclaration(_)) => {
                    let mut keep_var = KeepVar::new();
                    keep_var.visit_statement(&for_stmt.body);
                    let Some(ForStatementInit::VariableDeclaration(var_init)) =
                        for_stmt.init.take()
                    else {
                        unreachable!()
                    };
                    let var_decl =
                        if let Some(mut var_decl) = keep_var.get_variable_declaration(ctx) {
                            var_decl.declarations.splice(0..0, var_init.unbox().declarations);
                            var_decl
                        } else {
                            var_init
                        };
                    ctx.replace_statement(stmt, Statement::VariableDeclaration(var_decl));
                }
                None => {
                    let mut keep_var = KeepVar::new();
                    keep_var.visit_statement(&for_stmt.body);
                    let new_stmt = keep_var.get_variable_declaration(ctx).map_or_else(
                        || Statement::new_empty_statement(for_stmt.span, ctx),
                        Statement::VariableDeclaration,
                    );
                    ctx.replace_statement(stmt, new_stmt);
                }
                _ => {}
            },
            Some(true) => {
                if let Some(old) = for_stmt.test.take() {
                    ctx.drop_expression(&old);
                }
            }
            None => {}
        }
    }

    /// Remove meaningless labeled statements.
    ///
    /// ```js
    /// a: break a;
    /// ```
    pub fn try_fold_labeled(
        stmt: &mut Statement<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let Statement::LabeledStatement(s) = stmt else { return };
        let id = s.label.name;

        if ctx.options().drop_labels.contains(id.as_str()) {
            let new_stmt = Statement::new_empty_statement(s.span, ctx);
            ctx.replace_statement(stmt, new_stmt);
            return;
        }

        // Check the first statement in the block, or just the `break [id] ` statement.
        // Check if we need to remove the whole block.
        match &mut s.body {
            Statement::BreakStatement(break_stmt)
                if break_stmt.label.as_ref().is_some_and(|l| l.name == id) => {}
            Statement::BlockStatement(block) if block.body.first().is_some_and(|first| matches!(first, Statement::BreakStatement(break_stmt) if break_stmt.label.as_ref().is_some_and(|l| l.name == id))) => {}
            Statement::EmptyStatement(_) => {
                let new_stmt = Statement::new_empty_statement(s.span, ctx);
                ctx.replace_statement(stmt, new_stmt);
                return;
            }
            _ => return
        }
        let mut var = KeepVar::new();
        var.visit_statement(&s.body);
        let var_decl = var.get_variable_declaration_statement(ctx);
        let new_stmt = var_decl.unwrap_or_else(|| Statement::new_empty_statement(s.span, ctx));
        ctx.replace_statement(stmt, new_stmt);
    }

    /// Remove labels after rewriting jumps that do not need them.
    ///
    /// ```js
    /// a: for (;;) break a; // for (;;) break;
    /// a: foo();            // foo();
    /// ```
    ///
    /// Labeled function declarations are kept to preserve their sloppy-mode hoisting.
    pub fn remove_unused_label(
        stmt: &mut Statement<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let Statement::LabeledStatement(labeled) = stmt else { return };
        let label = labeled.label.name;
        let rewriter = LabelJumpRewriter::rewrite(&mut labeled.body, label);
        if rewriter.referenced || matches!(labeled.body, Statement::FunctionDeclaration(_)) {
            if rewriter.rewritten {
                ctx.notice_change();
            }
            return;
        }
        ctx.replace_statement_with(stmt, |stmt, _ctx| {
            let Statement::LabeledStatement(labeled) = stmt else { unreachable!() };
            labeled.unbox().body
        });
    }

    #[inline]
    pub fn try_fold_expression_stmt(
        stmt: &mut Statement<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let Statement::ExpressionStatement(expr_stmt) = stmt else { return };
        if Self::remove_unused_expression(&mut expr_stmt.expression, ctx) {
            let new_stmt = Statement::new_empty_statement(expr_stmt.span, ctx);
            ctx.replace_statement(stmt, new_stmt);
        }
    }

    pub fn try_fold_switch(
        stmt: &mut Statement<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let Statement::SwitchStatement(switch_stmt) = stmt else { return };

        // Remove empty case clauses that don't affect behavior.
        // Handles fall-through semantics: remove empty cases before default or at end (if no default).
        // e.g., `switch(x){ case 0: foo(); break; case 1: default: bar() }`
        // => `switch(x){ case 0: foo(); break; default: bar() }`
        // https://github.com/evanw/esbuild/commit/add452ed51333953dd38a26f28a775bb220ea2e9
        let case_count = switch_stmt.cases.len();
        if case_count == 1 {
            if Self::is_switch_case_removable(&switch_stmt.cases[0], true) {
                ctx.drop_switch_case(&switch_stmt.cases.pop().unwrap());
            }
        } else if case_count > 1 {
            // Determine the range [0, end] to check for removable cases.
            // 1. default exists and is empty: check the full switch.
            // 2. default exists and is non-removable and last: check only cases before that default.
            // 3. default exists, is non-removable, and is not last: skip this optimization (`end = 0`).
            // 4. no default case: check the full switch and allow a trailing unlabeled `break`.
            let default_pos = switch_stmt.cases.iter().rposition(SwitchCase::is_default_case);
            let (end, allow_break) = if let Some(default_pos) = default_pos {
                if Self::is_switch_case_removable(&switch_stmt.cases[default_pos], true) {
                    (case_count, true)
                } else if default_pos == case_count - 1 {
                    (default_pos, false)
                } else {
                    (0, false)
                }
            } else {
                (case_count, true)
            };

            if end > 0 {
                // Last non-removable case index in [0, end]. Returns None if all cases are removable.
                let last_non_removable_case_before_end = switch_stmt.cases[..end]
                    .iter()
                    .rposition(|case| !Self::is_switch_case_removable(case, allow_break));

                // Calculate the start of the removable suffix.
                // 1. next case after last non-removable: remove from pos + 1
                // 2. no non-removable case: all cases are removable, start from 0
                let start = match last_non_removable_case_before_end {
                    Some(pos) => pos + 1,
                    None => 0,
                };

                // Remove the removable suffix if any
                if start < end && default_pos.is_none_or(|pos| pos >= start) {
                    for removed_case in switch_stmt.cases.drain(start..end) {
                        ctx.drop_switch_case(&removed_case);
                    }
                }
            }
        }

        if switch_stmt.cases.is_empty() {
            let new_stmt = Statement::new_expression_statement(
                switch_stmt.span,
                switch_stmt.discriminant.take_in(ctx),
                ctx,
            );
            ctx.replace_statement(stmt, new_stmt);
        } else if !ctx.is_tree_shake_only() {
            Self::drop_trailing_jump_in_switch(switch_stmt, Jump::Break, ctx);
        } else if let Some(last_case) = switch_stmt.cases.last_mut()
            && let Some(Statement::BreakStatement(last_break)) = last_case.consequent.last()
            && last_break.label.is_none()
        {
            let dropped = last_case.consequent.pop().unwrap();
            ctx.drop_statement(&dropped);
        }
    }

    fn is_switch_case_removable(stmt: &SwitchCase, allow_break: bool) -> bool {
        let is_empty = if stmt.consequent.len() == 1 {
            match stmt.consequent.last() {
                Some(Statement::EmptyStatement(_)) => true,
                Some(Statement::BreakStatement(break_stmt)) => {
                    allow_break && break_stmt.label.is_none()
                }
                _ => false,
            }
        } else {
            stmt.consequent.is_empty()
        };

        is_empty && stmt.test.as_ref().is_none_or(Expression::is_literal)
    }

    pub fn try_fold_try(stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>) {
        let Statement::TryStatement(s) = stmt else { return };
        if s.block.body.is_empty()
            && let Some(handler) = &mut s.handler
        {
            let body = &handler.body.body;
            let is_canonical_body =
                body.is_empty() || (body.len() == 1 && Self::is_keep_var_canonical(&body[0]));
            if !is_canonical_body {
                let mut var = KeepVar::new();
                var.visit_block_statement(&handler.body);

                for dropped in handler.body.body.take_in(ctx) {
                    ctx.drop_statement(&dropped);
                }
                // The declaration stays inside the catch body.
                if let Some(mut var_decl) =
                    var.get_variable_declaration_in(handler.body.scope_id(), ctx)
                {
                    // The catch body already dropped its unused declarations.
                    if ctx.is_tree_shake_only() {
                        var_decl.declarations.retain(|decl| {
                            let remove = Self::should_remove_unused_declarator(
                                decl,
                                VariableDeclarationKind::Var,
                                ctx,
                            );
                            if remove {
                                ctx.drop_variable_declarator(decl);
                            }
                            !remove
                        });
                    }
                    if !var_decl.declarations.is_empty() {
                        handler.body.body.push(Statement::VariableDeclaration(var_decl));
                    }
                }
            }
        }

        if s.finalizer.as_ref().is_some_and(|finalizer| finalizer.body.is_empty()) {
            if s.handler.is_none() {
                // Keep the original block so lexical declarations retain their scope.
                ctx.replace_statement_with(stmt, |stmt, _ctx| {
                    let Statement::TryStatement(s) = stmt else { unreachable!() };
                    Statement::BlockStatement(s.unbox().block)
                });
                return;
            }
            s.finalizer = None;
            ctx.notice_change();
        }

        if s.block.body.is_empty()
            && s.handler.as_ref().is_none_or(|handler| handler.body.body.is_empty())
        {
            let new_stmt = if let Some(finalizer) = s.finalizer.take() {
                Statement::BlockStatement(finalizer)
            } else {
                Statement::new_empty_statement(s.span, ctx)
            };
            ctx.replace_statement(stmt, new_stmt);
        }
    }

    /// Try folding conditional expression (?:) if the condition results of the condition is known.
    pub fn try_fold_conditional_expression(
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let Expression::ConditionalExpression(e) = expr else { return };
        let Some(v) = e.test.evaluate_value_to_boolean(ctx) else { return };

        ctx.drop_expression(if v { &e.alternate } else { &e.consequent });
        ctx.replace_expression_with(expr, |e, ctx| {
            let Expression::ConditionalExpression(e) = e else {
                unreachable!();
            };
            let mut e = e.unbox();
            let result_expr = if v { e.consequent } else { e.alternate };

            if Self::remove_unused_expression(&mut e.test, ctx) {
                ctx.drop_expression(&e.test);
                // `(1 ? a.b : 0)()` => `(0, a.b)()`
                Self::preserve_indirect_access_if_needed(e.span, result_expr, ctx)
            } else {
                // `(a, true) ? b : c` => `a, b`
                Self::join_sequence(e.span, e.test, result_expr, ctx)
            }
        });
    }

    pub fn remove_sequence_expression(
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let Expression::SequenceExpression(e) = expr else { return };
        let should_keep_as_sequence_expr = e
            .expressions
            .last()
            .is_some_and(|last_expr| Self::should_keep_indirect_access(last_expr, ctx));
        if should_keep_as_sequence_expr
            && e.expressions.len() == 2
            && e.expressions.first().unwrap().is_number_0()
        {
            return;
        }
        let old_len = e.expressions.len();
        let mut i = 0;
        e.expressions.retain_mut(|e| {
            i += 1;
            if should_keep_as_sequence_expr && i == old_len - 1 {
                // Idempotency: skip the rewrite when `e` is already the canonical
                // `0` placeholder. Without this gate the re-wrap re-bumps the
                // mutation counter every iteration (mirrors the `len == 2` guard
                // above), spinning the fixed-point loop. `0` is side-effect-free,
                // so `remove_unused_expression` would return `true` and produce a
                // structurally-identical fresh `0`.
                if !e.is_number_0() && Self::remove_unused_expression(e, ctx) {
                    let new_expr = Expression::new_number_0(e.span(), ctx);
                    ctx.replace_expression(e, new_expr);
                }
                return true;
            }
            if i == old_len {
                return true;
            }
            if Self::remove_unused_expression(e, ctx) {
                ctx.drop_expression(e);
                false
            } else {
                true
            }
        });
        if e.expressions.len() == 1 {
            let new_expr = e.expressions.pop().unwrap();
            ctx.replace_expression(expr, new_expr);
        }
    }

    /// Record which function declarations are side-effect free. Runs on entry,
    /// and in tree-shake-only mode again on exit from a declaration that
    /// changed in between, so the calls after it in the same pass see the
    /// stronger summary.
    #[expect(clippy::inline_always, reason = "runs on entry to every statement")]
    #[inline(always)]
    pub fn keep_track_of_pure_functions(
        stmt: &mut Statement<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        match stmt {
            Statement::FunctionDeclaration(f) => {
                if let Some(body) = &f.body {
                    Self::try_save_pure_function(
                        f.id.as_ref(),
                        &f.params,
                        f.r#async,
                        f.generator,
                        body.statements.iter().any(|stmt| stmt.may_have_side_effects(ctx)),
                        body.is_empty(),
                        ctx,
                    );
                }
            }
            Statement::VariableDeclaration(decl) => {
                for d in &decl.declarations {
                    if let BindingPattern::BindingIdentifier(id) = &d.id {
                        let init = match &d.init {
                            // The value of `(0, () => {})` is still the function. Other items
                            // can call a `var` before it is assigned, or throw and leave it
                            // `undefined`.
                            Some(Expression::SequenceExpression(e))
                                if decl.kind.is_lexical()
                                    || e.expressions.len() == 2
                                        && e.expressions[0].is_number_0() =>
                            {
                                e.expressions.last()
                            }
                            init => init.as_ref(),
                        };
                        match init {
                            Some(Expression::ArrowFunctionExpression(a)) => {
                                Self::try_save_pure_function(
                                    Some(id),
                                    &a.params,
                                    a.r#async,
                                    false,
                                    a.get_expression().map_or_else(
                                        || {
                                            a.get_function_body().is_none_or(|body| {
                                                body.statements
                                                    .iter()
                                                    .any(|stmt| stmt.may_have_side_effects(ctx))
                                            })
                                        },
                                        |expression| expression.may_have_side_effects(ctx),
                                    ),
                                    a.body.is_empty(),
                                    ctx,
                                );
                            }
                            Some(Expression::FunctionExpression(f)) => {
                                if let Some(body) = &f.body {
                                    Self::try_save_pure_function(
                                        Some(id),
                                        &f.params,
                                        f.r#async,
                                        f.generator,
                                        body.statements
                                            .iter()
                                            .any(|stmt| stmt.may_have_side_effects(ctx)),
                                        body.is_empty(),
                                        ctx,
                                    );
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn is_pure_function_params(
        params: &FormalParameters<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        // Destructuring can throw. Default initializers run for missing or `undefined`
        // arguments, and function summaries are call-independent, so reject an initializer
        // that may have side effects. TDZ-only throws follow the minifier's documented
        // `No TDZ Violation` assumption.
        params.items.iter().all(|param| {
            param.pattern.is_binding_identifier()
                && param.initializer.as_ref().is_none_or(|init| !init.may_have_side_effects(ctx))
        }) && params.rest.as_ref().is_none_or(|rest| rest.rest.argument.is_binding_identifier())
    }

    pub(super) fn classify_function_expression_summary(
        f: &Function<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> FunctionSummary {
        if f.r#async || f.generator || !Self::is_pure_function_params(&f.params, ctx) {
            return FunctionSummary::Unknown;
        }
        let Some(body) = &f.body else {
            return FunctionSummary::Unknown;
        };
        if body.statements.iter().any(|stmt| stmt.may_have_side_effects(ctx)) {
            return FunctionSummary::Unknown;
        }
        if body.is_empty() {
            FunctionSummary::SideEffectFreeReturnsUndefined
        } else {
            FunctionSummary::SideEffectFree
        }
    }

    fn try_save_pure_function(
        id: Option<&BindingIdentifier<'a>>,
        params: &FormalParameters<'a>,
        r#async: bool,
        generator: bool,
        body_has_side_effects: bool,
        returns_undefined: bool,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if r#async || generator || !Self::is_pure_function_params(params, ctx) {
            return;
        }
        if body_has_side_effects {
            return;
        }
        let Some(id) = id else { return };
        let symbol_id = id.symbol_id();
        let binding_scope_id = ctx.scoping().symbol_scope_id(symbol_id);
        let binding_scope_flags = ctx.scoping().scope_flags(binding_scope_id);
        // Redeclarations are span-only in semantic and create no references,
        // so the read-only-reference check below cannot see them. A different
        // declaration of the same symbol may be impure and win at runtime.
        if !ctx.scoping().symbol_redeclarations(symbol_id).is_empty() {
            ctx.state.symbols.clear_function_summary(symbol_id);
            return;
        }
        // Direct eval and Script global properties can replace the binding
        // without producing a resolved write reference. Discard any summary
        // from an earlier pass; removing the last eval may make the binding
        // safe later, while Script roots are rejected again on every pass.
        if binding_scope_flags.contains_direct_eval()
            || (ctx.source_type().is_script() && binding_scope_id == ctx.scoping().root_scope_id())
        {
            ctx.state.symbols.clear_function_summary(symbol_id);
            return;
        }
        if ctx.scoping_references_for_writes(symbol_id).all(|r| r.flags().is_read_only()) {
            ctx.state.symbols.set_function_summary(
                symbol_id,
                if returns_undefined {
                    FunctionSummary::SideEffectFreeReturnsUndefined
                } else {
                    FunctionSummary::SideEffectFree
                },
            );
        }
    }

    pub fn remove_dead_code_call_expression(
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let Expression::CallExpression(e) = expr else { return };
        let returns_undefined = match &e.callee {
            Expression::Identifier(ident) => {
                ctx.scoping().get_reference(ident.reference_id()).symbol_id().is_some_and(
                    |symbol_id| ctx.state.symbols.function_summary(symbol_id).returns_undefined(),
                )
            }
            Expression::FunctionExpression(f) if !ctx.is_tree_shake_only() => {
                Self::classify_function_expression_summary(f, ctx).returns_undefined()
            }
            _ => false,
        };
        if returns_undefined {
            let mut exprs = Self::fold_arguments_into_needed_expressions(&mut e.arguments, ctx);
            if exprs.is_empty() {
                let new_expr = Expression::new_void_0(e.span, ctx);
                ctx.replace_expression(expr, new_expr);
                return;
            }
            exprs.push(Expression::new_void_0(e.span, ctx));
            let new_expr = Expression::new_sequence_expression(e.span, exprs, ctx);
            ctx.replace_expression(expr, new_expr);
        }
    }

    /// Whether the indirect access should be kept.
    /// For example, `(0, foo.bar)()` should not be transformed to `foo.bar()`.
    /// Example case: `let o = { f() { assert.ok(this !== o); } }; (true && o.f)(); (true && o.f)``;`
    /// Also applies to decorators: `@((0, foo.bar))` should not be
    /// transformed to `@(foo.bar)`, as the decorator's `this` differs.
    ///
    /// * `access_value` - The expression that may need to be kept as indirect reference (`foo.bar` in the example above)
    pub fn should_keep_indirect_access(
        access_value: &Expression<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        // Example case: `x = (0, class {})` (`x.name === ""`) -> `x = class {}` (`x.name === "x"`)
        if ctx.is_expression_whose_name_needs_to_be_kept(access_value)
            && Self::is_named_evaluation_position(ctx)
        {
            return true;
        }
        match ctx.parent() {
            Ancestor::CallExpressionCallee(call)
                if !call.optional()
                    && access_value.is_specific_id("eval")
                    && access_value.evaluate_value(ctx).is_none() =>
            {
                true
            }
            Ancestor::CallExpressionCallee(_) | Ancestor::TaggedTemplateExpressionTag(_) => {
                access_value.get_member_expr().is_some()
                    || matches!(access_value, Expression::Identifier(id) if id.name == "eval" && ctx.is_global_reference(id))
            }
            Ancestor::DecoratorExpression(_) => access_value.get_member_expr().is_some(),
            Ancestor::UnaryExpressionArgument(unary) => match unary.operator() {
                UnaryOperator::Typeof => {
                    // Example case: `typeof (0, foo)` (error) -> `typeof foo` (no error)
                    if let Expression::Identifier(id) = access_value {
                        ctx.is_global_reference(id)
                    } else {
                        false
                    }
                }
                UnaryOperator::Delete => {
                    // Example case: `delete (0, foo?.bar)` (noop) -> `delete foo?.bar` (deletes bar)
                    access_value.is_identifier_reference()
                        || access_value.get_member_expr().is_some()
                }
                _ => false,
            },
            _ => false,
        }
    }

    /// Returning an anonymous argument through a call suppresses NamedEvaluation.
    /// Even a class's own static initializer can observe a newly inferred name.
    /// With keep_names, preserve_indirect_access_if_needed already adds (0, ...).
    pub(super) fn would_infer_argument_name(
        arg: &Expression<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        arg.is_anonymous_function_definition()
            && !ctx.is_expression_whose_name_needs_to_be_kept(arg)
            && Self::is_named_evaluation_position(ctx)
    }

    /// Whether an anonymous function or class in the current position would be
    /// named by NamedEvaluation, e.g. `x = class {}` names the class `x`.
    ///
    /// Destructuring targets and member assignments do not name the value.
    /// `__proto__: class {}` does not either, but it is kept for simplicity.
    fn is_named_evaluation_position(ctx: &TraverseCtx<'a, MinifierState<'a, M>>) -> bool {
        match ctx.parent() {
            Ancestor::AssignmentExpressionRight(assign) => {
                let operator = *assign.operator();
                (operator.is_assign() || operator.is_logical())
                    && matches!(assign.left(), AssignmentTarget::AssignmentTargetIdentifier(_))
            }
            Ancestor::VariableDeclaratorInit(decl) => decl.id().is_binding_identifier(),
            Ancestor::AssignmentPatternRight(pattern) => pattern.left().is_binding_identifier(),
            Ancestor::FormalParameterInitializer(param) => param.pattern().is_binding_identifier(),
            Ancestor::AssignmentTargetWithDefaultInit(target) => {
                matches!(target.binding(), AssignmentTarget::AssignmentTargetIdentifier(_))
            }
            Ancestor::AssignmentTargetPropertyIdentifierInit(_)
            | Ancestor::ObjectPropertyValue(_)
            | Ancestor::PropertyDefinitionValue(_)
            | Ancestor::AccessorPropertyValue(_)
            | Ancestor::ExportDefaultDeclarationDeclaration(_) => true,
            _ => false,
        }
    }

    /// Wrap `expr` as `(0, expr)` so an access that
    /// [`Self::should_keep_indirect_access`] flagged stays indirect.
    ///
    /// The shape is load-bearing: `remove_sequence_expression`'s idempotency
    /// gate recognizes exactly a 2-element sequence whose head `is_number_0`.
    pub fn preserve_indirect_access(
        span: Span,
        expr: Expression<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> Expression<'a> {
        Expression::new_sequence_expression(
            span.merge(expr.span()),
            [Expression::new_number_0(span, ctx), expr],
            ctx,
        )
    }

    /// Wrap `expr` as `(0, expr)` only if [`Self::should_keep_indirect_access`] flags it.
    pub fn preserve_indirect_access_if_needed(
        span: Span,
        expr: Expression<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> Expression<'a> {
        if Self::should_keep_indirect_access(&expr, ctx) {
            Self::preserve_indirect_access(span, expr, ctx)
        } else {
            expr
        }
    }

    pub fn remove_dead_code_exit_class_body(
        body: &mut ClassBody<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let is_base =
            matches!(ctx.parent(), Ancestor::ClassBody(class) if class.heritage().is_none());
        body.body.retain(|element| {
            let remove = match element {
                ClassElement::StaticBlock(block) => block.body.is_empty(),
                ClassElement::MethodDefinition(method) => {
                    is_base
                        && method.kind.is_constructor()
                        && method.decorators.is_empty()
                        && !method.value.params.has_parameter()
                        && method.value.body.as_deref().is_some_and(FunctionBody::is_empty)
                }
                _ => false,
            };
            if remove {
                ctx.drop_class_element(element);
            }
            !remove
        });
    }
}

/// Rewrites `break label` and `continue label` when the unlabeled jump has the same target.
struct LabelJumpRewriter<'a> {
    label: Ident<'a>,
    break_is_redundant: bool,
    continue_is_redundant: bool,
    rewritten: bool,
    referenced: bool,
}

impl<'a> LabelJumpRewriter<'a> {
    fn rewrite(body: &mut Statement<'a>, label: Ident<'a>) -> Self {
        let mut rewriter = Self {
            label,
            break_is_redundant: false,
            continue_is_redundant: false,
            rewritten: false,
            referenced: false,
        };
        let mut target = body;
        while let Statement::LabeledStatement(labeled) = target {
            target = &mut labeled.body;
        }
        match target {
            Statement::SwitchStatement(switch) => {
                rewriter.break_is_redundant = true;
                for case in &mut switch.cases {
                    rewriter.visit_statements(&mut case.consequent);
                }
            }
            Statement::DoWhileStatement(stmt) => rewriter.visit_loop_body(&mut stmt.body),
            Statement::ForInStatement(stmt) => rewriter.visit_loop_body(&mut stmt.body),
            Statement::ForOfStatement(stmt) => rewriter.visit_loop_body(&mut stmt.body),
            Statement::ForStatement(stmt) => rewriter.visit_loop_body(&mut stmt.body),
            Statement::WhileStatement(stmt) => rewriter.visit_loop_body(&mut stmt.body),
            _ => rewriter.visit_statement(target),
        }
        rewriter
    }

    fn visit_loop_body(&mut self, body: &mut Statement<'a>) {
        self.break_is_redundant = true;
        self.continue_is_redundant = true;
        self.visit_statement(body);
    }

    fn visit_jump(&mut self, label: &mut Option<LabelIdentifier<'a>>, is_redundant: bool) {
        if label.as_ref().is_some_and(|label| label.name == self.label) {
            if is_redundant {
                *label = None;
                self.rewritten = true;
            } else {
                self.referenced = true;
            }
        }
    }
}

impl<'a> VisitJsMut<'a> for LabelJumpRewriter<'a> {
    fn visit_expression(&mut self, _it: &mut Expression<'a>) {}

    fn visit_statement(&mut self, it: &mut Statement<'a>) {
        match it {
            Statement::BreakStatement(stmt) => {
                self.visit_jump(&mut stmt.label, self.break_is_redundant);
            }
            Statement::ContinueStatement(stmt) => {
                self.visit_jump(&mut stmt.label, self.continue_is_redundant);
            }
            Statement::SwitchStatement(_) => {
                let break_is_redundant = mem::replace(&mut self.break_is_redundant, false);
                walk_js_mut::walk_statement(self, it);
                self.break_is_redundant = break_is_redundant;
            }
            _ if it.is_iteration_statement() => {
                let break_is_redundant = mem::replace(&mut self.break_is_redundant, false);
                let continue_is_redundant = mem::replace(&mut self.continue_is_redundant, false);
                walk_js_mut::walk_statement(self, it);
                self.break_is_redundant = break_is_redundant;
                self.continue_is_redundant = continue_is_redundant;
            }
            _ if it.is_declaration() => {}
            _ => walk_js_mut::walk_statement(self, it),
        }
    }
}
