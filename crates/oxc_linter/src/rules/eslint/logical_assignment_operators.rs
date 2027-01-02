use schemars::JsonSchema;
use serde::{Deserialize, Serialize, de};
use serde_json::Value;

use oxc_ast::{
    AstKind,
    ast::{
        Argument, AssignmentExpression, AssignmentTarget, BinaryExpression, BinaryOperator,
        CallExpression, Expression, IfStatement, LogicalExpression, LogicalOperator,
        MemberExpression, SimpleAssignmentTarget, Statement,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::NodeId;
use oxc_span::{GetSpan, Span};
use oxc_syntax::{operator::AssignmentOperator, precedence::GetPrecedence};

use crate::{
    AstNode,
    context::LintContext,
    fixer::RuleFixer,
    rule::{Rule, TupleRuleConfig},
    utils::{AlwaysNever, get_precedence, is_same_member_expression},
};

fn logical_assignment_operators_diagnostic(
    kind: &LogicalAssignmentOperatorsDiagnosticKind,
    operator: LogicalOperator,
    span: Span,
) -> OxcDiagnostic {
    let operator = operator.to_assignment_operator().as_str();
    let message = match kind {
        LogicalAssignmentOperatorsDiagnosticKind::Assignment => {
            format!("Assignment (=) can be replaced with operator assignment ({operator}).")
        }
        LogicalAssignmentOperatorsDiagnosticKind::Logical => {
            format!("Logical expression can be replaced with an assignment ({operator}).")
        }
        LogicalAssignmentOperatorsDiagnosticKind::If => {
            format!(
                "`if` statement can be replaced with a logical operator assignment with operator `{operator}`."
            )
        }
        LogicalAssignmentOperatorsDiagnosticKind::Unexpected => {
            format!("Unexpected logical operator assignment ({operator}) shorthand.")
        }
    };

    OxcDiagnostic::warn(message).with_label(span)
}

enum LogicalAssignmentOperatorsDiagnosticKind {
    Assignment,
    Logical,
    If,
    Unexpected,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct LogicalAssignmentOperatorsConfig {
    /// This option checks for additional patterns with if statements which could be expressed with the logical assignment operator.
    /// Only available if string option is set to `always`.
    ///
    /// Examples of **incorrect** code for this rule with the `["always", { enforceForIfStatements: true }]` option:
    /// ```js
    /// if (a) a = b // <=> a &&= b
    /// if (!a) a = b // <=> a ||= b
    ///
    /// if (a == null) a = b // <=> a ??= b
    /// if (a === null || a === undefined) a = b // <=> a ??= b
    /// ```
    ///
    /// Examples of **correct** code for this rule with the `["always", { enforceForIfStatements: true }]` option:
    /// ```js
    /// if (a) b = c
    /// if (a === 0) a = b
    /// ```
    enforce_for_if_statements: bool,
}

#[derive(Debug, Default, Clone, Serialize, JsonSchema)]
pub struct LogicalAssignmentOperators(AlwaysNever, LogicalAssignmentOperatorsConfig);

impl<'de> Deserialize<'de> for LogicalAssignmentOperators {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let values = Vec::<Value>::deserialize(deserializer)?;
        let mut mode = AlwaysNever::Always;
        let mut options = LogicalAssignmentOperatorsConfig::default();

        match values.as_slice() {
            [] => {}
            [first] if first.is_string() => {
                mode = serde_json::from_value(first.clone()).map_err(de::Error::custom)?;
            }
            [first, second] if first.is_string() && second.is_object() => {
                mode = serde_json::from_value(first.clone()).map_err(de::Error::custom)?;
                if mode == AlwaysNever::Never {
                    return Err(de::Error::custom(r#"options object is only valid with "always""#));
                }
                options = serde_json::from_value(second.clone()).map_err(de::Error::custom)?;
            }
            _ => {
                return Err(de::Error::custom(
                    r#"expected [], ["always"], ["never"], or ["always", options]"#,
                ));
            }
        }

        Ok(Self(mode, options))
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// This rule requires or disallows logical assignment operator shorthand.
    ///
    /// ### Why is this bad?
    ///
    /// ES2021 introduces the assignment operator shorthand for the logical operators `||`, `&&` and `??`.
    /// Before, this was only allowed for mathematical operations such as `+` or `*` (see the rule `operator-assignment`).
    /// The shorthand can be used if the assignment target and the left expression of a logical expression are the same.
    /// For example `a = a || b` can be shortened to `a ||= b`.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule with the default `always` option:
    /// ```js
    /// a = a || b
    /// a = a && b
    /// a = a ?? b
    /// a || (a = b)
    /// a && (a = b)
    /// a ?? (a = b)
    /// a = a || b || c
    /// a = a && b && c
    /// a = a ?? b ?? c
    /// ```
    ///
    /// Examples of **correct** code for this rule with the default `always` option:
    /// <!-- oxfmt-ignore-start -->
    /// ```js
    /// a = b
    /// a += b
    /// a ||= b
    /// a = b || c
    /// a || (b = c)
    /// if (a) a = b
    /// a = (a || b) || c
    /// ```
    /// <!-- oxfmt-ignore-end -->
    ///
    /// Examples of **incorrect** code for this rule with the `never` option:
    /// ```js
    /// a ||= b
    /// a &&= b
    /// a ??= b
    /// ```
    ///
    /// Examples of **correct** code for this rule with the `never` option:
    /// ```js
    /// a = a || b
    /// a = a && b
    /// a = a ?? b
    /// ```
    LogicalAssignmentOperators,
    eslint,
    style,
    conditional_fix_or_suggestion,
    config = LogicalAssignmentOperators,
    version = "1.63.0",
    short_description = "This rule requires or disallows logical assignment operator shorthand.",
);

impl Rule for LogicalAssignmentOperators {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        serde_json::from_value::<TupleRuleConfig<Self>>(value).map(TupleRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::AssignmentExpression(assignment) => match self.0 {
                AlwaysNever::Never => check_never(assignment, ctx),
                AlwaysNever::Always => check_assignment(assignment, ctx),
            },
            AstKind::LogicalExpression(logical) if self.0 == AlwaysNever::Always => {
                check_logical(logical, ctx);
            }
            AstKind::IfStatement(if_statement)
                if self.0 == AlwaysNever::Always && self.1.enforce_for_if_statements =>
            {
                check_if_statement(if_statement, ctx);
            }
            _ => {}
        }
    }
}

fn check_never<'a>(assignment: &'a AssignmentExpression<'a>, ctx: &LintContext<'a>) {
    let Some(operator) = assignment.operator.to_logical_operator() else {
        return;
    };

    let diagnostic = logical_assignment_operators_diagnostic(
        &LogicalAssignmentOperatorsDiagnosticKind::Unexpected,
        operator,
        assignment.span,
    );

    let Some(new_text) = never_fix_text(assignment, operator, ctx) else {
        ctx.diagnostic(diagnostic);
        return;
    };

    let span = assignment.span;
    let fix = move |fixer: RuleFixer<'_, 'a>| fixer.replace(span, new_text);

    // `a ||= b` -> `a = a || b` can trigger a setter when `a` is already truthy,
    // so only offer it as an auto-fix when `a` cannot be a getter/setter access.
    if cannot_be_getter(&assignment.left, assignment.node_id.get(), ctx) {
        ctx.diagnostic_with_fix(diagnostic, fix);
    } else {
        ctx.diagnostic_with_suggestion(diagnostic, fix);
    }
}

fn check_assignment(assignment: &AssignmentExpression, ctx: &LintContext) {
    if assignment.operator != AssignmentOperator::Assign {
        return;
    }

    let Expression::LogicalExpression(logical) = assignment.right.without_parentheses() else {
        return;
    };

    let leftmost_operand = get_leftmost_operand(logical);
    if !is_same_assignment_reference(&assignment.left, leftmost_operand, ctx) {
        return;
    }

    let diagnostic = logical_assignment_operators_diagnostic(
        &LogicalAssignmentOperatorsDiagnosticKind::Assignment,
        logical.operator,
        assignment.span,
    );

    report_with_optional_fix(
        ctx,
        diagnostic,
        assignment.span,
        assignment_fix_text(assignment, logical, ctx),
    );
}

fn check_logical<'a>(logical: &'a LogicalExpression<'a>, ctx: &LintContext<'a>) {
    let Expression::AssignmentExpression(assignment) = logical.right.get_inner_expression() else {
        return;
    };

    if assignment.operator != AssignmentOperator::Assign
        || !is_reference(&logical.left)
        || !is_same_assignment_reference(&assignment.left, &logical.left, ctx)
    {
        return;
    }

    let diagnostic = logical_assignment_operators_diagnostic(
        &LogicalAssignmentOperatorsDiagnosticKind::Logical,
        logical.operator,
        logical.span,
    );

    let needs_parens = needs_outer_parentheses(ctx.nodes().parent_kind(logical.node_id.get()));
    report_with_optional_fix(
        ctx,
        diagnostic,
        logical.span,
        logical_fix_text(logical, assignment, needs_parens, ctx),
    );
}

fn check_if_statement<'a>(if_statement: &'a IfStatement<'a>, ctx: &LintContext<'a>) {
    if if_statement.alternate.is_some() {
        return;
    }

    let body = match &if_statement.consequent {
        Statement::BlockStatement(block) if block.body.len() == 1 => &block.body[0],
        Statement::BlockStatement(_) => return,
        statement => statement,
    };

    let Statement::ExpressionStatement(expression_statement) = body else {
        return;
    };
    let Expression::AssignmentExpression(assignment) =
        expression_statement.expression.get_inner_expression()
    else {
        return;
    };

    if assignment.operator != AssignmentOperator::Assign {
        return;
    }

    let Some(existence) = get_existence(&if_statement.test, ctx) else {
        return;
    };

    if !is_same_assignment_reference(&assignment.left, existence.reference, ctx) {
        return;
    }

    let diagnostic = logical_assignment_operators_diagnostic(
        &LogicalAssignmentOperatorsDiagnosticKind::If,
        existence.operator,
        if_statement.span,
    );

    report_with_optional_fix(
        ctx,
        diagnostic,
        if_statement.span,
        if_fix_text(if_statement, body, existence.reference, assignment, existence.operator, ctx),
    );
}

fn get_leftmost_operand<'a>(logical: &'a LogicalExpression<'a>) -> &'a Expression<'a> {
    let mut left = &logical.left;

    while let Expression::LogicalExpression(left_logical) = left {
        if left_logical.operator != logical.operator {
            break;
        }
        left = &left_logical.left;
    }

    left
}

