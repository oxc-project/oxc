//! When arguments cannot move into the body, assign them in source order at
//! the call site. Promote the helper's parameters only if every use goes away.

use oxc_allocator::{ArenaHashMap, ArenaVec, GetAllocator, TakeIn};
use oxc_ast::ast::*;
use oxc_ast_visit::{VisitJsMut, walk_js_mut};
use oxc_str::Ident;
use oxc_syntax::{scope::ScopeFlags, symbol::SymbolId};

use super::{
    ArgumentOrder, Availability, CallPlan, Identity, InlineFunction, cost::call_syntax,
    preserve_annotated_call,
};
use crate::TraverseCtx;

struct Candidate<'a> {
    plan: CallPlan<'a>,
    arity: usize,
    calls: usize,
    locals: ArenaVec<'a, (Ident<'a>, SymbolId)>,
}

impl<'a> InlineFunction<'a> {
    pub(in crate::peephole) fn inline_with_temporaries(
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if !ctx.current_scope_flags().is_strict_mode()
            || ctx.current_scope_flags().contains_direct_eval()
            || ctx.state.body_frames.last().scope_id != ctx.current_scope_id()
        {
            return;
        }
        let mut candidates = ArenaHashMap::new_in(ctx.allocator());
        for stmt in &*stmts {
            let Statement::FunctionDeclaration(f) = stmt else { continue };
            let Some(id) = &f.id else { continue };
            let symbol = id.symbol_id();
            let Some(plan) = ctx.state.symbols.inline_functions.get(&symbol) else { continue };
            let ArgumentOrder::Check { used, .. } = plan.order else { continue };
            let arity = usize::from(plan.arity);
            let calls = ctx.state.symbols.usage(symbol).live_count();
            if plan.availability != Availability::Ready
                || plan.identity == Identity::Preserve
                || plan.captures
                || calls < 2
                || f.params.items.len() != arity
                || used.count_ones() as usize != arity
            {
                continue;
            }
            // Each argument occurs once in both versions. Charge the declaration,
            // assignment prefixes, parentheses and all reads of the new locals.
            let vars = "var ".len() + 2 * arity;
            let site = 2 + "a=,".len() * arity + plan.syntax + plan.operands.len();
            if vars + calls * site.saturating_sub(call_syntax(arity)) >= plan.declaration_cost {
                continue;
            }
            candidates.insert(
                symbol,
                Candidate {
                    plan: CallPlan { body: plan.body, operands: plan.operands, effects: 0 },
                    arity,
                    calls: 0,
                    locals: ArenaVec::new_in(ctx),
                },
            );
        }
        if candidates.is_empty() {
            return;
        }
        // Count on the final tree. A nested use, escape or call in another
        // activation prevents removing the declaration.
        let mut sites = Sites { candidates, ctx };
        sites.visit_statements(stmts);
        sites
            .candidates
            .retain(|symbol, p| p.calls == sites.ctx.state.symbols.usage(*symbol).live_count());
        if sites.candidates.is_empty() {
            return;
        }
        stmts.retain(|stmt| {
            let Statement::FunctionDeclaration(f) = stmt else { return true };
            let Some(id) = &f.id else { return true };
            let symbol = id.symbol_id();
            let Some(candidate) = sites.candidates.get_mut(&symbol) else { return true };
            for param in &f.params.items {
                let BindingPattern::BindingIdentifier(binding) = &param.pattern else {
                    unreachable!()
                };
                candidate
                    .locals
                    .push((sites.ctx.promote_iife_binding(binding), binding.symbol_id()));
            }
            sites.ctx.drop_statement(stmt);
            sites.ctx.state.symbols.inline_functions.remove(&symbol);
            false
        });
        sites.visit_statements(stmts);
    }
}

struct Sites<'b, 'a> {
    candidates: ArenaHashMap<'a, SymbolId, Candidate<'a>>,
    ctx: &'b mut TraverseCtx<'a>,
}

impl<'a> VisitJsMut<'a> for Sites<'_, 'a> {
    fn visit_expression(&mut self, expr: &mut Expression<'a>) {
        if let Expression::CallExpression(call) = expr
            && let Expression::Identifier(id) = &call.callee
            && let Some(symbol) = self.ctx.scoping().get_reference(id.reference_id()).symbol_id()
            && let Some(candidate) = self.candidates.get_mut(&symbol)
        {
            if candidate.locals.is_empty() {
                if !call.optional
                    && call.arguments.len() == candidate.arity
                    && !preserve_annotated_call(call.span, call.pure, self.ctx)
                    && self.ctx.scoping().get_reference(id.reference_id()).scope_id()
                        == self.ctx.current_scope_id()
                    && call.arguments.iter().all(|arg| {
                        arg.as_expression().is_some_and(|e| !e.is_anonymous_function_definition())
                    })
                {
                    candidate.calls += 1;
                }
                return;
            }
            let span = call.span;
            let mut sequence = ArenaVec::with_capacity_in(candidate.arity + 1, self.ctx);
            for (arg, &(name, binding)) in call.arguments.iter_mut().zip(&candidate.locals) {
                let arg = arg.to_expression_mut();
                let value = arg.take_in(self.ctx);
                sequence.push(self.ctx.new_local_assignment(span, name, binding, value));
                *arg = self.ctx.new_read_identifier(span, name, Some(binding));
            }
            let result = candidate.plan.expand(call, self.ctx);
            sequence.push(result);
            let replacement = Expression::new_sequence_expression(span, sequence, self.ctx);
            self.ctx.replace_expression(expr, replacement);
            return;
        }
        walk_js_mut::walk_expression(self, expr);
    }

    fn visit_function(&mut self, _: &mut Function<'a>, _: ScopeFlags) {}
    fn visit_arrow_function_expression(&mut self, _: &mut ArrowFunctionExpression<'a>) {}
    fn visit_class(&mut self, _: &mut Class<'a>) {}
}
