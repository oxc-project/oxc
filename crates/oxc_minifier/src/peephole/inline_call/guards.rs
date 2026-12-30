//! Inline standalone guards only when every use pays for removing the helper.

use oxc_allocator::{ArenaHashMap, ArenaVec, TakeIn};
use oxc_ast::ast::*;
use oxc_ecmascript::IsSimpleParameterList;
use oxc_syntax::{operator::UnaryOperator, symbol::SymbolId};

use super::{InlineFunction, preserve_annotated_call};
use crate::{CompressOptionsUnused, TraverseCtx};

pub(in crate::peephole) type Guards<'a> = ArenaHashMap<'a, SymbolId, Guard>;

pub(in crate::peephole) struct Guard {
    negate: bool,
    calls: usize,
}

pub(super) fn candidate(f: &Function<'_>, ctx: &TraverseCtx<'_>) -> Option<(SymbolId, Guard)> {
    let body = f.body.as_ref()?;
    let [Statement::IfStatement(guard)] = body.statements.as_slice() else { return None };
    let Statement::ThrowStatement(throw) = &guard.consequent else { return None };
    let [param] = f.params.items.as_slice() else { return None };
    let BindingPattern::BindingIdentifier(param) = &param.pattern else { return None };
    let (test, negate) = match &guard.test {
        Expression::UnaryExpression(e) if e.operator == UnaryOperator::LogicalNot => {
            (&e.argument, true)
        }
        test => (test, false),
    };
    let Expression::Identifier(test) = test else { return None };
    let Expression::Identifier(value) = &throw.argument else { return None };
    let symbol = f.id.as_ref()?.symbol_id();
    let usage = ctx.state.symbols.usage(symbol);
    let scoping = ctx.scoping();
    if guard.alternate.is_some()
        || !body.directives.is_empty()
        || !f.params.is_simple_parameter_list()
        || !ctx.parent().is_function_body()
        || !ctx.current_scope_flags().is_strict_mode()
        || ctx.options().unused == CompressOptionsUnused::Keep
        || usage.has_writes()
        || ctx.state.symbols.is_implicitly_observable(symbol)
        || scoping.symbol_scope_id(symbol) != ctx.current_scope_id()
        || !scoping.symbol_redeclarations(symbol).is_empty()
        || scoping.get_reference(test.reference_id()).symbol_id() != Some(param.symbol_id())
        || scoping.get_reference(value.reference_id()).symbol_id() != Some(param.symbol_id())
    {
        return None;
    }
    let growth = "if(a)throw a;".len() + usize::from(negate) - "f(a);".len();
    if growth * usage.live_count() >= "function f(a){if(a)throw a}".len() + usize::from(negate) {
        return None;
    }
    Some((symbol, Guard { negate, calls: 0 }))
}

fn site<'s, 'a>(
    stmt: &'s mut Statement<'a>,
    ctx: &TraverseCtx<'a>,
) -> Option<(SymbolId, &'s mut CallExpression<'a>, SymbolId)> {
    let Statement::ExpressionStatement(stmt) = stmt else { return None };
    let Expression::CallExpression(call) = &mut stmt.expression else { return None };
    let Expression::Identifier(id) = &call.callee else { return None };
    let [Argument::Identifier(arg)] = call.arguments.as_slice() else { return None };
    if call.optional || preserve_annotated_call(call.span, call.pure, ctx) {
        return None;
    }
    // ToBoolean cannot run user code between two reads of a local binding.
    let argument = ctx.scoping().get_reference(arg.reference_id()).symbol_id()?;
    if ctx.scoping().symbol_scope_id(argument) != ctx.current_scope_id() {
        return None;
    }
    let callee = ctx.scoping().get_reference(id.reference_id()).symbol_id()?;
    Some((callee, call, argument))
}

impl<'a> InlineFunction<'a> {
    pub(in crate::peephole) fn inline_guards(
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        mut guards: Guards<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        for stmt in &mut *stmts {
            if let Some((symbol, ..)) = site(stmt, ctx)
                && let Some(guard) = guards.get_mut(&symbol)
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
        stmts.retain_mut(|stmt| {
            if let Statement::FunctionDeclaration(f) = stmt
                && let Some(id) = &f.id
                && guards.contains_key(&id.symbol_id())
            {
                ctx.drop_statement(stmt);
                return false;
            }
            let Some((callee, call, argument)) = site(stmt, ctx) else { return true };
            let Some(guard) = guards.get(&callee) else { return true };
            let span = call.span;
            let arg = call.arguments[0].to_expression_mut().take_in(ctx);
            let Expression::Identifier(id) = &arg else { unreachable!() };
            let value = ctx.new_read_identifier(id.span, id.name, Some(argument));
            let test = if guard.negate {
                Expression::new_unary_expression(span, UnaryOperator::LogicalNot, arg, ctx)
            } else {
                arg
            };
            let throw = Statement::new_throw_statement(span, value, ctx);
            let replacement = Statement::new_if_statement(span, test, throw, None, ctx);
            ctx.replace_statement(stmt, replacement);
            true
        });
    }
}
