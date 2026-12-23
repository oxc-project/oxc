//! Validate a candidate and record operand uses in JavaScript evaluation
//! order. Track which reads precede any effect, exception or conditional branch.

use oxc_ast::ast::*;
use oxc_syntax::{
    operator::BinaryOperator,
    precedence::{GetPrecedence, Precedence},
    symbol::SymbolId,
};

use super::{
    MAX_NODES, Operand, PeepholeOptimizations, Source,
    cost::{Adjacent, binary_operands, literal_cost, logical_left, parens, precedence},
    preserve_annotated_call,
};
use crate::TraverseCtx;

pub(super) struct Analysis<'b, 'a> {
    pub(super) reads: [Operand<'a>; MAX_NODES],
    pub(super) arguments: usize,
    function: SymbolId,
    pub(super) eager: usize,
    pub(super) nodes: usize,
    strict: bool,
    pub(super) syntax: usize,
    pub(super) next: usize,
    params: &'b FormalParameters<'a>,
}

impl<'b, 'a> Analysis<'b, 'a> {
    pub(super) fn new(function: SymbolId, params: &'b FormalParameters<'a>, strict: bool) -> Self {
        Self {
            reads: [Operand {
                source: Source::Argument(0),
                parent: Precedence::Lowest,
                adjacent: Adjacent::None,
                copy: false,
            }; MAX_NODES],
            eager: MAX_NODES,
            arguments: 0,
            function,
            nodes: 0,
            syntax: 0,
            next: 0,
            params,
            strict,
        }
    }

    fn end_eager_reads(&mut self) {
        self.eager = self.eager.min(self.next);
    }

