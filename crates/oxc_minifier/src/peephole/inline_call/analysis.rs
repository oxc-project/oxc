//! Validate a candidate and record operand uses in JavaScript evaluation
//! order. Track which reads precede any effect, exception or conditional branch.

use oxc_ast::ast::*;
use oxc_syntax::{
    operator::BinaryOperator,
    precedence::{GetPrecedence, Precedence},
    symbol::SymbolId,
};

use super::{
    Access, MAX_NODES, Operand, PeepholeOptimizations, Source,
    cost::{Adjacent, binary_operands, literal_cost, logical_left, parens, precedence},
    preserve_annotated_call,
};
use crate::TraverseCtx;

#[derive(Clone, Copy)]
pub(super) enum Context {
    Expression,
    Statement,
    ReusedParameter(SymbolId),
}

pub(super) struct Analysis<'b, 'a> {
    pub(super) reads: [Operand<'a>; MAX_NODES],
    pub(super) arguments: usize,
    function: SymbolId,
    pub(super) context: Context,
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
            context: Context::Expression,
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

    fn capture(
        &mut self,
        symbol: SymbolId,
        access: Access,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Source<'a>> {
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
        // Resolving a local assignment target does not read its value.
        // Compound assignments and property accesses can observe the value
        // before the RHS, so the arguments must run first.
        match access {
            Access::Write => {}
            Access::Read
                if scoping.symbol_flags(symbol).is_function_scoped_declaration()
                    && !ctx.state.symbols.references(symbol).has_writes()
                    && !ctx.state.symbols.is_implicitly_observable(symbol)
                    && PeepholeOptimizations::is_initialized_local(symbol, ctx) => {}
            _ => self.end_eager_reads(),
        }
        Some(Source::Capture(symbol, access))
    }

    pub(super) fn arity(&self) -> usize {
        self.params.items.len() + usize::from(self.params.rest.is_some())
    }

    fn parameter_index(&self, symbol: SymbolId) -> Option<usize> {
        if let Context::ReusedParameter(local) = self.context {
            return (symbol == local).then_some(0);
        }
        if let Some(rest) = &self.params.rest
            && let BindingPattern::BindingIdentifier(id) = &rest.rest.argument
            && id.symbol_id() == symbol
        {
            return Some(self.params.items.len());
        }
        self.params.items.iter().position(|param| {
            matches!(&param.pattern, BindingPattern::BindingIdentifier(binding) if binding.symbol_id() == symbol)
        })
    }

    fn target(
        &mut self,
        target: &SimpleAssignmentTarget<'a>,
        read: bool,
        ctx: &TraverseCtx<'a>,
    ) -> Option<()> {
        if self.nodes == MAX_NODES {
            return None;
        }
        self.nodes += 1;
        let (id, access) = match target {
            SimpleAssignmentTarget::AssignmentTargetIdentifier(id) => {
                (&**id, if read { Access::ReadWrite } else { Access::Write })
            }
            SimpleAssignmentTarget::StaticMemberExpression(member) if !member.optional => {
                let Expression::Identifier(id) = &member.object else { return None };
                self.syntax += 1 + member.property.name.len();
                (&**id, Access::MemberWrite)
            }
            _ => return None,
        };
        let symbol = ctx.scoping().get_reference(id.reference_id()).symbol_id()?;
        let source = if matches!(self.context, Context::Statement)
            && access != Access::MemberWrite
            && let Some(index) = self.parameter_index(symbol)
        {
            // Statement sites must prove the argument binding is disposable.
            Source::ArgumentTarget(index, access)
        } else {
            self.capture(symbol, access, ctx)?
        };
        self.reads[self.next] =
            Operand { source, parent: Precedence::Lowest, adjacent: Adjacent::None, copy: false };
        self.next += 1;
        Some(())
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

    fn spread(&mut self, spread: &SpreadElement<'a>, ctx: &TraverseCtx<'a>) -> Option<()> {
        if !self.strict {
            return None;
        }
        self.record(&spread.argument, Precedence::Comma, ctx)?;
        // Iteration and property enumeration can execute user code.
        self.end_eager_reads();
        self.syntax += 3;
        Some(())
    }

    fn call_arguments(&mut self, args: &[Argument<'a>], ctx: &TraverseCtx<'a>) -> Option<()> {
        for arg in args {
            if let Argument::SpreadElement(spread) = arg {
                self.spread(spread, ctx)?;
            } else {
                self.record(arg.to_expression(), Precedence::Comma, ctx)?;
            }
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
                    self.capture(symbol, Access::Read, ctx)?
                };
                self.reads[self.next] = Operand { source, parent, adjacent, copy: false };
                self.next += 1;
                return Some(());
            }
            Expression::AssignmentExpression(e) if self.strict => {
                self.target(e.left.as_simple_assignment_target()?, !e.operator.is_assign(), ctx)?;
                let adjacent =
                    if e.operator.is_assign() { Adjacent::NamedEvaluation } else { Adjacent::None };
                self.record_operand(&e.right, Precedence::Comma, adjacent, ctx)?;
                self.syntax += e.operator.as_str().len();
            }
            Expression::UpdateExpression(e) if self.strict => {
                self.target(&e.argument, true, ctx)?;
                self.syntax += e.operator.as_str().len();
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
            Expression::ChainExpression(chain) if self.strict => match &chain.expression {
                ChainElement::StaticMemberExpression(e) => self.static_member(e, ctx)?,
                ChainElement::ComputedMemberExpression(e) => self.computed_member(e, ctx)?,
                ChainElement::CallExpression(e) => self.call(e, ctx)?,
                _ => return None,
            },
            Expression::NewExpression(e) if self.strict => {
                if preserve_annotated_call(e.span, e.pure, ctx) {
                    return None;
                }
                self.record(&e.callee, Precedence::Call, ctx)?;
                self.syntax += "new ".len();
                if !e.arguments.is_empty() {
                    self.call_arguments(&e.arguments, ctx)?;
                }
            }
            Expression::RegExpLiteral(re) if re.regex.pattern.text.len() <= 64 => {
                self.syntax +=
                    2 + re.regex.pattern.text.len() + re.regex.flags.bits().count_ones() as usize;
            }
            Expression::TemplateLiteral(e) if self.strict => {
                if e.expressions.len() > MAX_NODES - self.nodes {
                    return None;
                }
                for quasi in &e.quasis {
                    if quasi.value.raw.len() > 64 {
                        return None;
                    }
                    self.syntax += quasi.value.raw.len();
                }
                for item in &e.expressions {
                    self.record(item, Precedence::Lowest, ctx)?;
                    self.end_eager_reads();
                }
                self.syntax += 2 + 3 * e.expressions.len();
            }
            Expression::SequenceExpression(e) => {
                for expression in &e.expressions {
                    self.record(expression, Precedence::Comma, ctx)?;
                }
                self.syntax += e.expressions.len().saturating_sub(1);
            }
            Expression::ArrayExpression(e) => {
                for element in &e.elements {
                    if let ArrayExpressionElement::SpreadElement(spread) = element {
                        self.spread(spread, ctx)?;
                    } else {
                        self.record(element.as_expression()?, Precedence::Comma, ctx)?;
                    }
                }
                self.syntax += 2 + e.elements.len().saturating_sub(1);
            }
            Expression::ObjectExpression(e) => {
                for property in &e.properties {
                    let prop = match property {
                        ObjectPropertyKind::ObjectProperty(prop) => prop,
                        ObjectPropertyKind::MethodProperty(_) => return None,
                        ObjectPropertyKind::SpreadProperty(spread) => {
                            self.spread(spread, ctx)?;
                            continue;
                        }
                    };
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
