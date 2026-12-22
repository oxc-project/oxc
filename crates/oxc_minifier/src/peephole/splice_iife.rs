//! Replaces an immediately invoked function with its statements.
//!
//! ```js
//! // before
//! ready(), (function (node) { let next = node.next; next.prev = null, next.x() })(item.node);
//! // after
//! ready();
//! { let node = item.node, next = node.next; next.prev = null, next.x() }
//! ```
//!
//! `iife.rs` replaces a function that evaluates a single expression, which works anywhere. Any
//! other body needs a place for statements. That is a statement whose value is discarded, returned
//! or assigned to a variable, including the parts of a sequence, `&&`, `||` or `?:` in it.

use oxc_allocator::{ArenaVec, TakeIn};
use oxc_ast::ast::*;
use oxc_span::GetSpan;
use oxc_str::Ident;
use oxc_syntax::{scope::ScopeFlags, symbol::SymbolId};

use crate::TraverseCtx;

use super::PeepholeOptimizations;

/// What a statement does with the value of its expression.
#[derive(Clone, Copy)]
pub enum ResultUse<'a> {
    Discarded,
    Returned,
    Assigned(Ident<'a>, SymbolId),
}

impl<'a> ResultUse<'a> {
    pub fn new_statement(self, value: Expression<'a>, ctx: &mut TraverseCtx<'a>) -> Statement<'a> {
        let span = value.span();
        match self {
            Self::Discarded => Statement::new_expression_statement(span, value, ctx),
            Self::Returned => Statement::new_return_statement(span, Some(value), ctx),
            Self::Assigned(name, symbol_id) => {
                let assignment = ctx.new_binding_assignment(span, name, symbol_id, value);
                Statement::new_expression_statement(span, assignment, ctx)
            }
        }
    }
}

