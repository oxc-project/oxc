use oxc_allocator::ArenaVec;
use oxc_ast::ast::*;
use oxc_semantic::ScopeId;
use oxc_span::Span;
use oxc_str::Ident;
use oxc_syntax::{scope::ScopeFlags, symbol::SymbolId};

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
        statements: &mut [Statement<'a>],
        scope: ScopeId,
        ctx: &TraverseCtx<'a>,
    ) -> Option<ExitRewrite<'a, 'b>> {
        let (last, preceding) = statements.split_last()?;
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
                if preceding.is_empty()
                    && matches!(last, Statement::ReturnStatement(_) | Statement::IfStatement(_))
                {
                    return None;
                }
                let mut found = false;
                ExitContext::TAIL.statements(statements, scope, &mut |_, scope, _| {
                    if let Initializer::Binding(name, symbol) = target
                        && ctx.scoping().find_binding(scope, name) != Some(symbol)
                    {
                        return None;
                    }
                    found = true;
                    Some(())
                })?;
                found.then_some(ExitRewrite::Initialize(target))
            }
        }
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
                store_exits(statements, scope, name, symbol, ctx);
                None
            }
            Self::Initialize(Initializer::Temporary(output)) => {
                let (name, symbol) = ctx.new_block_temporary(span, destination);
                store_exits(statements, scope, name, symbol, ctx);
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

#[derive(Clone, Copy)]
pub(super) enum ExitAction {
    Store,
    StoreAndBreak,
    StoreInLastCase,
}

#[derive(Clone, Copy)]
struct ExitContext {
    action: Option<ExitAction>,
    caught: bool,
}

impl ExitContext {
    const TAIL: Self = Self { action: Some(ExitAction::Store), caught: false };
    const NON_TAIL: Self = Self { action: None, caught: false };

    fn breakable(self) -> Self {
        match self.action {
            Some(ExitAction::Store) => Self { action: Some(ExitAction::StoreAndBreak), ..self },
            _ => Self::NON_TAIL,
        }
    }

    fn statements<'a>(
        self,
        statements: &mut [Statement<'a>],
        scope: ScopeId,
        visit: &mut impl FnMut(&mut Statement<'a>, ScopeId, ExitAction) -> Option<()>,
    ) -> Option<()> {
        if let Some((last, prefix)) = statements.split_last_mut() {
            for stmt in prefix {
                Self::NON_TAIL.statement(stmt, scope, visit)?;
            }
            self.statement(last, scope, visit)?;
        }
        Some(())
    }

    fn statement<'a>(
        self,
        stmt: &mut Statement<'a>,
        scope: ScopeId,
        visit: &mut impl FnMut(&mut Statement<'a>, ScopeId, ExitAction) -> Option<()>,
    ) -> Option<()> {
        match stmt {
            Statement::ReturnStatement(ret) => {
                let action = self.action?;
                if ret.argument.as_ref()?.is_anonymous_function_definition() {
                    return None;
                }
                visit(stmt, scope, action)?;
            }
            Statement::BlockStatement(block) => {
                let scope = block.scope_id();
                self.statements(&mut block.body, scope, visit)?;
            }
            Statement::IfStatement(branch) => {
                self.statement(&mut branch.consequent, scope, visit)?;
                if let Some(other) = &mut branch.alternate {
                    self.statement(other, scope, visit)?;
                }
            }
            Statement::TryStatement(t) => {
                // A finalizer can override a pending return by continuing a loop
                // or throwing into an outer catch after the result has been stored.
                let arm = if t.finalizer.is_some()
                    && (self.caught || !matches!(self.action, Some(ExitAction::Store)))
                {
                    Self::NON_TAIL
                } else {
                    self
                };
                let protected = Self { caught: self.caught || t.handler.is_some(), ..arm };
                let scope = t.block.scope_id();
                protected.statements(&mut t.block.body, scope, visit)?;
                if let Some(handler) = &mut t.handler {
                    let scope = handler.body.scope_id();
                    arm.statements(&mut handler.body.body, scope, visit)?;
                }
                if let Some(finalizer) = &mut t.finalizer {
                    let scope = finalizer.scope_id();
                    Self::NON_TAIL.statements(&mut finalizer.body, scope, visit)?;
                }
            }
            Statement::SwitchStatement(s) => {
                let scope = s.scope_id();
                if let Some((last, cases)) = s.cases.split_last_mut() {
                    let mut arm = self.breakable();
                    for case in cases {
                        arm.statements(&mut case.consequent, scope, visit)?;
                    }
                    // Fallthrough exits the switch, but a break in finally can still override a return.
                    arm.action = arm.action.map(|_| ExitAction::StoreInLastCase);
                    arm.statements(&mut last.consequent, scope, visit)?;
                }
            }
            Statement::ForOfStatement(f) => {
                // IteratorClose can throw into a catch that falls through with no result.
                let body = if self.caught { Self::NON_TAIL } else { self.breakable() };
                let scope = f.scope_id();
                body.statement(&mut f.body, scope, visit)?;
            }
            Statement::ForStatement(f) => {
                let scope = f.scope_id();
                self.breakable().statement(&mut f.body, scope, visit)?;
            }
            Statement::ForInStatement(f) => {
                let scope = f.scope_id();
                self.breakable().statement(&mut f.body, scope, visit)?;
            }
            Statement::WhileStatement(w) => {
                self.breakable().statement(&mut w.body, scope, visit)?;
            }
            Statement::DoWhileStatement(w) => {
                self.breakable().statement(&mut w.body, scope, visit)?;
            }
            Statement::LabeledStatement(_) | Statement::WithStatement(_) => return None,
            _ => {}
        }
        Some(())
    }
}

fn store_exits<'a>(
    statements: &mut [Statement<'a>],
    scope: ScopeId,
    name: Ident<'a>,
    symbol: SymbolId,
    ctx: &mut TraverseCtx<'a>,
) {
    let previous = ctx.current_scope_id();
    ExitContext::TAIL
        .statements(statements, scope, &mut |stmt, scope, action| {
            ctx.set_current_scope_id(scope);
            store_return(stmt, name, symbol, action, ctx);
            Some(())
        })
        .expect("validated initializer exits");
    ctx.set_current_scope_id(previous);
}

pub(super) fn store_return<'a>(
    stmt: &mut Statement<'a>,
    name: Ident<'a>,
    symbol: SymbolId,
    action: ExitAction,
    ctx: &mut TraverseCtx<'a>,
) {
    let Statement::ReturnStatement(ret) = stmt else { unreachable!() };
    let span = ret.span;
    let value = ret.argument.take().unwrap();
    let store = ctx.new_local_assignment(span, name, symbol, value);
    let store = Statement::new_expression_statement(span, store, ctx);
    let replacement = if matches!(action, ExitAction::StoreAndBreak) {
        let exit = Statement::new_break_statement(span, None, ctx);
        let body = ArenaVec::from_array_in([store, exit], ctx);
        let scope = ctx.insert_scope_below_statements(&body, ScopeFlags::empty());
        Statement::new_block_statement_with_scope_id(span, body, scope, ctx)
    } else {
        store
    };
    ctx.replace_statement(stmt, replacement);
}
