//! Inline small statement helpers when every call can share the declaration saving.

use oxc_allocator::{ArenaHashMap, ArenaVec, GetAllocator, TakeIn};
use oxc_ast::ast::*;
use oxc_syntax::{operator::UnaryOperator, precedence::Precedence, symbol::SymbolId};

use super::{
    Analysis, ArgumentOrder, ArgumentPlan, InlineCost, InlineFunction, Operand,
    preserve_annotated_call,
};
use crate::{CompressOptionsUnused, TraverseCtx};

pub(in crate::peephole) type StatementHelpers<'a> = ArenaHashMap<'a, SymbolId, StatementHelper<'a>>;

pub(in crate::peephole) struct StatementHelper<'a> {
    index: usize,
    operands: &'a [Operand<'a>],
    calls: usize,
    reads: StatementReads,
}

enum StatementReads {
    TestAndThrow,
    Planned(ArgumentOrder),
}

impl<'a> Analysis<'_, 'a> {
    fn record_statements(
        &mut self,
        stmts: &[Statement<'a>],
        ctx: &TraverseCtx<'a>,
    ) -> Option<StatementReads> {
        let [first, rest @ ..] = stmts else { return None };
        // Until we track evaluation order across statements, require stable arguments.
        self.eager = 0;
        let effects = if let Statement::IfStatement(guard) = first {
            let Statement::ThrowStatement(throw) = &guard.consequent else { return None };
            if guard.alternate.is_some() {
                return None;
            }
            self.record(&guard.test, Precedence::Lowest, ctx)?;
            self.record(&throw.argument, Precedence::Lowest, ctx)?;
            self.syntax += "if()throw ".len();
            // ToBoolean cannot run user code between testing and throwing the same local.
            let test = match &guard.test {
                Expression::UnaryExpression(e) if e.operator == UnaryOperator::LogicalNot => {
                    &e.argument
                }
                test => test,
            };
            if rest.is_empty()
                && test.is_identifier_reference()
                && throw.argument.is_identifier_reference()
                && self.arguments == 2
            {
                return Some(StatementReads::TestAndThrow);
            }
            rest
        } else {
            stmts
        };

        for stmt in effects {
            let Statement::ExpressionStatement(effect) = stmt else { return None };
            self.record(&effect.expression, Precedence::Lowest, ctx)?;
        }
        self.syntax += rest.len();
        Some(StatementReads::Planned(self.argument_order()))
    }
}

pub(super) fn candidate<'a>(
    index: usize,
    f: &Function<'a>,
    ctx: &TraverseCtx<'a>,
) -> Option<(SymbolId, StatementHelper<'a>)> {
    let body = f.body.as_ref()?;
    let first = body.statements.first()?;
    if !matches!(first, Statement::IfStatement(_) | Statement::ExpressionStatement(_)) {
        return None;
    }
    let symbol = f.id.as_ref()?.symbol_id();
    let usage = ctx.state.symbols.usage(symbol);
    if (!usage.has_multiple_reads() && !matches!(first, Statement::IfStatement(_)))
        || !body.directives.is_empty()
        || f.params.items.len() != 1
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
    if analysis.arguments == 0 || !InlineCost::profitable_statement_helper(size, usage.live_count())
    {
        return None;
    }
    let operands = ctx.allocator().alloc_slice_copy(&analysis.operands[..analysis.reads]);
    Some((symbol, StatementHelper { index, operands, calls: 0, reads }))
}

impl<'a> StatementHelper<'a> {
    fn accepts(&self, call: &CallExpression<'a>, ctx: &TraverseCtx<'a>) -> bool {
        let [Argument::Identifier(arg)] = call.arguments.as_slice() else { return false };
        if call.optional || preserve_annotated_call(call.span, call.pure, ctx) {
            return false;
        }
        let Some(symbol) = ctx.scoping().get_reference(arg.reference_id()).symbol_id() else {
            return false;
        };
        if ctx.scoping().symbol_scope_id(symbol) != ctx.current_scope_id() {
            return false;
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

fn site<'s, 'a>(
    stmt: &'s mut Statement<'a>,
    ctx: &TraverseCtx<'a>,
) -> Option<(SymbolId, &'s mut CallExpression<'a>)> {
    let Statement::ExpressionStatement(stmt) = stmt else { return None };
    let Expression::CallExpression(call) = &mut stmt.expression else { return None };
    let Expression::Identifier(id) = &call.callee else { return None };
    let callee = ctx.scoping().get_reference(id.reference_id()).symbol_id()?;
    Some((callee, call))
}

impl<'a> InlineFunction<'a> {
    pub(in crate::peephole) fn inline_statement_helpers(
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        mut helpers: StatementHelpers<'a>,
        ctx: &mut TraverseCtx<'a>,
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
