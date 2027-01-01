use oxc_allocator::ArenaVec;
use oxc_ast::ast::*;
use oxc_semantic::ScopeId;
use oxc_span::Span;
use oxc_str::Ident;
use oxc_syntax::symbol::SymbolId;

use crate::TraverseCtx;

pub(super) enum BlockResult<'a, 'b> {
    Discard,
    Return,
    Initialize(Initializer<'a, 'b>),
}

pub(super) enum Initializer<'a, 'b> {
    Binding(Ident<'a>, SymbolId),
    Temporary(&'b mut ArenaVec<'a, Statement<'a>>),
}

pub(super) enum ExitRewrite<'a, 'b> {
    Keep,
    AppendReturn,
    DiscardReturn,
    Initialize(Initializer<'a, 'b>),
}

impl<'a, 'b> BlockResult<'a, 'b> {
    pub(super) fn plan(
        self,
        last: &Statement<'a>,
        preceding: &[Statement<'a>],
        scope: ScopeId,
        ctx: &TraverseCtx<'a>,
    ) -> Option<ExitRewrite<'a, 'b>> {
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
            Self::Initialize(target) => {
                if preceding.is_empty() || !preceding.iter().all(is_initializer_prefix) {
                    return None;
                }
                let ret = match last {
                    Statement::ReturnStatement(ret) => ret,
                    Statement::IfStatement(branch) if branch.alternate.is_none() => {
                        let Statement::ReturnStatement(ret) = &branch.consequent else {
                            return None;
                        };
                        ret
                    }
                    _ => return None,
                };
                if ret.argument.as_ref()?.is_anonymous_function_definition() {
                    return None;
                }
                if let Initializer::Binding(name, symbol) = target
                    && ctx.scoping().find_binding(scope, name) != Some(symbol)
                {
                    return None;
                }
                Some(ExitRewrite::Initialize(target))
            }
        }
    }
}

fn is_initializer_prefix(stmt: &Statement<'_>) -> bool {
    match stmt {
        Statement::VariableDeclaration(_) | Statement::ExpressionStatement(_) => true,
        Statement::IfStatement(branch) => {
            branch.alternate.is_none() && matches!(branch.consequent, Statement::ThrowStatement(_))
        }
        _ => false,
    }
}

impl<'a> ExitRewrite<'a, '_> {
    pub(super) fn apply(
        self,
        body: &mut FunctionBody<'a>,
        scope: ScopeId,
        span: Span,
        destination: ScopeId,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let statements = &mut body.statements;
        match self {
            Self::DiscardReturn => {
                if let Some(Statement::ReturnStatement(ret)) = statements.last_mut() {
                    let span = ret.span;
                    let argument = ret.argument.take();
                    statements.pop();
                    if let Some(argument) = argument {
                        statements.push(Statement::new_expression_statement(span, argument, ctx));
                    }
                }
                None
            }
            Self::Keep => None,
            Self::AppendReturn => {
                // Falling off the end of the helper must still exit the caller.
                statements.push(Statement::new_return_statement(body.span, None, ctx));
                None
            }
            Self::Initialize(Initializer::Binding(name, symbol)) => {
                store_final_return(statements, scope, name, symbol, ctx);
                None
            }
            Self::Initialize(Initializer::Temporary(output)) => {
                let (name, symbol) = ctx.new_block_temporary(span, destination);
                store_final_return(statements, scope, name, symbol, ctx);
                let binding =
                    BindingPattern::new_binding_identifier_with_symbol_id(span, name, symbol, ctx);
                let decl = VariableDeclarator::new(span, binding, None, None, false, ctx);
                output.push(Statement::new_variable_declaration(
                    span,
                    VariableDeclarationKind::Let,
                    [decl],
                    false,
                    ctx,
                ));
                Some(ctx.new_read_identifier(span, name, Some(symbol)))
            }
        }
    }
}

fn store_final_return<'a>(
    statements: &mut [Statement<'a>],
    scope: ScopeId,
    name: Ident<'a>,
    symbol: SymbolId,
    ctx: &mut TraverseCtx<'a>,
) {
    let last = statements.last_mut().unwrap();
    let exit = match last {
        Statement::IfStatement(branch) => &mut branch.consequent,
        _ => last,
    };
    let previous = ctx.current_scope_id();
    ctx.set_current_scope_id(scope);
    store_return(exit, name, symbol, ctx);
    ctx.set_current_scope_id(previous);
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