/// Get the logical expression that directly contains the leftmost operand.
///
/// For `a || b || c` this is the inner `a || b`, not the outer `a || (b || c)`.
fn get_leftmost_operand_parent<'a, 'b>(
    logical: &'b LogicalExpression<'a>,
) -> &'b LogicalExpression<'a> {
    let mut parent = logical;

    while let Expression::LogicalExpression(inner) = &parent.left {
        if inner.operator != logical.operator {
            break;
        }
        parent = inner;
    }

    parent
}

fn is_reference(expression: &Expression) -> bool {
    match expression.get_inner_expression() {
        Expression::Identifier(identifier) => !identifier.is_undefined(),
        expression => expression.as_member_expression().is_some(),
    }
}

fn is_same_assignment_reference(
    left: &AssignmentTarget,
    right: &Expression,
    ctx: &LintContext,
) -> bool {
    let Some(left) = left.as_simple_assignment_target() else {
        return false;
    };

    is_same_simple_assignment_reference(left, right, ctx)
}

fn is_same_simple_assignment_reference(
    left: &SimpleAssignmentTarget,
    right: &Expression,
    ctx: &LintContext,
) -> bool {
    let right = right.get_inner_expression();

    if let SimpleAssignmentTarget::AssignmentTargetIdentifier(left) = left {
        return matches!(right, Expression::Identifier(right) if left.name == right.name);
    }

    if let Some(left_expression) = left.get_expression() {
        return is_same_expression_reference(left_expression, right, ctx);
    }

    let Some(left_member) = left.as_member_expression() else {
        return false;
    };
    let Some(right_member) = right.as_member_expression() else {
        return false;
    };

    is_same_member_expression(left_member, right_member, ctx)
}

fn is_same_expression_reference(left: &Expression, right: &Expression, ctx: &LintContext) -> bool {
    let left = left.get_inner_expression();
    let right = right.get_inner_expression();

    match (left, right) {
        (Expression::Identifier(left), Expression::Identifier(right)) => left.name == right.name,
        (left, right) => {
            let Some(left_member) = left.as_member_expression() else {
                return false;
            };
            let Some(right_member) = right.as_member_expression() else {
                return false;
            };
            is_same_member_expression(left_member, right_member, ctx)
        }
    }
}

/// Report a diagnostic, attaching a fix when one is available.
fn report_with_optional_fix(
    ctx: &LintContext<'_>,
    diagnostic: OxcDiagnostic,
    span: Span,
    replacement: Option<String>,
) {
    if let Some(new_text) = replacement {
        ctx.diagnostic_with_fix(diagnostic, move |fixer| fixer.replace(span, new_text));
    } else {
        ctx.diagnostic(diagnostic);
    }
}

/// Find the span of `operator` between an assignment's target and right-hand side.
#[expect(clippy::cast_possible_truncation)]
fn find_operator_span(
    assignment: &AssignmentExpression,
    operator: &str,
    ctx: &LintContext,
) -> Span {
    let start = assignment.left.span().end;
    let offset = ctx
        .find_next_token_within(start, assignment.right.span().start, operator)
        .expect("operator must be present between the operands");
    Span::sized(start + offset, operator.len() as u32)
}

