use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
    AssignmentTarget, Expression, IdentifierReference, SequenceExpression, SimpleAssignmentTarget,
    UnaryOperator,
};
use oxc_span::Span;
use oxc_syntax::symbol::{SymbolFlags, SymbolId};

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

    /// Whether `read` evaluated right after `prev` yields the same value as `prev`,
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
                && Self::is_collapsible_local_symbol(symbol_id, ctx);
        }
        false
    }

    /// Collapse an `UpdateExpression` into an immediately following read of the
    /// same local binding within a `SequenceExpression` when the read is the
    /// first-evaluated operand (excluding `delete`):
    /// - `U--, U === 0` -> `--U === 0`
    /// - `U++, !U` -> `!++U`
    pub fn minimize_sequence_expression(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::SequenceExpression(seq) = expr else { return };
        if seq.expressions.len() < 2 {
            return;
        }

        let mut write = 1;
        for read in 1..seq.expressions.len() {
            if let Some(symbol_id) =
                Self::collapsible_local_update(&seq.expressions[write - 1], ctx)
            {
                let (head, tail) = seq.expressions.split_at_mut(read);
                if let Some(slot) =
                    Self::first_evaluated_symbol_read_mut(&mut tail[0], symbol_id, ctx)
                {
                    if let Expression::UpdateExpression(update) = &mut head[write - 1] {
                        update.prefix = true;
                    }
                    ctx.drop_expression(slot);
                    std::mem::swap(&mut head[write - 1], slot);
                    seq.expressions.swap(write - 1, read);
                    continue;
                }
            }
            seq.expressions.swap(write, read);
            write += 1;
        }
        debug_assert!(
            seq.expressions[write..].iter().all(|expr| matches!(expr, Expression::Identifier(_)))
        );
        seq.expressions.truncate(write);

        if seq.expressions.len() == 1 {
            let single = seq.expressions.pop().unwrap();
            ctx.replace_expression(expr, single);
        }
    }

    fn is_collapsible_local_symbol(symbol_id: SymbolId, ctx: &TraverseCtx<'a>) -> bool {
        let scoping = ctx.scoping();
        if scoping.symbol_flags(symbol_id).contains(SymbolFlags::FunctionExpression) {
            return false;
        }
        !(ctx.source_type().is_script()
            && scoping.symbol_scope_id(symbol_id) == scoping.root_scope_id())
    }

    fn collapsible_local_update(expr: &Expression<'a>, ctx: &TraverseCtx<'a>) -> Option<SymbolId> {
        let Expression::UpdateExpression(update) = expr else { return None };
        let SimpleAssignmentTarget::AssignmentTargetIdentifier(target) = &update.argument else {
            return None;
        };
        let symbol_id = ctx.scoping().get_reference(target.reference_id()).symbol_id()?;
        Self::is_collapsible_local_symbol(symbol_id, ctx).then_some(symbol_id)
    }

    fn first_evaluated_symbol_read_mut<'e>(
        expr: &'e mut Expression<'a>,
        symbol_id: SymbolId,
        ctx: &TraverseCtx<'a>,
    ) -> Option<&'e mut Expression<'a>> {
        match expr {
            Expression::Identifier(ident)
                if ctx.scoping().get_reference(ident.reference_id()).symbol_id()
                    == Some(symbol_id) =>
            {
                Some(expr)
            }
            Expression::BinaryExpression(bin) => {
                Self::first_evaluated_symbol_read_mut(&mut bin.left, symbol_id, ctx)
            }
            Expression::LogicalExpression(logical) => {
                Self::first_evaluated_symbol_read_mut(&mut logical.left, symbol_id, ctx)
            }
            Expression::ConditionalExpression(cond) => {
                Self::first_evaluated_symbol_read_mut(&mut cond.test, symbol_id, ctx)
            }
            Expression::UnaryExpression(unary) if unary.operator != UnaryOperator::Delete => {
                Self::first_evaluated_symbol_read_mut(&mut unary.argument, symbol_id, ctx)
            }
            Expression::AwaitExpression(await_expr) => {
                Self::first_evaluated_symbol_read_mut(&mut await_expr.argument, symbol_id, ctx)
            }
            Expression::YieldExpression(yield_expr) => yield_expr
                .argument
                .as_mut()
                .and_then(|arg| Self::first_evaluated_symbol_read_mut(arg, symbol_id, ctx)),
            _ => None,
        }
    }
}
