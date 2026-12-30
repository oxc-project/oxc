//! Plan the call-site prefix in argument order. Remaining reads are substituted
//! directly from the arguments, with the last read taking ownership.

use oxc_ast::ast::*;
use oxc_str::Ident;
use oxc_syntax::symbol::SymbolId;

use super::{ArgumentOrder, InlineFunction, MAX_NODES, PeepholeOptimizations, Source};
use crate::TraverseCtx;

/// A set of zero-based argument positions in a bounded helper call.
#[derive(Clone, Copy, Default)]
pub(super) struct ArgumentMask(u16);

const _: () = assert!(MAX_NODES <= u16::BITS as usize);

impl ArgumentMask {
    pub(super) fn insert(&mut self, index: usize) {
        self.0 |= 1 << index;
    }

    pub(super) fn contains(self, index: usize) -> bool {
        self.0 & (1 << index) != 0
    }

    pub(super) fn count(self) -> usize {
        self.0.count_ones() as usize
    }

    pub(super) fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub(super) fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    fn complement(self, arity: u8) -> Self {
        let all = u16::MAX.checked_shr(u16::BITS - u32::from(arity)).unwrap_or_default();
        Self(all & !self.0)
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct ArgumentPlan {
    pub(super) effects: ArgumentMask,
    pub(super) saved: ArgumentMask,
}

impl ArgumentPlan {
    pub(super) fn with_temporaries(order: ArgumentOrder, arity: u8) -> Option<Self> {
        let ArgumentOrder::Check { used, .. } = order else { return None };
        if used.is_empty() {
            return None;
        }
        Some(Self { saved: used, effects: used.complement(arity) })
    }
}

impl<'a> PeepholeOptimizations {
    pub(in crate::peephole) fn stable_argument_binding(
        argument: &Argument<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<(Ident<'a>, SymbolId)> {
        let Argument::Identifier(ident) = argument else { return None };
        let scoping = ctx.scoping();
        let symbol_id = scoping.get_reference(ident.reference_id()).symbol_id()?;
        let flags = scoping.symbol_flags(symbol_id);
        if !flags.is_variable()
            || (flags.is_block_scoped() && ctx.state.symbols.value(symbol_id).is_none())
            || !scoping.symbol_redeclarations(symbol_id).is_empty()
            || ctx.state.symbols.is_implicitly_observable(symbol_id)
            || ctx.state.symbols.references(symbol_id).has_writes()
        {
            return None;
        }
        Some((ident.name, symbol_id))
    }

    pub(in crate::peephole) fn is_reorderable_literal(argument: &Argument<'a>) -> bool {
        let expr = argument.to_expression();
        Self::is_pure_primitive_literal(expr) || expr.is_no_substitution_template()
    }
}

pub(super) fn stable_argument<'a>(arg: &Argument<'a>, ctx: &TraverseCtx<'a>) -> bool {
    if !matches!(arg, Argument::Identifier(_)) {
        return PeepholeOptimizations::is_reorderable_literal(arg);
    }
    ctx.current_scope_flags().is_strict_mode()
        && !ctx.current_scope_flags().contains_direct_eval()
        && PeepholeOptimizations::stable_argument_binding(arg, ctx)
            .is_some_and(|(_, symbol)| PeepholeOptimizations::is_initialized_local(symbol, ctx))
}

impl<'a> InlineFunction<'a> {
    pub(super) fn plan_arguments(
        &self,
        call: &CallExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<ArgumentPlan> {
        let mut plan = ArgumentPlan::default();
        let ArgumentOrder::Check { used, eager } = self.order else { return Some(plan) };
        let mut next_effect = 0;
        // An unused effect cannot overtake an earlier argument still evaluated in the body.
        for (index, arg) in call.arguments.iter().enumerate() {
            if !used.contains(index) && !stable_argument(arg, ctx) {
                plan.effects.insert(index);
                next_effect = index + 1;
            }
        }
        // Prefixing unused arguments can keep a captured object alive through
        // calls in its own methods. Leave those calls to property folding.
        if self.captures && !plan.effects.is_empty() {
            return None;
        }
        for (read, operand) in self.operands.iter().enumerate() {
            let Source::Argument(index) = operand.source else { continue };
            let index = usize::from(index);
            if !stable_argument(&call.arguments[index], ctx) {
                if operand.copy || read >= usize::from(eager) || index < next_effect {
                    return None;
                }
                next_effect = index + 1;
            }
        }
        Some(plan)
    }
}
