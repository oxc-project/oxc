use std::{iter, ops::ControlFlow};

use oxc_allocator::{ArenaBox, ArenaVec, BitSet, GetAllocator, TakeIn};
use oxc_ast::ast::*;
use oxc_ast_visit::{VisitJs, walk_js};
use oxc_ecmascript::{
    BoundNames, GlobalContext, ToJsString,
    constant_evaluation::{ConstantEvaluation, DetermineValueType, IsLiteralValue, ValueType},
    side_effects::MayHaveSideEffects,
};
use oxc_semantic::{ScopeFlags, SymbolId};
use oxc_span::{ContentEq, GetSpan, GetSpanMut, SPAN};

use crate::{
    TraverseCtx,
    generated::ancestor::Ancestor,
    is_terminated::IsTerminated,
    keep_var::KeepVar,
    state::{FullMode, MinifierState, Mode},
    symbol_value::ValueOrigin,
};

use super::{Normalize, PeepholeOptimizations};

type StatementIter<'a> = <ArenaVec<'a, Statement<'a>> as IntoIterator>::IntoIter;

#[derive(Clone, Copy)]
pub(super) enum Jump<'b, 'a> {
    Return(&'b Option<Expression<'a>>),
    Break,
    Continue,
}

impl Jump<'_, '_> {
    fn from_unlabeled_jump(stmt: &Statement<'_>) -> Option<Self> {
        match stmt {
            Statement::BreakStatement(jump) if jump.label.is_none() => Some(Self::Break),
            Statement::ContinueStatement(jump) if jump.label.is_none() => Some(Self::Continue),
            _ => None,
        }
    }

    fn matches(self, stmt: &Statement<'_>) -> bool {
        match (self, stmt) {
            (Self::Return(argument), Statement::ReturnStatement(ret)) => {
                ret.argument.content_eq(argument)
            }
            (Self::Break, Statement::BreakStatement(jump)) => jump.label.is_none(),
            (Self::Continue, Statement::ContinueStatement(jump)) => jump.label.is_none(),
            _ => false,
        }
    }
}

/// `false` when dropping `stmt` produces a byte-identical AST — a `var`
/// with no initializers, which `KeepVar` re-emits unchanged at the end of
/// the block. Flagging such an identity drop as a real change would
/// oscillate the peephole fixed-point loop forever.
///
/// A TS type annotation disqualifies the identity classification: `KeepVar`'s
/// re-emit strips annotations, and an annotation can hold resolved references
/// (computed keys in a type literal) that must go through the drop walk.
fn dead_drop_mutates_ast(stmt: &Statement<'_>) -> bool {
    !matches!(stmt, Statement::VariableDeclaration(decl)
        if decl.kind.is_var()
            && decl.declarations.iter().all(|d| d.init.is_none() && d.type_annotation.is_none()))
}

