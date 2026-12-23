//! When direct substitution would duplicate or reorder effects, evaluate the
//! arguments into locals first. Reuse a dead caller parameter or promote a
//! parameter of the helper. This requires removing every call and the declaration in
//! the same transaction, within one activation of the enclosing function.

use oxc_allocator::{ArenaHashMap, ArenaVec, GetAllocator, TakeIn};
use oxc_ast::ast::*;
use oxc_ast_visit::{VisitJsMut, walk_js_mut};
use oxc_str::Ident;
use oxc_syntax::{scope::ScopeFlags, symbol::SymbolId};

use super::{
    Availability, Captures, Identity, InlineFunction, Parameters, PeepholeOptimizations, Source,
    cost::{call_syntax, parens, precedence, stable_body_argument_cost},
    preserve_annotated_call,
};
use crate::TraverseCtx;

struct Assignments {
    promoted: u16,
    reused: u16,
}

// A single reference is a last use only outside loops. The caller is strict,
// so writing its parameter cannot change an aliased arguments object.
fn reusable_parameter<'a>(
    expr: &Expression<'a>,
    ctx: &TraverseCtx<'a>,
) -> Option<(Ident<'a>, SymbolId)> {
    let base = match expr {
        Expression::CallExpression(call) => &call.callee,
        _ => expr.get_member_expr()?.object(),
    };
    let Expression::Identifier(id) = base else { return None };
    let scoping = ctx.scoping();
    let symbol = scoping.get_reference(id.reference_id()).symbol_id()?;
    (scoping.symbol_scope_id(symbol) == ctx.current_scope_id()
        && scoping.symbol_flags(symbol).is_function_scoped_declaration()
        && scoping.symbol_redeclarations(symbol).is_empty()
        && scoping.get_resolved_reference_ids(symbol).len() == 1
        && !ctx.state.symbols.is_implicitly_observable(symbol)
        && PeepholeOptimizations::is_initialized_local(symbol, ctx))
    .then_some((id.name, symbol))
}

struct Candidate<'a> {
    body: &'a Expression<'a>,
    params: Parameters<'a>,
    syntax: usize,
    budget: usize,
    slots: usize,
    assignments: ArenaVec<'a, Assignments>,
    locals: ArenaVec<'a, (Ident<'a>, SymbolId)>,
}

impl<'a> Candidate<'a> {
    // Price each site separately. Stable arguments can stay in the expression
    // even when a neighbouring argument must run before a branch or coercion.
    fn price(&mut self, call: &CallExpression<'a>, in_loop: bool, ctx: &TraverseCtx<'a>) {
        let Some(plan) = self.params.plan_arguments(call, ctx, stable_body_argument_cost) else {
            return;
        };
        let mut assignments = Assignments { promoted: plan.stored, reused: 0 };
        let mut size = self.syntax
            + 2
            + plan.effects
            + plan.copies
            + "a=,".len() * plan.stored.count_ones() as usize;
        // A direct replacement may need (0, value) in a callee or delete
        // position. The two parentheses are already included above.
        if plan.stored == 0
            && plan.effects == 0
            && (self.body.is_identifier_reference() || self.body.get_member_expr().is_some())
        {
            size += "0,".len();
        }
        for read in self.params.reads {
            let Source::Argument(index) = read.source else {
                size += 1;
                continue;
            };
            let arg = call.arguments[index].to_expression();
            let bit = 1 << index;
            if plan.stored & bit != 0 {
                size += 1;
                if !in_loop && !read.copy && reusable_parameter(arg, ctx).is_some() {
                    assignments.reused |= bit;
                    assignments.promoted &= !bit;
                }
            } else {
                size += parens(precedence(arg), read.parent)
                    + read.adjacent.space(arg)
                    + usize::from(read.adjacent.needs_indirection(arg, ctx)) * "(0,)".len();
            }
        }
        let growth = size.saturating_sub(call_syntax(call.arguments.len()));
        self.budget = self.budget.saturating_sub(growth);
        self.slots = self.slots.max(assignments.promoted.count_ones() as usize);
        self.assignments.push(assignments);
    }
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
            let arity = plan.params.arity;
            if !plan.cost.needs_temps
                || plan.availability != Availability::Ready
                || plan.identity == Identity::Preserve
                || arity == 0
                || f.params.items.len() != arity
                // All accepted sites are in this exact scope. Recheck once
                // after child rewrites, before detaching the declaration.
                || !matches!(plan.params.resolve_captures(ctx), Some(Captures::Resolved))
            {
                continue;
            }
            candidates.insert(
                symbol,
                Candidate {
                    body: plan.body,
                    params: plan.params,
                    syntax: plan.syntax,
                    budget: plan.declaration_cost,
                    slots: 0,
                    assignments: ArenaVec::new_in(ctx),
                    locals: ArenaVec::new_in(ctx),
                },
            );
        }
        if candidates.is_empty() {
            return;
        }

        // Recheck the final tree after all child rewrites. The first walk stops
        // at each proposed site, so a nested use or an escape fails the count.
        let mut sites = Sites { candidates, ctx, in_loop: false, expanding: false };
        sites.visit_statements(stmts);
        sites.candidates.retain(|symbol, plan| {
            // Non-overlapping calls can share the same locals, even when
            // different argument positions need them at each site.
            let declarations = if plan.slots == 0 { 0 } else { "var ".len() + 2 * plan.slots };
            declarations < plan.budget
                && !plan.assignments.is_empty()
                && sites
                    .ctx
                    .state
                    .symbols
                    .usage(*symbol)
                    .has_reference_count(plan.assignments.len())
        });
        if sites.candidates.is_empty() {
            return;
        }
        stmts.retain(|stmt| {
            let Statement::FunctionDeclaration(f) = stmt else { return true };
            let Some(id) = &f.id else { return true };
            let symbol = id.symbol_id();
            let Some(plan) = sites.candidates.get_mut(&symbol) else { return true };
            plan.assignments.reverse();
            for param in f.params.items.iter().take(plan.slots) {
                let BindingPattern::BindingIdentifier(binding) = &param.pattern else {
                    unreachable!()
                };
                plan.locals.push((sites.ctx.promote_iife_binding(binding), binding.symbol_id()));
            }
            sites.ctx.drop_statement(stmt);
            sites.ctx.state.symbols.inline_functions.remove(&symbol);
            false
        });
        sites.expanding = true;
        sites.visit_statements(stmts);
        debug_assert!(sites.candidates.values().all(|p| p.assignments.is_empty()));
    }
}