impl<'a> PeepholeOptimizations {
    /// Splice the functions called by an expression or `return` statement.
    pub(super) fn splice_iifes_in_statement(stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a>) {
        let (expr, result) = match stmt {
            Statement::ExpressionStatement(stmt) => (&mut stmt.expression, ResultUse::Discarded),
            Statement::ReturnStatement(stmt) => {
                let Some(argument) = &mut stmt.argument else { return };
                (argument, ResultUse::Returned)
            }
            _ => return,
        };
        let span = expr.span();
        let mut statements = ArenaVec::new_in(ctx);
        if !Self::splice_iifes(expr, result, &mut statements, ctx) {
            return;
        }
        let replacement = if statements.len() == 1 {
            statements.pop().unwrap()
        } else {
            let scope_id = ctx.insert_scope_below_statements(&statements, ScopeFlags::empty());
            Statement::new_block_statement_with_scope_id(span, statements, scope_id, ctx)
        };
        ctx.replace_statement(stmt, replacement);
    }

    /// Splice the functions called by initializers: `let x = (() => { ... })()` becomes
    /// `let x; { ... }`.
    pub(super) fn splice_iifes_in_declarations(
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let mut index = 0;
        while let Some(stmt) = stmts.get_mut(index) {
            index += 1;
            let Statement::VariableDeclaration(declaration) = stmt else { continue };
            if !matches!(
                declaration.kind,
                VariableDeclarationKind::Let | VariableDeclarationKind::Var
            ) {
                continue;
            }
            let mut spliced = ArenaVec::new_in(ctx);
            let position = declaration.declarations.iter_mut().position(|declarator| {
                let BindingPattern::BindingIdentifier(id) = &declarator.id else { return false };
                let result = ResultUse::Assigned(id.name, id.symbol_id());
                let Some(init) = &mut declarator.init else { return false };
                if !Self::splice_iifes(init, result, &mut spliced, ctx) {
                    return false;
                }
                ctx.drop_expression(init);
                declarator.init = None;
                true
            });
            let Some(position) = position else { continue };
            // Later initializers must run after the statements.
            let rest = declaration.declarations.drain(position + 1..);
            let rest = ArenaVec::from_iter_in(rest, ctx);
            if !rest.is_empty() {
                let (span, kind) = (declaration.span, declaration.kind);
                spliced.push(Statement::new_variable_declaration(span, kind, rest, false, ctx));
            }
            for (offset, stmt) in spliced.into_iter().enumerate() {
                stmts.insert(index + offset, stmt);
            }
            ctx.notice_change();
        }
    }

    /// Add statements that do the same as `result` with `expr` to `statements`, if that removes a
    /// function. Otherwise change nothing and return `false`.
    ///
    /// Keep `place_spliceable_calls` in `inline_function.rs` in sync.
    fn splice_iifes(
        expr: &mut Expression<'a>,
        result: ResultUse<'a>,
        statements: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) -> bool {
        match expr {
            Expression::CallExpression(call) => {
                let destination = ctx.current_scope_id();
                let Some(block) = Self::take_iife_block(call, result, destination, ctx) else {
                    return false;
                };
                statements.push(block);
                true
            }
            Expression::SequenceExpression(sequence) => {
                let last = sequence.expressions.len() - 1;
                let mut start = 0;
                for index in 0..=last {
                    let result = if index == last { result } else { ResultUse::Discarded };
                    let mut spliced = ArenaVec::new_in(ctx);
                    let expr = &mut sequence.expressions[index];
                    if Self::splice_iifes(expr, result, &mut spliced, ctx) {
                        for expr in &mut sequence.expressions[start..index] {
                            let expr = expr.take_in(ctx);
                            statements.push(ResultUse::Discarded.new_statement(expr, ctx));
                        }
                        statements.append(&mut spliced);
                        start = index + 1;
                    }
                }
                if start == 0 {
                    return false;
                }
                for index in start..=last {
                    let result = if index == last { result } else { ResultUse::Discarded };
                    let expr = sequence.expressions[index].take_in(ctx);
                    statements.push(result.new_statement(expr, ctx));
                }
                true
            }
            Expression::LogicalExpression(logical)
                if matches!(result, ResultUse::Discarded) && !logical.operator.is_coalesce() =>
            {
                let Some(consequent) = Self::splice_branch(&mut logical.right, result, ctx) else {
                    return false;
                };
                let mut test = logical.left.take_in(ctx);
                if logical.operator.is_or() {
                    test = Self::minimize_not(test.span(), test, ctx, true);
                }
                statements.push(Statement::new_if_statement(
                    logical.span,
                    test,
                    consequent,
                    None,
                    ctx,
                ));
                true
            }
            Expression::ConditionalExpression(conditional) => {
                let consequent = Self::splice_branch(&mut conditional.consequent, result, ctx);
                let alternate = Self::splice_branch(&mut conditional.alternate, result, ctx);
                if consequent.is_none() && alternate.is_none() {
                    return false;
                }
                let consequent = consequent.unwrap_or_else(|| {
                    result.new_statement(conditional.consequent.take_in(ctx), ctx)
                });
                let alternate = alternate.unwrap_or_else(|| {
                    result.new_statement(conditional.alternate.take_in(ctx), ctx)
                });
                let test = conditional.test.take_in(ctx);
                statements.push(Statement::new_if_statement(
                    conditional.span,
                    test,
                    consequent,
                    Some(alternate),
                    ctx,
                ));
                true
            }
            Expression::AssignmentExpression(assignment)
                if matches!(result, ResultUse::Discarded) =>
            {
                Self::assigned_result(assignment, ctx).is_some_and(|result| {
                    Self::splice_iifes(&mut assignment.right, result, statements, ctx)
                })
            }
            _ => false,
        }
    }

    pub(super) fn assigned_result(
        assignment: &AssignmentExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<ResultUse<'a>> {
        let AssignmentTarget::AssignmentTargetIdentifier(target) = &assignment.left else {
            return None;
        };
        let symbol_id = ctx.scoping().get_reference(target.reference_id()).symbol_id()?;
        assignment.operator.is_assign().then_some(ResultUse::Assigned(target.name, symbol_id))
    }

    /// Splice a part of an expression that becomes the body of an `if` statement.
    fn splice_branch(
        expr: &mut Expression<'a>,
        result: ResultUse<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Statement<'a>> {
        let span = expr.span();
        let mut statements = ArenaVec::new_in(ctx);
        if !Self::splice_iifes(expr, result, &mut statements, ctx) {
            return None;
        }
        // Always a block, so that an `else` can't attach to an `if` inside it.
        let scope_id = ctx.insert_scope_below_statements(&statements, ScopeFlags::empty());
        Some(Statement::new_block_statement_with_scope_id(span, statements, scope_id, ctx))
    }
}