/// `a = a || b` -> `a ||= b`
fn assignment_fix_text(
    assignment: &AssignmentExpression,
    logical: &LogicalExpression,
    ctx: &LintContext,
) -> Option<String> {
    if ctx.has_comments_between(assignment.span) {
        return None;
    }

    if !cannot_be_getter(&assignment.left, assignment.node_id.get(), ctx) {
        return None;
    }

    let parent_logical = get_leftmost_operand_parent(logical);
    let operator_span = find_operator_span(assignment, "=", ctx);
    let source = ctx.source_text();

    // Keep the assignment target, add the logical operator to the assignment operator,
    // and drop the leftmost operand (and its operator) from the right-hand side.
    Some(format!(
        "{}{}={}{}",
        Span::new(assignment.span.start, operator_span.start).source_text(source),
        logical.operator.as_str(),
        Span::new(operator_span.end, parent_logical.span.start).source_text(source),
        Span::new(parent_logical.right.span().start, assignment.span.end).source_text(source),
    ))
}

/// `a || (a = b)` -> `a ||= b`
fn logical_fix_text(
    logical: &LogicalExpression,
    assignment: &AssignmentExpression,
    needs_parens: bool,
    ctx: &LintContext,
) -> Option<String> {
    if ctx.has_comments_between(logical.span) {
        return None;
    }

    let node_id = logical.node_id.get();
    if !(cannot_be_getter_expression(&logical.left, node_id, ctx)
        || accesses_single_property(&logical.left, node_id, ctx))
    {
        return None;
    }

    let operator_span = find_operator_span(assignment, "=", ctx);
    let source = ctx.source_text();
    let left = Span::new(assignment.span.start, operator_span.start).source_text(source);
    let right = Span::new(operator_span.end, assignment.span.end).source_text(source);
    let replacement = format!("{left}{}={right}", logical.operator.as_str());

    Some(if needs_parens { format!("({replacement})") } else { replacement })
}

/// `if (a) a = b` -> `a &&= b`
fn if_fix_text(
    if_statement: &IfStatement,
    body: &Statement,
    reference: &Expression,
    assignment: &AssignmentExpression,
    operator: LogicalOperator,
    ctx: &LintContext,
) -> Option<String> {
    if ctx.has_comments_between(if_statement.span) {
        return None;
    }

    let node_id = if_statement.node_id.get();
    let can_fix = cannot_be_getter_expression(reference, node_id, ctx)
        || (!matches!(&if_statement.test, Expression::LogicalExpression(_))
            && accesses_single_property(reference, node_id, ctx));
    if !can_fix {
        return None;
    }

    let operator_span = find_operator_span(assignment, "=", ctx);
    let source = ctx.source_text();
    let body_span = body.span();
    let left = Span::new(body_span.start, operator_span.start).source_text(source);
    let right = Span::new(operator_span.end, body_span.end).source_text(source);
    let mut replacement = format!("{left}{}={right}", operator.as_str());

    // Removing a block body also removes the `}` that might have followed the
    // expression statement's semicolon, so add one back when it is missing.
    if matches!(&if_statement.consequent, Statement::BlockStatement(_)) && !right.ends_with(';') {
        replacement.push(';');
    }

    Some(replacement)
}

/// `a ||= b` -> `a = a || b`
fn never_fix_text(
    assignment: &AssignmentExpression,
    operator: LogicalOperator,
    ctx: &LintContext,
) -> Option<String> {
    if ctx.has_comments_between(assignment.span) {
        return None;
    }

    let operator_span = find_operator_span(assignment, assignment.operator.as_str(), ctx);
    let source = ctx.source_text();
    let prefix = Span::new(assignment.span.start, operator_span.start).source_text(source);
    let left = assignment.left.span().source_text(source);
    let leading = Span::new(operator_span.end, assignment.right.span().start).source_text(source);
    let right = assignment.right.span().source_text(source);

    let needs_parens = !matches!(assignment.right, Expression::ParenthesizedExpression(_))
        && never_needs_parentheses(assignment.operator, &assignment.right);
    let right = if needs_parens { format!("({right})") } else { right.to_string() };

    Some(format!("{prefix}= {left} {}{leading}{right}", operator.as_str()))
}

/// Does replacing this logical expression with an assignment expression require
/// wrapping the result in parentheses to preserve its meaning?
fn needs_outer_parentheses(parent_kind: AstKind) -> bool {
    matches!(
        parent_kind,
        AstKind::LogicalExpression(_)
            | AstKind::BinaryExpression(_)
            | AstKind::ConditionalExpression(_)
    )
}

/// Does the right-hand side of `a <op>= <right>` need parentheses when expanded
/// to `a = a <op> <right>`?
fn never_needs_parentheses(operator: AssignmentOperator, right: &Expression) -> bool {
    let Some(logical_operator) = operator.to_logical_operator() else {
        return false;
    };

    let requires_parentheses =
        get_precedence(right).is_some_and(|precedence| precedence <= logical_operator.precedence());

    // `??` cannot be mixed with `||`/`&&` without parentheses.
    let mixed = operator == AssignmentOperator::LogicalNullish
        && matches!(right, Expression::LogicalExpression(logical) if !logical.operator.is_coalesce());

    requires_parentheses || mixed
}

/// Returns true if the node with `node_id` is inside the body of a `with` statement.
fn is_inside_with_block(node_id: NodeId, ctx: &LintContext) -> bool {
    let nodes = ctx.nodes();
    let mut id = node_id;

    loop {
        let parent_id = nodes.parent_id(id);
        if parent_id == id {
            return false;
        }

        if let AstKind::WithStatement(with_statement) = nodes.kind(parent_id) {
            let child_span = nodes.kind(id).span();
            let body_span = with_statement.body.span();
            if child_span.start >= body_span.start && child_span.end <= body_span.end {
                return true;
            }
        }

        id = parent_id;
    }
}

/// Returns true when accessing `node_id` cannot go through a getter/setter, so
/// the fix cannot observe different runtime semantics.
fn is_safe_from_getters(node_id: NodeId, ctx: &LintContext) -> bool {
    ctx.source_type().is_strict() || !is_inside_with_block(node_id, ctx)
}

/// Returns false if the assignment target could be a getter/setter access, in
/// which case the fix may change runtime semantics.
fn cannot_be_getter(target: &AssignmentTarget, node_id: NodeId, ctx: &LintContext) -> bool {
    matches!(
        target.as_simple_assignment_target(),
        Some(SimpleAssignmentTarget::AssignmentTargetIdentifier(_))
    ) && is_safe_from_getters(node_id, ctx)
}

