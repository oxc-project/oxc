use oxc_allocator::ArenaVec;
use oxc_ast::ast::{AssignmentTarget, Expression, IdentifierReference, SequenceExpression};
use oxc_span::Span;
use oxc_syntax::symbol::SymbolFlags;

use crate::TraverseCtx;

use super::PeepholeOptimizations;

impl<'a> PeepholeOptimizations {
    /// Joins two expressions into a sequence, preserving evaluation order.
    pub fn join_sequence(
        span: Span,
        a: Expression<'a>,
        b: Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Expression<'a> {
        if let Expression::SequenceExpression(mut sequence_expr) = a {
            // `(a, b); c`
            sequence_expr.expressions.push(b);
            sequence_expr.span = span;
            return Expression::SequenceExpression(sequence_expr);
        }
        let exprs = if let Expression::SequenceExpression(sequence_expr) = b {
            // `a; (b, c)`
            ArenaVec::from_iter_in(std::iter::once(a).chain(sequence_expr.unbox().expressions), ctx)
        } else {
            // `a; b`
            ArenaVec::from_array_in([a, b], ctx)
        };
        Expression::new_sequence_expression(span, exprs, ctx)
    }

    /// Returns the final expression, descending through non-empty trailing sequences.
    /// For `(a, (b, c))`, returns `c`. An empty outer sequence returns [`None`];
    /// an empty trailing sequence is returned as-is.
    pub fn last_expression_in_sequence<'s>(
        seq: &'s SequenceExpression<'a>,
    ) -> Option<&'s Expression<'a>> {
        let mut last = seq.expressions.last()?;
        while let Expression::SequenceExpression(inner) = last {
            let Some(next) = inner.expressions.last() else { break };
            last = next;
        }
        Some(last)
    }

    /// Removes and returns the final expression, descending through trailing sequences
    /// and discarding any that become empty.
    /// For `(a, (b, c))`, returns `c` and leaves `(a, (b))`.
    /// Returns [`None`] if the outer sequence or a trailing nested sequence is already empty.
    pub fn pop_expression_from_sequence(
        seq: &mut SequenceExpression<'a>,
    ) -> Option<Expression<'a>> {
        if let Some(Expression::SequenceExpression(inner)) = seq.expressions.last_mut() {
            let last = Self::pop_expression_from_sequence(inner)?;
            if inner.expressions.is_empty() {
                seq.expressions.pop();
            }
            return Some(last);
        }

        seq.expressions.pop()
    }

    /// Whether `read` evaluated right after `prev` observes the value `prev` last assigned,
    /// so the read can be replaced by `prev`: `x = e, x` -> `x = e`.
    ///
    /// Named function expression self-names are skipped because sloppy writes to them are
    /// ignored, and Script-root bindings because they can be global accessor properties.
    pub fn reads_last_assigned_local(
        prev: &Expression<'a>,
        read: &IdentifierReference<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        let last = match prev {
            Expression::SequenceExpression(seq) => Self::last_expression_in_sequence(seq),
            _ => Some(prev),
        };
        let scoping = ctx.scoping();
        if let Some(Expression::AssignmentExpression(assign)) = last
            && let AssignmentTarget::AssignmentTargetIdentifier(target) = &assign.left
            && let Some(symbol_id) = scoping.get_reference(target.reference_id()).symbol_id()
        {
            return scoping.get_reference(read.reference_id()).symbol_id() == Some(symbol_id)
                && !scoping.symbol_flags(symbol_id).contains(SymbolFlags::FunctionExpression)
                && !(ctx.source_type().is_script()
                    && scoping.symbol_scope_id(symbol_id) == scoping.root_scope_id());
        }
        false
    }
}
