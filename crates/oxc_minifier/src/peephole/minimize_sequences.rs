use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
    AssignmentExpression, ChainElement, Expression, ForStatementLeft, IdentifierReference,
    SequenceExpression, SimpleAssignmentTarget, UnaryOperator,
};
use oxc_span::Span;
use oxc_syntax::symbol::{SymbolFlags, SymbolId};

use crate::{CompressOptionsUnused, TraverseCtx, generated::ancestor::Ancestor};

use super::PeepholeOptimizations;

const MAX_ASSIGNMENT_CHAIN_DEPTH: usize = 32;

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
        let Some(Expression::AssignmentExpression(assign)) = last else { return false };
        let Some(target) = assign.left.as_simple_assignment_target() else { return false };
        Self::collapsible_local_target(target, ctx).is_some_and(|symbol_id| {
            ctx.scoping().get_reference(read.reference_id()).symbol_id() == Some(symbol_id)
        })
    }

    pub(super) fn starts_with_plain_assignment(expr: &Expression<'a>) -> bool {
        let Expression::SequenceExpression(seq) = expr else { return false };
        matches!(seq.expressions.first(), Some(Expression::AssignmentExpression(assign)) if assign.operator.is_assign())
    }

    fn can_merge_into_declaration(ctx: &TraverseCtx<'a>) -> bool {
        let parent = match ctx.parent() {
            Ancestor::ArrowFunctionExpressionBody(_) => {
                return ctx.state.body_frames.last().iife_vars.is_some();
            }
            Ancestor::VariableDeclaratorInit(_) => ctx.ancestor(2),
            Ancestor::ExpressionStatementExpression(_)
            | Ancestor::ReturnStatementArgument(_)
            | Ancestor::ThrowStatementArgument(_)
            | Ancestor::IfStatementTest(_)
            | Ancestor::SwitchStatementDiscriminant(_)
            | Ancestor::ForStatementInit(_) => ctx.ancestor(1),
            Ancestor::ForOfStatementRight(stmt) if !stmt.left().is_lexical_declaration() => {
                ctx.ancestor(1)
            }
            Ancestor::ForInStatementRight(stmt)
                if !stmt.left().is_lexical_declaration()
                    && !matches!(stmt.left(), ForStatementLeft::VariableDeclaration(decl) if decl.has_init()) =>
            {
                ctx.ancestor(1)
            }
            _ => return false,
        };
        matches!(
            parent,
            Ancestor::ProgramBody(_)
                | Ancestor::FunctionBodyStatements(_)
                | Ancestor::BlockStatementBody(_)
                | Ancestor::StaticBlockBody(_)
                | Ancestor::SwitchCaseConsequent(_)
        )
    }

    pub fn minimize_sequence_expression(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        if !Self::starts_with_plain_assignment(expr) || !Self::can_merge_into_declaration(ctx) {
            Self::compact_sequence(expr, ctx);
        }
    }

    /// Collapse an assignment or update into an immediately following read of the
    /// same local binding within a `SequenceExpression` when the read is the
    /// first-evaluated operand (excluding `delete`):
    /// - `U--, U === 0` -> `--U === 0`
    /// - `a = f(), !a` -> `!(a = f())`
    pub(super) fn compact_sequence(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::SequenceExpression(seq) = expr else { return };
        if seq.expressions.len() < 2 {
            return;
        }

        let mut write = 1;
        let mut chain_depth = 0;
        for read in 1..seq.expressions.len() {
            let (head, tail) = seq.expressions.split_at_mut(read);
            let keep_indirect = write == 1
                && tail.len() == 1
                && tail[0].get_member_expr().is_some()
                && Self::should_keep_indirect_access(&tail[0], ctx);
            if !keep_indirect
                && Self::collapse_into_next_read(
                    &mut head[write - 1],
                    &mut tail[0],
                    &mut chain_depth,
                    ctx,
                )
            {
                seq.expressions.swap(write - 1, read);
            } else {
                seq.expressions.swap(write, read);
                write += 1;
            }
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

    pub(super) fn collapse_into_next_read(
        prev: &mut Expression<'a>,
        mut next: &mut Expression<'a>,
        chain_depth: &mut usize,
        ctx: &mut TraverseCtx<'a>,
    ) -> bool {
        let prev_depth = std::mem::take(chain_depth);
        let target = match prev {
            Expression::UpdateExpression(update) => &update.argument,
            Expression::AssignmentExpression(assign) => {
                let Some(target) = assign.left.as_simple_assignment_target() else { return false };
                while let Expression::SequenceExpression(seq) = next {
                    let Some(first) = seq.expressions.first_mut() else { return false };
                    next = first;
                }
                target
            }
            _ => return false,
        };
        let Some(symbol_id) = Self::collapsible_local_target(target, ctx) else { return false };
        let can_forward = matches!(&*prev, Expression::AssignmentExpression(assign)
            if Self::can_elide_local_read(assign, symbol_id, ctx));
        let slot = if let (
            Expression::AssignmentExpression(assign),
            Expression::AssignmentExpression(copy),
        ) = (&*prev, &mut *next)
        {
            if !can_forward || !Self::is_local_copy(copy, symbol_id, ctx) {
                return false;
            }
            let depth =
                if prev_depth == 0 { Self::assignment_chain_depth(assign) } else { prev_depth };
            if depth >= MAX_ASSIGNMENT_CHAIN_DEPTH {
                return false;
            }
            *chain_depth = depth + 1;
            &mut copy.right
        } else {
            let Some(slot) =
                Self::first_evaluated_symbol_read_mut(next, symbol_id, can_forward, ctx)
            else {
                return false;
            };
            slot
        };
        if let Expression::UpdateExpression(update) = prev {
            update.prefix = true;
        }
        ctx.drop_expression(slot);
        std::mem::swap(prev, slot);
        true
    }

    fn can_elide_local_read(
        assign: &AssignmentExpression<'a>,
        symbol_id: SymbolId,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        if ctx.options().unused != CompressOptionsUnused::Remove || !assign.operator.is_assign() {
            return true;
        }
        !assign.right.is_anonymous_function_definition()
            && (!ctx.scoping().symbol_flags(symbol_id).is_block_scoped()
                || ctx.scoping().symbol_scope_id(symbol_id)
                    == ctx.state.body_frames.last().scope_id)
    }

    fn is_local_copy(
        copy: &AssignmentExpression<'a>,
        source: SymbolId,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        let Expression::Identifier(read) = &copy.right else { return false };
        if !copy.operator.is_assign()
            || ctx.scoping().get_reference(read.reference_id()).symbol_id() != Some(source)
        {
            return false;
        }
        let Some(target) = copy.left.as_simple_assignment_target() else { return false };
        let Some(receiver) = Self::collapsible_local_target(target, ctx) else { return false };
        let writable = |id| {
            let flags = ctx.scoping().symbol_flags(id);
            (flags.is_variable() || flags.is_function()) && !flags.is_const_variable()
        };
        receiver != source && writable(source) && writable(receiver)
    }

    fn assignment_chain_depth(mut assign: &AssignmentExpression<'a>) -> usize {
        let mut depth = 1;
        while depth < MAX_ASSIGNMENT_CHAIN_DEPTH
            && let Expression::AssignmentExpression(inner) = &assign.right
        {
            depth += 1;
            assign = inner;
        }
        depth
    }

    fn collapsible_local_target(
        target: &SimpleAssignmentTarget<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<SymbolId> {
        let SimpleAssignmentTarget::AssignmentTargetIdentifier(target) = target else {
            return None;
        };
        let scoping = ctx.scoping();
        let reference = scoping.get_reference(target.reference_id());
        let symbol_id = reference.symbol_id()?;
        let binding_scope = scoping.symbol_scope_id(symbol_id);
        if scoping.symbol_flags(symbol_id).contains(SymbolFlags::FunctionExpression)
            || (ctx.source_type().is_script() && binding_scope == scoping.root_scope_id())
            || scoping.scope_flags(binding_scope).contains_direct_eval()
            || scoping
                .scope_ancestors(reference.scope_id())
                .take_while(|&scope| scope != binding_scope)
                .any(|scope| scoping.scope_flags(scope).is_with())
        {
            return None;
        }
        Some(symbol_id)
    }

    fn first_evaluated_symbol_read_mut<'e>(
        mut expr: &'e mut Expression<'a>,
        symbol_id: SymbolId,
        allow_member: bool,
        ctx: &TraverseCtx<'a>,
    ) -> Option<&'e mut Expression<'a>> {
        loop {
            expr = match expr {
                Expression::Identifier(ident) => {
                    let read = ctx.scoping().get_reference(ident.reference_id());
                    return (read.symbol_id() == Some(symbol_id)).then_some(expr);
                }
                Expression::BinaryExpression(bin) => &mut bin.left,
                Expression::LogicalExpression(logical) => &mut logical.left,
                Expression::ConditionalExpression(cond) => &mut cond.test,
                Expression::UnaryExpression(unary) => {
                    if unary.operator == UnaryOperator::Delete {
                        return None;
                    }
                    &mut unary.argument
                }
                Expression::AwaitExpression(await_expr) => &mut await_expr.argument,
                Expression::YieldExpression(yield_expr) => yield_expr.argument.as_mut()?,
                other if allow_member => Self::member_base_mut(other)?,
                _ => return None,
            };
        }
    }

    fn member_base_mut<'e>(expr: &'e mut Expression<'a>) -> Option<&'e mut Expression<'a>> {
        let call = match expr {
            Expression::CallExpression(call) => call,
            Expression::ChainExpression(chain) => match &mut chain.expression {
                ChainElement::CallExpression(call) => call,
                member => return Some(member.as_member_expression_mut()?.object_mut()),
            },
            member => return Some(member.as_member_expression_mut()?.object_mut()),
        };
        if call.pure {
            return None;
        }
        let member = match &mut call.callee {
            Expression::ChainExpression(chain) => chain.expression.as_member_expression_mut()?,
            callee => callee.as_member_expression_mut()?,
        };
        Some(member.object_mut())
    }
}