fn cannot_be_getter_expression(
    expression: &Expression,
    node_id: NodeId,
    ctx: &LintContext,
) -> bool {
    matches!(expression.get_inner_expression(), Expression::Identifier(_))
        && is_safe_from_getters(node_id, ctx)
}

fn is_base_expression(expression: &Expression) -> bool {
    matches!(
        expression.get_inner_expression(),
        Expression::Identifier(_) | Expression::ThisExpression(_) | Expression::Super(_)
    )
}

/// Returns true if the reference accesses exactly one property on a base value,
/// e.g. `a.b`, `a['b']`, `a[0]`, `this.#prop`.
fn accesses_single_property(expression: &Expression, node_id: NodeId, ctx: &LintContext) -> bool {
    let expression = expression.get_inner_expression();

    if !ctx.source_type().is_strict() && is_inside_with_block(node_id, ctx) {
        return matches!(expression, Expression::Identifier(_));
    }

    match expression.as_member_expression() {
        Some(MemberExpression::StaticMemberExpression(member)) => {
            is_base_expression(&member.object)
        }
        Some(MemberExpression::PrivateFieldExpression(member)) => {
            is_base_expression(&member.object)
        }
        Some(MemberExpression::ComputedMemberExpression(member)) => {
            let property = member.expression.get_inner_expression();
            is_base_expression(&member.object)
                && property.as_member_expression().is_none()
                && !matches!(property, Expression::ChainExpression(_))
        }
        None => false,
    }
}

struct Existence<'a> {
    reference: &'a Expression<'a>,
    operator: LogicalOperator,
}

fn get_existence<'a>(expression: &'a Expression<'a>, ctx: &LintContext) -> Option<Existence<'a>> {
    let expression = expression.get_inner_expression();
    let (is_negated, base) = if let Expression::UnaryExpression(unary) = expression
        && unary.operator.is_not()
    {
        (true, unary.argument.get_inner_expression())
    } else {
        (false, expression)
    };

    if is_reference(base) {
        return Some(Existence {
            reference: base,
            operator: if is_negated { LogicalOperator::Or } else { LogicalOperator::And },
        });
    }

    if let Expression::UnaryExpression(unary) = base
        && unary.operator.is_not()
        && is_reference(&unary.argument)
    {
        return Some(Existence {
            reference: unary.argument.get_inner_expression(),
            operator: LogicalOperator::And,
        });
    }

    if let Expression::CallExpression(call_expression) = base
        && is_boolean_cast(call_expression, ctx)
        && let Some(reference) = call_expression.arguments.first().and_then(Argument::as_expression)
        && is_reference(reference)
    {
        return Some(Existence {
            reference: reference.get_inner_expression(),
            operator: if is_negated { LogicalOperator::Or } else { LogicalOperator::And },
        });
    }

    if let Some(reference) = is_implicit_nullish_comparison(expression, ctx) {
        return Some(Existence { reference, operator: LogicalOperator::Coalesce });
    }

    if let Some(reference) = is_explicit_nullish_comparison(expression, ctx) {
        return Some(Existence { reference, operator: LogicalOperator::Coalesce });
    }

    None
}

fn is_boolean_cast(call_expression: &CallExpression, ctx: &LintContext) -> bool {
    matches!(
        call_expression.callee.get_inner_expression(),
        Expression::Identifier(identifier)
            if identifier.name == "Boolean" && ctx.is_reference_to_global_variable(identifier)
    ) && call_expression.arguments.len() == 1
}

fn is_implicit_nullish_comparison<'a>(
    expression: &'a Expression<'a>,
    ctx: &LintContext,
) -> Option<&'a Expression<'a>> {
    let Expression::BinaryExpression(binary) = expression else {
        return None;
    };
    if binary.operator != BinaryOperator::Equality {
        return None;
    }

    nullish_comparison_parts(binary, ctx).map(|(reference, _)| reference)
}

fn is_explicit_nullish_comparison<'a>(
    expression: &'a Expression<'a>,
    ctx: &LintContext,
) -> Option<&'a Expression<'a>> {
    let Expression::LogicalExpression(logical) = expression else {
        return None;
    };
    if !logical.operator.is_or() {
        return None;
    }

    let Expression::BinaryExpression(left) = logical.left.get_inner_expression() else {
        return None;
    };
    let Expression::BinaryExpression(right) = logical.right.get_inner_expression() else {
        return None;
    };
    if left.operator != BinaryOperator::StrictEquality
        || right.operator != BinaryOperator::StrictEquality
    {
        return None;
    }

    let (left_reference, left_nullish) = nullish_comparison_parts(left, ctx)?;
    let (right_reference, right_nullish) = nullish_comparison_parts(right, ctx)?;

    if !is_same_expression_reference(left_reference, right_reference, ctx) {
        return None;
    }

    let left_is_null = is_null_literal(left_nullish);
    let right_is_null = is_null_literal(right_nullish);
    let left_is_undefined = is_undefined(left_nullish, ctx);
    let right_is_undefined = is_undefined(right_nullish, ctx);

    if (left_is_null && right_is_undefined) || (left_is_undefined && right_is_null) {
        Some(left_reference)
    } else {
        None
    }
}

fn nullish_comparison_parts<'a>(
    binary: &'a BinaryExpression<'a>,
    ctx: &LintContext,
) -> Option<(&'a Expression<'a>, &'a Expression<'a>)> {
    let left = binary.left.get_inner_expression();
    let right = binary.right.get_inner_expression();

    if is_reference(left) {
        Some((left, right)).filter(|(_, nullish)| is_nullish(nullish, ctx))
    } else if is_reference(right) {
        Some((right, left)).filter(|(_, nullish)| is_nullish(nullish, ctx))
    } else {
        None
    }
}

fn is_nullish(expression: &Expression, ctx: &LintContext) -> bool {
    is_null_literal(expression) || is_undefined(expression, ctx)
}

fn is_null_literal(expression: &Expression) -> bool {
    expression.get_inner_expression().is_null()
}

