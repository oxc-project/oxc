use oxc_ast::{
    AstKind,
    ast::{
        ChainElement, ConditionalExpression, Expression, IfStatement, Statement, UnaryExpression,
        YieldExpression,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_span::{GetSpan, Span};
use oxc_syntax::{
    identifier::is_identifier_part,
    line_terminator::is_line_terminator,
    operator::{BinaryOperator, LogicalOperator, UnaryOperator},
};

use crate::{
    AstNode,
    ast_util::could_be_asi_hazard,
    context::LintContext,
    fixer::{RuleFix, RuleFixer},
};

fn no_negated_condition_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Unexpected negated condition.")
        .with_help("Remove the negation operator and switch the consequent and alternate branches.")
        .with_label(span)
}

pub const DOCUMENTATION: &str = r"### What it does

Disallow negated conditions.

### Why is this bad?

Negated conditions are more difficult to understand. Code can be made more readable by inverting the condition.

### Examples

Examples of **incorrect** code for this rule:
```javascript
if (!a) {
	doSomethingC();
} else {
	doSomethingB();
}

!a ? doSomethingC() : doSomethingB()
```

Examples of **correct** code for this rule:
```javascript
if (a) {
	doSomethingB();
} else {
	doSomethingC();
}

a ? doSomethingB() : doSomethingC()
```
";

pub const UNICORN_DOCUMENTATION: &str = r"### What it does

Disallow negated conditions.

### Why is this bad?

Negated conditions are more difficult to understand. Code can be made more readable by inverting the condition.

### Examples

Examples of **incorrect** code for this rule:
```javascript
if (!a) {
	doSomethingC();
} else {
	doSomethingB();
}

!a ? doSomethingC() : doSomethingB()

const foo = !a && !b ? x : y;
const bar = a != null && b != null ? x : y;

if (!a || !b) {
	doSomethingC();
} else {
	doSomethingB();
}
```

Examples of **correct** code for this rule:
```javascript
if (a) {
	doSomethingB();
} else {
	doSomethingC();
}

a ? doSomethingB() : doSomethingC()

const foo = a || b ? y : x;
const bar = a == null || b == null ? y : x;

if (a && b) {
	doSomethingB();
} else {
	doSomethingC();
}
```
";

pub fn run_on_if_statement<'a>(
    if_stmt: &IfStatement<'a>,
    check_logical_expressions: bool,
    ctx: &LintContext<'a>,
) {
    let Some(alternate) = &if_stmt.alternate else {
        return;
    };

    if matches!(alternate, Statement::IfStatement(_)) {
        return;
    }

    let test = if_stmt.test.without_parentheses();
    if !is_negated_condition(test, check_logical_expressions) {
        return;
    }

    ctx.diagnostic_with_fix(no_negated_condition_diagnostic(test.span()), |fixer| {
        fix_if_statement(fixer, if_stmt, alternate, test, ctx)
    });
}

pub fn run_on_conditional_expression<'a>(
    node: &AstNode<'a>,
    conditional_expr: &ConditionalExpression<'a>,
    check_logical_expressions: bool,
    ctx: &LintContext<'a>,
) {
    let test = conditional_expr.test.without_parentheses();
    if !is_negated_condition(test, check_logical_expressions) {
        return;
    }

    ctx.diagnostic_with_fix(no_negated_condition_diagnostic(test.span()), |fixer| {
        fix_conditional_expression(fixer, node, conditional_expr, test, ctx)
    });
}

fn is_negated_condition(expr: &Expression, check_logical_expressions: bool) -> bool {
    if is_negated_operand(expr) {
        return true;
    }

    if check_logical_expressions
        && let Expression::LogicalExpression(logical) = expr
        && matches!(logical.operator, LogicalOperator::And | LogicalOperator::Or)
    {
        return is_negated_logical_operands(&logical.left, logical.operator)
            && is_negated_logical_operands(&logical.right, logical.operator);
    }

    false
}

fn is_negated_logical_operands(expr: &Expression, op: LogicalOperator) -> bool {
    let expr = expr.without_parentheses();
    if let Expression::LogicalExpression(logical) = expr
        && logical.operator == op
    {
        return is_negated_logical_operands(&logical.left, op)
            && is_negated_logical_operands(&logical.right, op);
    }

    is_negated_operand(expr)
}

fn is_negated_operand(expr: &Expression) -> bool {
    match expr {
        Expression::UnaryExpression(unary_expr) => unary_expr.operator == UnaryOperator::LogicalNot,
        Expression::BinaryExpression(binary_expr) => matches!(
            binary_expr.operator,
            BinaryOperator::Inequality | BinaryOperator::StrictInequality
        ),
        _ => false,
    }
}

