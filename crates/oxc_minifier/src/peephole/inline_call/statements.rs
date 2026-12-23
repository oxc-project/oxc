//! Statement bodies can only replace calls where their control flow executes
//! unconditionally. Price all sites in the enclosing statement list together.
//! Every reference must be accounted for before spending the declaration.

use oxc_allocator::{ArenaHashMap, ArenaVec, CloneIn, GetAllocator, TakeIn};
use oxc_ast::ast::*;
use oxc_ast_visit::VisitJsMut;
use oxc_syntax::{precedence::Precedence, symbol::SymbolId};

use super::{
    InlineFunction, MAX_NODES, Operand, PeepholeOptimizations, Source,
    analysis::{Analysis, Context},
    cost::{call_syntax, parens, precedence, stable_body_argument_cost, void_cost},
    preserve_annotated_call,
    substitute::Substitute,
};
use crate::TraverseCtx;

pub(super) struct Block<'a> {
    body: &'a [Statement<'a>],
    reuse: bool,
    observed_cost: usize,
    declaration_cost: usize,
    reads: &'a [Operand<'a>],
    arity: usize,
    size: usize,
    calls: usize,
    growth: usize,
}

impl<'a> Block<'a> {
    pub(super) fn analyze(
        symbol: SymbolId,
        params: &FormalParameters<'a>,
        body: &FunctionBody<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Self> {
        let (prefix, stmt) = match body.statements.as_slice() {
            [
                stmt @ (Statement::IfStatement(_)
                | Statement::ThrowStatement(_)
                | Statement::ForStatement(_)
                | Statement::TryStatement(_)),
            ] => (None, stmt),
            [
                prefix @ Statement::VariableDeclaration(_),
                stmt @ (Statement::ExpressionStatement(_) | Statement::ReturnStatement(_)),
            ] if params.items.len() == 1 => (Some(prefix), stmt),
            [.., stmt @ (Statement::ExpressionStatement(_) | Statement::ReturnStatement(_))]
                if body.statements.len() <= 2
                    && params.items.len() <= MAX_NODES
                    && params.items.iter().any(|param| {
                        let BindingPattern::BindingIdentifier(id) = &param.pattern else {
                            return false;
                        };
                        ctx.state.symbols.usage(id.symbol_id()).has_writes()
                    }) =>
            {
                ((body.statements.len() == 2).then(|| &body.statements[0]), stmt)
            }
            _ => return None,
        };
        if params.rest.is_some() || !InlineFunction::eligible(symbol, params, ctx) {
            return None;
        }
        let mut analysis = Analysis::new(symbol, params, true);
        analysis.context = Context::Statement;
        let prefix = match prefix {
            None => None,
            Some(Statement::ExpressionStatement(e)) => {
                analysis.record(&e.expression, Precedence::Lowest, ctx)?;
                analysis.syntax += 1;
                Some(&e.expression)
            }
            Some(Statement::VariableDeclaration(decl)) if !decl.kind.is_using() => {
                let [d] = decl.declarations.as_slice() else { return None };
                let BindingPattern::BindingIdentifier(id) = &d.id else { return None };
                let local = id.symbol_id();
                if !ctx.scoping().symbol_redeclarations(local).is_empty()
                    || !ctx.state.symbols.usage(local).has_multiple_reads()
                    || ctx.state.symbols.usage(local).has_writes()
                {
                    return None;
                }
                let init = d.init.as_ref()?;
                analysis.record(init, Precedence::Comma, ctx)?;
                // After initialization the slot belongs to the local. A later
                // read of the original parameter now fails binding resolution.
                analysis.context = Context::ReusedParameter(local);
                analysis.syntax += "x=,".len();
                Some(init)
            }
            _ => return None,
        };
        // Only a final, unconditional return can be used as the replacement
        // value. Nested returns would transfer control out of the caller.
        if let Statement::ReturnStatement(ret) = stmt {
            analysis.record(ret.argument.as_ref()?, Precedence::Lowest, ctx)?;
        } else {
            analysis.statement(stmt, ctx)?;
        }
        let reads = &mut analysis.reads[..analysis.next];
        // All argument reads in a loop or catch are recreated in their new scope.
        // Do not move a reference from the surrounding function into a branch.
        for read in &mut *reads {
            read.copy = true;
        }
        let observed_cost = match stmt {
            // An unconditional throw removes the continuation.
            Statement::ThrowStatement(_) => 0,
            Statement::ReturnStatement(_) => usize::from(prefix.is_some()) * 2,
            Statement::ExpressionStatement(e) if prefix.is_none() => void_cost(&e.expression),
            _ => ";void 0".len(),
        };
        let arity = params.items.len();
        let size = analysis.syntax + reads.len();
        let declaration_cost = "function f(){}".len()
            + arity
            + arity.saturating_sub(1)
            + size
            + if matches!(stmt, Statement::ReturnStatement(_)) { "return".len() } else { 0 };
        Some(Self {
            body: &[],
            reuse: matches!(analysis.context, Context::ReusedParameter(_)),
            observed_cost,
            declaration_cost,
            reads: ctx.allocator().alloc_slice_copy(reads),
            arity,
            size,
            calls: 0,
            growth: 0,
        })
    }

    fn expand(&self, call: &mut CallExpression<'a>, ctx: &mut TraverseCtx<'a>) -> Statement<'a> {
        let (statement, prefix) = self.body.split_last().unwrap();
        let mut expansion = statement.clone_in(ctx.allocator());
        let mut sub = Substitute {
            args: &mut call.arguments,
            reads: self.reads.iter(),
            span: call.span,
            ctx,
        };
        let prefix = prefix.first().map(|prefix| {
            let expr = match prefix {
                Statement::VariableDeclaration(decl) => decl.declarations[0].init.as_ref().unwrap(),
                Statement::ExpressionStatement(stmt) => &stmt.expression,
                _ => unreachable!(),
            };
            let mut expression = expr.clone_in(sub.ctx.allocator());
            sub.visit_expression(&mut expression);
            if self.reuse {
                let Argument::Identifier(id) = &sub.args[0] else { unreachable!() };
                let symbol =
                    sub.ctx.scoping().get_reference(id.reference_id()).symbol_id().unwrap();
                sub.ctx.new_local_assignment(call.span, id.name, symbol, expression)
            } else {
                expression
            }
        });
        sub.visit_statement(&mut expansion);
        debug_assert!(sub.reads.next().is_none());
        if let Some(prefix) = prefix {
            let value = match &mut expansion {
                Statement::ExpressionStatement(e) => &mut e.expression,
                Statement::ReturnStatement(s) => s.argument.as_mut().unwrap(),
                _ => unreachable!(),
            };
            *value =
                PeepholeOptimizations::join_sequence(call.span, prefix, value.take_in(ctx), ctx);
        }
        expansion
    }

