use oxc_ast::ast::*;
use oxc_semantic::SymbolId;
use oxc_str::Ident;

use crate::TraverseCtx;

#[derive(Clone, Copy)]
pub(super) enum BlockResult {
    Discard,
    Return,
}

pub(super) enum ExitRewrite {
    Keep,
    AppendReturn,
    DiscardReturn,
}

impl BlockResult {
    pub(super) fn plan(
        self,
        last: &Statement<'_>,
        preceding: &[Statement<'_>],
        ctx: &TraverseCtx<'_>,
    ) -> Option<ExitRewrite> {
        match self {
            Self::Discard => Some(ExitRewrite::DiscardReturn),
            Self::Return if ctx.is_closest_function_scope_an_async_generator() => None,
            Self::Return => match last {
                Statement::ReturnStatement(_) | Statement::ThrowStatement(_) => {
                    Some(ExitRewrite::Keep)
                }
                Statement::TryStatement(_)
                | Statement::SwitchStatement(_)
                | Statement::IfStatement(_) => Some(ExitRewrite::AppendReturn),
                Statement::ExpressionStatement(_) if !preceding.is_empty() => {
                    Some(ExitRewrite::AppendReturn)
                }
                _ if last.is_iteration_statement() => Some(ExitRewrite::AppendReturn),
                _ => None,
            },
        }
    }
}

impl ExitRewrite {
    pub(super) fn apply<'a>(self, body: &mut FunctionBody<'a>, ctx: &TraverseCtx<'a>) {
        let statements = &mut body.statements;
        match self {
            Self::Keep => {}
            Self::AppendReturn => {
                // Falling off the end of the helper must still exit the caller.
                statements.push(Statement::new_return_statement(body.span, None, ctx));
            }
            Self::DiscardReturn => {
                let Some(Statement::ReturnStatement(ret)) = statements.last_mut() else { return };
                let span = ret.span;
                let argument = ret.argument.take();
                statements.pop();
                if let Some(argument) = argument {
                    statements.push(Statement::new_expression_statement(span, argument, ctx));
                }
            }
        }
    }
}

pub(super) fn store_return<'a>(
    stmt: &mut Statement<'a>,
    name: Ident<'a>,
    symbol: SymbolId,
    ctx: &mut TraverseCtx<'a>,
) {
    let Statement::ReturnStatement(ret) = stmt else { unreachable!() };
    let span = ret.span;
    let store = ctx.new_local_assignment(span, name, symbol, ret.argument.take().unwrap());
    *stmt = Statement::new_expression_statement(span, store, ctx);
}