/// Return the leftmost `!expr` operand when it starts the expression unparenthesized,
/// since deleting its leading `!` exposes the operand at the start of the ternary.
fn leading_unparenthesized_unary<'a>(expr: &'a Expression<'a>) -> Option<&'a UnaryExpression<'a>> {
    match expr {
        Expression::UnaryExpression(unary) if unary.operator == UnaryOperator::LogicalNot => {
            Some(unary)
        }
        Expression::LogicalExpression(logical) => leading_unparenthesized_unary(&logical.left),
        _ => None,
    }
}

/// Span-local edits only: invert the negated test in place, then swap branches.
/// Avoids rebuilding the whole `if` / ternary (important for large branch bodies).
fn fix_if_statement<'a>(
    fixer: RuleFixer<'_, 'a>,
    if_stmt: &IfStatement<'a>,
    alternate: &Statement<'a>,
    negated_test: &Expression<'a>,
    ctx: &LintContext<'a>,
) -> RuleFix {
    let fixer = fixer.for_multifix();
    // invert test (1–2) + swap branches (2) — capacity 4 is enough
    let mut fixes = fixer.new_fix_with_capacity(4);

    push_invert_test_fixes(&mut fixes, &fixer, negated_test, ctx);
    push_swap_statement_branches(&mut fixes, &fixer, &if_stmt.consequent, alternate, ctx);

    fixes.with_message(
        "Remove the negation operator and switch the consequent and alternate branches.",
    )
}

fn fix_conditional_expression<'a>(
    fixer: RuleFixer<'_, 'a>,
    node: &AstNode<'a>,
    conditional_expr: &ConditionalExpression<'a>,
    negated_test: &Expression<'a>,
    ctx: &LintContext<'a>,
) -> RuleFix {
    let fixer = fixer.for_multifix();
    let mut fixes = fixer.new_fix_with_capacity(10);

    let source = ctx.source_text();
    let expr_span = conditional_expr.span;

    let leading_unary = leading_unparenthesized_unary(&conditional_expr.test);

    // Detect ASI / keyword spacing from what the expression will look like after removing `!`.
    let (needs_space_before, needs_asi_semi, needs_restricted_parens, needs_exposed_expr_parens) =
        if let Some(unary) = leading_unary {
            // Text after deleting the leading `!` (preserves comments between `!` and operand).
            let after_bang = ctx.source_range(Span::new(unary.span.start + 1, unary.span.end));
            let between_bang_and_arg =
                ctx.source_range(Span::new(unary.span.start + 1, unary.argument.span().start));
            let first_significant = after_bang.trim_start().chars().next();
            let has_line_terminator_between_bang_and_arg =
                between_bang_and_arg.chars().any(is_line_terminator);

            let needs_restricted_parens = has_line_terminator_between_bang_and_arg
                && is_restricted_statement_or_yield_argument(node, ctx);

            let needs_space_before = !needs_restricted_parens && {
                let start = expr_span.start as usize;
                start > 0
                    && source[..start].chars().next_back().is_some_and(can_continue_token)
                    && first_significant.is_some_and(needs_separator_after_keyword)
            };

            let needs_asi_semi = !needs_restricted_parens
                && !needs_space_before
                && matches!(first_significant, Some('(' | '[' | '`' | '+' | '-' | '/' | '<'))
                && could_be_asi_hazard(node, ctx);

            let needs_exposed_expr_parens = match expression_start_context(node, ctx) {
                ExpressionStartContext::ExpressionStatement => {
                    starts_with_statement_ambiguous_expr(&unary.argument, false)
                }
                ExpressionStartContext::ArrowBody => {
                    starts_with_statement_ambiguous_expr(&unary.argument, true)
                }
                ExpressionStartContext::None => false,
            };

            (needs_space_before, needs_asi_semi, needs_restricted_parens, needs_exposed_expr_parens)
        } else {
            (false, false, false, false)
        };

    if needs_asi_semi {
        fixes.push(fixer.insert_text_before_range(expr_span, ";"));
    } else if needs_space_before {
        fixes.push(fixer.insert_text_before_range(expr_span, " "));
    }

    if needs_restricted_parens {
        fixes.push(fixer.insert_text_before_range(expr_span, "("));
        fixes.push(fixer.insert_text_after_range(expr_span, ")"));
    }

    if needs_exposed_expr_parens && let Some(unary) = leading_unary {
        let argument_span = unary.argument.span();
        fixes.push(fixer.insert_text_before_range(argument_span, "("));
        fixes.push(fixer.insert_text_after_range(argument_span, ")"));
    }

    push_invert_test_fixes(&mut fixes, &fixer, negated_test, ctx);
    push_swap_expression_branches(
        &mut fixes,
        &fixer,
        node,
        conditional_expr,
        &conditional_expr.consequent,
        &conditional_expr.alternate,
        ctx,
    );

    fixes.with_message(
        "Remove the negation operator and switch the consequent and alternate branches.",
    )
}