/// Check manually instead of `expr.is_undefined()` for cases like
/// `const undefined = 0; if (a == undefined) a = b`
fn is_undefined(expression: &Expression, ctx: &LintContext) -> bool {
    match expression.get_inner_expression() {
        Expression::Identifier(identifier) if identifier.is_undefined() => {
            ctx.is_reference_to_global_variable(identifier)
        }
        Expression::UnaryExpression(unary) if unary.operator.is_void() => {
            unary.argument.get_inner_expression().is_number_0()
        }
        _ => false,
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("a || b", None),
        ("a && b", None),
        ("a ?? b", None),
        ("a || a || b", None),
        ("var a = a || b", None),
        ("a === undefined ? a : b", None),
        ("while (a) a = b", None),
        ("a ||= b", None),
        ("a &&= b", None),
        ("a ??= b", None),
        ("a += a || b", None),
        ("a *= a || b", None),
        ("a ||= a || b", None),
        ("a &&= a || b", None),
        ("a = a", None),
        ("a = b", None),
        ("a = a === b", None),
        ("a = a + b", None),
        ("a = a / b", None),
        ("a = fn(a) || b", None),
        ("a = false || c", None),
        ("a = f() || g()", None),
        ("a = b || c", None),
        ("a = b || a", None),
        ("object.a = object.b || c", None),
        ("[a] = a || b", None),
        ("({ a } = a || b)", None),
        ("(a = b) || a", None),
        ("a + (a = b)", None),
        ("a || (b ||= c)", None),
        ("a || (b &&= c)", None),
        ("a || b === 0", None),
        ("a || fn()", None),
        ("a || (b && c)", None),
        ("a || (b ?? c)", None),
        ("a || (b = c)", None),
        ("a || (a ||= b)", None),
        ("fn() || (a = b)", None),
        ("a.b || (a = b)", None),
        ("a?.b || (a.b = b)", None),
        ("class Class { #prop; constructor() { this.#prop || (this.prop = value) } }", None), // { "ecmaVersion": 2022 },
        ("class Class { #prop; constructor() { this.prop || (this.#prop = value) } }", None), // { "ecmaVersion": 2022 },
        ("if (a) a = b", None),
        ("if (a) a = b", Some(serde_json::json!(["always", { "enforceForIfStatements": false }]))),
        (
            "if (a) { a = b } else {}",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) { a = b } else if (a) {}",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) {} else if (a) a = b; else {}",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) {} else if (a) a = b; else if (unrelated) {}",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        ("if (a) {}", Some(serde_json::json!(["always", { "enforceForIfStatements": true }]))),
        (
            "if (a) { before; a = b }",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) { a = b; after }",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) throw new Error()",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        ("if (a) a", Some(serde_json::json!(["always", { "enforceForIfStatements": true }]))),
        ("if (a) a ||= b", Some(serde_json::json!(["always", { "enforceForIfStatements": true }]))),
        ("if (a) b = a", Some(serde_json::json!(["always", { "enforceForIfStatements": true }]))),
        ("if (a) { a() }", Some(serde_json::json!(["always", { "enforceForIfStatements": true }]))),
        (
            "if (a) { a += a || b }",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (true) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (predicate(a)) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a?.b) a.b = c",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (!a?.b) a.b = c",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === b) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === undefined) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === null) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a != null) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === null && a === undefined) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === 0 || a === undefined) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === null || a === 1) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a == null || a == undefined) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === null || a === !0) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === null || a === +0) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === null || a === null) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === undefined || a === void 0) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === null || a === void void 0) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === null || a === void 'string') a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === null || a === void fn()) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a == a) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a == b) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (null == null) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (undefined == undefined) undefined = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (null == x) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (null == fn()) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (null === a || a === 0) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (0 === a || null === a) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (1 === a || a === undefined) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (undefined === a || 1 === a) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === null || a === b) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (b === undefined || a === null) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (null === a || b === a) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (null === null || undefined === undefined) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (null === null || a === a) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (undefined === undefined || a === a) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (null === undefined || a === a) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "{
               const undefined = 0;
               if (a == undefined) a = b
            }",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "(() => {
               const undefined = 0;
               if (condition) {
                   if (a == undefined) a = b
               }
            })()",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "{
               if (a == undefined) a = b
            }
            var undefined = 0;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "{
               const undefined = 0;
               if (undefined == null) undefined = b
            }",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "{
               const undefined = 0;
               if (a === undefined || a === null) a = b
            }",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "{
               const undefined = 0;
               if (undefined === a || null === a) a = b
            }",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        ("if (a) b = c", Some(serde_json::json!(["always", { "enforceForIfStatements": true }]))),
        ("if (!a) b = c", Some(serde_json::json!(["always", { "enforceForIfStatements": true }]))),
        ("if (!!a) b = c", Some(serde_json::json!(["always", { "enforceForIfStatements": true }]))),
        (
            "if (a == null) b = c",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === null || a === undefined) b = c",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === null || b === undefined) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === null || b === undefined) b = c",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (Boolean(a)) b = c",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "function fn(Boolean) {
               if (Boolean(a)) a = b
            }",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        ("a = a || b", Some(serde_json::json!(["never"]))),
        ("a = a && b", Some(serde_json::json!(["never"]))),
        ("a = a ?? b", Some(serde_json::json!(["never"]))),
        ("a = b", Some(serde_json::json!(["never"]))),
        ("a += b", Some(serde_json::json!(["never"]))),
        ("a -= b", Some(serde_json::json!(["never"]))),
        ("a.b = a.b || c", Some(serde_json::json!(["never"]))),
        ("a = a && b || c", Some(serde_json::json!(["always"]))),
        ("a = a && b && c || d", Some(serde_json::json!(["always"]))),
        ("a = (a || b) || c", Some(serde_json::json!(["always"]))),
        ("a = (a && b) && c", Some(serde_json::json!(["always"]))),
        ("a = (a ?? b) ?? c", Some(serde_json::json!(["always"]))),
    ];

    let fail = vec![
        ("a = a || b", None),
        ("a = a && b", None),
        ("a = a ?? b", None),
        ("foo = foo || bar", None),
        ("a = a || fn()", None),
        ("a = a || b && c", None),
        ("a = a || (b || c)", None),
        ("a = a || (b ? c : d)", None),
        ("/* before */ a = a || b", None),
        ("a = a || b // after", None),
        ("a /* between */ = a || b", None),
        ("a = /** @type */ a || b", None),
        ("a = a || /* between */ b", None),
        ("(a) = a || b", None),
        ("a = (a) || b", None),
        ("a = a || (b)", None),
        ("a = a || ((b))", None),
        ("(a = a || b)", None),
        ("a = a || (f(), b)", None),
        ("a.b = a.b ?? c", None),
        ("a.b.c = a.b.c ?? d", None),
        ("a[b] = a[b] ?? c", None),
        ("a['b'] = a['b'] ?? c", None),
        ("a.b = a['b'] ?? c", None),
        ("a['b'] = a.b ?? c", None),
        ("this.prop = this.prop ?? {}", None),
        ("with (object) a = a || b", None),
        ("with (object) { a = a || b }", None),
        ("with (object) { if (condition) a = a || b }", None),
        ("with (a = a || b) {}", None),
        ("with (object) {} a = a || b", None),
        ("a = a || b; with (object) {}", None),
        ("if (condition) a = a || b", None),
        (
            r#"with (object) {
              "use strict";
               a = a || b
            }"#,
            None,
        ),
        ("fn(a = a || b)", None),
        ("fn((a = a || b))", None),
        ("(a = a || b) ? c : d", None),
        ("a = b = b || c", None),
        ("a || (a = b)", None),
        ("a && (a = b)", None),
        ("a ?? (a = b)", None),
        ("foo ?? (foo = bar)", None),
        ("a || (a = 0)", None),
        ("a || (a = fn())", None),
        ("a || (a = (b || c))", None),
        ("(a) || (a = b)", None),
        ("a || ((a) = b)", None),
        ("a || (a = (b))", None),
        ("a || ((a = b))", None),
        ("a || (((a = b)))", None),
        ("a || ( ( a = b ) )", None),
        ("/* before */ a || (a = b)", None),
        ("a || (a = b) // after", None),
        ("a /* between */ || (a = b)", None),
        ("a || /* between */ (a = b)", None),
        ("a.b || (a.b = c)", None),
        ("class Class { #prop; constructor() { this.#prop || (this.#prop = value) } }", None), // { "ecmaVersion": 2022 },
        ("a['b'] || (a['b'] = c)", None),
        ("a[0] || (a[0] = b)", None),
        ("a[this] || (a[this] = b)", None),
        ("foo.bar || (foo.bar = baz)", None),
        ("a.b.c || (a.b.c = d)", None),
        ("a[b.c] || (a[b.c] = d)", None),
        ("a[b?.c] || (a[b?.c] = d)", None),
        ("with (object) a.b || (a.b = c)", None),
        ("a = a.b || (a.b = {})", None),
        ("a || (a = 0) || b", None),
        ("(a || (a = 0)) || b", None),
        ("a || (b || (b = 0))", None),
        ("a = b || (b = c)", None),
        ("a || (a = 0) ? b : c", None),
        ("fn(a || (a = 0))", None),
        ("if (a) a = b", Some(serde_json::json!(["always", { "enforceForIfStatements": true }]))),
        (
            "if (Boolean(a)) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        ("if (!!a) a = b", Some(serde_json::json!(["always", { "enforceForIfStatements": true }]))),
        ("if (!a) a = b", Some(serde_json::json!(["always", { "enforceForIfStatements": true }]))),
        (
            "if (!Boolean(a)) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a == undefined) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a == null) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === null || a === undefined) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === undefined || a === null) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === null || a === void 0) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === void 0 || a === null) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) { a = b; }",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "{ const undefined = 0; }
            if (a == undefined) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a == undefined) a = b
            { const undefined = 0; }",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (null == a) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (undefined == a) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (undefined === a || a === null) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === undefined || null === a) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (undefined === a || null === a) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (null === a || a === undefined) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === null || undefined === a) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (null === a || undefined === a) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        ("if ((a)) a = b", Some(serde_json::json!(["always", { "enforceForIfStatements": true }]))),
        ("if (a) (a) = b", Some(serde_json::json!(["always", { "enforceForIfStatements": true }]))),
        ("if (a) a = (b)", Some(serde_json::json!(["always", { "enforceForIfStatements": true }]))),
        ("if (a) (a = b)", Some(serde_json::json!(["always", { "enforceForIfStatements": true }]))),
        (
            ";if (a) (a) = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "{ if (a) (a) = b }",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "fn();if (a) (a) = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "fn()
            if (a) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "id
            if (a) (a) = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "object.prop
            if (a) (a) = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "object[computed]
            if (a) (a) = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "fn()
            if (a) (a) = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) a = b; fn();",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) { a = b }",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) { a = b; }
            fn();",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) { a = b }
            fn();",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) { a = b } fn();",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) { a = b
            } fn();",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        ("if (a) a  =  b", Some(serde_json::json!(["always", { "enforceForIfStatements": true }]))),
        (
            "if (a)
             a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) {
             a = b; 
            }",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "/* before */ if (a) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) a = b /* after */",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) /* between */ a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) a = /* between */ b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a.b) a.b = c",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a[b]) a[b] = c",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a['b']) a['b'] = c",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (this.prop) this.prop = value",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "(class extends SuperClass { method() { if (super.prop) super.prop = value } })",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "with (object) if (a) a = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a.b === undefined || a.b === null) a.b = c",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a.b.c) a.b.c = d",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a.b.c.d) a.b.c.d = e",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a[b].c) a[b].c = d",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "with (object) if (a.b) a.b = c",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) {} else if (a) a = b;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) {} else if (b) {} else if (a) a = b;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) {} else
            if (a) a = b;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) {
            }
            else if (a) {
            a = b;
            }",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) statement; else if (a) a = b;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) id
            else if (a) (a) = b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) {} else if (a) a = b; else if (c) c = d",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) { /* body */ } else if (a) a = b;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) {} /* before else */ else if (a) a = b;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) {} else // Line
            if (a) a = b;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) {} else /* Block */ if (a) a = b;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (array) array = array.filter(predicate)",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        ("a ||= b", Some(serde_json::json!(["never"]))),
        ("a &&= b", Some(serde_json::json!(["never"]))),
        ("a ??= b", Some(serde_json::json!(["never"]))),
        ("foo ||= bar", Some(serde_json::json!(["never"]))),
        ("a.b ||= c", Some(serde_json::json!(["never"]))),
        ("a[b] ||= c", Some(serde_json::json!(["never"]))),
        ("a['b'] ||= c", Some(serde_json::json!(["never"]))),
        ("this.prop ||= 0", Some(serde_json::json!(["never"]))),
        ("with (object) a ||= b", Some(serde_json::json!(["never"]))),
        ("(a) ||= b", Some(serde_json::json!(["never"]))),
        ("a ||= (b)", Some(serde_json::json!(["never"]))),
        ("(a ||= b)", Some(serde_json::json!(["never"]))),
        ("/* before */ a ||= b", Some(serde_json::json!(["never"]))),
        ("a ||= b // after", Some(serde_json::json!(["never"]))),
        ("a /* before */ ||= b", Some(serde_json::json!(["never"]))),
        ("a ||= /* after */ b", Some(serde_json::json!(["never"]))),
        ("a ||= b && c", Some(serde_json::json!(["never"]))),
        ("a &&= b || c", Some(serde_json::json!(["never"]))),
        ("a ||= b || c", Some(serde_json::json!(["never"]))),
        ("a &&= b && c", Some(serde_json::json!(["never"]))),
        ("a ??= b || c", Some(serde_json::json!(["never"]))),
        ("a ??= b && c", Some(serde_json::json!(["never"]))),
        ("a ??= b ?? c", Some(serde_json::json!(["never"]))),
        ("a ??= (b || c)", Some(serde_json::json!(["never"]))),
        ("a ??= b + c", Some(serde_json::json!(["never"]))),
        ("a ||= b as number;", Some(serde_json::json!(["never"]))), // { "parser": require( parser( "typescript-parsers/logical-assignment-with-assertion", ), ), },
        ("a.b.c || (a.b.c = d as number)", None), // { "parser": require( parser( "typescript-parsers/logical-with-assignment-with-assertion-1", ), ), },
        ("a.b.c || (a.b.c = (d as number))", None), // { "parser": require( parser( "typescript-parsers/logical-with-assignment-with-assertion-2", ), ), },
        ("(a.b.c || (a.b.c = d)) as number", None), // { "parser": require( parser( "typescript-parsers/logical-with-assignment-with-assertion-3", ), ), },
        ("a = a || b || c", Some(serde_json::json!(["always"]))),
        ("a = a && b && c", Some(serde_json::json!(["always"]))),
        ("a = a ?? b ?? c", Some(serde_json::json!(["always"]))),
        ("a = a || b && c", Some(serde_json::json!(["always"]))),
        ("a = a || b || c || d", Some(serde_json::json!(["always"]))),
        ("a = a && b && c && d", Some(serde_json::json!(["always"]))),
        ("a = a ?? b ?? c ?? d", Some(serde_json::json!(["always"]))),
        ("a = a || b || c && d", Some(serde_json::json!(["always"]))),
        ("a = a || b && c || d", Some(serde_json::json!(["always"]))),
        ("a = (a) || b || c", Some(serde_json::json!(["always"]))),
        ("a = a || (b || c) || d", Some(serde_json::json!(["always"]))),
        ("a = (a || b || c)", Some(serde_json::json!(["always"]))),
        ("a = ((a) || (b || c) || d)", Some(serde_json::json!(["always"]))),
    ];

    let fix = vec![
        ("a = a || b", "a ||= b", None),
        ("a = a && b", "a &&= b", None),
        ("a = a ?? b", "a ??= b", None),
        ("foo = foo || bar", "foo ||= bar", None),
        ("a = a || fn()", "a ||= fn()", None),
        ("a = a || b && c", "a ||= b && c", None),
        ("a = a || (b || c)", "a ||= (b || c)", None),
        ("a = a || (b ? c : d)", "a ||= (b ? c : d)", None),
        ("/* before */ a = a || b", "/* before */ a ||= b", None),
        ("a = a || b // after", "a ||= b // after", None),
        ("(a) = a || b", "(a) ||= b", None),
        ("a = (a) || b", "a ||= b", None),
        ("a = a || (b)", "a ||= (b)", None),
        ("a = a || ((b))", "a ||= ((b))", None),
        ("(a = a || b)", "(a ||= b)", None),
        ("a = a || (f(), b)", "a ||= (f(), b)", None),
        ("with (a = a || b) {}", "with (a ||= b) {}", None),
        ("with (object) {} a = a || b", "with (object) {} a ||= b", None),
        ("a = a || b; with (object) {}", "a ||= b; with (object) {}", None),
        ("if (condition) a = a || b", "if (condition) a ||= b", None),
        ("fn(a = a || b)", "fn(a ||= b)", None),
        ("fn((a = a || b))", "fn((a ||= b))", None),
        ("(a = a || b) ? c : d", "(a ||= b) ? c : d", None),
        ("a = b = b || c", "a = b ||= c", None),
        ("a || (a = b)", "a ||= b", None),
        ("a && (a = b)", "a &&= b", None),
        ("a ?? (a = b)", "a ??= b", None),
        ("foo ?? (foo = bar)", "foo ??= bar", None),
        ("a || (a = 0)", "a ||= 0", None),
        ("a || (a = fn())", "a ||= fn()", None),
        ("a || (a = (b || c))", "a ||= (b || c)", None),
        ("(a) || (a = b)", "a ||= b", None),
        ("a || ((a) = b)", "(a) ||= b", None),
        ("a || (a = (b))", "a ||= (b)", None),
        ("a || ((a = b))", "a ||= b", None),
        ("a || (((a = b)))", "a ||= b", None),
        ("a || ( ( a = b ) )", "a ||= b", None),
        ("/* before */ a || (a = b)", "/* before */ a ||= b", None),
        ("a || (a = b) // after", "a ||= b // after", None),
        ("a.b || (a.b = c)", "a.b ||= c", None),
        (
            "class Class { #prop; constructor() { this.#prop || (this.#prop = value) } }",
            "class Class { #prop; constructor() { this.#prop ||= value } }",
            None,
        ),
        ("a['b'] || (a['b'] = c)", "a['b'] ||= c", None),
        ("a[0] || (a[0] = b)", "a[0] ||= b", None),
        ("a[this] || (a[this] = b)", "a[this] ||= b", None),
        ("foo.bar || (foo.bar = baz)", "foo.bar ||= baz", None),
        ("a = a.b || (a.b = {})", "a = a.b ||= {}", None),
        ("a || (a = 0) || b", "(a ||= 0) || b", None),
        ("(a || (a = 0)) || b", "(a ||= 0) || b", None),
        ("a || (b || (b = 0))", "a || (b ||= 0)", None),
        ("a = b || (b = c)", "a = b ||= c", None),
        ("a || (a = 0) ? b : c", "(a ||= 0) ? b : c", None),
        ("fn(a || (a = 0))", "fn(a ||= 0)", None),
        (
            "if (a) a = b",
            "a &&= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (Boolean(a)) a = b",
            "a &&= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (!!a) a = b",
            "a &&= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (!a) a = b",
            "a ||= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (!Boolean(a)) a = b",
            "a ||= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a == undefined) a = b",
            "a ??= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a == null) a = b",
            "a ??= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === null || a === undefined) a = b",
            "a ??= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === undefined || a === null) a = b",
            "a ??= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === null || a === void 0) a = b",
            "a ??= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === void 0 || a === null) a = b",
            "a ??= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) { a = b; }",
            "a &&= b;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (null == a) a = b",
            "a ??= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (undefined == a) a = b",
            "a ??= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (undefined === a || a === null) a = b",
            "a ??= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === undefined || null === a) a = b",
            "a ??= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (undefined === a || null === a) a = b",
            "a ??= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (null === a || a === undefined) a = b",
            "a ??= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a === null || undefined === a) a = b",
            "a ??= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (null === a || undefined === a) a = b",
            "a ??= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if ((a)) a = b",
            "a &&= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) (a) = b",
            "(a) &&= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) a = (b)",
            "a &&= (b)",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) (a = b)",
            "(a &&= b)",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            ";if (a) (a) = b",
            ";(a) &&= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "{ if (a) (a) = b }",
            "{ (a) &&= b }",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "fn();if (a) (a) = b",
            "fn();(a) &&= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "fn()
            if (a) a = b",
            "fn()
            a &&= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) a = b; fn();",
            "a &&= b; fn();",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) { a = b }",
            "a &&= b;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) { a = b; }
            fn();",
            "a &&= b;
            fn();",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) { a = b }
            fn();",
            "a &&= b;
            fn();",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) { a = b } fn();",
            "a &&= b; fn();",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) { a = b
            } fn();",
            "a &&= b; fn();",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) a  =  b",
            "a  &&=  b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a)
             a = b",
            "a &&= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) {
             a = b; 
            }",
            "a &&= b;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "/* before */ if (a) a = b",
            "/* before */ a &&= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) a = b /* after */",
            "a &&= b /* after */",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a.b) a.b = c",
            "a.b &&= c",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a[b]) a[b] = c",
            "a[b] &&= c",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a['b']) a['b'] = c",
            "a['b'] &&= c",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (this.prop) this.prop = value",
            "this.prop &&= value",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "(class extends SuperClass { method() { if (super.prop) super.prop = value } })",
            "(class extends SuperClass { method() { super.prop &&= value } })",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "with (object) if (a) a = b",
            "with (object) a &&= b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) {} else if (a) a = b;",
            "if (unrelated) {} else a &&= b;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (a) {} else if (b) {} else if (a) a = b;",
            "if (a) {} else if (b) {} else a &&= b;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) {} else
            if (a) a = b;",
            "if (unrelated) {} else
            a &&= b;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) {
            }
            else if (a) {
            a = b;
            }",
            "if (unrelated) {
            }
            else a &&= b;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) statement; else if (a) a = b;",
            "if (unrelated) statement; else a &&= b;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) {} else if (a) a = b; else if (c) c = d",
            "if (unrelated) {} else if (a) a = b; else c &&= d",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) { /* body */ } else if (a) a = b;",
            "if (unrelated) { /* body */ } else a &&= b;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) {} /* before else */ else if (a) a = b;",
            "if (unrelated) {} /* before else */ else a &&= b;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) {} else // Line
            if (a) a = b;",
            "if (unrelated) {} else // Line
            a &&= b;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (unrelated) {} else /* Block */ if (a) a = b;",
            "if (unrelated) {} else /* Block */ a &&= b;",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        (
            "if (array) array = array.filter(predicate)",
            "array &&= array.filter(predicate)",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        ("a ||= b", "a = a || b", Some(serde_json::json!(["never"]))),
        ("a &&= b", "a = a && b", Some(serde_json::json!(["never"]))),
        ("a ??= b", "a = a ?? b", Some(serde_json::json!(["never"]))),
        ("foo ||= bar", "foo = foo || bar", Some(serde_json::json!(["never"]))),
        ("(a) ||= b", "(a) = a || b", Some(serde_json::json!(["never"]))),
        ("a ||= (b)", "a = a || (b)", Some(serde_json::json!(["never"]))),
        ("(a ||= b)", "(a = a || b)", Some(serde_json::json!(["never"]))),
        ("/* before */ a ||= b", "/* before */ a = a || b", Some(serde_json::json!(["never"]))),
        ("a ||= b // after", "a = a || b // after", Some(serde_json::json!(["never"]))),
        ("a ||= b && c", "a = a || b && c", Some(serde_json::json!(["never"]))),
        ("a &&= b || c", "a = a && (b || c)", Some(serde_json::json!(["never"]))),
        ("a ||= b || c", "a = a || (b || c)", Some(serde_json::json!(["never"]))),
        ("a &&= b && c", "a = a && (b && c)", Some(serde_json::json!(["never"]))),
        ("a ??= b || c", "a = a ?? (b || c)", Some(serde_json::json!(["never"]))),
        ("a ??= b && c", "a = a ?? (b && c)", Some(serde_json::json!(["never"]))),
        ("a ??= b ?? c", "a = a ?? (b ?? c)", Some(serde_json::json!(["never"]))),
        ("a ??= (b || c)", "a = a ?? (b || c)", Some(serde_json::json!(["never"]))),
        ("a ??= b + c", "a = a ?? b + c", Some(serde_json::json!(["never"]))),
        ("a ||= b as number;", "a = a || (b as number);", Some(serde_json::json!(["never"]))),
        ("a = a || b || c", "a ||= b || c", Some(serde_json::json!(["always"]))),
        ("a = a && b && c", "a &&= b && c", Some(serde_json::json!(["always"]))),
        ("a = a ?? b ?? c", "a ??= b ?? c", Some(serde_json::json!(["always"]))),
        ("a = a || b && c", "a ||= b && c", Some(serde_json::json!(["always"]))),
        ("a = a || b || c || d", "a ||= b || c || d", Some(serde_json::json!(["always"]))),
        ("a = a && b && c && d", "a &&= b && c && d", Some(serde_json::json!(["always"]))),
        ("a = a ?? b ?? c ?? d", "a ??= b ?? c ?? d", Some(serde_json::json!(["always"]))),
        ("a = a || b || c && d", "a ||= b || c && d", Some(serde_json::json!(["always"]))),
        ("a = a || b && c || d", "a ||= b && c || d", Some(serde_json::json!(["always"]))),
        ("a = (a) || b || c", "a ||= b || c", Some(serde_json::json!(["always"]))),
        ("a = a || (b || c) || d", "a ||= (b || c) || d", Some(serde_json::json!(["always"]))),
        ("a = (a || b || c)", "a ||= (b || c)", Some(serde_json::json!(["always"]))),
        (
            "a = ((a) || (b || c) || d)",
            "a ||= ((b || c) || d)",
            Some(serde_json::json!(["always"])),
        ),
        // The following cases are not part of the upstream ESLint test suite.
        // They cover extra edge cases added manually.
        //
        // Whitespace and multi-line preservation
        ("a=a||b", "a||=b", None),
        ("a =\n  a || b", "a ||=\n  b", None),
        (
            "if(a)a=b",
            "a&&=b",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        // Parenthesized, member, and computed references
        ("(a) || ((a) = b)", "(a) ||= b", None),
        ("this.x || (this.x = y)", "this.x ||= y", None),
        ("a[b] || (a[b] = c)", "a[b] ||= c", None),
        ("[a || (a = 0)]", "[a ||= 0]", None),
        // Right-hand sides that are themselves logical/conditional expressions
        ("a = a && (b ?? c)", "a &&= (b ?? c)", None),
        ("a || (a = b ? c : d)", "a ||= b ? c : d", None),
        (
            "if (a) a = b ? c : d",
            "a &&= b ? c : d",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        // Comments after the replaced node are preserved
        (
            "if (a) { a = b } // after",
            "a &&= b; // after",
            Some(serde_json::json!(["always", { "enforceForIfStatements": true }])),
        ),
        // `never` mode expansion
        ("a||= b", "a= a || b", Some(serde_json::json!(["never"]))),
        ("a ??= b ? c : d", "a = a ?? (b ? c : d)", Some(serde_json::json!(["never"]))),
        ("a ||= b!", "a = a || b!", Some(serde_json::json!(["never"]))),
        ("this.x ||= y", "this.x = this.x || y", Some(serde_json::json!(["never"]))),
    ];

    Tester::new(LogicalAssignmentOperators::NAME, LogicalAssignmentOperators::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
