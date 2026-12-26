//! Plan argument substitution and binding resolution at each call site.
//! The same evaluation-order checks drive direct and temporary-based inlining.

use oxc_ast::ast::{Argument, CallExpression};
use oxc_syntax::symbol::SymbolId;

use super::{Parameters, Source};
use crate::TraverseCtx;

#[derive(Default)]
pub(super) struct ArgumentPlan {
    pub(super) effects: usize,
    pub(super) stored: u16,
    pub(super) copies: usize,
}

pub(super) enum Captures {
    Resolved,
    Shadowed(SymbolId),
}

impl<'a> Parameters<'a> {
    pub(super) fn uses(&self, index: usize) -> bool {
        index < self.arity && self.used & (1 << index) != 0
    }

    pub(super) fn resolve_captures(&self, ctx: &TraverseCtx<'a>) -> Option<Captures> {
        if !self.captures {
            return Some(Captures::Resolved);
        }
        let mut shadowed = None;
        let scoping = ctx.scoping();
        for read in self.reads {
            if let Source::Global(name) = read.source
                && scoping.find_binding(ctx.current_scope_id(), name).is_some()
            {
                return None;
            }
            let Source::Capture(binding, _) = read.source else { continue };
            let name = scoping.symbol_ident(binding);
            if scoping.find_binding(ctx.current_scope_id(), name) != Some(binding) {
                // Price a single conflict. Never expand a call until the
                // declaration walk has resolved the binding.
                if scoping.symbol_scope_id(binding) == scoping.root_scope_id()
                    || shadowed.is_some_and(|other| other != binding)
                {
                    return None;
                }
                shadowed = Some(binding);
            }
            if ctx.state.symbols.usage(binding).is_unused()
                || ctx.state.symbols.inline_functions.contains_key(&binding)
            {
                return None;
            }
        }
        Some(shadowed.map_or(Captures::Resolved, Captures::Shadowed))
    }

    pub(super) fn plan_arguments(
        &self,
        call: &CallExpression<'a>,
        ctx: &TraverseCtx<'a>,
        stable: impl Fn(&Argument<'a>, &TraverseCtx<'a>) -> Option<usize>,
    ) -> Option<ArgumentPlan> {
        let mut plan = ArgumentPlan::default();
        if self.rest {
            return (call.arguments.len() >= self.arity - 1).then_some(plan);
        }
        if self.ordered && call.arguments.len() <= self.arity {
            return Some(plan);
        }

        // Keep unused arguments before the body. Duplicating a captured
        // object read into its own methods can prevent their removal.
        let can_prefix = !self.captures || self.arity == 0;
        let mut pending = 0u16;
        for (index, arg) in call.arguments.iter().enumerate() {
            if can_prefix && !self.uses(index) {
                plan.effects += 1;
                plan.stored |= pending;
                pending = 0;
            } else if stable(arg, ctx).is_none() {
                if !self.uses(index) {
                    return None;
                }
                pending |= 1 << index;
            }
        }
        if pending != 0 {
            plan.stored |= self.storage_mask(pending);
        }
        for read in self.reads {
            if read.copy
                && let Source::Argument(index) = read.source
                && plan.stored & (1 << index) == 0
                && let Some(arg) = call.arguments.get(index)
            {
                plan.copies += stable(arg, ctx)?;
            }
        }
        Some(plan)
    }

    // Effects must run exactly once in argument order. Mark repeated reads,
    // earlier arguments overtaken by a later one, and anything still unseen
    // at the first operation that can throw, branch or run user code.
    fn storage_mask(&self, pending: u16) -> u16 {
        let mut unseen = pending;
        let mut blocked = 0;
        for read in &self.reads[..usize::from(self.eager)] {
            let Source::Argument(index) = read.source else { continue };
            let bit = 1 << index;
            if unseen & bit != 0 {
                blocked |= unseen & (bit - 1);
                if read.copy {
                    blocked |= bit;
                }
                unseen &= !bit;
            }
        }
        blocked |= unseen;
        if blocked == 0 {
            return 0;
        }
        // Saving an argument before the body also requires saving every
        // preceding effect. For y - x with h(a(), b()), only a() is saved.
        pending & (u16::MAX >> blocked.leading_zeros())
    }
}