#[expect(clippy::cast_possible_truncation)]
fn push_invert_test_fixes<'a>(
    fixes: &mut RuleFix,
    fixer: &RuleFixer<'_, 'a>,
    negated_test: &Expression<'a>,
    ctx: &LintContext<'a>,
) {
    match negated_test {
        Expression::UnaryExpression(unary) if unary.operator == UnaryOperator::LogicalNot => {
            // Delete only the `!` punctuator (1 byte) so comments/whitespace after it stay.
            fixes.push(fixer.delete_range(Span::new(unary.span.start, unary.span.start + 1)));
        }
        Expression::BinaryExpression(binary) => {
            let binary_operator_str = binary.operator.as_str();
            if let Some(op_span) = ctx
                .find_next_token_within(
                    binary.left.span().end,
                    binary.right.span().start,
                    binary_operator_str,
                )
                .map(|s| Span::sized(binary.left.span().end + s, binary_operator_str.len() as u32))
                && let Some(inverse_op) = binary.operator.equality_inverse_operator()
            {
                fixes.push(fixer.replace(op_span, inverse_op.as_str()));
            }
        }
        Expression::LogicalExpression(logical) => {
            let inverse_op = match logical.operator {
                LogicalOperator::And => "||",
                LogicalOperator::Or => "&&",
                LogicalOperator::Coalesce => return,
            };
            push_invert_test_fixes(fixes, fixer, logical.left.without_parentheses(), ctx);
            let logical_operator_str = logical.operator.as_str();
            if let Some(op_span) = ctx
                .find_next_token_within(
                    logical.left.span().end,
                    logical.right.span().start,
                    logical_operator_str,
                )
                .map(|s| {
                    Span::sized(logical.left.span().end + s, logical_operator_str.len() as u32)
                })
            {
                fixes.push(fixer.replace(op_span, inverse_op));
            }
            push_invert_test_fixes(fixes, fixer, logical.right.without_parentheses(), ctx);
        }
        _ => {}
    }
}

fn push_swap_statement_branches<'a>(
    fixes: &mut RuleFix,
    fixer: &RuleFixer<'_, 'a>,
    consequent: &Statement<'a>,
    alternate: &Statement<'a>,
    ctx: &LintContext<'a>,
) {
    let cons_span = consequent.span();
    let alt_span = alternate.span();
    let cons_src = ctx.source_range(cons_span);
    let alt_src = ctx.source_range(alt_span);

    // Identical branches: only the test needs changing.
    if cons_src == alt_src
        && matches!(consequent, Statement::BlockStatement(_))
            == matches!(alternate, Statement::BlockStatement(_))
    {
        return;
    }

    let cons_is_block = matches!(consequent, Statement::BlockStatement(_));
    let alt_is_block = matches!(alternate, Statement::BlockStatement(_));

    // Non-block branches must be wrapped after the swap so ASI / dangling `else` stay valid.
    let new_cons = if alt_is_block { alt_src.to_string() } else { format!("{{{alt_src}}}") };
    let new_alt = if cons_is_block { cons_src.to_string() } else { format!("{{{cons_src}}}") };

    fixes.push(fixer.replace(cons_span, new_cons));
    fixes.push(fixer.replace(alt_span, new_alt));
}

fn push_swap_expression_branches<'a>(
    fixes: &mut RuleFix,
    fixer: &RuleFixer<'_, 'a>,
    node: &AstNode<'a>,
    conditional_expr: &ConditionalExpression<'a>,
    consequent: &Expression<'a>,
    alternate: &Expression<'a>,
    ctx: &LintContext<'a>,
) {
    let cons_span = consequent.span();
    let alt_span = alternate.span();
    let cons_src = ctx.source_range(cons_span);
    let alt_src = ctx.source_range(alt_span);

    if cons_src == alt_src {
        return;
    }

    // Must own the replacement strings because both edits reference the other branch's text.
    fixes.push(fixer.replace(cons_span, alt_src.to_string()));
    let new_alt = if is_for_statement_init(node, conditional_expr, ctx)
        && contains_unparenthesized_in_expression(consequent)
    {
        format!("({cons_src})")
    } else {
        cons_src.to_string()
    };
    fixes.push(fixer.replace(alt_span, new_alt));
}