    fn price(
        &mut self,
        call: &CallExpression<'a>,
        observed: bool,
        ctx: &TraverseCtx<'a>,
    ) -> Option<()> {
        if call.optional
            || call.arguments.len() != self.arity
            || preserve_annotated_call(call.span, call.pure, ctx)
        {
            return None;
        }
        let mut size = self.size + if observed { self.observed_cost } else { 0 };
        for (index, arg) in call.arguments.iter().enumerate() {
            let len = stable_body_argument_cost(arg, ctx)?;
            // A strict caller's parameter with exactly this one reference is
            // dead after the call. It can be used for a mutable parameter or
            // a local once that parameter's last read has run.
            let written = self.reuse
                || self
                    .reads
                    .iter()
                    .any(|read| matches!(read.source, Source::ArgumentTarget(i,_) if i==index));
            if written {
                let Argument::Identifier(id) = arg else { return None };
                let scoping = ctx.scoping();
                let symbol = scoping.get_reference(id.reference_id()).symbol_id()?;
                if scoping.get_resolved_reference_ids(symbol).len() != 1 {
                    return None;
                }
            }
            for read in self.reads {
                if read.source == Source::Argument(index) {
                    size += len.saturating_sub(1)
                        + parens(precedence(arg.to_expression()), read.parent)
                        + read.adjacent.space(arg.to_expression());
                }
            }
        }
        self.growth += size.saturating_sub(call_syntax(self.arity) + self.arity);
        self.calls += 1;
        Some(())
    }
}

impl<'a> Analysis<'_, 'a> {
    fn statement(&mut self, stmt: &Statement<'a>, ctx: &TraverseCtx<'a>) -> Option<()> {
        if self.nodes == MAX_NODES {
            return None;
        }
        self.nodes += 1;
        match stmt {
            Statement::ThrowStatement(s) => {
                self.syntax += "throw ".len();
                self.record(&s.argument, Precedence::Lowest, ctx)?;
            }
            Statement::IfStatement(s) => {
                self.syntax += "if()".len();
                self.record(&s.test, Precedence::Lowest, ctx)?;
                self.statement(&s.consequent, ctx)?;
                if let Some(alternate) = &s.alternate {
                    self.syntax += ";else ".len();
                    self.statement(alternate, ctx)?;
                }
            }
            Statement::ExpressionStatement(s) => {
                self.record(&s.expression, Precedence::Lowest, ctx)?;
            }
            Statement::ForStatement(s) if s.init.is_none() && s.update.is_none() => {
                self.syntax += "for(;;)".len();
                self.record(s.test.as_ref()?, Precedence::Lowest, ctx)?;
                self.statement(&s.body, ctx)?;
            }
            Statement::TryStatement(s) if s.finalizer.is_none() => {
                let handler = s.handler.as_ref()?;
                if handler.param.is_some() || !handler.body.body.is_empty() {
                    return None;
                }
                let [stmt] = s.block.body.as_slice() else { return None };
                self.syntax += "try{}catch{}".len();
                self.statement(stmt, ctx)?;
            }
            _ => return None,
        }
        Some(())
    }
}