struct Sites<'b, 'a> {
    candidates: ArenaHashMap<'a, SymbolId, Candidate<'a>>,
    ctx: &'b mut TraverseCtx<'a>,
    in_loop: bool,
    expanding: bool,
}

impl<'a> VisitJsMut<'a> for Sites<'_, 'a> {
    fn visit_statement(&mut self, stmt: &mut Statement<'a>) {
        let in_loop = self.in_loop;
        self.in_loop |= stmt.is_iteration_statement();
        walk_js_mut::walk_statement(self, stmt);
        self.in_loop = in_loop;
    }

    fn visit_expression(&mut self, expr: &mut Expression<'a>) {
        if let Expression::CallExpression(call) = expr
            && let Expression::Identifier(id) = &call.callee
            && let Some(symbol) = self.ctx.scoping().get_reference(id.reference_id()).symbol_id()
            && let Some(plan) = self.candidates.get_mut(&symbol)
        {
            if !self.expanding {
                if call.optional
                    || call.arguments.len() < plan.params.arity
                    || preserve_annotated_call(call.span, call.pure, self.ctx)
                    || call.arguments.iter().any(|arg| {
                        arg.is_spread() || arg.to_expression().is_anonymous_function_definition()
                    })
                    || self.ctx.scoping().get_reference(id.reference_id()).scope_id()
                        != self.ctx.current_scope_id()
                {
                    return;
                }
                plan.price(call, self.in_loop, self.ctx);
                return;
            }
            let assignments = plan.assignments.pop().unwrap();
            let mut locals = plan.locals.iter();
            let span = call.span;
            let mut sequence = ArenaVec::new_in(self.ctx);
            for (index, arg) in call.arguments.iter_mut().enumerate() {
                let arg = arg.to_expression_mut();
                if !plan.params.uses(index) {
                    sequence.push(arg.take_in(self.ctx));
                    continue;
                }
                let (name, binding) = if assignments.reused & (1 << index) != 0 {
                    reusable_parameter(arg, self.ctx).unwrap()
                } else if assignments.promoted & (1 << index) != 0 {
                    *locals.next().unwrap()
                } else {
                    continue;
                };
                let value = arg.take_in(self.ctx);
                sequence.push(self.ctx.new_local_assignment(span, name, binding, value));
                *arg = self.ctx.new_read_identifier(span, name, Some(binding));
            }
            let result = InlineFunction::expand(call, plan.body, plan.params, self.ctx);
            // This walk has no parent stack. Preserve value semantics here
            // and let the normal traversal discard unnecessary indirection.
            let result = if sequence.is_empty() {
                if result.is_identifier_reference() || result.get_member_expr().is_some() {
                    PeepholeOptimizations::preserve_indirect_access(span, result, self.ctx)
                } else {
                    result
                }
            } else {
                sequence.push(result);
                Expression::new_sequence_expression(span, sequence, self.ctx)
            };
            self.ctx.replace_expression(expr, result);
            return;
        }
        walk_js_mut::walk_expression(self, expr);
    }

    fn visit_function(&mut self, _: &mut Function<'a>, _: ScopeFlags) {}
    fn visit_arrow_function_expression(&mut self, _: &mut ArrowFunctionExpression<'a>) {}
    fn visit_class(&mut self, _: &mut Class<'a>) {}
}
