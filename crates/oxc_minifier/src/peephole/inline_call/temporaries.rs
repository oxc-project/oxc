//! When arguments cannot move into the body, evaluate them in source order at
//! the call site. Promote the helper's parameters only if every use goes away.

use oxc_allocator::{ArenaHashMap, ArenaVec, GetAllocator};
use oxc_ast::ast::*;
use oxc_ast_visit::{VisitJsMut, walk_js_mut};
use oxc_str::Ident;
use oxc_syntax::{scope::ScopeFlags, symbol::SymbolId};

use super::{
    ArgumentPlan, Availability, CallPlan, Identity, InlineFunction, Source, preserve_annotated_call,
};
use crate::TraverseCtx;

struct Candidate<'a> {
    plan: CallPlan<'a>,
    captures: bool,
    arity: usize,
    calls: usize,
}

impl<'a> InlineFunction<'a> {
    pub(super) fn can_use_temporaries(&self) -> bool {
        !self.captures
            || self.operands.iter().all(|operand| match operand.source {
                Source::Argument(_) | Source::ParameterWrite(..) => true,
                Source::Capture(_, flags) => flags.is_member_write_target() || flags.is_write(),
                Source::Global(_) => false,
            })
    }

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
            if plan.explicit_receiver {
                continue;
            }
            let Some(arguments) =
                ArgumentPlan::with_temporaries(plan.order, plan.arity, plan.operands)
            else {
                continue;
            };
            let arity = usize::from(plan.arity);
            // Direct substitution may have already removed all but one call.
            // The remaining call can still pay for its slots by dropping the helper.
            let calls = ctx.state.symbols.usage(symbol).live_count();
            if plan.availability != Availability::Ready
                || plan.identity == Identity::Preserve
                || !plan.can_use_temporaries()
                || (plan.captures && !plan.captures_resolve(ctx))
                || calls == 0
                || f.params.items.len() != arity
            {
                continue;
            }
            if !plan.profitable_with_temporaries(arguments, calls) {
                continue;
            }
            candidates.insert(
                symbol,
                Candidate {
                    plan: CallPlan { body: plan.body, operands: plan.operands, arguments },
                    captures: plan.captures,
                    arity,
                    calls: 0,
                },
            );
        }
        if candidates.is_empty() {
            return;
        }
        // Count on the final tree. An escape or a call in another
        // activation prevents removing the declaration.
        let original_count = candidates.len();
        let mut sites = Sites { candidates, locals: ArenaVec::new_in(ctx), ctx, live: 0, peak: 0 };
        sites.visit_statements(stmts);
        sites
            .candidates
            .retain(|symbol, p| p.calls == sites.ctx.state.symbols.usage(*symbol).live_count());
        if sites.candidates.is_empty() {
            return;
        }
        // Rejected calls need no slots, including while evaluating their arguments.
        // Recompute only if the peak could fall below the first estimate.
        if sites.candidates.len() != original_count
            && sites.candidates.values().all(|p| p.plan.arguments.saved.count() < sites.peak)
        {
            sites.peak = 0;
            sites.visit_statements(stmts);
        }
        if sites.peak
            > sites.candidates.values().map(|p| p.plan.arguments.saved.count()).sum::<usize>()
        {
            return;
        }
        stmts.retain(|stmt| {
            let Statement::FunctionDeclaration(f) = stmt else { return true };
            let Some(id) = &f.id else { return true };
            let symbol = id.symbol_id();
            if !sites.candidates.contains_key(&symbol) {
                return true;
            }
            for param in f.params.items.iter().take(sites.peak - sites.locals.len()) {
                let BindingPattern::BindingIdentifier(binding) = &param.pattern else {
                    unreachable!()
                };
                sites
                    .locals
                    .push((sites.ctx.promote_iife_binding(binding, "tmp"), binding.symbol_id()));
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
    locals: ArenaVec<'a, (Ident<'a>, SymbolId)>,
    live: usize,
    peak: usize,
}

impl<'a> VisitJsMut<'a> for Sites<'_, 'a> {
    fn visit_expression(&mut self, expr: &mut Expression<'a>) {
        if let Expression::CallExpression(call) = expr
            && let Expression::Identifier(id) = &call.callee
            && let Some(symbol) = self.ctx.scoping().get_reference(id.reference_id()).symbol_id()
            && let Some(candidate) = self.candidates.get_mut(&symbol)
        {
            if self.locals.is_empty() {
                if call.optional
                    // The capture was resolved in the declaring scope. A nested
                    // block may shadow the object receiving the write.
                    || (candidate.captures
                        && self.ctx.scoping().get_reference(id.reference_id()).scope_id()
                            != self.ctx.current_scope_id())
                    || call.arguments.len() != candidate.arity
                    || preserve_annotated_call(call.span, call.pure, self.ctx)
                    || call.arguments.iter().any(|arg| {
                        arg.is_spread() || arg.to_expression().is_anonymous_function_definition()
                    })
                {
                    return;
                }
                candidate.calls += 1;
            }
            // A slot becomes live only after its argument finishes. In f(a, g(b))
            // g must leave a alone, but f(g(b), a) can use g's slot for its result.
            let start = self.live;
            let arguments = candidate.plan.arguments;
            for (index, arg) in call.arguments.iter_mut().enumerate() {
                self.visit_argument(arg);
                self.live += usize::from(arguments.saved.contains(index));
            }
            let end = self.live;
            self.live = start;
            if self.locals.is_empty() {
                self.peak = self.peak.max(end);
                return;
            }
            let replacement =
                self.candidates[&symbol].plan.expand(call, &self.locals[start..end], self.ctx);
            self.ctx.replace_expression(expr, replacement);
            return;
        }
        walk_js_mut::walk_expression(self, expr);
    }

    // Blocks and loops share this activation. Stop before nested code that
    // could outlive it or re-enter while a temporary is live.
    fn visit_function(&mut self, _: &mut Function<'a>, _: ScopeFlags) {}
    fn visit_arrow_function_expression(&mut self, _: &mut ArrowFunctionExpression<'a>) {}
    fn visit_class(&mut self, _: &mut Class<'a>) {}
}
