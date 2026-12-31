//! Inline small statement helpers when every call can share the declaration saving.

use oxc_allocator::{ArenaHashMap, ArenaVec, GetAllocator, TakeIn};
use oxc_ast::ast::*;
use oxc_syntax::{operator::UnaryOperator, precedence::Precedence, symbol::SymbolId};

use super::{
    Analysis, ArgumentOrder, ArgumentPlan, InlineCost, InlineFunction, Operand, Source,
    preserve_annotated_call,
};
use crate::{
    CompressOptionsUnused, TraverseCtx,
    state::{MinifierState, Mode},
};

pub(in crate::peephole) type StatementHelpers<'a> = ArenaHashMap<'a, SymbolId, StatementHelper<'a>>;

pub(in crate::peephole) struct StatementHelper<'a> {
    index: usize,
    operands: &'a [Operand<'a>],
    calls: usize,
    arity: u8,
    reads: StatementReads,
}

enum StatementReads {
    TestAndThrow,
    Planned(ArgumentOrder),
}

impl<'a> Analysis<'_, 'a> {
    fn record_statements<M: Mode>(
        &mut self,
        stmts: &[Statement<'a>],
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> Option<StatementReads> {
        // Reads after a branch may be skipped or follow an effect.
        self.eager = 0;
        for stmt in stmts {
            if let Statement::IfStatement(branch) = stmt {
                self.record(&branch.test, Precedence::Lowest, ctx)?;
                self.syntax += "if()".len();
                self.record_branch(&branch.consequent, ctx)?;
                if let Some(alternate) = &branch.alternate {
                    self.syntax += ";else ".len();
                    self.record_branch(alternate, ctx)?;
                }
            } else {
                self.record_branch(stmt, ctx)?;
            }
        }
        // ToBoolean cannot run user code between testing and throwing the same local.
        if self.params.items.len() == 1
            && self.arguments == 2
            && let [Statement::IfStatement(branch)] = stmts
            && branch.alternate.is_none()
            && let Statement::ThrowStatement(throw) = &branch.consequent
            && throw.argument.is_identifier_reference()
        {
            let test = match &branch.test {
                Expression::UnaryExpression(e) if e.operator == UnaryOperator::LogicalNot => {
                    &e.argument
                }
                test => test,
            };
            if test.is_identifier_reference() {
                return Some(StatementReads::TestAndThrow);
            }
        }
        self.syntax += stmts.len() - 1;
        Some(StatementReads::Planned(self.argument_order()))
    }

    fn record_branch<M: Mode>(
        &mut self,
        stmt: &Statement<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> Option<()> {
        let expr = match stmt {
            Statement::ExpressionStatement(effect) => &effect.expression,
            Statement::ThrowStatement(throw) => {
                self.syntax += "throw ".len();
                &throw.argument
            }
            _ => return None,
        };
        self.record(expr, Precedence::Lowest, ctx)
    }
}

pub(super) fn candidate<'a, M: Mode>(
    index: usize,
    f: &Function<'a>,
    ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
) -> Option<(SymbolId, StatementHelper<'a>)> {
    let body = f.body.as_ref()?;
    let first = body.statements.first()?;
    if !matches!(first, Statement::IfStatement(_) | Statement::ExpressionStatement(_)) {
        return None;
    }
    let arity = f.params.items.len();
    let symbol = f.id.as_ref()?.symbol_id();
    let usage = ctx.state.symbols.usage(symbol);
    if (!usage.has_multiple_reads() && !matches!(first, Statement::IfStatement(_)))
        || !body.directives.is_empty()
        || arity == 0
        || !ctx.parent().is_function_body()
        || !ctx.current_scope_flags().is_strict_mode()
        || ctx.options().unused == CompressOptionsUnused::Keep
        || !InlineFunction::eligible_binding(symbol, &f.params, ctx)
    {
        return None;
    }

    let mut analysis = Analysis::new(Some(symbol), &f.params, true);
    let reads = analysis.record_statements(&body.statements, ctx)?;
    if !matches!(reads, StatementReads::TestAndThrow) && !usage.has_multiple_reads() {
        return None;
    }
    // Each mangled parameter read and each separator costs one byte. The
    // declaration is saved once, while the body replaces every call.
    let size = analysis.syntax + analysis.arguments;
    if analysis.arguments == 0
        || !InlineCost::profitable_statement_helper(size, arity, usage.live_count())
    {
        return None;
    }
    let operands = ctx.allocator().alloc_slice_copy(&analysis.operands[..analysis.reads]);
    Some((
        symbol,
        StatementHelper { index, arity: u8::try_from(arity).unwrap(), operands, calls: 0, reads },
    ))
}

impl<'a> StatementHelper<'a> {
    fn accepts<M: Mode>(
        &self,
        call: &CallExpression<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        if call.optional
            || call.arguments.len() != usize::from(self.arity)
            || preserve_annotated_call(call.span, call.pure, ctx)
        {
            return false;
        }
        for (index, arg) in call.arguments.iter().enumerate() {
            if let Argument::Identifier(id) = arg {
                let Some(symbol) = ctx.scoping().get_reference(id.reference_id()).symbol_id()
                else {
                    return false;
                };
                if ctx.scoping().symbol_scope_id(symbol) != ctx.current_scope_id() {
                    return false;
                }
            } else if !arg.as_expression().is_some_and(Expression::is_literal)
                || self.operands.iter().any(|op| {
                    op.copy && matches!(op.source, Source::Argument(i) if usize::from(i) == index)
                })
            {
                // A literal printed once cancels out of the call cost. Copies could grow it.
                return false;
            }
        }
        match self.reads {
            StatementReads::TestAndThrow => true,
            StatementReads::Planned(order) => {
                ArgumentPlan::direct(order, self.operands, &call.arguments, ctx)
                    .is_some_and(|plan| plan.effects.is_empty())
            }
        }
    }
}

fn site<'s, 'a, M: Mode>(
    stmt: &'s mut Statement<'a>,
    ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
) -> Option<(SymbolId, &'s mut CallExpression<'a>)> {
    let Statement::ExpressionStatement(stmt) = stmt else { return None };
    let Expression::CallExpression(call) = &mut stmt.expression else { return None };
    let Expression::Identifier(id) = &call.callee else { return None };
    let callee = ctx.scoping().get_reference(id.reference_id()).symbol_id()?;
    Some((callee, call))
}

impl<'a> InlineFunction<'a> {
    pub(in crate::peephole) fn inline_statement_helpers<M: Mode>(
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        mut helpers: StatementHelpers<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        for stmt in &mut *stmts {
            let Some((symbol, call)) = site(stmt, ctx) else { continue };
            let Some(helper) = helpers.get_mut(&symbol) else { continue };
            if helper.accepts(call, ctx) {
                helper.calls += 1;
            }
        }
        helpers.retain(|symbol, helper| {
            helper.calls != 0 && helper.calls == ctx.state.symbols.usage(*symbol).live_count()
        });
        if helpers.is_empty() {
            return;
        }
        // Keep declarations available as templates even for calls before their definition.
        let mut output = ArenaVec::with_capacity_in(stmts.len(), ctx);
        for i in 0..stmts.len() {
            if let Statement::FunctionDeclaration(f) = &stmts[i]
                && let Some(id) = &f.id
                && helpers.contains_key(&id.symbol_id())
            {
                continue;
            }
            let mut stmt = stmts[i].take_in(ctx);
            if let Some((symbol, call)) = site(&mut stmt, ctx)
                && let Some(plan) = helpers.get(&symbol)
            {
                let Statement::FunctionDeclaration(f) = &stmts[plan.index] else { unreachable!() };
                super::substitute::expand_statements(
                    &f.body.as_ref().unwrap().statements,
                    plan.operands,
                    call,
                    &mut output,
                    ctx,
                );
                ctx.drop_statement(&stmt);
            } else {
                output.push(stmt);
            }
        }
        for plan in helpers.values() {
            ctx.drop_statement(&stmts[plan.index]);
        }
        *stmts = output;
    }
}
