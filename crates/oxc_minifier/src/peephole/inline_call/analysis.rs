//! Validate a candidate and record operand uses in JavaScript evaluation
//! order. Track which reads precede any effect, exception or conditional branch.

use oxc_ast::ast::*;
use oxc_syntax::{
    operator::BinaryOperator,
    precedence::{GetPrecedence, Precedence},
    symbol::SymbolId,
};

use super::{
    ArgumentMask, ArgumentOrder, MAX_NODES, MAX_OPERANDS, Operand, Source,
    cost::{Adjacent, binary_operands, literal_cost, logical_left, parens, precedence},
    preserve_annotated_call,
};
use crate::TraverseCtx;

pub(super) struct Analysis<'b, 'a> {
    pub(super) operands: [Operand<'a>; MAX_OPERANDS],
    pub(super) arguments: usize,
    pub(super) function: Option<SymbolId>,
    pub(super) reads: usize,
    pub(super) nodes: usize,
    pub(super) strict: bool,
    pub(super) explicit_receiver: bool,
    pub(super) syntax: usize,
    pub(super) eager: usize,
    pub(super) params: &'b FormalParameters<'a>,
}

impl<'b, 'a> Analysis<'b, 'a> {
    pub(super) fn new(
        symbol: Option<SymbolId>,
        params: &'b FormalParameters<'a>,
        strict: bool,
    ) -> Self {
        Self {
            operands: [Operand {
                source: Source::Argument(0),
                copy: false,
                parent: Precedence::Lowest,
                adjacent: Adjacent::None,
            }; MAX_OPERANDS],
            reads: 0,
            arguments: 0,
            function: symbol,
            nodes: 0,
            syntax: 0,
            eager: MAX_NODES,
            params,
            strict,
            explicit_receiver: false,
        }
    }

    pub(super) fn argument_order(&self) -> ArgumentOrder {
        let operands = &self.operands[..self.reads];
        if self.reads == self.params.items.len() + usize::from(self.explicit_receiver)
            && self.reads <= self.eager
            && operands.iter().enumerate().all(
                |(i, op)| matches!(op.source, Source::Argument(index) if usize::from(index) == i),
            )
        {
            return ArgumentOrder::Direct;
        }
        let mut used = ArgumentMask::default();
        let mut writes = false;
        for operand in operands {
            let index = match operand.source {
                Source::Argument(index) => index,
                Source::ParameterWrite(index, _) => {
                    writes = true;
                    index
                }
                _ => continue,
            };
            used.insert(usize::from(index));
        }
        if writes {
            return ArgumentOrder::NeedsStorage { used };
        }
        ArgumentOrder::Check { used, eager: u8::try_from(self.eager).unwrap() }
    }

    fn argument(&mut self, index: usize) -> Source<'a> {
        let source = Source::Argument(u8::try_from(index).unwrap());
        if let Some(previous) =
            self.operands[..self.reads].iter_mut().rfind(|op| op.source == source)
        {
            previous.copy = true;
        }
        self.arguments += 1;
        source
    }

    fn identifier(
        &mut self,
        id: &IdentifierReference<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Source<'a>> {
        let scoping = ctx.scoping();
        let reference = scoping.get_reference(id.reference_id());
        let symbol = reference.symbol_id();
        if let Some(symbol) = symbol {
            if !scoping.symbol_redeclarations(symbol).is_empty() {
                return None;
            }
            if let Some(index) = self.params.items.iter().position(|param| {
                let BindingPattern::BindingIdentifier(binding) = &param.pattern else {
                    return false;
                };
                binding.symbol_id() == symbol
            }) {
                // The receiver is evaluated first, even if the body never reads it.
                let index = index + usize::from(self.explicit_receiver);
                return Some(self.argument(index));
            }
            if Some(symbol) == self.function
                || !scoping.symbol_flags(symbol).is_variable()
                || scoping.symbol_scope_id(symbol) != ctx.current_scope_id()
            {
                return None;
            }
        }
        if !self.strict || matches!(id.name.as_str(), "arguments" | "eval" | "await" | "yield") {
            return None;
        }
        // A later argument could mutate a capture, or a global lookup could throw.
        self.eager = self.eager.min(self.reads);
        self.syntax += if symbol.is_some() { 1 } else { id.name.len() };
        Some(match symbol {
            Some(symbol) => Source::Capture(symbol, reference.flags()),
            None => Source::Global(id.name),
        })
    }