fn is_restricted_statement_or_yield_argument(node: &AstNode, ctx: &LintContext) -> bool {
    matches!(
        ctx.nodes().parent_kind(node.id()),
        AstKind::ReturnStatement(_)
            | AstKind::ThrowStatement(_)
            | AstKind::YieldExpression(YieldExpression { delegate: false, .. })
    )
}

fn starts_with_statement_ambiguous_expr(expr: &Expression, object_only: bool) -> bool {
    match expr {
        Expression::ObjectExpression(_) => true,
        Expression::FunctionExpression(_) | Expression::ClassExpression(_) => !object_only,
        Expression::StaticMemberExpression(m) => {
            starts_with_statement_ambiguous_expr(&m.object, object_only)
        }
        Expression::ComputedMemberExpression(m) => {
            starts_with_statement_ambiguous_expr(&m.object, object_only)
        }
        Expression::PrivateFieldExpression(m) => {
            starts_with_statement_ambiguous_expr(&m.object, object_only)
        }
        Expression::CallExpression(c) => {
            starts_with_statement_ambiguous_expr(&c.callee, object_only)
        }
        Expression::TaggedTemplateExpression(t) => {
            starts_with_statement_ambiguous_expr(&t.tag, object_only)
        }
        Expression::ChainExpression(c) => match &c.expression {
            ChainElement::CallExpression(call) => {
                starts_with_statement_ambiguous_expr(&call.callee, object_only)
            }
            ChainElement::TSNonNullExpression(expr) => {
                starts_with_statement_ambiguous_expr(&expr.expression, object_only)
            }
            ChainElement::ComputedMemberExpression(m) => {
                starts_with_statement_ambiguous_expr(&m.object, object_only)
            }
            ChainElement::StaticMemberExpression(m) => {
                starts_with_statement_ambiguous_expr(&m.object, object_only)
            }
            ChainElement::PrivateFieldExpression(m) => {
                starts_with_statement_ambiguous_expr(&m.object, object_only)
            }
        },
        Expression::TSNonNullExpression(t) => {
            starts_with_statement_ambiguous_expr(&t.expression, object_only)
        }
        Expression::TSAsExpression(t) => {
            starts_with_statement_ambiguous_expr(&t.expression, object_only)
        }
        Expression::TSSatisfiesExpression(t) => {
            starts_with_statement_ambiguous_expr(&t.expression, object_only)
        }
        _ => false,
    }
}

enum ExpressionStartContext {
    ExpressionStatement,
    ArrowBody,
    None,
}

fn can_continue_token(c: char) -> bool {
    is_identifier_part(c) || c.is_ascii_digit()
}

fn needs_separator_after_keyword(c: char) -> bool {
    is_identifier_part(c) || c == '\\' || matches!(c, '(' | '[' | '`' | '/' | '+' | '-' | '.')
}

fn expression_start_context(node: &AstNode, ctx: &LintContext) -> ExpressionStartContext {
    let node_span = node.span();
    for ancestor in ctx.nodes().ancestors(node.id()) {
        match ancestor.kind() {
            AstKind::ExpressionStatement(expr_stmt) => {
                return if node_span.start == expr_stmt.span.start {
                    ExpressionStartContext::ExpressionStatement
                } else {
                    ExpressionStartContext::None
                };
            }
            AstKind::ArrowFunctionExpression(arrow) => {
                return if arrow.get_expression().is_some_and(|e| node_span.start == e.span().start)
                {
                    ExpressionStartContext::ArrowBody
                } else {
                    ExpressionStartContext::None
                };
            }
            AstKind::ParenthesizedExpression(_)
            | AstKind::ChainExpression(_)
            | AstKind::SequenceExpression(_)
            | AstKind::AssignmentExpression(_)
            | AstKind::LogicalExpression(_)
            | AstKind::BinaryExpression(_)
            | AstKind::ConditionalExpression(_)
            | AstKind::TSAsExpression(_)
            | AstKind::TSSatisfiesExpression(_)
            | AstKind::TSNonNullExpression(_)
            | AstKind::TSTypeAssertion(_)
            | AstKind::TSInstantiationExpression(_) => {}
            _ => return ExpressionStartContext::None,
        }
    }
    ExpressionStartContext::None
}

fn is_for_statement_init(
    node: &AstNode,
    conditional_expr: &ConditionalExpression,
    ctx: &LintContext,
) -> bool {
    matches!(
        ctx.nodes().parent_kind(node.id()),
        AstKind::ForStatement(for_stmt)
            if for_stmt.init.as_ref().is_some_and(|init| init.span() == conditional_expr.span)
    )
}

fn contains_unparenthesized_in_expression(expr: &Expression) -> bool {
    matches!(
        expr,
        Expression::BinaryExpression(binary) if binary.operator == BinaryOperator::In
    )
}
