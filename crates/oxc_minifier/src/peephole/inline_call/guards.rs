//! Inline small statement helpers when every call can share the declaration saving.

use oxc_allocator::{ArenaHashMap, ArenaVec, GetAllocator, TakeIn};
use oxc_ast::ast::*;
use oxc_ecmascript::IsSimpleParameterList;
use oxc_syntax::{operator::UnaryOperator, precedence::Precedence, symbol::SymbolId};

use super::{
    Analysis, InlineFunction, Operand, cost::stable_argument_cost, preserve_annotated_call,
};
use crate::{CompressOptionsUnused, TraverseCtx};

pub(in crate::peephole) type Guards<'a> = ArenaHashMap<'a, SymbolId, Guard<'a>>;

pub(in crate::peephole) struct Guard<'a> {
    index: usize,
    operands: &'a [Operand<'a>],
    calls: usize,
    simple: bool,
}

pub(super) fn candidate<'a>(
    index: usize,
    f: &Function<'a>,
    ctx: &TraverseCtx<'a>,
) -> Option<(SymbolId, Guard<'a>)> {
    let body = f.body.as_ref()?;
    let [first, rest @ ..] = body.statements.as_slice() else { return None };
    if !matches!(first, Statement::IfStatement(_) | Statement::ExpressionStatement(_)) {
        return None;
    }
    let symbol = f.id.as_ref()?.symbol_id();
    let usage = ctx.state.symbols.usage(symbol);
    let scoping = ctx.scoping();
    if !body.directives.is_empty()
        || f.params.items.len() != 1
        || !f.params.is_simple_parameter_list()
        || !ctx.parent().is_function_body()
        || !ctx.current_scope_flags().is_strict_mode()
        || ctx.options().unused == CompressOptionsUnused::Keep
        || usage.has_writes()
        || ctx.state.symbols.is_implicitly_observable(symbol)
        || scoping.symbol_scope_id(symbol) != ctx.current_scope_id()
        || !scoping.symbol_redeclarations(symbol).is_empty()
    {
        return None;
    }

    let mut analysis = Analysis::new(symbol, &f.params, true);
    let mut simple = false;
    let effects = if let Statement::IfStatement(guard) = first {
        let Statement::ThrowStatement(throw) = &guard.consequent else { return None };
        if guard.alternate.is_some() {
            return None;
        }
        analysis.record(&guard.test, Precedence::Lowest, ctx)?;
        analysis.record(&throw.argument, Precedence::Lowest, ctx)?;
        analysis.syntax += "if()throw ".len();
        // ToBoolean cannot run user code between testing and throwing the same local.
        let test = match &guard.test {
            Expression::UnaryExpression(e) if e.operator == UnaryOperator::LogicalNot => {
                &e.argument
            }
            test => test,
        };
        simple = rest.is_empty()
            && test.is_identifier_reference()
            && throw.argument.is_identifier_reference()
            && analysis.arguments == 2;
        rest
    } else {
        body.statements.as_slice()
    };
    if !simple && !usage.has_multiple_reads() {
        return None;
    }
    for stmt in effects {
        let Statement::ExpressionStatement(effect) = stmt else { return None };
        analysis.record(&effect.expression, Precedence::Lowest, ctx)?;
    }
    // Each mangled parameter read and each separator costs one byte. The
    // declaration is saved once, while the body replaces every call.
    let size = analysis.syntax + analysis.arguments + rest.len();
    if analysis.arguments == 0
        || size.saturating_sub("f(a)".len()) * usage.live_count() >= "function f(a){}".len() + size
    {
        return None;
    }
    let operands = ctx.allocator().alloc_slice_copy(&analysis.operands[..analysis.reads]);
    Some((symbol, Guard { index, operands, calls: 0, simple }))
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
    pub(in crate::peephole) fn inline_guards(
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        mut guards: Guards<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        for stmt in &mut *stmts {
            let Some((symbol, call)) = site(stmt, ctx) else { continue };
            let Some(guard) = guards.get_mut(&symbol) else { continue };
            let [Argument::Identifier(arg)] = call.arguments.as_slice() else { continue };
            if !call.optional
                && !preserve_annotated_call(call.span, call.pure, ctx)
                && let Some(argument) = ctx.scoping().get_reference(arg.reference_id()).symbol_id()
                && ctx.scoping().symbol_scope_id(argument) == ctx.current_scope_id()
                && (guard.simple || stable_argument_cost(&call.arguments[0], ctx).is_some())
            {
                guard.calls += 1;
            }
        }
        guards.retain(|symbol, guard| {
            guard.calls != 0 && guard.calls == ctx.state.symbols.usage(*symbol).live_count()
        });
        if guards.is_empty() {
            return;
        }
        // Keep declarations available as templates even for calls before their definition.
        let mut output = ArenaVec::with_capacity_in(stmts.len(), ctx);
        for i in 0..stmts.len() {
            if let Statement::FunctionDeclaration(f) = &stmts[i]
                && let Some(id) = &f.id
                && guards.contains_key(&id.symbol_id())
            {
                continue;
            }
            let mut stmt = stmts[i].take_in(ctx);
            if let Some((symbol, call)) = site(&mut stmt, ctx)
                && let Some(plan) = guards.get(&symbol)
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
        for plan in guards.values() {
            ctx.drop_statement(&stmts[plan.index]);
        }
        *stmts = output;
    }
}