    fn write_target(
        &mut self,
        target: &SimpleAssignmentTarget<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<()> {
        let (id, nodes) = match target {
            SimpleAssignmentTarget::AssignmentTargetIdentifier(id) => (&**id, 1),
            SimpleAssignmentTarget::StaticMemberExpression(member) => {
                let Expression::Identifier(id) = &member.object else { return None };
                self.syntax += 1 + member.property.name.len();
                (&**id, 2)
            }
            _ => return None,
        };
        self.nodes += nodes;
        if self.nodes > MAX_NODES || self.reads == MAX_OPERANDS {
            return None;
        }
        let rebind = matches!(target, SimpleAssignmentTarget::AssignmentTargetIdentifier(_));
        let source = match self.identifier(id, ctx)? {
            Source::Argument(index) if rebind => {
                let flags = ctx.scoping().get_reference(id.reference_id()).flags();
                Source::ParameterWrite(index, flags)
            }
            source @ Source::Capture(symbol, _)
                if !rebind || !ctx.scoping().symbol_flags(symbol).is_const_variable() =>
            {
                source
            }
            _ => return None,
        };
        self.operands[self.reads] =
            Operand { source, copy: false, parent: Precedence::Lowest, adjacent: Adjacent::None };
        self.reads += 1;
        Some(())
    }

    pub(super) fn record(
        &mut self,
        expr: &Expression<'a>,
        parent: Precedence,
        ctx: &TraverseCtx<'a>,
    ) -> Option<()> {
        self.record_operand(expr, parent, Adjacent::None, ctx)
    }

    fn record_operand(
        &mut self,
        expr: &Expression<'a>,
        parent: Precedence,
        adjacent: Adjacent,
        ctx: &TraverseCtx<'a>,
    ) -> Option<()> {
        if self.nodes == MAX_NODES || self.reads == MAX_OPERANDS {
            return None;
        }
        self.nodes += 1;
        let source = match expr {
            Expression::Identifier(id) => Some(self.identifier(id, ctx)?),
            Expression::ThisExpression(_) if self.explicit_receiver => Some(self.argument(0)),
            _ => None,
        };
        if let Some(source) = source {
            self.operands[self.reads] = Operand { source, copy: false, parent, adjacent };
            self.reads += 1;
            return Some(());
        }
        // In sloppy code user-defined coercions and getters can inspect Function.caller.
        match expr {
            Expression::AssignmentExpression(e) if self.strict => {
                self.write_target(e.left.as_simple_assignment_target()?, ctx)?;
                self.record(&e.right, Precedence::Comma, ctx)?;
                self.syntax += e.operator.as_str().len();
            }
            Expression::UpdateExpression(e) if self.strict => {
                self.write_target(&e.argument, ctx)?;
                self.syntax += 2;
            }
            Expression::ArrayExpression(e) if self.nodes == 1 => {
                for element in &e.elements {
                    self.record(element.as_expression()?, Precedence::Comma, ctx)?;
                }
                self.syntax += 2 + e.elements.len().saturating_sub(1);
            }
            Expression::SequenceExpression(e) => {
                for item in &e.expressions {
                    self.record(item, Precedence::Comma, ctx)?;
                }
                self.syntax += e.expressions.len() - 1;
            }
            Expression::UnaryExpression(e)
                if !e.operator.is_delete()
                    && (self.strict
                        || !(e.operator.is_arithmetic() || e.operator.is_bitwise())) =>
            {
                // Substituting an unresolved name directly into typeof would
                // suppress the ReferenceError from evaluating the argument.
                if e.operator.is_typeof()
                    && matches!(
                        e.argument,
                        Expression::Identifier(_) | Expression::ThisExpression(_)
                    )
                {
                    self.eager = self.eager.min(self.reads);
                }
                self.record_operand(
                    &e.argument,
                    Precedence::Exponentiation,
                    e.operator.into(),
                    ctx,
                )?;
                self.syntax += e.operator.as_str().len() + usize::from(e.operator.is_keyword());
            }
            Expression::BinaryExpression(e)
                if self.strict
                    || matches!(
                        e.operator,
                        BinaryOperator::StrictEquality | BinaryOperator::StrictInequality
                    ) =>
            {
                let (left, right) = binary_operands(e.operator);
                self.record(&e.left, left, ctx)?;
                self.record_operand(&e.right, right, e.operator.into(), ctx)?;
                self.syntax += e.operator.as_str().len() + 2 * usize::from(e.operator.is_keyword());
            }
            Expression::StaticMemberExpression(e) if self.strict && !e.optional => {
                self.record_operand(&e.object, Precedence::Postfix, Adjacent::Dot, ctx)?;
                self.syntax += 1 + e.property.name.len();
            }
            Expression::ChainExpression(e) if self.strict => {
                let ChainElement::StaticMemberExpression(member) = &e.expression else {
                    return None;
                };
                if !member.optional || self.nodes == MAX_NODES {
                    return None;
                }
                self.nodes += 1;
                self.record(&member.object, Precedence::Postfix, ctx)?;
                self.syntax += 2 + member.property.name.len();
            }
            Expression::ComputedMemberExpression(e) if self.strict && !e.optional => {
                let start = self.reads;
                self.record(&e.object, Precedence::Postfix, ctx)?;
                // A shadowed lookup table can become visible only after mangling,
                // changing which calls inline on a second minification.
                if self.operands[start..self.reads]
                    .iter()
                    .any(|op| matches!(op.source, Source::Capture(..)))
                {
                    return None;
                }
                self.record(&e.expression, Precedence::Lowest, ctx)?;
                self.syntax += 2;
            }
            Expression::CallExpression(e) if self.strict && !e.optional => {
                if preserve_annotated_call(e.span, e.pure, ctx) {
                    return None;
                }
                let reads = self.reads;
                let arguments = self.arguments;
                self.record_operand(&e.callee, Precedence::Postfix, Adjacent::Call, ctx)?;
                if self.reads == reads
                    || (self.arguments != arguments && !e.callee.is_identifier_reference())
                {
                    return None;
                }
                for arg in &e.arguments {
                    self.record(arg.as_expression()?, Precedence::Comma, ctx)?;
                }
                self.syntax += 2 + e.arguments.len().saturating_sub(1);
            }
            Expression::LogicalExpression(e) => {
                self.record(&e.left, logical_left(e.operator), ctx)?;
                // Argument evaluation cannot move into a branch that may be skipped.
                self.eager = self.eager.min(self.reads);
                self.record(&e.right, e.operator.precedence(), ctx)?;
                self.syntax += e.operator.as_str().len();
            }
            Expression::ConditionalExpression(e) => {
                self.record(&e.test, Precedence::Conditional, ctx)?;
                self.eager = self.eager.min(self.reads);
                self.record(&e.consequent, Precedence::Comma, ctx)?;
                self.record(&e.alternate, Precedence::Comma, ctx)?;
                self.syntax += 2;
            }
            _ => self.syntax += literal_cost(expr)?,
        }
        // A coercion or exception here must not precede a later argument.
        // For example, a & ~b consumes both arguments before ~, but ~a & b does not.
        if !expr.is_literal() && !expr.is_void_0() {
            self.eager = self.eager.min(self.reads);
        }
        self.syntax += parens(precedence(expr), parent) + adjacent.space(expr);
        Some(())
    }
}