// Only a contiguous prefix may leave its expression. Keep each group to one
// helper so that a rejected plan never strands an effect before a lifted one.
fn sites<'a>(
    stmt: &mut Statement<'a>,
    ctx: &mut TraverseCtx<'a>,
    mut visit: impl FnMut(SymbolId, &mut Expression<'a>, bool, &mut TraverseCtx<'a>) -> bool,
) {
    let mut first = None;
    let mut site = |expr: &mut Expression<'a>, observed: bool| {
        let Expression::CallExpression(call) = expr else { return false };
        let Expression::Identifier(id) = &call.callee else { return false };
        let Some(symbol) = ctx.scoping().get_reference(id.reference_id()).symbol_id() else {
            return false;
        };
        *first.get_or_insert(symbol) == symbol && visit(symbol, expr, observed, ctx)
    };
    let (expr, observed) = match stmt {
        Statement::ExpressionStatement(e) => (&mut e.expression, false),
        Statement::ReturnStatement(s) => {
            let Some(expr) = &mut s.argument else { return };
            (expr, true)
        }
        Statement::ThrowStatement(s) => (&mut s.argument, true),
        Statement::IfStatement(s) => (&mut s.test, true),
        _ => return,
    };
    match expr {
        Expression::ArrayExpression(a) => {
            for element in &mut a.elements {
                let Some(expr) = element.as_expression_mut() else { break };
                if !site(expr, true) {
                    break;
                }
            }
        }
        Expression::SequenceExpression(s) => {
            let last = s.expressions.len() - 1;
            for (i, expr) in s.expressions.iter_mut().enumerate() {
                if !site(expr, observed && i == last) {
                    break;
                }
            }
        }
        expr => {
            site(expr, observed);
        }
    }
}

pub(super) fn inline<'a>(
    stmts: &mut ArenaVec<'a, Statement<'a>>,
    mut blocks: ArenaHashMap<'a, SymbolId, Block<'a>>,
    ctx: &mut TraverseCtx<'a>,
) {
    for stmt in &mut *stmts {
        sites(stmt, ctx, |symbol, expr, observed, ctx| {
            let Expression::CallExpression(call) = expr else { unreachable!() };
            blocks.get_mut(&symbol).and_then(|block| block.price(call, observed, ctx)).is_some()
        });
    }
    blocks.retain(|symbol, block| {
        block.calls >= 2
            && block.calls == ctx.scoping().get_resolved_reference_ids(*symbol).len()
            && block.growth < block.declaration_cost
    });
    if blocks.is_empty() {
        return;
    }
    // All reads are accounted for. Detach the original body as the template
    // so only actual replacements need AST clones, including forward calls.
    stmts.retain_mut(|stmt| {
        let Statement::FunctionDeclaration(f) = stmt else { return true };
        let Some(id) = &f.id else { return true };
        let symbol = id.symbol_id();
        let Some(block) = blocks.get_mut(&symbol) else { return true };
        ctx.drop_statement(stmt);
        ctx.state.symbols.inline_functions.remove(&symbol);
        let Statement::FunctionDeclaration(f) = stmt else { unreachable!() };
        block.body = f.body.take().unwrap().unbox().statements.into_arena_slice();
        false
    });
    let mut output = ArenaVec::with_capacity_in(stmts.len(), ctx);
    for mut stmt in stmts.drain(..) {
        sites(&mut stmt, ctx, |symbol, expr, observed, ctx| {
            let Some(block) = blocks.get(&symbol) else { return false };
            let Expression::CallExpression(call) = expr else { unreachable!() };
            let span = call.span;
            let expansion = block.expand(call, ctx);
            let value = match expansion {
                Statement::ReturnStatement(ret) => ret.unbox().argument.unwrap(),
                Statement::ExpressionStatement(e) if observed => Expression::new_unary_expression(
                    span,
                    UnaryOperator::Void,
                    e.unbox().expression,
                    ctx,
                ),
                Statement::ExpressionStatement(e) => e.unbox().expression,
                other => {
                    output.push(other);
                    Expression::new_void_0(span, ctx)
                }
            };
            ctx.replace_expression(expr, value);
            true
        });
        output.push(stmt);
    }
    *stmts = output;
}