impl<'a, M: Mode> PeepholeOptimizations<M> {
    /// `mangleStmts`: <https://github.com/evanw/esbuild/blob/v0.24.2/internal/js_ast/js_parser.go#L8788>
    ///
    /// See also
    ///
    /// ## Statement Fusion
    /// <https://github.com/google/closure-compiler/blob/v20240609/src/com/google/javascript/jscomp/StatementFusion.java>
    ///
    /// ## Collapse variable declarations
    /// `var a; var b = 1; var c = 2` => `var a, b = 1; c = 2`
    /// <https://github.com/google/closure-compiler/blob/v20240609/src/com/google/javascript/jscomp/CollapseVariableDeclarations.java>
    ///
    /// ## Collapse into for statements:
    /// `var a = 0; for(;a<0;a++) {}` => `for(var a = 0;a<0;a++) {}`
    /// <https://github.com/google/closure-compiler/blob/v20240609/src/com/google/javascript/jscomp/Denormalize.java>
    ///
    /// ## MinimizeExitPoints:
    /// <https://github.com/google/closure-compiler/blob/v20240609/src/com/google/javascript/jscomp/MinimizeExitPoints.java>
    pub fn minimize_statements(
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        match stmts.as_slice() {
            [] => return,
            [stmt] => {
                let expression = match stmt {
                    Statement::ExpressionStatement(stmt) => Some(&stmt.expression),
                    Statement::ReturnStatement(stmt) => stmt
                        .argument
                        .as_ref()
                        .filter(|arg| arg.value_type(ctx) != ValueType::Undefined),
                    _ => None,
                };
                if expression.is_some_and(|expr| !Self::starts_with_plain_assignment(expr)) {
                    return;
                }
            }
            _ => {}
        }
        // Record symbols freed while this list is minimized: a declarator the
        // loop already passed is retried by `drain_dirty_declarators`.
        let dirty_since = ctx.state.pass_changes.dirty_symbols.len();
        let was_recording =
            std::mem::replace(&mut ctx.state.pass_changes.record_dirty_symbols, true);
        let mut new_stmts = Self::minimize_statement_list(stmts.take_in(ctx), ctx);

        // Drop a trailing unconditional jump statement if applicable
        if let Some(last_stmt) = new_stmts.last()
            && Self::can_remove_termination_statement(last_stmt, ctx)
        {
            let dropped = new_stmts.pop().unwrap();
            ctx.drop_statement(&dropped);
        }
        if !ctx.is_tree_shake_only() && ctx.parent().is_function_body() {
            Self::drop_trailing_jump_in_statements(&mut new_stmts, Jump::Return(&None), ctx);
        }
        if ctx.state.pass_changes.dirty_symbols.len() > dirty_since {
            Self::drain_dirty_declarators(&mut new_stmts, dirty_since, ctx);
            // A nested call leaves its records to the enclosing list.
            if !was_recording {
                ctx.state.pass_changes.dirty_symbols.truncate(dirty_since);
            }
        }
        ctx.state.pass_changes.record_dirty_symbols = was_recording;
        if ctx.options().join_vars
            && new_stmts.len() >= 3
            && !ctx.current_scope_flags().contains_direct_eval()
        {
            Self::join_bare_lets(&mut new_stmts, ctx);
        }
        *stmts = new_stmts;
    }

    fn minimize_statement_list(
        mut stmts: ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> ArenaVec<'a, Statement<'a>> {
        // With no following statements to consume, reuse the input buffer for the result.
        if stmts.len() == 1 {
            let stmt = stmts.pop().unwrap();
            let mut pending = ArenaVec::new_in(ctx).into_iter();
            Self::minimize_statement(stmt, &mut pending, &mut stmts, ctx);
            return stmts;
        }

        let mut new_stmts = ArenaVec::with_capacity_in(stmts.len(), ctx);
        let mut old_stmts = stmts.into_iter();
        let mut is_control_flow_dead = false;
        let mut keep_var = KeepVar::new();
        let mut identity_drops = 0u32;
        while let Some(stmt) = old_stmts.next() {
            if is_control_flow_dead
                && !stmt.is_module_declaration()
                && !matches!(stmt.as_declaration(), Some(Declaration::FunctionDeclaration(_)))
                && !Self::declares_lexical_export(&stmt, ctx)
            {
                // Harvest any `var` bindings so they re-emit at the end of
                // the block (see `keep_var.get_variable_declaration_statement`
                // below).
                keep_var.visit_statement(&stmt);
                // Re-flag the peephole loop so the next iteration runs with
                // refreshed reference counts and the unused-declarator pass
                // can remove bindings that this drop just orphaned (e.g.
                // `var x = {}` after dropping `module.exports = x;`).
                if dead_drop_mutates_ast(&stmt) {
                    ctx.drop_statement(&stmt);
                } else {
                    identity_drops += 1;
                }
                continue; // drop: `stmt` is intentionally not pushed into `new_stmts`.
            }
            Self::minimize_statement(stmt, &mut old_stmts, &mut new_stmts, ctx);
            // A statement that never completes normally — a direct jump, a
            // kept block ending in a jump, an if/else or try/catch where
            // every branch jumps — makes the rest of the list unreachable.
            // https://github.com/rolldown/rolldown/issues/10184
            if !is_control_flow_dead
                && !old_stmts.as_slice().is_empty()
                && new_stmts.last().is_some_and(Statement::is_terminated)
            {
                is_control_flow_dead = true;
            }
        }
        if let Some(stmt) = keep_var.get_variable_declaration_statement(ctx) {
            match Self::remove_unused_variable_declaration(stmt, ctx) {
                // Multiple identity-dropped `var x;`s coalesce into a single
                // `var x, y;`. The individual drops looked byte-identical, but
                // the combined re-emit is a real AST change — re-flag so the
                // fixed-point loop doesn't terminate one iteration early.
                Some(stmt) => {
                    new_stmts.push(stmt);
                    if identity_drops > 1 {
                        ctx.notice_change();
                    }
                }
                // The harvested `var` was entirely unused; the net effect of
                // drop + re-hoist + remove is removing the declaration, even
                // though every individual drop was classified as identity.
                None => ctx.notice_change(),
            }
        }
        new_stmts
    }

    /// React Compiler emits `let a; if (...) ...; let b; if (...) ...` (#31309).
    /// Give assignment folding and single-use inlining first chance at each
    /// declaration before joining the remaining slots.
    fn join_bare_lets(
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let mut target: Option<(usize, &mut VariableDeclaration<'a>)> = None;
        let mut retry_from = None;
        let mut iter = stmts.iter_mut().enumerate().peekable();
        while let Some((index, stmt)) = iter.next() {
            let Statement::VariableDeclaration(decl) = stmt else { continue };
            if decl.kind != VariableDeclarationKind::Let || decl.declare {
                continue;
            }
            // Only the last binding can absorb a following assignment, so
            // neither move this declaration nor append more bindings to it.
            if let Some(last) = decl.declarations.last()
                && last.init.is_none()
                && let BindingPattern::BindingIdentifier(id) = &last.id
                && let Some((_, next)) = iter.peek()
                && Self::may_initialize_let(id, next, ctx)
            {
                continue;
            }
            if let Some((previous_index, previous)) = &mut target
                && decl.declarations.iter().all(|d| Self::can_move_bare_let(d, ctx))
            {
                if let Some(first) = decl.declarations.first() {
                    ctx.state.move_comments(decl.node_id(), first.node_id());
                }
                previous.declarations.append(&mut decl.declarations);
                retry_from.get_or_insert(*previous_index + 1);
            } else {
                target = Some((index, decl));
            }
        }

        let Some(start) = retry_from else { return };
        ctx.notice_change();
        // Retry only the affected suffix, once. Removing a declaration can
        // unblock a preceding early return, or expose a run of expressions
        // that can fuse into a single return. Keep the original output buffer.
        let mut suffix = stmts.split_off(start);
        suffix.retain(|stmt| {
            !matches!(stmt, Statement::VariableDeclaration(decl) if decl.declarations.is_empty())
        });
        let mut pending = suffix.into_iter();
        while let Some(stmt) = pending.next() {
            Self::minimize_statement(stmt, &mut pending, stmts, ctx);
        }
    }

    /// A guard such as `enabled() && (x = 1)` can become unconditional
    /// after inlining. Keep the write adjacent so the next pass can fold
    /// it into the declaration and propagate the constant.
    fn may_initialize_let(
        id: &BindingIdentifier<'a>,
        stmt: &Statement<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        let expr = match stmt {
            Statement::ExpressionStatement(s) => &s.expression,
            Statement::ReturnStatement(s) => {
                let Some(expr) = &s.argument else { return false };
                expr
            }
            Statement::ThrowStatement(s) => &s.argument,
            Statement::IfStatement(s) => &s.test,
            Statement::SwitchStatement(s) => &s.discriminant,
            _ => return false,
        };
        let first = match expr {
            Expression::SequenceExpression(seq) => &seq.expressions[0],
            _ => expr,
        };
        let Expression::LogicalExpression(logical) = first else { return false };
        let Expression::AssignmentExpression(assign) = &logical.right else { return false };
        let AssignmentTarget::AssignmentTargetIdentifier(write) = &assign.left else {
            return false;
        };
        // A plain flag has already had its constant propagated on the
        // in-order walk. More complex guards may need another pass.
        assign.operator.is_assign()
            && write.name == id.name
            && !logical.left.is_identifier_reference()
            && assign.right.evaluate_value(ctx).is_some()
    }

    fn can_move_bare_let(
        decl: &VariableDeclarator<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        let BindingPattern::BindingIdentifier(id) = &decl.id else { return false };
        let symbol_id = id.symbol_id();
        if decl.init.is_some()
            || decl.type_annotation.is_some()
            || decl.definite
            || ctx.scoping().symbol_scope_id(symbol_id) != ctx.current_scope_id()
            || !matches!(
                ctx.state.symbols.value(symbol_id).map(|v| v.origin),
                Some(ValueOrigin::BareLet)
            )
        {
            return false;
        }
        // Even a later function declaration can be called before this statement.
        // Check only this binding's references, never rescan the statements between slots.
        !ctx.scoping_references(symbol_id).any(|reference| {
            Self::read_crosses_function_boundary(reference.scope_id(), ctx.current_scope_id(), ctx)
        })
    }

    /// Retry declarations in this statement list whose binding lost its last
    /// live reference while the list was being minimized, after the loop had
    /// already passed the declarator. Callers run it only when such a binding
    /// was recorded (`dirty_since` onwards), so lists it cannot help pay
    /// nothing. Statement indices stay stable while it runs: emptied
    /// declarations are kept as placeholders and removed at the end.
    ///
    /// Removing one declarator can dirty more symbols, so chains such as
    /// `var a = 0; var b = [a, a]; var c = [b, b];` collapse without another
    /// pass.
    ///
    /// Based on the approach in #25589.
    fn drain_dirty_declarators(
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        dirty_since: usize,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if !Self::can_remove_unused_declarators(ctx) {
            return;
        }
        // Only a list that declares a recorded symbol can gain anything. The
        // recorded slice is usually one or two symbols long; sort a copy when
        // it is long so the check stays linear in the list's declarators.
        let recorded = &ctx.state.pass_changes.dirty_symbols[dirty_since..];
        let sorted_recorded = (recorded.len() > 16).then(|| {
            let mut sorted = ArenaVec::from_iter_in(recorded.iter().copied(), &ctx.allocator());
            sorted.sort_unstable_by_key(|symbol_id| symbol_id.index());
            sorted
        });
        let is_recorded = |symbol_id: SymbolId| match &sorted_recorded {
            Some(sorted) => {
                sorted.binary_search_by_key(&symbol_id.index(), |id| id.index()).is_ok()
            }
            None => recorded.contains(&symbol_id),
        };
        let mut declaration_count = 0;
        let mut owns_dirty_symbol = false;
        for stmt in stmts.iter() {
            let Statement::VariableDeclaration(var_decl) = stmt else { continue };
            for decl in &var_decl.declarations {
                let BindingPattern::BindingIdentifier(ident) = &decl.id else { continue };
                declaration_count += 1;
                owns_dirty_symbol |= is_recorded(ident.symbol_id());
            }
        }
        if !owns_dirty_symbol {
            return;
        }

        // A sorted flat index avoids one allocation per symbol while still
        // supporting several declarations of a redeclared symbol.
        let mut declarations_by_symbol =
            ArenaVec::<(SymbolId, usize)>::with_capacity_in(declaration_count, ctx);
        for (statement_index, stmt) in stmts.iter().enumerate() {
            let Statement::VariableDeclaration(var_decl) = stmt else { continue };
            for decl in &var_decl.declarations {
                let BindingPattern::BindingIdentifier(ident) = &decl.id else { continue };
                declarations_by_symbol.push((ident.symbol_id(), statement_index));
            }
        }
        declarations_by_symbol.sort_unstable_by_key(|(symbol_id, statement_index)| {
            (symbol_id.index(), *statement_index)
        });
        declarations_by_symbol.dedup();

        // One scan handles every declarator in a statement. A statement's
        // pending bit stays set until its scan starts, so symbols dirtied in
        // the meantime do not queue it twice.
        let mut pending = BitSet::new_in(stmts.len(), ctx.allocator());
        let empty = ArenaVec::new_in(ctx);
        let mut worklist = std::mem::replace(&mut ctx.state.dirty_statement_scratch, empty);
        let mut cursor = dirty_since;

        loop {
            while cursor < ctx.state.pass_changes.dirty_symbols.len() {
                let symbol_id = ctx.state.pass_changes.dirty_symbols[cursor];
                cursor += 1;
                let start =
                    declarations_by_symbol.partition_point(|(candidate, _)| *candidate < symbol_id);
                let end = declarations_by_symbol
                    .partition_point(|(candidate, _)| *candidate <= symbol_id);
                for &(_, index) in &declarations_by_symbol[start..end] {
                    if !pending.has_bit(index) {
                        pending.set_bit(index);
                        worklist.push(index);
                    }
                }
            }
            let Some(statement_index) = worklist.pop() else { break };
            pending.unset_bit(statement_index);
            let Statement::VariableDeclaration(var_decl) = &mut stmts[statement_index] else {
                unreachable!("only variable declarations are queued");
            };
            let kind = var_decl.kind;
            let mut previous = None;
            let mut removed_leading = false;
            var_decl.declarations.retain_mut(|decl| {
                if !Self::should_remove_unused_declarator(decl, kind, ctx) {
                    previous = Some(Self::inlinable_symbol(decl));
                    return true;
                }
                // Reuse the unused-expression reducer. If it leaves an
                // observable residue, keep the declarator for the next pass
                // to lower; any reductions already made stay valid.
                if let Some(mut init) = decl.init.take() {
                    if !Self::remove_unused_expression(&mut init, ctx) {
                        decl.init = Some(init);
                        previous = Some(Self::inlinable_symbol(decl));
                        return true;
                    }
                    ctx.drop_expression(&init);
                }
                ctx.drop_variable_declarator(decl);
                match previous {
                    Some(previous) => Self::revisit_if_single_use(previous, ctx),
                    None => removed_leading = true,
                }
                false
            });
            if removed_leading {
                let previous = Self::last_declared_symbol(&stmts[..statement_index], ctx);
                Self::revisit_if_single_use(previous, ctx);
            }
        }
        ctx.state.dirty_statement_scratch = worklist;

        // References in emptied declarations were already dropped above.
        stmts.retain(|stmt| {
            !matches!(stmt, Statement::VariableDeclaration(decl) if decl.declarations.is_empty())
        });
        if ctx.is_tree_shake_only()
            && stmts
                .windows(2)
                .any(|pair| Self::initializes_bare_declarator(&pair[0], &pair[1], ctx))
        {
            ctx.state.request_late_rewrite();
        }
    }

    /// Whether `next` starts by assigning a binding that `stmt` declares without
    /// an initializer: `var a; a = b();` → `var a = b();`
    fn initializes_bare_declarator(
        stmt: &Statement<'a>,
        next: &Statement<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        let Statement::VariableDeclaration(var_decl) = stmt else { return false };
        let Statement::ExpressionStatement(next) = next else { return false };
        let first = match &next.expression {
            Expression::SequenceExpression(sequence) => &sequence.expressions[0],
            expr => expr,
        };
        let Expression::AssignmentExpression(assign) = first else { return false };
        let AssignmentTarget::AssignmentTargetIdentifier(target) = &assign.left else {
            return false;
        };
        let target = ctx.scoping().get_reference(target.reference_id()).symbol_id();
        assign.operator.is_assign()
            && target.is_some()
            && var_decl.declarations.iter().any(|decl| {
                decl.init.is_none()
                    && matches!(&decl.id, BindingPattern::BindingIdentifier(id)
                        if Some(id.symbol_id()) == target)
            })
    }

    /// The symbol whose initializer single-use inlining could move out of `decl`.
    fn inlinable_symbol(decl: &VariableDeclarator<'a>) -> Option<SymbolId> {
        decl.init.as_ref()?;
        decl.id.get_binding_identifier().map(BindingIdentifier::symbol_id)
    }

    /// [`Self::inlinable_symbol`] of the declarator that directly precedes
    /// whatever follows `stmts`.
    fn last_declared_symbol(
        stmts: &[Statement<'a>],
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> Option<SymbolId> {
        let mut end = stmts.len();
        loop {
            end = Self::skip_hoisted_functions(&stmts[..end], ctx);
            let Statement::VariableDeclaration(var_decl) = stmts[..end].last()? else {
                return None;
            };
            if let Some(decl) = var_decl.declarations.last() {
                return Self::inlinable_symbol(decl);
            }
            end -= 1;
        }
    }

    /// A declarator was removed after single-use inlining ran, so the code
    /// after it now directly follows `previous`. Ask for the pass that inlines
    /// `previous` there if it is read once.
    fn revisit_if_single_use(
        previous: Option<SymbolId>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only()
            && let Some(symbol_id) = previous
            && ctx.state.symbols.value(symbol_id).is_some()
        {
            let references = ctx.state.symbols.references(symbol_id);
            if !references.has_multiple_reads() && !references.has_writes() {
                ctx.state.request_late_rewrite();
            }
        }
    }

    /// Some parsers cannot parse long conditional expressions.
    /// See <https://bugzilla.mozilla.org/show_bug.cgi?id=2033215>
    fn conditional_expression_count_exceeded(expr: &Expression<'a>) -> bool {
        let mut depth = 0u16;
        let mut current = expr;
        while let Expression::ConditionalExpression(c) = current {
            depth += 1;
            if depth == 500 {
                return true;
            }
            current = &c.alternate;
        }
        false
    }

    fn minimize_statement(
        mut stmt: Statement<'a>,
        stmts: &mut StatementIter<'a>,
        result: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if !ctx.is_tree_shake_only()
            && let Some(decl) = Self::previous_variable_declaration(result)
            && decl.kind == VariableDeclarationKind::Let
            && let Some(last) = decl.declarations.last_mut()
            && last.init.is_none()
            && let BindingPattern::BindingIdentifier(binding) = &last.id
        {
            Self::fold_initial_let_read(&mut stmt, binding, &mut last.init, ctx);
        }
        match stmt {
            Statement::EmptyStatement(_) => (),
            // A later statement may have dropped the last reference since we visited the declaration.
            Statement::FunctionDeclaration(ref f) => {
                if let Some(id) = &f.id
                    && ctx.state.symbols.usage(id.symbol_id()).is_unused()
                    && Self::can_remove_unused_function(id.symbol_id(), ctx)
                {
                    ctx.drop_statement(&stmt);
                } else {
                    result.push(stmt);
                }
            }
            Statement::VariableDeclaration(var_decl) => {
                Self::handle_variable_declaration(var_decl, result, ctx);
            }
            Statement::ExpressionStatement(expr_stmt) => {
                Self::handle_expression_statement(expr_stmt, result, ctx);
            }
            Statement::SwitchStatement(switch_stmt) => {
                Self::handle_switch_statement(switch_stmt, result, ctx);
            }
            Statement::IfStatement(if_stmt) => {
                Self::handle_if_statement(stmts, if_stmt, result, ctx);
            }
            Statement::ReturnStatement(ret_stmt) => {
                Self::handle_return_statement(ret_stmt, result, ctx);
            }
            Statement::BreakStatement(_) | Statement::ContinueStatement(_) => {
                if !ctx.is_tree_shake_only()
                    && let Some(target) = Jump::from_unlabeled_jump(&stmt)
                {
                    Self::drop_trailing_jump_in_statements(result, target, ctx);
                }
                result.push(stmt);
            }
            Statement::ThrowStatement(throw_stmt) => {
                Self::handle_throw_statement(throw_stmt, result, ctx);
            }
            Statement::ForStatement(for_stmt) => {
                Self::handle_for_statement(for_stmt, result, ctx);
            }
            Statement::ForInStatement(for_in_stmt) => {
                Self::handle_for_in_statement(for_in_stmt, result, ctx);
            }
            Statement::ForOfStatement(for_of_stmt) => {
                Self::handle_for_of_statement(for_of_stmt, result, ctx);
            }
            Statement::BlockStatement(block_stmt) => Self::handle_block(result, block_stmt, ctx),
            Statement::ExportDeclaration(export) => {
                Self::handle_export_declaration(export, result, ctx);
            }
            stmt => result.push(stmt),
        }
    }

    /// `export const a = 1; export const b = 2` => `export const a = 1, b = 2`
    fn handle_export_declaration(
        mut export: ArenaBox<'a, ExportDeclaration<'a>>,
        result: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let export_id = export.node_id();
        if ctx.options().join_vars
            && let Declaration::VariableDeclaration(var_decl) = &mut export.declaration
            && !var_decl.declare
            && let Some(Statement::ExportDeclaration(prev_export)) = result.last_mut()
            && let Declaration::VariableDeclaration(prev_var_decl) = &mut prev_export.declaration
            && !prev_var_decl.declare
            && prev_var_decl.kind == var_decl.kind
            && let Some(first) = var_decl.declarations.first()
        {
            let first = first.node_id();
            ctx.state.move_comments(export_id, first);
            ctx.state.move_comments(var_decl.node_id(), first);
            prev_var_decl.declarations.append(&mut var_decl.declarations);
            ctx.notice_change();
            return;
        }
        result.push(Statement::ExportDeclaration(export));
    }

    /// Merge `expr` expression with the previous expression statement or emit as a new one.
    fn push_new_expression_stmt_to_result(
        expr: Expression<'a>,
        result: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.options().sequences
            && let Some(Statement::ExpressionStatement(prev_expr_stmt)) = result.last_mut()
        {
            let span = prev_expr_stmt.span;
            ctx.replace_expression_with(&mut prev_expr_stmt.expression, |a, ctx| {
                Self::join_sequence(span, a, expr, ctx)
            });
        } else {
            result.push(Statement::new_expression_statement(expr.span(), expr, ctx));
            ctx.notice_change();
        }
    }

    fn skip_hoisted_functions(
        stmts: &[Statement<'a>],
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> usize {
        // Sloppy-mode block/switch function declarations assign to an outer `var` binding at
        // their syntactic position (Annex B.3.2), so only skip them in hoisted/strict scopes.
        let flags = ctx.current_scope_flags();
        let mut end = stmts.len();
        if flags.is_function() || flags.is_top() || flags.is_strict_mode() {
            while end > 0 && matches!(stmts[end - 1], Statement::FunctionDeclaration(_)) {
                end -= 1;
            }
        }
        end
    }

    /// Fold `target` expression into previous expression as sequence
    /// `a; b` -> `a, b`, dropping a read of the local `a` just assigned:
    /// `x = e; return x` -> `return x = e`.
    fn merge_last_expression_into_sequence(
        target: &mut Expression<'a>,
        result: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if !ctx.options().sequences
            || !matches!(result.last(), Some(Statement::ExpressionStatement(_)))
        {
            return;
        }
        let last_epr = result.pop().unwrap();
        let Statement::ExpressionStatement(prev_expr_stmt) = last_epr else { unreachable!() };
        let ExpressionStatement { span, expression: mut a, .. } = prev_expr_stmt.unbox();
        if !ctx.is_tree_shake_only() && Self::collapse_trailing_assignment(&mut a, target, ctx) {
            return;
        }
        ctx.replace_expression_with(target, |b, ctx| Self::join_sequence(span, a, b, ctx));
    }

    /// For variable declarations:
    /// * merge retained declarators across hoisted functions into a declaration of the same
    ///   kind when `join_vars` is enabled or at least one declarator is removed
    /// * remove the variable declarator if it is unused
    /// * keep the initializer if it has side effects
    fn handle_variable_declaration(
        mut var_decl: ArenaBox<'a, VariableDeclaration<'a>>,
        result: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        loop {
            if let Some(first_decl) = var_decl.declarations.first_mut()
                && let Some(first_decl_init) = first_decl.init.as_mut()
                && Self::inline_preceding_statements_into_init(first_decl_init, result, ctx)
            {
                Self::record_inlined_initializer(first_decl, ctx);
            }
            let first_inlined = Self::substitute_single_use_symbol_within_declaration(
                var_decl.kind,
                &mut var_decl.declarations,
                ctx,
            );
            // The new first declarator now follows the preceding statements directly:
            // `var a = x; var b = y, c = { a, b };` → `var c = { a: x, b: y };`
            if !first_inlined || !ctx.is_tree_shake_only() {
                break;
            }
        }

        let kind = var_decl.kind;
        // `if (true) { var a = 0; }` → `var a = 0;`
        if ctx.is_tree_shake_only()
            && kind.is_var()
            && (ctx.parent().is_function_body() || ctx.parent().is_program())
        {
            for decl in &var_decl.declarations {
                if let BindingPattern::BindingIdentifier(id) = &decl.id
                    && ctx.state.symbols.value_was_withheld_by_position(id.symbol_id())
                {
                    ctx.state.symbols.mark_value_improved(id.symbol_id());
                }
            }
        }
        if var_decl
            .declarations
            .iter()
            .all(|d| !Self::should_remove_unused_declarator(d, kind, ctx))
        {
            let end = Self::skip_hoisted_functions(result, ctx);
            if ctx.options().join_vars
                && let Some(Statement::VariableDeclaration(prev_var_decl)) =
                    result[..end].last_mut()
                && kind == prev_var_decl.kind
            {
                if let Some(first) = var_decl.declarations.first() {
                    ctx.state.move_comments(var_decl.node_id(), first.node_id());
                }
                prev_var_decl.declarations.append(&mut var_decl.declarations);
                ctx.notice_change();
            } else {
                result.push(Statement::VariableDeclaration(var_decl));
            }
            return;
        }

        // If `join_vars` is off, but there are unused declarators ... just join them to make our code simpler.
        if let Some(Statement::VariableDeclaration(prev_var_decl)) = result.last()
            && kind == prev_var_decl.kind
        {
            ctx.notice_change();
        }
        let mut original_id = Some(var_decl.node_id());
        let VariableDeclaration { span, declarations, declare, .. } = var_decl.unbox();
        let mut follows_removed = false;
        for mut decl in declarations {
            if Self::should_remove_unused_declarator(&decl, kind, ctx) {
                follows_removed = true;
                // `init` is `mut` because `remove_unused_expression` rewrites
                // it in place (peeling pure-call wrappers, etc). It is taken
                // out first because it may survive as an expression statement
                // — the declarator walk below must not mark its refs dead.
                if let Some(mut init) = decl.init.take() {
                    if Self::remove_unused_expression(&mut init, ctx) {
                        ctx.drop_expression(&init);
                    } else if ctx.is_tree_shake_only() {
                        let stmt = Statement::new_expression_statement(init.span(), init, ctx);
                        ctx.notice_change();
                        if let Some(id) = original_id {
                            ctx.state.preserved_comments.record_effect(id, &stmt);
                        }
                        let Statement::ExpressionStatement(stmt) = stmt else { unreachable!() };
                        Self::handle_expression_statement(stmt, result, ctx);
                    } else {
                        let index = result.len();
                        Self::push_new_expression_stmt_to_result(init, result, ctx);
                        if let Some(id) = original_id
                            && let Some(effect) = result.get(index)
                        {
                            ctx.state.preserved_comments.record_effect(id, effect);
                        }
                    }
                }
                // Walk the rest of the dropped declarator (binding pattern +
                // TS type annotation, which can contain references). Also
                // records the mutation for the fixed-point loop driver.
                ctx.drop_variable_declarator(&decl);
            } else {
                // The removed declarator may have been all that kept the ones before it apart.
                if follows_removed
                    && ctx.is_tree_shake_only()
                    && let Some(init) = &mut decl.init
                    && Self::inline_preceding_statements_into_init(init, result, ctx)
                {
                    Self::record_inlined_initializer(&decl, ctx);
                }
                if let Some(Statement::VariableDeclaration(prev_var_decl)) = result.last_mut()
                    && kind == prev_var_decl.kind
                {
                    if let Some(id) = original_id.take() {
                        ctx.state.move_comments(id, decl.node_id());
                    }
                    prev_var_decl.declarations.push(decl);
                    continue;
                }
                let new_decl =
                    Statement::new_variable_declaration(span, kind, [decl], declare, ctx);
                if let Some(id) = original_id.take() {
                    new_decl.set_node_id(id);
                }
                result.push(new_decl);
            }
        }
    }

    /// Returns whether a single-use value was inlined into `init`.
    fn inline_preceding_statements_into_init(
        init: &mut Expression<'a>,
        result: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        let inlined = Self::substitute_single_use_symbol_in_statement(init, result, ctx, false);
        // "var a; var b = (a = 1, c);" => "var a = 1; var b = c;"
        Self::merge_leading_assignments_to_declaration(init, false, result, ctx);
        inlined
    }

    /// `decl`'s value was recorded before a single-use value was inlined into
    /// its initializer. If that made it constant (`var a = 1, b = a` →
    /// `var b = 1`), the next pass can fold the reads of `decl`.
    fn record_inlined_initializer(
        decl: &VariableDeclarator<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only()
            && let Some(init) = &decl.init
            && let BindingPattern::BindingIdentifier(id) = &decl.id
            && !ctx.state.symbols.has_initialized_constant(id.symbol_id())
            && init.evaluate_value(ctx).is_some()
        {
            ctx.state.symbols.mark_value_improved(id.symbol_id());
        }
    }

    fn handle_expression_statement(
        mut expr_stmt: ArenaBox<'a, ExpressionStatement<'a>>,
        result: &mut ArenaVec<'a, Statement<'a>>,

        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let inlined = Self::substitute_single_use_symbol_in_statement(
            &mut expr_stmt.expression,
            result,
            ctx,
            false,
        );
        // The unused expression was simplified before it held the inlined value.
        if inlined
            && ctx.is_tree_shake_only()
            && Self::remove_unused_expression(&mut expr_stmt.expression, ctx)
        {
            let dropped = Statement::ExpressionStatement(expr_stmt);
            ctx.drop_statement(&dropped);
            return;
        }

        // In a derived constructor, `this` after an unconditional `super()` is safe to drop.
        // Walk backwards through preceding sibling statements looking for `super()`.
        // Only consider top-level expression statements — `super()` inside `if`/loops
        // is conditional and doesn't guarantee `this` is initialized.
        if matches!(expr_stmt.expression, Expression::ThisExpression(_))
            && Self::derived_constructor_this_scope(ctx).is_some()
            && result.iter().rev().any(|stmt| {
                matches!(
                    stmt,
                    Statement::ExpressionStatement(prev)
                        if Self::expression_contains_super_call(&prev.expression)
                )
            })
        {
            let dropped = Statement::ExpressionStatement(expr_stmt);
            ctx.drop_statement(&dropped);
            return;
        }

        // `var a; a = b();` => `var a = b();`
        if Self::merge_leading_assignments_to_declaration(
            &mut expr_stmt.expression,
            true,
            result,
            ctx,
        ) {
            let dropped = Statement::ExpressionStatement(expr_stmt);
            ctx.drop_statement(&dropped);
            return;
        }

        if ctx.options().sequences
            && matches!(result.last(), Some(Statement::FunctionDeclaration(_)))
        {
            let end = Self::skip_hoisted_functions(result, ctx);
            if let Some(Statement::ExpressionStatement(prev)) = result[..end].last()
                && !Self::is_single_use_function_call(&prev.expression, ctx)
            {
                result[end - 1..].rotate_left(1);
            }
        }

        // `a; b;` => `a, b;`
        Self::merge_last_expression_into_sequence(&mut expr_stmt.expression, result, ctx);
        result.push(Statement::ExpressionStatement(expr_stmt));
    }

    fn is_single_use_function_call(
        expr: &Expression<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        let Expression::CallExpression(call) = expr else { return false };
        let Expression::Identifier(callee) = &call.callee else { return false };
        let scoping = ctx.scoping();
        let Some(symbol) = scoping.get_reference(callee.reference_id()).symbol_id() else {
            return false;
        };
        scoping.symbol_flags(symbol).is_function()
            && ctx.scoping_reference_ids_for_count(symbol).len() == 1
    }

    /// Merge a single assignment into a matching uninitialized declarator of the
    /// immediately preceding variable declaration.
    fn merge_assignment_to_declaration(
        assign_expr: &mut AssignmentExpression<'a>,
        var_decl: &mut VariableDeclaration<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        if assign_expr.operator != AssignmentOperator::Assign {
            return false;
        }
        let AssignmentTarget::AssignmentTargetIdentifier(id) = &assign_expr.left else {
            return false;
        };
        let Some(target) = ctx.scoping().get_reference(id.reference_id()).symbol_id() else {
            return false;
        };
        let declaration_kind = var_decl.kind;
        for decl in var_decl.declarations.iter_mut().rev() {
            let BindingPattern::BindingIdentifier(binding) = &decl.id else {
                break;
            };
            if binding.symbol_id() == target {
                if decl.init.is_none()
                    && (declaration_kind.is_var()
                        || Self::can_merge_let_initializer(&assign_expr.right, target, ctx))
                {
                    // "var a; a = b();" => "var a = b();"
                    decl.init = Some(assign_expr.right.take_in(ctx));
                    return true;
                }
                // Note it is not possible to compress like:
                // - "var a = b(); a = c();" => "var a = (b(), c());"
                //   This is not possible as we need to consider cases when `c()` accesses `a`
                // - "var a = 1; a = b();" => "var a = b();"
                //   This is not possible as we need to consider cases when `b()` accesses `a`
                // - "let a; a = foo(a);" => "let a = foo(a);"
                //   This is not possible as TDZ error would be introduced
                break;
            }
            // should not move assignment above variables with initializer to keep the execution order
            if decl.init.is_some() {
                break;
            }
            // should not move assignment above other variables for let
            // this could cause TDZ errors (e.g. `let a, b; a = b;`)
            if declaration_kind == VariableDeclarationKind::Let {
                break;
            }
        }
        false
    }

    fn can_merge_let_initializer(
        rhs: &Expression<'a>,
        target: SymbolId,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        if rhs.is_literal_value(true, ctx) {
            return true;
        }
        // Moving the read into the initializer puts the target in its TDZ.
        // An import can resolve back to the target through a module cycle.
        let Expression::Identifier(id) = rhs else { return false };
        Self::collapsible_local(id, ctx).is_some_and(|source| {
            source != target && !ctx.scoping().symbol_flags(source).is_import()
        })
    }

    fn previous_variable_declaration<'b>(
        result: &'b mut [Statement<'a>],
    ) -> Option<&'b mut VariableDeclaration<'a>> {
        let decl = match result.last_mut()? {
            Statement::ExportDeclaration(export) => &mut export.declaration,
            stmt => stmt.as_declaration_mut()?,
        };
        let Declaration::VariableDeclaration(decl) = decl else { return None };
        Some(decl)
    }

    /// A bare `let` is undefined until the next statement starts evaluating.
    /// IIFE inlining can put that first read in a block's parameter initializer.
    fn fold_initial_let_read(
        stmt: &mut Statement<'a>,
        binding: &BindingIdentifier<'a>,
        init: &mut Option<Expression<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let stmt = match stmt {
            Statement::BlockStatement(block) => {
                let Some(first) = block.body.first_mut() else { return };
                first
            }
            _ => stmt,
        };
        let (expr, initializer) = match stmt {
            Statement::ExpressionStatement(s) => (&mut s.expression, false),
            Statement::VariableDeclaration(decl) => {
                let Some(expr) = decl.declarations.first_mut().and_then(|d| d.init.as_mut()) else {
                    return;
                };
                (expr, true)
            }
            _ => return,
        };
        let expr = match expr {
            Expression::SequenceExpression(seq) => &mut seq.expressions[0],
            _ => expr,
        };
        let target = binding.symbol_id();
        let assign = match expr {
            Expression::LogicalExpression(logical)
                if matches!(logical.operator, LogicalOperator::Or | LogicalOperator::Coalesce) =>
            {
                let Expression::Identifier(read) = &logical.left else { return };
                if ctx.scoping().get_reference(read.reference_id()).symbol_id() != Some(target) {
                    return;
                }
                let Expression::AssignmentExpression(assign) = &mut logical.right else { return };
                if !assign.operator.is_assign() {
                    return;
                }
                assign
            }
            Expression::AssignmentExpression(assign)
                if matches!(
                    assign.operator,
                    AssignmentOperator::LogicalOr | AssignmentOperator::LogicalNullish
                ) =>
            {
                assign
            }
            _ => return,
        };
        let AssignmentTarget::AssignmentTargetIdentifier(write) = &assign.left else { return };
        let reference = ctx.scoping().get_reference(write.reference_id());
        if reference.symbol_id() != Some(target) {
            return;
        }

        // An empty object has no dependencies on the inner scope. Keep the
        // assignment's value as a plain alias for the next inlining pass.
        let lift = initializer
            && matches!(&assign.right, Expression::ObjectExpression(obj) if obj.properties.is_empty());
        if !lift && assign.operator.is_assign() {
            ctx.replace_expression_with(expr, Self::take_logical_right);
            return;
        }
        let scope = reference.scope_id();
        let (span, name) = (write.span, write.name);
        let outer = ctx.current_scope_id();
        ctx.set_current_scope_id(scope);
        let value = assign.right.take_in(ctx);
        let replacement = if lift {
            *init = Some(value);
            ctx.new_read_identifier(span, name, Some(target))
        } else {
            ctx.new_local_assignment(assign.span, name, target, value)
        };
        ctx.set_current_scope_id(outer);
        ctx.replace_expression(expr, replacement);
    }

    /// Fold leading assignments in `expr` into the variable declaration.
    fn merge_leading_assignments_to_declaration(
        expr: &mut Expression<'a>,
        value_is_discarded: bool,
        result: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        let deferred_sequence =
            !ctx.is_tree_shake_only() && Self::starts_with_plain_assignment(expr);
        if let Some(decl) = Self::previous_variable_declaration(result)
            && matches!(decl.kind, VariableDeclarationKind::Var | VariableDeclarationKind::Let)
            && Self::try_merge_leading_assignments(expr, value_is_discarded, decl, ctx)
        {
            return true;
        }
        if deferred_sequence {
            Self::compact_sequence(expr, ctx);
        }
        false
    }

    fn merge_statement_head_expression(
        expr: &mut Expression<'a>,
        target: SubstitutionTarget,
        result: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        Self::substitute_single_use_symbol_in_statement_target(expr, target, result, ctx, false);
        Self::merge_leading_assignments_to_declaration(expr, false, result, ctx);
        Self::merge_last_expression_into_sequence(expr, result, ctx);
    }

    fn try_merge_leading_assignments(
        expr: &mut Expression<'a>,
        value_is_discarded: bool,
        decl: &mut VariableDeclaration<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        match expr {
            // "var a; a = b();" => "var a = b();"
            Expression::AssignmentExpression(assign_expr) if value_is_discarded => {
                Self::merge_assignment_to_declaration(assign_expr, decl, ctx)
            }
            // "var a; return a = b(), c;" => "var a = b(); return c;"
            Expression::SequenceExpression(sequence_expr) => {
                // The value of the last expression is observed unless discarded.
                let limit = sequence_expr.expressions.len() - usize::from(!value_is_discarded);
                let first_non_merged_index =
                    sequence_expr.expressions.iter_mut().take(limit).position(|expr| match expr {
                        Expression::AssignmentExpression(assign_expr) => {
                            !Self::merge_assignment_to_declaration(assign_expr, decl, ctx)
                        }
                        Expression::SequenceExpression(_) => {
                            !Self::try_merge_leading_assignments(expr, true, decl, ctx)
                        }
                        _ => true,
                    });
                // `None` means every candidate merged, so the whole prefix is taken.
                let taken = first_non_merged_index.unwrap_or(limit);
                if taken == 0 {
                    return false;
                }
                match sequence_expr.expressions.len() - taken {
                    // all elements are merged
                    0 => true,
                    // all elements are merged except for the last expression
                    1 => {
                        let only_expr = sequence_expr.expressions.pop().unwrap();
                        ctx.replace_expression(expr, only_expr);
                        false
                    }
                    // The sequence stays in the AST, so remove the targets here.
                    _ => {
                        for dropped in sequence_expr.expressions.drain(0..taken) {
                            ctx.drop_expression(&dropped);
                        }
                        false
                    }
                }
            }
            _ => false,
        }
    }

    fn can_switch_case_be_inlined(case: &SwitchCase<'a>) -> bool {
        // The `if` test runs outside the switch scope, so it must not depend on
        // bindings declared in the case body, as in `case x: let x;`.
        if case.test.as_ref().is_some_and(|test| !test.is_literal())
            && case.consequent.iter().any(Self::statement_cares_about_scope)
        {
            return false;
        }

        !FindNestedJump::has_unlabelled_break(&case.consequent)
    }

    fn handle_switch_statement(
        mut switch_stmt: ArenaBox<'a, SwitchStatement<'a>>,
        result: &mut ArenaVec<'a, Statement<'a>>,

        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        Self::merge_statement_head_expression(
            &mut switch_stmt.discriminant,
            SubstitutionTarget::Condition,
            result,
            ctx,
        );

        if !ctx.is_tree_shake_only()
            && switch_stmt.cases.len() == 1
            && Self::can_switch_case_be_inlined(&switch_stmt.cases[0])
            && let Some(case) = switch_stmt.cases.pop()
        {
            ctx.notice_change();
            let switch_scope_id = switch_stmt.scope_id();
            let SwitchStatement { span: switch_span, discriminant, .. } = switch_stmt.unbox();
            let SwitchCase { span: case_span, test, mut consequent, .. } = case;

            let block_stmt =
                if consequent.len() == 1 && matches!(consequent[0], Statement::BlockStatement(_)) {
                    consequent.pop().unwrap()
                } else {
                    Statement::new_block_statement_with_scope_id(
                        case_span,
                        consequent,
                        switch_scope_id,
                        ctx,
                    )
                };

            if let Some(test) = test {
                result.push(Statement::new_if_statement(
                    switch_span,
                    Expression::new_binary_expression(
                        SPAN,
                        discriminant,
                        BinaryOperator::StrictEquality,
                        test,
                        ctx,
                    ),
                    block_stmt,
                    None,
                    ctx,
                ));
                return;
            }

            if !discriminant.is_literal() {
                Self::push_new_expression_stmt_to_result(discriminant, result, ctx);
            }

            result.push(block_stmt);
            return;
        }

        result.push(Statement::SwitchStatement(switch_stmt));
    }

    fn handle_if_statement(
        stmts: &mut StatementIter<'a>,
        mut if_stmt: ArenaBox<'a, IfStatement<'a>>,
        result: &mut ArenaVec<'a, Statement<'a>>,

        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        Self::merge_statement_head_expression(
            &mut if_stmt.test,
            SubstitutionTarget::Condition,
            result,
            ctx,
        );

        if ctx.options().sequences {
            if let Some(Statement::IfStatement(prev_if_stmt)) = result.last_mut()
                && prev_if_stmt.alternate.is_none()
                && if_stmt.consequent.is_terminated()
                && prev_if_stmt.consequent.content_eq(&if_stmt.consequent)
            {
                // Merge previous stmt if its terminated and both have same content
                // `if (a) JUMP; if (b) JUMP;` => `if (a || b) JUMP;`
                // `if (a) { b; JUMP }; if (b) { b; JUMP };` => `if (a || b) { b; JUMP };`
                let previous = result.pop().unwrap();
                let Statement::IfStatement(previous) = previous else { unreachable!() };
                let previous = previous.unbox();
                let span = if_stmt.test.span();
                ctx.replace_expression_with(&mut if_stmt.test, |test, ctx| {
                    Self::join_with_left_associative_op(
                        span,
                        LogicalOperator::Or,
                        previous.test,
                        test,
                        ctx,
                    )
                });
                ctx.drop_statement(&previous.consequent);
            }

            let consequent_tail = match &if_stmt.consequent {
                Statement::BlockStatement(block) => block.body.last(),
                stmt => Some(stmt),
            };
            let can_merge_with_alternate = consequent_tail
                .is_some_and(|stmt| Self::can_remove_termination_statement(stmt, ctx));
            if !ctx.is_tree_shake_only()
                && let Some(target) = consequent_tail.and_then(Jump::from_unlabeled_jump)
                && let Some(Statement::BlockStatement(alternate)) = &mut if_stmt.alternate
                && alternate.body.last().is_some_and(|stmt| target.matches(stmt))
            {
                let jump = alternate.body.pop().unwrap();
                Self::drop_trailing_jump_in_body(&mut if_stmt.consequent, target, ctx);
                result.push(Statement::IfStatement(if_stmt));
                result.push(jump);
                return;
            }
            if can_merge_with_alternate {
                // Don't do this transformation if the branch condition could
                // potentially access symbols declared later on in this scope below.
                // If so, inverting the branch condition and nesting statements after
                // this in a block would break that access which is a behavior change.
                //
                //   // This transformation is incorrect
                //   if (a()) return; function a() {}
                //   if (!a()) { function a() {} }
                //
                //   // This transformation is incorrect
                //   if (a(() => b)) return; let b;
                //   if (a(() => b)) { let b; }
                //
                let can_move_branch_condition_outside_scope =
                    !if_stmt.alternate.as_ref().is_some_and(Self::statement_cares_about_scope)
                        && !stmts.as_slice().iter().any(Self::statement_cares_about_scope);

                if can_move_branch_condition_outside_scope {
                    let drained_stmts = stmts.by_ref();
                    let mut body = if let Some(alternate) = if_stmt.alternate.take() {
                        ArenaVec::from_iter_in(iter::once(alternate).chain(drained_stmts), ctx)
                    } else {
                        ArenaVec::from_iter_in(drained_stmts, ctx)
                    };
                    let span = if body.is_empty() { SPAN } else { body[0].span() };
                    Self::minimize_statements(&mut body, ctx);
                    let alternate = if body.len() == 1 {
                        body.remove(0)
                    } else {
                        let scope_id = ctx.create_child_scope_of_current(ScopeFlags::empty());
                        Statement::new_block_statement_with_scope_id(span, body, scope_id, ctx)
                    };

                    if let Statement::BlockStatement(block) = &mut if_stmt.consequent {
                        ctx.drop_statement(&block.body.pop().unwrap());
                        // after removal check if there is one remaining stmt and if it requires block
                        // IfStatement is excluded as we would add it afterward in `try_minimize_if`
                        if block.body.len() == 1
                            && !matches!(&block.body[0], Statement::IfStatement(_))
                            && !Self::statement_cares_about_scope(&block.body[0])
                        {
                            let new_stmt = block.body.remove(0);
                            ctx.replace_statement(&mut if_stmt.consequent, new_stmt);
                        }
                        if_stmt.alternate = Some(alternate);
                    } else {
                        ctx.replace_expression_with(&mut if_stmt.test, |test, ctx| {
                            Self::minimize_not(test.span(), test, ctx, true)
                        });
                        // Inverting `!x || !(x = f())` exposes `x && (x = f())`.
                        Self::minimize_logical_expression(&mut if_stmt.test, ctx);
                        ctx.replace_statement(&mut if_stmt.consequent, alternate);
                    }

                    let mut if_stmt = Statement::IfStatement(if_stmt);
                    Self::try_minimize_if(&mut if_stmt, ctx);
                    ctx.notice_change();
                    Self::minimize_statement(if_stmt, stmts, result, ctx);
                    return;
                }
            }

            if !if_stmt.alternate.as_ref().is_none_or(Self::statement_cares_about_scope)
                && if_stmt.consequent.is_terminated()
                && let Some(stmt) = if_stmt.alternate.take()
            {
                // "if (a) return b; else if (c) return d; else return e;" => "if (a) return b; if (c) return d; return e;"
                ctx.notice_change();
                result.push(Statement::IfStatement(if_stmt));
                Self::minimize_statement(stmt, stmts, result, ctx);
                return;
            }
        }

        result.push(Statement::IfStatement(if_stmt));
    }

    fn handle_return_statement(
        mut ret_stmt: ArenaBox<'a, ReturnStatement<'a>>,
        result: &mut ArenaVec<'a, Statement<'a>>,

        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if let Some(ret_argument_expr) = &mut ret_stmt.argument {
            Self::substitute_single_use_symbol_in_statement(ret_argument_expr, result, ctx, false);
            // `var a; return a = b(), c;` => `var a = b(); return c;`
            Self::merge_leading_assignments_to_declaration(ret_argument_expr, false, result, ctx);
        }

        if let Some(argument) = &ret_stmt.argument
            && argument.value_type(ctx) == ValueType::Undefined
            // `return undefined` has a different semantic in async generator function.
            && !ctx.is_closest_function_scope_an_async_generator()
        {
            let mut argument = ret_stmt.argument.take().unwrap();
            // The new expression statement has no exit of its own in this pass.
            if ctx.is_tree_shake_only() && Self::remove_unused_expression(&mut argument, ctx) {
                ctx.drop_expression(&argument);
            } else if argument.may_have_side_effects(ctx) {
                // `x; return a,void 0;` -> `x,a,void 0; return;`
                // `return a,void 0;` -> `a,void 0; return;`
                if ctx.is_tree_shake_only() {
                    let stmt = ExpressionStatement::boxed(argument.span(), argument, ctx);
                    ctx.notice_change();
                    Self::handle_expression_statement(stmt, result, ctx);
                } else {
                    Self::push_new_expression_stmt_to_result(argument, result, ctx);
                }
            } else {
                // `return void 0;` -> `return;`
                ctx.drop_expression(&argument);
            }
        } else if let Some(argument) = &mut ret_stmt.argument {
            // `a; return b;` => `return b, c;`
            Self::merge_last_expression_into_sequence(argument, result, ctx);
        }

        // `if (a) return b; return c;` => `return a ? b : c;`
        // `if (a) return; return;` => `a; return;`
        if ctx.options().sequences {
            'return_loop: while !result.is_empty() {
                if let Some(Statement::IfStatement(if_stmt)) = result.last()
                    && if_stmt.alternate.is_none()
                    && let Statement::ReturnStatement(prev_return) = &if_stmt.consequent
                {
                    let prev_has_arg = prev_return.argument.is_some();
                    let ret_has_arg = ret_stmt.argument.is_some();

                    if !prev_has_arg && !ret_has_arg {
                        // `if (a) return; return;` => `a; return;`
                        ctx.notice_change();
                        let prev_stmt = result.pop().unwrap();
                        let Statement::IfStatement(prev_if) = prev_stmt else { unreachable!() };
                        let test_expr = prev_if.unbox().test;

                        Self::push_new_expression_stmt_to_result(test_expr, result, ctx);
                        break 'return_loop;
                    }

                    // do not collapse if conditional count exceeded
                    if ret_stmt
                        .argument
                        .as_ref()
                        .is_some_and(Self::conditional_expression_count_exceeded)
                    {
                        break 'return_loop;
                    }
                    // do not collapse if return could be removed
                    if !ret_has_arg && ctx.parent().is_function_body() {
                        break 'return_loop;
                    }
                    // do not collapse if parent is async generator and any of arguments is empty
                    if (!prev_has_arg || !ret_has_arg)
                        && ctx.is_closest_function_scope_an_async_generator()
                    {
                        break 'return_loop;
                    }

                    // `if (a) return b; return c;` => `return a ? b : c;`
                    ctx.notice_change();
                    let prev_stmt = result.pop().unwrap();
                    let Statement::IfStatement(prev_if) = prev_stmt else { unreachable!() };
                    let prev_if = prev_if.unbox();
                    let Statement::ReturnStatement(mut prev_return) = prev_if.consequent else {
                        unreachable!()
                    };

                    let left_span = prev_return.span();
                    let right_span = ret_stmt.span();
                    // "if (a) return; return b;" => "return a ? void 0 : b;"
                    let left = prev_return
                        .argument
                        .take()
                        .unwrap_or_else(|| Expression::new_void_0(left_span, ctx));
                    // "if (a) return a; return;" => "return a ? b : void 0;"
                    let right = ret_stmt
                        .argument
                        .take()
                        .unwrap_or_else(|| Expression::new_void_0(right_span, ctx));

                    let argument =
                        Self::minimize_conditional(prev_if.span, prev_if.test, left, right, ctx);
                    ret_stmt.argument = Some(argument);
                } else {
                    break 'return_loop;
                }
            }
        }

        if !ctx.is_tree_shake_only()
            && ret_stmt.argument.as_ref().is_none_or(Self::is_pure_primitive_literal)
            // In an async generator, `return <expr>` performs an implicit `Await(<expr>)`
            // before leaving enclosing blocks (ECMA-262 §14.10.1). Moving it out of a block
            // would run `using` / `await using` disposal before that microtask suspension.
            && !(ret_stmt.argument.is_some() && ctx.is_closest_function_scope_an_async_generator())
        {
            Self::drop_trailing_jump_in_statements(result, Jump::Return(&ret_stmt.argument), ctx);
        }

        result.push(Statement::ReturnStatement(ret_stmt));
    }

    fn last_runtime_statement_index(stmts: &[Statement<'_>]) -> Option<usize> {
        stmts.iter().rposition(|stmt| {
            !matches!(
                stmt,
                Statement::VariableDeclaration(decl)
                    if decl.kind.is_var() && decl.declarations.iter().all(|d| d.init.is_none())
            )
        })
    }

    pub(super) fn is_pure_primitive_literal(expr: &Expression<'_>) -> bool {
        match expr {
            Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
            | Expression::NumericLiteral(_)
            | Expression::BigIntLiteral(_)
            | Expression::StringLiteral(_) => true,
            Expression::UnaryExpression(e) => match e.operator {
                UnaryOperator::Void | UnaryOperator::LogicalNot => {
                    matches!(e.argument, Expression::NumericLiteral(_))
                }
                UnaryOperator::UnaryNegation => {
                    matches!(
                        e.argument,
                        Expression::NumericLiteral(_) | Expression::BigIntLiteral(_)
                    )
                }
                _ => false,
            },
            _ => false,
        }
    }

    pub(super) fn drop_trailing_jump_in_switch(
        switch: &mut SwitchStatement<'a>,
        target: Jump<'_, 'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        for case in switch.cases.iter_mut().rev() {
            Self::drop_trailing_jump_in_statements(&mut case.consequent, target, ctx);
            if Self::last_runtime_statement_index(&case.consequent).is_some() {
                break;
            }
        }
    }

    pub(super) fn drop_trailing_jump_in_body(
        stmt: &mut Statement<'a>,
        target: Jump<'_, 'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if Self::drop_trailing_jump(stmt, target, ctx) {
            ctx.replace_statement(stmt, Statement::new_empty_statement(stmt.span(), ctx));
        }
    }

    fn drop_trailing_jump_in_statements(
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        target: Jump<'_, 'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let Some(idx) = Self::last_runtime_statement_index(stmts) else { return };
        if Self::drop_trailing_jump(&mut stmts[idx], target, ctx) {
            let dropped = stmts.remove(idx);
            ctx.drop_statement(&dropped);
        }
    }

    fn drop_trailing_jump(
        stmt: &mut Statement<'a>,
        target: Jump<'_, 'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        match stmt {
            Statement::BlockStatement(block) => {
                Self::drop_trailing_jump_in_statements(&mut block.body, target, ctx);
                false
            }
            Statement::IfStatement(if_stmt) => {
                Self::drop_trailing_jump_in_body(&mut if_stmt.consequent, target, ctx);
                if let Some(alternate) = &mut if_stmt.alternate
                    && Self::drop_trailing_jump(alternate, target, ctx)
                {
                    let dropped = if_stmt.alternate.take().unwrap();
                    ctx.drop_statement(&dropped);
                }
                false
            }
            Statement::TryStatement(try_stmt) => {
                if try_stmt.finalizer.is_some() {
                    return false;
                }
                if let Some(handler) = &mut try_stmt.handler {
                    Self::drop_trailing_jump_in_statements(&mut handler.body.body, target, ctx);
                    Self::drop_trailing_jump_in_statements(&mut try_stmt.block.body, target, ctx);
                }
                false
            }
            Statement::SwitchStatement(switch_stmt) if !matches!(target, Jump::Break) => {
                Self::drop_trailing_jump_in_switch(switch_stmt, target, ctx);
                false
            }
            _ => target.matches(stmt),
        }
    }

    fn handle_throw_statement(
        mut throw_stmt: ArenaBox<'a, ThrowStatement<'a>>,
        result: &mut ArenaVec<'a, Statement<'a>>,

        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        Self::merge_statement_head_expression(
            &mut throw_stmt.argument,
            SubstitutionTarget::Throw,
            result,
            ctx,
        );

        // `if (a) throw b; throw c;` => `throw a ? b : c;`
        if ctx.options().sequences {
            'Loop: while !result.is_empty() {
                if let Some(Statement::IfStatement(if_stmt)) = result.last()
                    && if_stmt.alternate.is_none()
                    && matches!(&if_stmt.consequent, Statement::ThrowStatement(_))
                    && !Self::conditional_expression_count_exceeded(&throw_stmt.argument)
                {
                    ctx.notice_change();
                    let prev_stmt = result.pop().unwrap();
                    let Statement::IfStatement(prev_if) = prev_stmt else { unreachable!() };
                    let prev_if = prev_if.unbox();
                    let Statement::ThrowStatement(prev_throw) = prev_if.consequent else {
                        unreachable!()
                    };

                    ctx.replace_expression_with(&mut throw_stmt.argument, |expr, ctx| {
                        Self::minimize_conditional(
                            prev_if.span,
                            prev_if.test,
                            prev_throw.unbox().argument,
                            expr,
                            ctx,
                        )
                    });
                } else {
                    break 'Loop;
                }
            }
        }

        result.push(Statement::ThrowStatement(throw_stmt));
    }

    fn handle_for_statement(
        mut for_stmt: ArenaBox<'a, ForStatement<'a>>,
        result: &mut ArenaVec<'a, Statement<'a>>,

        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if let Some(init) = &mut for_stmt.init {
            match init {
                ForStatementInit::VariableDeclaration(var_decl) => {
                    let declaration_kind = var_decl.kind;
                    loop {
                        if let Some(first_decl) = var_decl.declarations.first_mut()
                            && let Some(first_decl_init) = first_decl.init.as_mut()
                        {
                            let is_block_scoped_decl = !declaration_kind.is_var();
                            if Self::substitute_single_use_symbol_in_statement(
                                first_decl_init,
                                result,
                                ctx,
                                is_block_scoped_decl,
                            ) {
                                Self::record_inlined_initializer(first_decl, ctx);
                            }
                        }
                        let first_inlined = Self::substitute_single_use_symbol_within_declaration(
                            var_decl.kind,
                            &mut var_decl.declarations,
                            ctx,
                        );
                        if !first_inlined || !ctx.is_tree_shake_only() {
                            break;
                        }
                    }
                }
                match_expression!(ForStatementInit) => {
                    let init = init.to_expression_mut();
                    Self::substitute_single_use_symbol_in_statement(init, result, ctx, false);
                    // "var a; for (a = b(), c; ;) d;" => "var a = b(); for (c; ;) d;"
                    if Self::merge_leading_assignments_to_declaration(init, true, result, ctx)
                        && let Some(old_init) = for_stmt.init.take()
                    {
                        ctx.drop_expression(old_init.to_expression());
                    }
                }
            }
        }

        if let Some(ForStatementInit::VariableDeclaration(var_decl)) = &mut for_stmt.init {
            let declaration_kind = var_decl.kind;
            let old_len = var_decl.declarations.len();
            let mut previous = None;
            var_decl.declarations.retain_mut(|decl| {
                let should_keep =
                    !Self::should_remove_unused_declarator(decl, declaration_kind, ctx)
                        || decl.init.as_ref().is_some_and(|init| {
                            Self::has_side_effects_or_preserved_iife(init, ctx)
                        });
                if should_keep {
                    previous = Some(Self::inlinable_symbol(decl));
                } else {
                    // Same leak hazard as `remove_unused_variable_declaration`:
                    // the `retain` silently drops the declarator, so its refs
                    // (init and TS type annotation) need an explicit walk to
                    // reach `PassChanges`.
                    ctx.drop_variable_declarator(decl);
                    let previous =
                        previous.unwrap_or_else(|| Self::last_declared_symbol(result, ctx));
                    Self::revisit_if_single_use(previous, ctx);
                }
                should_keep
            });
            if old_len != var_decl.declarations.len() {
                if var_decl.declarations.is_empty() {
                    for_stmt.init = None;
                }
                ctx.notice_change();
            }
        }

        if ctx.options().sequences {
            match result.last_mut() {
                Some(Statement::ExpressionStatement(_)) => {
                    if let Some(init) = &mut for_stmt.init {
                        if let Some(init) = init.as_expression_mut() {
                            // `a; for (b;;) c;` => `for (a, b;;) c;`
                            Self::merge_last_expression_into_sequence(init, result, ctx);
                        }
                    } else {
                        let previous = result.pop().unwrap();
                        let Statement::ExpressionStatement(previous) = previous else {
                            unreachable!()
                        };
                        for_stmt.init = Some(ForStatementInit::from(previous.unbox().expression));
                        ctx.notice_change();
                    }
                }
                Some(Statement::VariableDeclaration(prev_var_decl)) => {
                    if let Some(init) = &mut for_stmt.init {
                        if prev_var_decl.kind.is_var()
                            && let ForStatementInit::VariableDeclaration(var_decl) = init
                            && var_decl.kind.is_var()
                        {
                            var_decl
                                .declarations
                                .splice(0..0, prev_var_decl.declarations.drain(..));
                            let dropped = result.pop().unwrap();
                            ctx.drop_statement(&dropped);
                        }
                    } else if prev_var_decl.kind.is_var() {
                        let Some(Statement::VariableDeclaration(prev_var_decl)) = result.pop()
                        else {
                            unreachable!()
                        };
                        for_stmt.init = Some(ForStatementInit::VariableDeclaration(prev_var_decl));
                        ctx.notice_change();
                    }
                }
                _ => {}
            }
        }
        result.push(Statement::ForStatement(for_stmt));
    }

    fn handle_for_in_statement(
        mut for_in_stmt: ArenaBox<'a, ForInStatement<'a>>,
        result: &mut ArenaVec<'a, Statement<'a>>,

        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        // Annex B.3.5 allows initializers in non-strict mode
        // <https://tc39.es/ecma262/multipage/additional-ecmascript-features-for-web-browsers.html#sec-initializers-in-forin-statement-heads>
        // That is evaluated before the right hand side is evaluated. So, in that case, skip the single use substitution.
        if !matches!(&for_in_stmt.left, ForStatementLeft::VariableDeclaration(var_decl) if var_decl.has_init())
        {
            let is_block_scoped_decl = matches!(&for_in_stmt.left, ForStatementLeft::VariableDeclaration(var_decl) if !var_decl.kind.is_var());
            Self::substitute_single_use_symbol_in_statement(
                &mut for_in_stmt.right,
                result,
                ctx,
                is_block_scoped_decl,
            );
            // "var a; for (b in a = c(), d) e;" => "var a = c(); for (b in d) e;"
            if !for_in_stmt.left.is_lexical_declaration() {
                Self::merge_leading_assignments_to_declaration(
                    &mut for_in_stmt.right,
                    false,
                    result,
                    ctx,
                );
            }
        }

        if ctx.options().sequences {
            match result.last() {
                // "a; for (var b in c) d" => "for (var b in a, c) d"
                Some(Statement::ExpressionStatement(_)) => {
                    // Annex B.3.5 allows initializers in non-strict mode
                    // <https://tc39.es/ecma262/multipage/additional-ecmascript-features-for-web-browsers.html#sec-initializers-in-forin-statement-heads>
                    // Only allow inlining when the for-in variable is declared with `var` and
                    // there's not a side-effectful initializer.
                    // Block-scoped declarations (let/const) can cause variable shadowing issues
                    // where the inlined expression might reference a variable with the same name
                    // as the for-in variable, but after inlining, it would incorrectly refer to
                    // the shadowed for-in variable instead.
                    // <https://github.com/oxc-project/oxc/issues/18650>
                    let can_inline = if let ForStatementLeft::VariableDeclaration(var_decl) =
                        &for_in_stmt.left
                    {
                        match var_decl.declarations.as_slice() {
                            [decl] => {
                                var_decl.kind.is_var()
                                    && !decl
                                        .init
                                        .as_ref()
                                        .is_some_and(|init| init.may_have_side_effects(ctx))
                            }
                            _ => false,
                        }
                    } else {
                        true
                    };
                    if can_inline {
                        Self::merge_last_expression_into_sequence(
                            &mut for_in_stmt.right,
                            result,
                            ctx,
                        );
                    }
                }
                // "var a; for (a in b) c" => "for (var a in b) c"
                Some(Statement::VariableDeclaration(_)) => {
                    Self::merge_prev_var_decl_into_for_left(&mut for_in_stmt.left, result, ctx);
                }
                _ => {}
            }
        }
        result.push(Statement::ForInStatement(for_in_stmt));
    }

    fn handle_for_of_statement(
        mut for_of_stmt: ArenaBox<'a, ForOfStatement<'a>>,
        result: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let is_block_scoped_decl = matches!(&for_of_stmt.left, ForStatementLeft::VariableDeclaration(var_decl) if !var_decl.kind.is_var());
        Self::substitute_single_use_symbol_in_statement(
            &mut for_of_stmt.right,
            result,
            ctx,
            is_block_scoped_decl,
        );

        if !for_of_stmt.left.is_lexical_declaration() {
            // "var a; for (b of a = c(), d) e;" => "var a = c(); for (b of d) e;"
            Self::merge_leading_assignments_to_declaration(
                &mut for_of_stmt.right,
                false,
                result,
                ctx,
            );
        }

        // "var a; for (a of b) c" => "for (var a of b) c"
        Self::merge_prev_var_decl_into_for_left(&mut for_of_stmt.left, result, ctx);
        result.push(Statement::ForOfStatement(for_of_stmt));
    }

    /// `"var a; for (a in b) c"` => `"for (var a in b) c"`
    /// `"var a; for (a of b) c"` => `"for (var a of b) c"`
    fn merge_prev_var_decl_into_for_left(
        left: &mut ForStatementLeft<'a>,
        result: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if let ForStatementLeft::AssignmentTargetIdentifier(id) = left
            && let Some(Statement::VariableDeclaration(prev_var_decl)) = result.last()
            && prev_var_decl.kind.is_var()
            && let [decl] = prev_var_decl.declarations.as_slice()
            && decl.init.is_none()
            && let BindingPattern::BindingIdentifier(decl_id) = &decl.id
            && id.name == decl_id.name
        {
            let Some(Statement::VariableDeclaration(prev_var_decl)) = result.pop() else {
                unreachable!()
            };
            let new_left = ForStatementLeft::VariableDeclaration(prev_var_decl);
            ctx.replace_for_statement_left(left, new_left);
        }
    }

    /// `appendIfOrLabelBodyPreservingScope`: <https://github.com/evanw/esbuild/blob/v0.24.2/internal/js_parser/js_parser.go#L9839>
    fn handle_block(
        result: &mut ArenaVec<'a, Statement<'a>>,
        block_stmt: ArenaBox<'a, BlockStatement<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let keep_block = block_stmt.body.iter().any(Self::statement_cares_about_scope);
        if keep_block {
            result.push(Statement::BlockStatement(block_stmt));
        } else {
            ctx.notice_change();
            let mut body = block_stmt.unbox().body;
            if ctx.is_tree_shake_only() {
                // The body was minimized as its own list. Its statements now have new
                // preceding siblings, for example a declaration to inline from.
                let start = result.len();
                let mut stmts = body.into_iter();
                while let Some(stmt) = stmts.next() {
                    Self::minimize_statement(stmt, &mut stmts, result, ctx);
                }
                // The enclosing list only checks its last statement for a jump, so
                // `return; var a;` hides one. The next pass drops what follows it.
                if let Some([jumps @ .., _]) = result.get(start..)
                    && jumps.iter().any(Statement::is_terminated)
                {
                    ctx.state.request_late_rewrite();
                }
            } else {
                result.append(&mut body);
            }
        }
    }

    /// Whether a separate `export { a }` names something that this statement declares. Such a name
    /// must be declared even if the module never gets there. `var`s are kept by [`KeepVar`].
    fn declares_lexical_export(
        stmt: &Statement<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        if !ctx.source_type().is_module() {
            return false;
        }
        let mut is_export = false;
        let mut visit = |id: &BindingIdentifier<'a>| {
            is_export |= ctx.state.symbols.is_implicitly_observable(id.symbol_id());
        };
        match stmt {
            // Every `using` binding is implicitly observable because of disposal, so only one
            // that something still refers to (such as `export { a }`) can be exported.
            Statement::VariableDeclaration(declaration) if declaration.kind.is_using() => {
                declaration.bound_names(&mut |id| {
                    is_export |= !ctx.symbol_has_no_live_references(id.symbol_id());
                });
            }
            Statement::VariableDeclaration(declaration) if declaration.kind.is_lexical() => {
                declaration.bound_names(&mut visit);
            }
            Statement::ClassDeclaration(class) => class.bound_names(&mut visit),
            _ => {}
        }
        is_export
    }

    /// `statementCaresAboutScope`: <https://github.com/evanw/esbuild/blob/v0.24.2/internal/js_parser/js_parser.go#L9754-L9768>
    pub fn statement_cares_about_scope(stmt: &Statement<'a>) -> bool {
        match stmt {
            Statement::BlockStatement(_)
            | Statement::EmptyStatement(_)
            | Statement::DebuggerStatement(_)
            | Statement::ExpressionStatement(_)
            | Statement::IfStatement(_)
            | Statement::ForStatement(_)
            | Statement::ForInStatement(_)
            | Statement::ForOfStatement(_)
            | Statement::DoWhileStatement(_)
            | Statement::WhileStatement(_)
            | Statement::WithStatement(_)
            | Statement::TryStatement(_)
            | Statement::SwitchStatement(_)
            | Statement::ReturnStatement(_)
            | Statement::ThrowStatement(_)
            | Statement::BreakStatement(_)
            | Statement::ContinueStatement(_) => false,
            Statement::LabeledStatement(label) => Self::statement_cares_about_scope(&label.body),
            Statement::VariableDeclaration(decl) => !decl.kind.is_var(),
            _ => true,
        }
    }

    pub(super) fn expand_object_shorthand(
        prop: &mut ObjectProperty<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if prop.shorthand && prop.key.is_specific_id("__proto__") {
            let key = PropertyKey::new_string_literal(prop.key.span(), "__proto__", None, ctx);
            ctx.replace_property_key(&mut prop.key, key);
        }
        prop.shorthand = false;
    }

    /// Inline single-use variable declarations where possible:
    /// ```js
    /// // before
    /// let x = fn();
    /// return x.y();
    ///
    /// // after
    /// return fn().y();
    /// ```
    ///
    /// part of `mangleStmts`: <https://github.com/evanw/esbuild/blob/v0.25.9/internal/js_parser/js_parser.go#L9111-L9189>
    /// `substituteSingleUseSymbolInStmt`: <https://github.com/evanw/esbuild/blob/v0.25.9/internal/js_parser/js_parser.go#L9583>
    fn substitute_single_use_symbol_in_statement(
        expr_in_stmt: &mut Expression<'a>,
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
        non_scoped_literal_only: bool,
    ) -> bool {
        Self::substitute_single_use_symbol_in_statement_target(
            expr_in_stmt,
            SubstitutionTarget::Other,
            stmts,
            ctx,
            non_scoped_literal_only,
        )
    }

    /// [`Self::substitute_single_use_symbol_in_statement`] for a target that
    /// needs special handling, see [`SubstitutionTarget`].
    #[inline]
    fn substitute_single_use_symbol_in_statement_target(
        expr_in_stmt: &mut Expression<'a>,
        target: SubstitutionTarget,
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
        non_scoped_literal_only: bool,
    ) -> bool {
        if Self::is_script_root_scope(ctx)
            || ctx.current_scope_flags().contains_direct_eval()
            || expr_in_stmt.is_literal()
        {
            return false;
        }

        let mut inlined = false;
        let mut read = stmts.len();
        let mut write = read;
        loop {
            let next = Self::skip_hoisted_functions(&stmts[..read], ctx);
            if next == 0 {
                break;
            }
            let Statement::VariableDeclaration(prev_var_decl) = &mut stmts[next - 1] else {
                break;
            };
            if prev_var_decl.kind.is_using() {
                break;
            }
            let old_len = prev_var_decl.declarations.len();
            let new_len = Self::substitute_single_use_symbol_in_expression_from_declarators(
                expr_in_stmt,
                target,
                &mut prev_var_decl.declarations,
                ctx,
                non_scoped_literal_only,
            );
            // The inlined declarators' inits were already taken out by the
            // substitution, but the discarded declarators themselves still
            // need a drop walk — their TS type annotations can hold resolved
            // references (computed keys in a type literal).
            if new_len == 0 {
                inlined = true;
                if read == write {
                    write = next;
                } else {
                    for index in (next..read).rev() {
                        write -= 1;
                        stmts.swap(index, write);
                    }
                }
                ctx.drop_statement(&stmts[next - 1]);
                read = next - 1;
            } else if old_len != new_len {
                inlined = true;
                for decl in prev_var_decl.declarations.drain(new_len..) {
                    ctx.drop_variable_declarator(&decl);
                }
                break;
            } else {
                break;
            }
        }
        if read < write {
            stmts.drain(read..write);
        }
        inlined
    }

    /// Returns whether the first declarator was inlined into a later one.
    fn substitute_single_use_symbol_within_declaration(
        kind: VariableDeclarationKind,
        declarations: &mut ArenaVec<'a, VariableDeclarator<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        if Self::is_script_root_scope(ctx)
            || ctx.current_scope_flags().contains_direct_eval()
            || kind.is_using()
        {
            return false;
        }

        let mut first_inlined = false;
        let mut i = 1;
        while i < declarations.len() {
            let (prev_decls, [decl, ..]) = declarations.split_at_mut(i) else { unreachable!() };
            let Some(decl_init) = &mut decl.init else {
                i += 1;
                continue;
            };
            let old_len = prev_decls.len();
            let new_len = Self::substitute_single_use_symbol_in_expression_from_declarators(
                decl_init,
                SubstitutionTarget::Other,
                prev_decls,
                ctx,
                false,
            );
            if old_len != new_len {
                first_inlined |= new_len == 0;
                let drop_count = old_len - new_len;
                // Same drop-walk requirement as the truncate above: the
                // drained declarators' type annotations can hold references.
                for decl in declarations.drain(i - drop_count..i) {
                    ctx.drop_variable_declarator(&decl);
                }
                i -= drop_count;
                Self::record_inlined_initializer(&declarations[i], ctx);
            }
            i += 1;
        }
        first_inlined
    }

    /// Returns new length.
    ///
    /// CONTRACT: the consumed suffix `declarators[new_len..]` is the caller's
    /// to discard, and the caller must route each discarded declarator through
    /// `ctx.drop_variable_declarator` (or an enclosing `drop_statement`) — the
    /// inlined inits are already taken out, but binding patterns and TS type
    /// annotations can still hold resolved references that would otherwise
    /// leak past the incremental scoping refresh.
    fn substitute_single_use_symbol_in_expression_from_declarators(
        target_expr: &mut Expression<'a>,
        target: SubstitutionTarget,
        declarators: &mut [VariableDeclarator<'a>],
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
        non_scoped_literal_only: bool,
    ) -> usize {
        let last_non_inlined_index = declarators.iter_mut().rposition(|prev_decl| {
            let Some(prev_decl_init) = &mut prev_decl.init else {
                return true;
            };
            let BindingPattern::BindingIdentifier(prev_decl_id) = &prev_decl.id else {
                return true;
            };
            // Don't inline `var e` inside `catch (e) { ... }`. Removing the var declarator
            // would lose the function-scoped hoisting that `var` provides. The declarator
            // carries the catch parameter's symbol because its initializer assigns there;
            // `Scoping::catch_var_binding` identifies the separate enclosing binding.
            if ctx.scoping().symbol_flags(prev_decl_id.symbol_id()).is_catch_variable() {
                return true;
            }
            // A `var` in a block is bound in the enclosing var scope, where a direct eval
            // can read it even when the current block has no eval.
            let binding_scope_id = ctx.scoping().symbol_scope_id(prev_decl_id.symbol_id());
            if ctx.scoping().scope_flags(binding_scope_id).contains_direct_eval() {
                return true;
            }
            if ctx.is_expression_whose_name_needs_to_be_kept(prev_decl_init) {
                return true;
            }
            ctx.debug_assert_reference_counts_current(prev_decl_id.symbol_id());
            if ctx.state.symbols.value(prev_decl_id.symbol_id()).is_none() {
                return true;
            }
            let references = ctx.state.symbols.references(prev_decl_id.symbol_id());
            // Implicitly observable bindings remain live independently of
            // their resolved-reference count.
            // An `export { foo }` specifier also contributes a reference, but
            // consult the shared metadata explicitly for consistency with the
            // other count-based consumers.
            if ctx.state.symbols.is_implicitly_observable(prev_decl_id.symbol_id())
                || references.has_multiple_reads()
                || references.has_writes()
            {
                return true;
            }
            if non_scoped_literal_only && !prev_decl_init.is_literal_value(false, ctx) {
                return true;
            }
            !SingleUseSubstituter::substitute(
                target_expr,
                target,
                prev_decl_id.name,
                prev_decl_init,
                ctx,
            )
        });
        match last_non_inlined_index {
            None => 0,
            Some(last_non_inlined_index) => last_non_inlined_index + 1,
        }
    }

    /// Returns `true` if the statement is an unconditional termination that can be
    /// safely removed:
    /// - Unlabeled `continue` statements that terminate a loop body
    /// - Bare `return` statements that terminate a function body
    fn can_remove_termination_statement(
        stmt: &Statement<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        match stmt {
            // unlabeled `continue;` that terminates a `for`, `for...in`, `for...of`, `while`, `do...while` body.
            Statement::ContinueStatement(stmt) if stmt.label.is_none() => {
                matches!(
                    ctx.ancestor(1),
                    Ancestor::ForStatementBody(_)
                        | Ancestor::ForInStatementBody(_)
                        | Ancestor::ForOfStatementBody(_)
                        | Ancestor::WhileStatementBody(_)
                        | Ancestor::DoWhileStatementBody(_)
                )
            }
            // unlabeled `break;` that terminates a `do...while` body if test is false.
            Statement::BreakStatement(stmt) if stmt.label.is_none() => match ctx.ancestor(1) {
                Ancestor::DoWhileStatementBody(do_while) => {
                    do_while.test().get_side_free_boolean_value(ctx) == Some(false)
                }
                _ => false,
            },
            // bare `return;` in function-body scope.
            Statement::ReturnStatement(stmt) if stmt.argument.is_none() => {
                ctx.parent().is_function_body()
            }
            _ => false,
        }
    }
}

/// What the expression that receives a single-use value is to its statement.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SubstitutionTarget {
    /// A `throw` argument, which is never marked pure.
    Throw,
    /// An `if` test or `switch` discriminant. The statement has already exited,
    /// so a constant condition needs another pass to fold.
    Condition,
    Other,
}

/// `substituteSingleUseSymbolInExpr`: <https://github.com/evanw/esbuild/blob/v0.25.9/internal/js_parser/js_parser.go#L9642>
struct SingleUseSubstituter<'a, 'b, M: Mode = FullMode> {
    search_for: Ident<'a>,
    replacement: &'b mut Expression<'a>,
    replacement_has_side_effect: bool,
    /// Whether the expression about to be visited may be marked pure. Only
    /// the target itself can be a `throw` argument, which never is.
    may_set_pure: bool,
    /// Tree-shake-only mode: a parent may fold once it holds the replacement.
    replacement_enables_fold: bool,
    ctx: &'b mut TraverseCtx<'a, MinifierState<'a, M>>,
}

impl<'a, 'b, M: Mode> SingleUseSubstituter<'a, 'b, M> {
    fn substitute(
        target_expr: &mut Expression<'a>,
        target: SubstitutionTarget,
        search_for: Ident<'a>,
        replacement: &'b mut Expression<'a>,
        ctx: &'b mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        let replacement_has_side_effect = replacement.may_have_side_effects(ctx);
        let replacement_enables_fold =
            ctx.is_tree_shake_only() && Self::is_foldable_operand(replacement, ctx);
        // `(0, () => {})` keeps its `0` only in some positions.
        let is_sequence = matches!(replacement, Expression::SequenceExpression(_));
        let mut substituter = Self {
            search_for,
            replacement,
            replacement_has_side_effect,
            may_set_pure: target != SubstitutionTarget::Throw,
            replacement_enables_fold,
            ctx,
        };
        let inlined = substituter.visit_expr(target_expr) == ControlFlow::Break(true);
        if inlined
            && replacement_enables_fold
            && (is_sequence
                || target == SubstitutionTarget::Condition
                    && (target_expr.evaluate_value_to_boolean(substituter.ctx).is_some()
                        || target_expr.evaluate_value(substituter.ctx).is_some()))
        {
            substituter.ctx.state.request_late_rewrite();
        }
        inlined
    }

    /// Whether the tree-shake-only folds can learn more from `expr` than from
    /// the identifier it replaces.
    fn is_foldable_operand(
        expr: &Expression<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        match expr {
            // An alias of a constant: `var a = 1, b = a; b || c()`.
            Expression::Identifier(_) => expr.evaluate_value(ctx).is_some(),
            Expression::ThisExpression(_)
            | Expression::CallExpression(_)
            | Expression::AwaitExpression(_)
            | Expression::YieldExpression(_)
            | Expression::StaticMemberExpression(_)
            | Expression::ComputedMemberExpression(_)
            | Expression::PrivateFieldExpression(_) => false,
            _ => true,
        }
    }

    /// Whether a tree-shake-only exit pass may fold `expr` now that one of its
    /// operands was replaced. It may report a fold that does not happen, which
    /// only costs a pass.
    fn may_fold(expr: &Expression<'a>, ctx: &TraverseCtx<'a, MinifierState<'a, M>>) -> bool {
        let is_constant = |e: &Expression<'a>| e.evaluate_value(ctx).is_some();
        let is_known_boolean = |e: &Expression<'a>| e.evaluate_value_to_boolean(ctx).is_some();
        match expr {
            Expression::TemplateLiteral(e) => {
                e.expressions.iter().any(|e| e.to_js_string(ctx).is_some() || is_constant(e))
            }
            Expression::ObjectExpression(e) => e.properties.iter().any(|property| {
                matches!(property, ObjectPropertyKind::SpreadProperty(spread)
                    if spread.argument.is_literal()
                        || matches!(
                            spread.argument,
                            Expression::ObjectExpression(_)
                                | Expression::ArrayExpression(_)
                                | Expression::ArrowFunctionExpression(_)
                                | Expression::FunctionExpression(_)
                        )
                        || is_constant(&spread.argument))
            }),
            Expression::BinaryExpression(e) => {
                let is_known_operand =
                    |e: &Expression<'a>| is_constant(e) || e.to_js_string(ctx).is_some();
                // `a + "b" + "c"` and `typeof a === "undefined"` fold with one constant operand.
                let is_operand = |e: &Expression<'a>| {
                    matches!(
                        e,
                        Expression::BinaryExpression(_)
                            | Expression::TemplateLiteral(_)
                            | Expression::UnaryExpression(_)
                    ) || is_known_operand(e)
                };
                is_constant(expr)
                    || (is_known_operand(&e.left) || is_known_operand(&e.right))
                        && is_operand(&e.left)
                        && is_operand(&e.right)
            }
            Expression::UnaryExpression(_)
            | Expression::StaticMemberExpression(_)
            | Expression::ComputedMemberExpression(_) => is_constant(expr),
            Expression::LogicalExpression(e) => {
                is_known_boolean(&e.left)
                    || is_known_boolean(&e.right)
                    || e.operator.is_coalesce() && !e.left.value_type(ctx).is_undetermined()
            }
            Expression::ConditionalExpression(e) => is_known_boolean(&e.test),
            Expression::ChainExpression(_) => true,
            Expression::CallExpression(e) => {
                matches!(
                    e.callee,
                    Expression::FunctionExpression(_) | Expression::ArrowFunctionExpression(_)
                ) || ctx.is_global_expr("Number", &e.callee)
            }
            Expression::SequenceExpression(e) => {
                // An unused item can also shrink: `({} + a(), b)` → `(`${a()}`, b)`.
                e.expressions.iter().rev().skip(1).any(|e| !e.is_literal())
            }
            _ => false,
        }
    }

    /// Visit `target_expr` with [`Self::visit_expr_inner`]. In tree-shake-only
    /// mode, an inlined value can enable a fold in an expression that has
    /// already exited (`` `${a}px` `` → `` `${12}px` ``). No fact read records
    /// that, so ask for the pass that folds it.
    fn visit_expr(&mut self, target_expr: &mut Expression<'a>) -> ControlFlow<bool> {
        let was_operand = target_expr.is_identifier_reference();
        let result = self.visit_expr_inner(target_expr);
        if result == ControlFlow::Break(true)
            && self.replacement_enables_fold
            && !was_operand
            && Self::may_fold(target_expr, self.ctx)
        {
            self.ctx.state.request_late_rewrite();
        }
        result
    }

    fn replacement_may_change(&self) -> bool {
        !self.replacement.is_literal_value(true, self.ctx)
            && PeepholeOptimizations::member_part_blocks_reorder(self.replacement, self.ctx)
    }

    /// Returns `ControlFlow::Break(true)` when the expression is successfully replaced.
    /// Returns `ControlFlow::Break(false)` when the expression is not replaced, and cannot try the subsequent expressions.
    /// Returns `ControlFlow::Continue(())` when the expression is not replaced, and can try the subsequent expressions.
    fn visit_expr_inner(&mut self, target_expr: &mut Expression<'a>) -> ControlFlow<bool> {
        let may_set_pure = std::mem::replace(&mut self.may_set_pure, true);
        match target_expr {
            Expression::Identifier(id) => {
                if id.name == self.search_for {
                    let mut new_expr = self.replacement.take_in(self.ctx);
                    // Later passes look up @__NOINLINE__ by the call's original start offset.
                    if !new_expr.is_call_expression()
                        || !self.ctx.state.is_no_inline(new_expr.span())
                    {
                        *new_expr.span_mut() = id.span;
                    }
                    if new_expr.is_literal() {
                        new_expr.set_node_id(id.node_id());
                    }
                    self.ctx.replace_expression(target_expr, new_expr);
                    return ControlFlow::Break(true);
                }
                // If the identifier is not a getter and the identifier is read-only,
                // we know that the value is same even if we reordered the expression.
                // Imported names are live bindings, so local read-only status is
                // insufficient for them.
                //
                // But a lexical binding that is closed over from an enclosing
                // function/module scope may still be in its Temporal Dead Zone
                // when this function runs (e.g. the function is called before the
                // binding's declaration executes). Reordering its read earlier —
                // in particular before a side-effecting replacement such as an
                // `await` — can surface a `ReferenceError` that the original order
                // avoids. https://github.com/rolldown/rolldown/issues/9959
                if !PeepholeOptimizations::identifier_read_blocks_reorder(id, self.ctx) {
                    return ControlFlow::Continue(());
                }
            }
            Expression::AwaitExpression(await_expr) => {
                self.visit_expr(&mut await_expr.argument)?;
            }
            Expression::YieldExpression(yield_expr) => {
                if let Some(argument) = &mut yield_expr.argument {
                    self.visit_expr(argument)?;
                }
            }
            Expression::ImportExpression(import_expr) => {
                // Move bundler directives to the inlined source without overwriting
                // the initializer's own annotations.
                let source_id = import_expr.source.node_id();
                let result = self.visit_expr(&mut import_expr.source);
                self.ctx.state.move_comments(source_id, import_expr.source.node_id());
                result?;

                // Loading is asynchronous, but specifier conversion and option
                // evaluation (including attribute getters) happen synchronously.
                let may_run_user_code = import_expr.options.is_some()
                    || matches!(
                        import_expr.source.value_type(self.ctx),
                        ValueType::Object | ValueType::Undetermined
                    );
                if !self.replacement_has_side_effect
                    && !import_expr.source.may_have_side_effects(self.ctx)
                    && (!may_run_user_code || !self.replacement_may_change())
                {
                    return ControlFlow::Continue(());
                }
            }
            Expression::UnaryExpression(unary_expr) => {
                if unary_expr.operator.is_typeof()
                    && unary_expr.argument.is_specific_id(self.search_for)
                    && let Expression::Identifier(id) = self.replacement
                    && self.ctx.is_global_reference(id)
                {
                    return ControlFlow::Break(false);
                }
                if !unary_expr.operator.is_delete() {
                    self.visit_expr(&mut unary_expr.argument)?;
                }
            }
            Expression::StaticMemberExpression(member_expr) => {
                self.visit_expr(&mut member_expr.object)?;
            }
            Expression::BinaryExpression(binary_expr) => {
                self.visit_expr(&mut binary_expr.left)?;
                self.visit_expr(&mut binary_expr.right)?;
            }
            Expression::AssignmentExpression(assign_expr) => {
                if let Expression::AssignmentExpression(inner) = &assign_expr.right
                    && inner.right.is_specific_id(self.search_for)
                    && self.replacement.is_anonymous_function_definition()
                {
                    return ControlFlow::Break(false);
                }
                if assign_expr.left.may_have_side_effects(self.ctx) {
                    // Do not reorder past a side effect in an assignment target, as that may
                    // change the replacement value. For example, "fn()" may change "a" here:
                    // ```js
                    // let a = 1;
                    // foo[fn()] = a;
                    // ```
                    return ControlFlow::Break(false);
                }
                if assign_expr.operator != AssignmentOperator::Assign {
                    // A replacement can change the target before its read. Conversely,
                    // GetValue can invoke a getter that changes a saved RHS value.
                    let read_may_have_effects = match &assign_expr.left {
                        AssignmentTarget::AssignmentTargetIdentifier(id) => {
                            id.may_have_side_effects(self.ctx)
                        }
                        _ => true,
                    };
                    if self.replacement_has_side_effect
                        || (read_may_have_effects && self.replacement_may_change())
                    {
                        return ControlFlow::Break(false);
                    }
                }
                if self.replacement_has_side_effect {
                    // If the assignment target may depend on side effects of the replacement,
                    // don't reorder it past the assignment target. The non-last part of the
                    // assignment target is evaluated before the assignment evaluation so that
                    // part may be changed by the side effect. For example, "fn()" may change
                    // "foo" here:
                    // ```js
                    // let a = fn();
                    // foo.bar = a;
                    // ```
                    let may_depend_on_side_effect = match &assign_expr.left {
                        AssignmentTarget::AssignmentTargetIdentifier(_) => false,
                        AssignmentTarget::ComputedMemberExpression(member_expr) => {
                            PeepholeOptimizations::member_part_blocks_reorder(
                                &member_expr.object,
                                self.ctx,
                            ) || PeepholeOptimizations::computed_key_blocks_reorder(
                                &member_expr.expression,
                                self.ctx,
                            )
                        }
                        AssignmentTarget::PrivateFieldExpression(member_expr) => {
                            PeepholeOptimizations::member_part_blocks_reorder(
                                &member_expr.object,
                                self.ctx,
                            )
                        }
                        AssignmentTarget::StaticMemberExpression(member_expr) => {
                            PeepholeOptimizations::member_part_blocks_reorder(
                                &member_expr.object,
                                self.ctx,
                            )
                        }
                        AssignmentTarget::ArrayAssignmentTarget(_)
                        | AssignmentTarget::ObjectAssignmentTarget(_)
                        | AssignmentTarget::TSAsExpression(_)
                        | AssignmentTarget::TSNonNullExpression(_)
                        | AssignmentTarget::TSSatisfiesExpression(_)
                        | AssignmentTarget::TSTypeAssertion(_) => true,
                    };
                    if may_depend_on_side_effect {
                        return ControlFlow::Break(false);
                    }
                }
                // If we get here then it should be safe to attempt to substitute the
                // replacement past the left operand into the right operand.
                self.visit_expr(&mut assign_expr.right)?;
            }
            Expression::LogicalExpression(logical_expr) => {
                self.visit_expr(&mut logical_expr.left)?;
                // Do not substitute our unconditionally-executed value into a branch
                // unless the value itself has no side effects
                if !self.replacement_has_side_effect {
                    self.visit_expr(&mut logical_expr.right)?;
                }
            }
            Expression::PrivateInExpression(private_in_expr) => {
                self.visit_expr(&mut private_in_expr.right)?;
            }
            Expression::ConditionalExpression(cond_expr) => {
                self.visit_expr(&mut cond_expr.test)?;
                // Do not substitute our unconditionally-executed value into a branch
                // unless the value itself has no side effects
                if !self.replacement_has_side_effect {
                    // Unlike other branches in this function such as "a && b" or "a?.[b]",
                    // the "a ? b : c" form has potential code evaluation along both control
                    // flow paths. Handle this by allowing substitution into either branch.
                    // Side effects in one branch should not prevent the substitution into
                    // the other branch.
                    let consequent = self.visit_expr(&mut cond_expr.consequent);
                    if consequent == ControlFlow::Break(true) {
                        return consequent;
                    }
                    // Side effects in either branch should stop us from continuing to try to
                    // substitute the replacement after the control flow branches merge again.
                    self.visit_expr(&mut cond_expr.alternate)?;
                    consequent?;
                }
            }
            Expression::ComputedMemberExpression(member_expr) => {
                self.visit_expr(&mut member_expr.object)?;
                // Do not substitute our unconditionally-executed value into a branch
                // unless the value itself has no side effects
                if !self.replacement_has_side_effect || !member_expr.optional {
                    self.visit_expr(&mut member_expr.expression)?;
                }
            }
            Expression::PrivateFieldExpression(private_field_expr) => {
                self.visit_expr(&mut private_field_expr.object)?;
            }
            Expression::CallExpression(call_expr) => {
                if self.ctx.state.is_no_inline(call_expr.span)
                    && call_expr.callee.is_specific_id(self.search_for)
                {
                    return ControlFlow::Break(false);
                }
                let optional = call_expr.optional;
                self.visit_callee(&mut call_expr.callee, !optional)?;

                // Do not substitute our unconditionally-executed value into a branch
                // unless the value itself has no side effects
                if !self.replacement_has_side_effect || !optional {
                    self.visit_arguments(&mut call_expr.arguments)?;
                }
            }
            Expression::NewExpression(new_expr) => {
                self.visit_expr(&mut new_expr.callee)?;
                let arguments = self.visit_arguments(&mut new_expr.arguments);
                // `exit_new_expression` already ran, and the inlined argument may
                // make the call pure (`new DataView(new ArrayBuffer(1))`). Check
                // now so this pass's removals see it.
                if arguments == ControlFlow::Break(true)
                    && may_set_pure
                    && self.ctx.is_tree_shake_only()
                {
                    Normalize::set_pure_or_no_side_effects_to_new_expr(new_expr, self.ctx);
                }
                arguments?;
            }
            Expression::ArrayExpression(array_expr) => {
                for elem in &mut array_expr.elements {
                    match elem {
                        ArrayExpressionElement::SpreadElement(spread_elem) => {
                            self.visit_expr(&mut spread_elem.argument)?;
                            // spread element may have sideeffects
                            return ControlFlow::Break(false);
                        }
                        ArrayExpressionElement::Elision(_) => {}
                        match_expression!(ArrayExpressionElement) => {
                            self.visit_expr(elem.to_expression_mut())?;
                        }
                    }
                }
            }
            Expression::ObjectExpression(obj_expr) => {
                for prop in &mut obj_expr.properties {
                    match prop {
                        ObjectPropertyKind::ObjectProperty(prop) => {
                            if prop.key.is_computed() {
                                self.visit_expr(prop.key.to_expression_mut())?;
                                // Stop now because computed keys have side effects
                                return ControlFlow::Break(false);
                            }

                            if let ControlFlow::Break(changed) = self.visit_expr(&mut prop.value) {
                                // Only a replaced value stops being shorthand: `Break(false)`
                                // means the search stopped here without replacing anything.
                                if changed {
                                    PeepholeOptimizations::expand_object_shorthand(prop, self.ctx);
                                }
                                return ControlFlow::Break(changed);
                            }
                        }
                        ObjectPropertyKind::MethodProperty(prop) => {
                            if prop.key.is_computed() {
                                self.visit_expr(prop.key.to_expression_mut())?;
                                // Stop now because computed keys have side effects
                                return ControlFlow::Break(false);
                            }
                        }
                        ObjectPropertyKind::SpreadProperty(prop) => {
                            self.visit_expr(&mut prop.argument)?;
                            // Stop now because spread properties have side effects
                            return ControlFlow::Break(false);
                        }
                    }
                }
            }
            Expression::TaggedTemplateExpression(tagged_expr) => {
                self.visit_callee(&mut tagged_expr.tag, false)?;
                self.visit_expressions(&mut tagged_expr.quasi.expressions)?;
            }
            Expression::TemplateLiteral(template_literal) => {
                self.visit_expressions(&mut template_literal.expressions)?;
            }
            Expression::ChainExpression(chain_expr) => {
                let mut expr = Expression::from(chain_expr.expression.take_in(self.ctx));
                let result = self.visit_expr(&mut expr);
                chain_expr.expression = expr.into_chain_element().expect("should be chain element");
                return result;
            }
            Expression::SequenceExpression(sequence_expr) => {
                self.visit_expressions(&mut sequence_expr.expressions)?;
            }
            _ => {}
        }

        // If both the replacement and this expression have no observable side
        // effects, then we can reorder the replacement past this expression
        //
        // ```js
        // // Substitution is ok
        // let replacement = 123;
        // return x + replacement;
        //
        // // Substitution is not ok because "fn()" may change "x"
        // let replacement = fn();
        // return x + replacement;
        //
        // // Substitution is not ok because "x == x" may change "x" due to "valueOf()" evaluation
        // let replacement = [x];
        // return (x == x) + replacement;
        // ```
        if !self.replacement_has_side_effect && !target_expr.may_have_side_effects(self.ctx) {
            return ControlFlow::Continue(());
        }

        // We can always reorder past literal values
        if self.replacement.is_literal_value(true, self.ctx)
            || target_expr.is_literal_value(true, self.ctx)
        {
            return ControlFlow::Continue(());
        }

        // Otherwise we should stop trying to substitute past this point
        ControlFlow::Break(false)
    }

    fn visit_callee(
        &mut self,
        callee: &mut Expression<'a>,
        can_be_direct_eval: bool,
    ) -> ControlFlow<bool> {
        let is_target = callee.is_specific_id(self.search_for);
        let result = self.visit_expr(callee);
        if is_target
            && result == ControlFlow::Break(true)
            && (callee.get_member_expr().is_some()
                || (can_be_direct_eval && callee.is_specific_id("eval")))
        {
            self.ctx.replace_expression_with(callee, |callee, ctx| {
                PeepholeOptimizations::preserve_indirect_access(callee.span(), callee, ctx)
            });
        }
        result
    }

    fn visit_arguments(&mut self, args: &mut [Argument<'a>]) -> ControlFlow<bool> {
        for arg in args {
            match arg {
                Argument::SpreadElement(spread_elem) => {
                    self.visit_expr(&mut spread_elem.argument)?;
                    // spread element may have sideeffects
                    return ControlFlow::Break(false);
                }
                match_expression!(Argument) => {
                    self.visit_expr(arg.to_expression_mut())?;
                }
            }
        }
        ControlFlow::Continue(())
    }

    fn visit_expressions(&mut self, exprs: &mut [Expression<'a>]) -> ControlFlow<bool> {
        for expr in exprs {
            self.visit_expr(expr)?;
        }
        ControlFlow::Continue(())
    }
}

#[derive(Default)]
pub(super) struct FindNestedJump {
    check_continue: bool,
    in_switch: bool,
    found: bool,
}

impl FindNestedJump {
    pub(super) fn has_unlabelled_break(stmts: &[Statement]) -> bool {
        let mut visitor = Self::default();
        stmts.iter().any(|stmt| {
            visitor.visit_statement(stmt);
            visitor.found
        })
    }

    pub(super) fn has_loop_jump(body: &Statement) -> bool {
        let mut visitor = Self { check_continue: true, ..Self::default() };
        visitor.visit_statement(body);
        visitor.found
    }
}

impl<'a> VisitJs<'a> for FindNestedJump {
    fn visit_expression(&mut self, _it: &Expression<'a>) {
        // do nothing
    }

    fn visit_statement(&mut self, it: &Statement<'a>) {
        if self.found || it.is_declaration() || it.is_iteration_statement() {
            return;
        }
        match it {
            Statement::ThrowStatement(_)
            | Statement::ReturnStatement(_)
            | Statement::ExpressionStatement(_) => {}
            Statement::BreakStatement(it) => self.found = !self.in_switch && it.label.is_none(),
            Statement::ContinueStatement(it) => {
                self.found = self.check_continue && it.label.is_none();
            }
            Statement::SwitchStatement(_) => {
                // A switch captures `break`, but `continue` still targets the enclosing loop.
                if self.check_continue {
                    let was_in_switch = std::mem::replace(&mut self.in_switch, true);
                    walk_js::walk_statement(self, it);
                    self.in_switch = was_in_switch;
                }
            }
            _ => walk_js::walk_statement(self, it),
        }
    }
}
