use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
    AssignmentExpression, AssignmentTarget, ChainElement, Expression, ForStatementLeft,
    IdentifierReference, SequenceExpression, SimpleAssignmentTarget, UnaryOperator,
};
use oxc_span::Span;
use oxc_str::{JSStr, Str};
use oxc_syntax::{
    operator::AssignmentOperator,
    symbol::{SymbolFlags, SymbolId},
};

use crate::{CompressOptionsUnused, TraverseCtx, generated::ancestor::Ancestor};

use super::PeepholeOptimizations;

const MAX_ASSIGNMENT_CHAIN_DEPTH: usize = 32;

#[derive(Clone, Copy, PartialEq)]
enum AssignmentValue<'a> {
    Local(SymbolId),
    Number(u64),
    BigInt(Str<'a>, bool),
    String(JSStr<'a>),
    Boolean(bool),
    Null,
    Undefined,
}

impl<'a> AssignmentValue<'a> {
    fn from_expression(expr: &Expression<'a>, ctx: &TraverseCtx<'a>) -> Option<Self> {
        Some(match expr {
            Expression::Identifier(read) => {
                let id = PeepholeOptimizations::collapsible_local(read, ctx)?;
                if ctx.scoping().symbol_flags(id).is_import() {
                    return None;
                }
                Self::Local(id)
            }
            Expression::NumericLiteral(num) => Self::Number(num.value.to_bits()),
            Expression::BigIntLiteral(num) => Self::BigInt(num.value, false),
            Expression::StringLiteral(string) => Self::String(string.value),
            Expression::BooleanLiteral(boolean) => Self::Boolean(boolean.value),
            Expression::NullLiteral(_) => Self::Null,
            Expression::UnaryExpression(unary) => match (unary.operator, &unary.argument) {
                (UnaryOperator::UnaryNegation, Expression::NumericLiteral(num)) => {
                    Self::Number((-num.value).to_bits())
                }
                (UnaryOperator::UnaryPlus, Expression::NumericLiteral(num)) => {
                    Self::Number(num.value.to_bits())
                }
                (UnaryOperator::UnaryNegation, Expression::BigIntLiteral(num)) => {
                    Self::BigInt(num.value, num.value != "0")
                }
                (UnaryOperator::LogicalNot, Expression::NumericLiteral(num))
                    if matches!(num.value, 0.0 | 1.0) =>
                {
                    Self::Boolean(num.value == 0.0)
                }
                (UnaryOperator::Void, _) if unary.argument.is_number_0() => Self::Undefined,
                _ => return None,
            },
            _ => return None,
        })
    }
}

impl<'a> PeepholeOptimizations {
    // Inlined calls can leave a sequence in each element. Pull the effects
    // out of a returned array while preceding values are safe to delay.
    pub(super) fn lift_array_sequences(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::ArrayExpression(array) = expr else { return };
        if !matches!(ctx.parent(), Ancestor::ReturnStatementArgument(_)) {
            return;
        }
        let mut prefix: Option<Expression<'a>> = None;
        for element in &mut array.elements {
            let Some(value) = element.as_expression_mut() else { break };
            let Expression::SequenceExpression(seq) = value else { break };
            let last = seq.expressions.pop().unwrap();
            if let Some(Expression::SequenceExpression(head)) = &mut prefix {
                head.expressions.append(&mut seq.expressions);
                ctx.replace_expression(value, last);
            } else {
                prefix = Some(std::mem::replace(value, last));
            }
            match AssignmentValue::from_expression(value, ctx) {
                Some(AssignmentValue::Local(id))
                    if !ctx.current_scope_flags().is_strict_mode()
                        || ctx.state.symbols.references(id).has_writes()
                        || ctx.state.symbols.is_implicitly_observable(id)
                        || !Self::is_initialized_local(id, ctx) =>
                {
                    break;
                }
                None => break,
                _ => {}
            }
        }
        if let Some(prefix) = prefix {
            let span = array.span;
            ctx.replace_expression_with(expr, |array, ctx| {
                Self::join_sequence(span, prefix, array, ctx)
            });
        }
    }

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

    pub(super) fn starts_with_plain_assignment(expr: &Expression<'a>) -> bool {
        let Expression::SequenceExpression(seq) = expr else { return false };
        matches!(seq.expressions.first(), Some(Expression::AssignmentExpression(assign)) if assign.operator.is_assign())
    }

    pub(super) fn is_statement_body(ancestor: Ancestor<'a, '_>) -> bool {
        matches!(
            ancestor,
            Ancestor::ProgramBody(_)
                | Ancestor::FunctionBodyStatements(_)
                | Ancestor::BlockStatementBody(_)
                | Ancestor::StaticBlockBody(_)
                | Ancestor::SwitchCaseConsequent(_)
        )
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
        Self::is_statement_body(parent)
    }

    pub fn minimize_sequence_expression(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        if !Self::starts_with_plain_assignment(expr) || !Self::can_merge_into_declaration(ctx) {
            Self::compact_sequence(expr, ctx);
        }
    }

    /// Collapse adjacent local writes with a shared value or forward an assignment
    /// or update into the first-evaluated read (excluding `delete`):
    /// - `U--, U === 0` -> `--U === 0`
    /// - `a = f(), !a` -> `!(a = f())`
    pub(super) fn compact_sequence(expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let Expression::SequenceExpression(seq) = expr else { return };
        let changed = Self::merge_adjacent_string_add_assignments(seq, ctx);
        if seq.expressions.len() < 2 {
            if changed && seq.expressions.len() == 1 {
                let single = seq.expressions.pop().unwrap();
                ctx.replace_expression(expr, single);
            }
            return;
        }

        let mut write = 1;
        for read in 1..seq.expressions.len() {
            let (head, tail) = seq.expressions.split_at_mut(read);
            let keep_indirect = write == 1
                && tail.len() == 1
                && tail[0].get_member_expr().is_some()
                && Self::should_keep_indirect_access(&tail[0], ctx);
            if !keep_indirect
                && Self::collapse_adjacent_expressions(&mut head[write - 1], &mut tail[0], ctx)
            {
                seq.expressions.swap(write - 1, read);
            } else {
                seq.expressions.swap(write, read);
                write += 1;
            }
        }
        debug_assert!(seq.expressions[write..].iter().all(|expr| {
            matches!(expr, Expression::Identifier(_))
                || matches!(expr, Expression::SequenceExpression(seq) if seq.expressions.is_empty())
                || AssignmentValue::from_expression(expr, ctx).is_some()
        }));
        seq.expressions.truncate(write);

        if seq.expressions.len() == 1 {
            let single = seq.expressions.pop().unwrap();
            ctx.replace_expression(expr, single);
        }
    }

    fn static_string_literal(expr: &Expression<'a>) -> Option<(Span, JSStr<'a>)> {
        match expr {
            Expression::StringLiteral(lit) => Some((lit.span, lit.value)),
            Expression::TemplateLiteral(t) => t.single_quasi().map(|value| (t.span, value)),
            _ => None,
        }
    }

    fn try_merge_string_add_pair(
        prev: &Expression<'a>,
        next: &Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<(Span, JSStr<'a>)> {
        let (
            Expression::AssignmentExpression(prev_assign),
            Expression::AssignmentExpression(next_assign),
        ) = (prev, next)
        else {
            return None;
        };
        if prev_assign.operator != AssignmentOperator::Addition
            || next_assign.operator != AssignmentOperator::Addition
        {
            return None;
        }
        let (
            AssignmentTarget::AssignmentTargetIdentifier(prev_id),
            AssignmentTarget::AssignmentTargetIdentifier(next_id),
        ) = (&prev_assign.left, &next_assign.left)
        else {
            return None;
        };
        let prev_symbol = Self::collapsible_local(prev_id, ctx)?;
        let next_symbol = Self::collapsible_local(next_id, ctx)?;
        if prev_symbol != next_symbol {
            return None;
        }
        let flags = ctx.scoping().symbol_flags(prev_symbol);
        if !(flags.is_variable() || flags.is_function())
            || flags.is_const_variable()
            || flags.is_import()
        {
            return None;
        }
        let (prev_span, prev_value) = Self::static_string_literal(&prev_assign.right)?;
        let (next_span, next_value) = Self::static_string_literal(&next_assign.right)?;
        let parent_span = prev_assign.span.merge(next_assign.span);
        let span = prev_span.merge_within(next_span, parent_span).unwrap_or(prev_span);
        let value = JSStr::from_js_strs_array_in([prev_value, next_value], ctx);
        Some((span, value))
    }

    /// Merge adjacent local string `+=` assignments in a sequence:
    /// `path += 'a', path += 'b'` -> `path += 'ab'`.
    fn merge_adjacent_string_add_assignments(
        seq: &mut SequenceExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> bool {
        if ctx.is_tree_shake_only() {
            return false;
        }
        let mut changed = false;
        let mut i = 0;
        while i + 1 < seq.expressions.len() {
            let pair = {
                let prev = &seq.expressions[i];
                let next = &seq.expressions[i + 1];
                Self::try_merge_string_add_pair(prev, next, ctx)
            };
            let Some((span, value)) = pair else {
                i += 1;
                continue;
            };
            {
                let (head, _) = seq.expressions.split_at_mut(i + 1);
                let Some(Expression::AssignmentExpression(prev_assign)) = head.last_mut() else {
                    unreachable!()
                };
                let new_right = Expression::new_string_literal(span, value, None, ctx);
                ctx.replace_expression(&mut prev_assign.right, new_right);
            }
            let next = seq.expressions.remove(i + 1);
            ctx.drop_expression(&next);
            changed = true;
        }
        changed
    }

    /// Collapse a trailing assignment in `prev` into `next`.
    /// Returns `true` when `prev` itself was completely consumed.
    pub(super) fn collapse_trailing_assignment(
        prev: &mut Expression<'a>,
        next: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> bool {
        let Expression::SequenceExpression(seq) = prev else {
            return prev.is_assignment() && Self::collapse_adjacent_expressions(prev, next, ctx);
        };
        let Some(last) = seq.expressions.last_mut() else {
            return false;
        };
        let len_before = match last {
            Expression::SequenceExpression(inner) => inner.expressions.len(),
            _ => 0,
        };
        if Self::collapse_trailing_assignment(last, next, ctx) {
            seq.expressions.pop();
            return seq.expressions.is_empty();
        }
        if let Expression::SequenceExpression(inner) = last
            && inner.expressions.len() == 1
            && len_before > 1
        {
            let single = inner.expressions.pop().unwrap();
            *last = single;
        }
        false
    }

    fn collapse_adjacent_expressions(
        prev: &mut Expression<'a>,
        mut next: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> bool {
        let target = match prev {
            Expression::SequenceExpression(_) => {
                return Self::collapse_trailing_assignment(prev, next, ctx);
            }
            Expression::UpdateExpression(update) => Some(&update.argument),
            Expression::AssignmentExpression(assign) => assign.left.as_simple_assignment_target(),
            _ => None,
        };
        let Some(symbol_id) = target.and_then(|target| Self::collapsible_local_target(target, ctx))
        else {
            return false;
        };
        while let Expression::SequenceExpression(seq) = next {
            let Some(first) = seq.expressions.first_mut() else { return false };
            next = first;
        }
        let slot = if let (
            Expression::AssignmentExpression(assign),
            Expression::AssignmentExpression(copy),
        ) = (&*prev, &mut *next)
            && !matches!(copy.left, AssignmentTarget::ComputedMemberExpression(_))
        {
            if !copy.operator.is_assign()
                || !Self::can_extend_assignment_chain(assign, symbol_id, copy, ctx)
            {
                return false;
            }
            &mut copy.right
        } else {
            let can_forward = matches!(&*prev, Expression::AssignmentExpression(assign)
                if Self::can_elide_local_read(assign, symbol_id, ctx));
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

    fn can_extend_assignment_chain(
        mut assign: &AssignmentExpression<'a>,
        source: SymbolId,
        copy: &AssignmentExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        let value = match &copy.right {
            Expression::Identifier(read)
                if ctx.scoping().get_reference(read.reference_id()).symbol_id() == Some(source) =>
            {
                None
            }
            right => {
                let Some(value) = AssignmentValue::from_expression(right, ctx) else {
                    return false;
                };
                Some(value)
            }
        };
        // Sharing a local RHS eliminates only the duplicate read of that local.
        // Keep the forwarding limits for copies and literals.
        if !matches!(value, Some(AssignmentValue::Local(_)))
            && !Self::can_elide_local_read(assign, source, ctx)
        {
            return false;
        }
        let Some(receiver) = copy
            .left
            .as_simple_assignment_target()
            .and_then(|target| Self::collapsible_local_target(target, ctx))
        else {
            return false;
        };
        let writable = |id| {
            let flags = ctx.scoping().symbol_flags(id);
            (flags.is_variable() || flags.is_function()) && !flags.is_const_variable()
        };
        if receiver == source
            || value == Some(AssignmentValue::Local(receiver))
            || !writable(source)
            || !writable(receiver)
        {
            return false;
        }
        let mut depth = 1;
        loop {
            if depth >= MAX_ASSIGNMENT_CHAIN_DEPTH
                || (value.is_some() && !assign.operator.is_assign())
            {
                return false;
            }
            let Expression::AssignmentExpression(inner) = &assign.right else { break };
            if value.is_some() {
                let Some(target) = inner
                    .left
                    .as_simple_assignment_target()
                    .and_then(|target| Self::collapsible_local_target(target, ctx))
                else {
                    return false;
                };
                if target == receiver
                    || value == Some(AssignmentValue::Local(target))
                    || !writable(target)
                {
                    return false;
                }
            }
            depth += 1;
            assign = inner;
        }
        value.is_none() || value == AssignmentValue::from_expression(&assign.right, ctx)
    }

    fn collapsible_local_target(
        target: &SimpleAssignmentTarget<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<SymbolId> {
        let SimpleAssignmentTarget::AssignmentTargetIdentifier(target) = target else {
            return None;
        };
        Self::collapsible_local(target, ctx)
    }

    pub(super) fn collapsible_local(
        ident: &IdentifierReference<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<SymbolId> {
        let scoping = ctx.scoping();
        let reference = scoping.get_reference(ident.reference_id());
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
                other if allow_member => Self::member_read_mut(other, ctx)?,
                _ => return None,
            };
        }
    }

    fn can_reorder_write_object(object: &Expression<'a>, ctx: &TraverseCtx<'a>) -> bool {
        let Expression::Identifier(ident) = object else { return false };
        let Some(id) = Self::collapsible_local(ident, ctx) else { return false };
        !ctx.state.symbols.references(id).has_writes()
            && !ctx.state.symbols.is_implicitly_observable(id)
            && !ctx.scoping().symbol_flags(id).is_import()
            && !Self::read_crosses_function_boundary(
                ctx.current_scope_id(),
                ctx.scoping().symbol_scope_id(id),
                ctx,
            )
    }

    fn member_read_mut<'e>(
        expr: &'e mut Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<&'e mut Expression<'a>> {
        let call = match expr {
            Expression::AssignmentExpression(assign) => {
                let AssignmentTarget::ComputedMemberExpression(member) = &mut assign.left else {
                    return None;
                };
                return (member.expression.is_identifier_reference()
                    && Self::can_reorder_write_object(&member.object, ctx))
                .then_some(&mut member.expression);
            }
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