    fn capture(&mut self, symbol: SymbolId, ctx: &TraverseCtx<'a>) -> Option<Source<'a>> {
        let scoping = ctx.scoping();
        if !self.strict
            || symbol == self.function
            || scoping.symbol_scope_id(symbol) != ctx.current_scope_id()
            || !scoping.symbol_flags(symbol).is_variable()
            || !scoping.symbol_redeclarations(symbol).is_empty()
            || matches!(scoping.symbol_name(symbol), "eval" | "arguments" | "await" | "yield")
        {
            return None;
        }
        if !scoping.symbol_flags(symbol).is_function_scoped_declaration()
            || ctx.state.symbols.references(symbol).has_writes()
            || ctx.state.symbols.is_implicitly_observable(symbol)
            || !PeepholeOptimizations::is_initialized_local(symbol, ctx)
        {
            self.end_eager_reads();
        }
        Some(Source::Capture(symbol))
    }

    fn parameter_index(&self, symbol: SymbolId) -> Option<usize> {
        self.params.items.iter().position(|param| {
            matches!(&param.pattern, BindingPattern::BindingIdentifier(binding) if binding.symbol_id() == symbol)
        })
    }

    fn static_member(
        &mut self,
        e: &StaticMemberExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<()> {
        self.record_operand(&e.object, Precedence::Postfix, Adjacent::Dot, ctx)?;
        self.syntax += 1 + usize::from(e.optional) + e.property.name.len();
        Some(())
    }

    fn computed_member(
        &mut self,
        e: &ComputedMemberExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<()> {
        self.record(&e.object, Precedence::Postfix, ctx)?;
        if e.optional {
            self.end_eager_reads();
            self.syntax += 2;
        }
        self.record(&e.expression, Precedence::Lowest, ctx)?;
        self.syntax += 2;
        Some(())
    }

    fn call(&mut self, e: &CallExpression<'a>, ctx: &TraverseCtx<'a>) -> Option<()> {
        if preserve_annotated_call(e.span, e.pure, ctx) {
            return None;
        }
        self.record_operand(&e.callee, Precedence::Postfix, Adjacent::Callee, ctx)?;
        if e.optional {
            self.end_eager_reads();
            self.syntax += 2;
        }
        self.call_arguments(&e.arguments, ctx)
    }

    fn call_arguments(&mut self, args: &[Argument<'a>], ctx: &TraverseCtx<'a>) -> Option<()> {
        for arg in args {
            if arg.is_spread() {
                return None;
            }
            self.record(arg.to_expression(), Precedence::Comma, ctx)?;
        }
        self.syntax += 2 + args.len().saturating_sub(1);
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
        if self.nodes == MAX_NODES {
            return None;
        }
        self.nodes += 1;
        // In sloppy code user-defined coercions and getters can inspect Function.caller.
        match expr {
            Expression::Identifier(id) => {
                let Some(symbol) = ctx.scoping().get_reference(id.reference_id()).symbol_id()
                else {
                    if !self.strict
                        || matches!(id.name.as_str(), "arguments" | "eval" | "await" | "yield")
                    {
                        return None;
                    }
                    self.end_eager_reads();
                    // Unresolved names keep their full spelling, even after mangling.
                    self.syntax += id.name.len().saturating_sub(1);
                    self.reads[self.next] =
                        Operand { source: Source::Global(id.name), parent, adjacent, copy: false };
                    self.next += 1;
                    return Some(());
                };
                let scoping = ctx.scoping();
                if !scoping.symbol_redeclarations(symbol).is_empty() {
                    return None;
                }
                let source = if let Some(index) = self.parameter_index(symbol) {
                    self.arguments += 1;
                    // Move the original on the last use. Earlier reads need fresh IDs.
                    if let Some(previous) = self.reads[..self.next]
                        .iter_mut()
                        .rev()
                        .find(|read| read.source == Source::Argument(index))
                    {
                        previous.copy = true;
                    }
                    Source::Argument(index)
                } else {
                    self.capture(symbol, ctx)?
                };
                self.reads[self.next] = Operand { source, parent, adjacent, copy: false };
                self.next += 1;
                return Some(());
            }
            Expression::UnaryExpression(e)
                if !e.operator.is_delete()
                    && (self.strict
                        || !(e.operator.is_arithmetic() || e.operator.is_bitwise())) =>
            {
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
            Expression::StaticMemberExpression(e) if self.strict => self.static_member(e, ctx)?,
            Expression::ComputedMemberExpression(e) if self.strict => {
                self.computed_member(e, ctx)?;
            }
            Expression::CallExpression(e) if self.strict => self.call(e, ctx)?,
            Expression::SequenceExpression(e) => {
                for expression in &e.expressions {
                    self.record(expression, Precedence::Comma, ctx)?;
                }
                self.syntax += e.expressions.len().saturating_sub(1);
            }
            Expression::ArrayExpression(e) => {
                for element in &e.elements {
                    self.record(element.as_expression()?, Precedence::Comma, ctx)?;
                }
                self.syntax += 2 + e.elements.len().saturating_sub(1);
            }
            Expression::ObjectExpression(e) => {
                for property in &e.properties {
                    let ObjectPropertyKind::ObjectProperty(prop) = property else { return None };
                    let PropertyKey::StaticIdentifier(key) = &prop.key else { return None };
                    if key.name == "__proto__" {
                        return None;
                    }
                    self.record_operand(
                        &prop.value,
                        Precedence::Comma,
                        Adjacent::NamedEvaluation,
                        ctx,
                    )?;
                    self.syntax += key.name.len() + 1;
                }
                self.syntax += 2 + e.properties.len().saturating_sub(1);
            }
            Expression::LogicalExpression(e) => {
                self.record(&e.left, logical_left(e.operator), ctx)?;
                // Argument evaluation cannot move into a branch that may be skipped.
                self.end_eager_reads();
                self.record(&e.right, e.operator.precedence(), ctx)?;
                self.syntax += e.operator.as_str().len();
            }
            Expression::ConditionalExpression(e) => {
                self.record(&e.test, Precedence::Conditional, ctx)?;
                self.end_eager_reads();
                self.record(&e.consequent, Precedence::Comma, ctx)?;
                self.record(&e.alternate, Precedence::Comma, ctx)?;
                self.syntax += 2;
            }
            _ => self.syntax += literal_cost(expr)?,
        }
        // A coercion or exception here must not precede a later argument.
        // For example, a & ~b consumes both arguments before ~, but ~a & b does not.
        if !expr.is_literal() {
            self.end_eager_reads();
        }
        self.syntax += parens(precedence(expr), parent) + adjacent.space(expr);
        Some(())
    }
}
