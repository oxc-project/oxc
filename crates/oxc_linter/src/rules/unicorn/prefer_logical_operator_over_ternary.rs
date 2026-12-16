use oxc_ast::{
    AstKind,
    ast::{ConditionalExpression, Expression},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_syntax::operator::{BinaryOperator, LogicalOperator, UnaryOperator};

use crate::{
    AstNode,
    ast_util::could_be_asi_hazard,
    context::LintContext,
    rule::Rule,
    utils::{is_same_expression, pad_fix_with_token_boundary},
};

fn prefer_logical_operator_over_ternary_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Prefer using a logical operator over a ternary.")
        .with_help("Switch to \"||\" or \"??\" operator")
        .with_label(span)
}

fn prefer_nullish_coalescing_over_ternary_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Prefer using a logical operator over a ternary.")
        .with_help("Switch to \"??\" operator")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct PreferLogicalOperatorOverTernary;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// This rule finds ternary expressions that can be simplified to a logical operator.
    ///
    /// ### Why is this bad?
    ///
    /// Using a logical operator is shorter and simpler than a ternary expression.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// const foo = bar ? bar : baz;
    /// console.log(foo ? foo : bar);
    /// const qux = foo == null ? bar : foo;
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// const foo = bar || baz;
    /// console.log(foo ?? bar);
    /// const qux = foo ?? bar;
    /// ```
    PreferLogicalOperatorOverTernary,
    unicorn,
    style,
    recommended,
    suggestion,
    version = "0.0.15",
    short_description =
        "This rule finds ternary expressions that can be simplified to a logical operator.",
);

impl Rule for PreferLogicalOperatorOverTernary {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::ConditionalExpression(conditional_expression) = node.kind() else {
            return;
        };

        // `foo == null ? bar : foo` -> `foo ?? bar`
        if let Some(nullish_test) = get_nullish_test(&conditional_expression.test, ctx) {
            let (fallback, value) = if nullish_test.is_true_when_nullish {
                (&conditional_expression.consequent, &conditional_expression.alternate)
            } else {
                (&conditional_expression.alternate, &conditional_expression.consequent)
            };
            if is_same_node(nullish_test.reference, value, ctx) {
                report_nullish_ternary(
                    node,
                    conditional_expression,
                    nullish_test.reference,
                    fallback,
                    ctx,
                );
                return;
            }
        }

        // `foo ? foo : bar` -> `foo || bar`
        if is_same_node(&conditional_expression.test, &conditional_expression.consequent, ctx) {
            let test_expr = preferred_test_expr(
                &conditional_expression.test,
                &conditional_expression.consequent,
            );
            let test_text = wrap_logical_operand(
                test_expr,
                ctx.source_range(test_expr.span()),
                LogicalOperator::Or,
            );
            let alternate_text = wrap_logical_operand(
                &conditional_expression.alternate,
                ctx.source_range(conditional_expression.alternate.span()),
                LogicalOperator::Or,
            );
            let span = conditional_expression.span;

            ctx.diagnostic_with_suggestion(
                prefer_logical_operator_over_ternary_diagnostic(span),
                |fixer| fixer.replace(span, format!("{test_text} || {alternate_text}")),
            );
            return;
        }

        // `!bar ? foo : bar` -> `bar || foo`
        if let Expression::UnaryExpression(unary_expression) = &conditional_expression.test
            && unary_expression.operator == UnaryOperator::LogicalNot
            && is_same_node(&unary_expression.argument, &conditional_expression.alternate, ctx)
        {
            let alternate_expr = preferred_alternate_expr(
                &conditional_expression.test,
                &conditional_expression.alternate,
                ctx,
            );
            let alternate_text = wrap_logical_operand(
                alternate_expr,
                ctx.source_range(alternate_expr.span()),
                LogicalOperator::Or,
            );
            let consequent_text = wrap_logical_operand(
                &conditional_expression.consequent,
                ctx.source_range(conditional_expression.consequent.span()),
                LogicalOperator::Or,
            );
            let span = conditional_expression.span;

            ctx.diagnostic_with_suggestion(
                prefer_logical_operator_over_ternary_diagnostic(span),
                |fixer| fixer.replace(span, format!("{alternate_text} || {consequent_text}")),
            );
        }
    }
}

fn report_nullish_ternary<'a>(
    node: &AstNode<'a>,
    conditional_expression: &ConditionalExpression<'a>,
    reference: &Expression<'a>,
    fallback: &Expression<'a>,
    ctx: &LintContext<'a>,
) {
    let span = conditional_expression.span;
    let diagnostic = prefer_nullish_coalescing_over_ternary_diagnostic(span);

    // The suggestion only keeps `reference` and `fallback`, so any other comment would be lost.
    let kept_spans = [reference.span(), fallback.span()];
    let would_remove_comments = ctx
        .comments_range(span.start..span.end)
        .any(|comment| !kept_spans.iter().any(|kept| kept.contains_inclusive(comment.span)));
    if would_remove_comments {
        ctx.diagnostic(diagnostic);
        return;
    }

    ctx.diagnostic_with_suggestion(diagnostic, |fixer| {
        let reference_text = wrap_logical_operand(
            reference,
            ctx.source_range(reference.span()),
            LogicalOperator::Coalesce,
        );
        let fallback_text = wrap_logical_operand(
            fallback,
            ctx.source_range(fallback.span()),
            LogicalOperator::Coalesce,
        );
        let mut text = format!("{reference_text} ?? {fallback_text}");
        if matches!(text.as_bytes().first(), Some(b'(' | b'[' | b'`' | b'+' | b'-' | b'/'))
            && could_be_asi_hazard(node, ctx)
        {
            text.insert(0, ';');
        }
        pad_fix_with_token_boundary(ctx.source_text(), span, &mut text);
        fixer.replace(span, text)
    });
}

struct NullishTest<'e, 'a> {
    reference: &'e Expression<'a>,
    is_true_when_nullish: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum NullishKind {
    Null,
    Undefined,
    Nullish,
}

/// Matches `foo == null`, `foo != undefined`, `foo === null || foo === undefined`
/// and `foo !== null && foo !== undefined`, in either operand order.
fn get_nullish_test<'e, 'a>(
    test: &'e Expression<'a>,
    ctx: &LintContext<'a>,
) -> Option<NullishTest<'e, 'a>> {
    if let Some((test, NullishKind::Nullish)) = get_nullish_binary_check(test, ctx) {
        return Some(test);
    }

    let Expression::LogicalExpression(logical_expr) = test.without_parentheses() else {
        return None;
    };
    let (left, left_kind) = get_nullish_binary_check(&logical_expr.left, ctx)?;
    let (right, right_kind) = get_nullish_binary_check(&logical_expr.right, ctx)?;

    let checks_null_and_undefined = matches!(
        (left_kind, right_kind),
        (NullishKind::Null, NullishKind::Undefined) | (NullishKind::Undefined, NullishKind::Null)
    );
    if !checks_null_and_undefined
        || left.is_true_when_nullish != right.is_true_when_nullish
        || !is_same_node(left.reference, right.reference, ctx)
        || !has_same_optional_chaining(left.reference, right.reference, ctx)
    {
        return None;
    }

    let expected_operator =
        if left.is_true_when_nullish { LogicalOperator::Or } else { LogicalOperator::And };
    (logical_expr.operator == expected_operator).then_some(left)
}

/// `is_same_node` treats `foo?.bar` and `foo.bar` as the same reference. That is fine
/// for the value branch, but not for the two halves of a combined check:
/// `foo?.bar === null || foo.bar === undefined` throws when `foo` is nullish,
/// while `foo?.bar ?? fallback` does not.
fn has_same_optional_chaining(left: &Expression, right: &Expression, ctx: &LintContext) -> bool {
    let left = left.get_inner_expression();
    let right = right.get_inner_expression();
    if !matches!(left, Expression::ChainExpression(_))
        && !matches!(right, Expression::ChainExpression(_))
    {
        return true;
    }
    ctx.source_range(left.span()) == ctx.source_range(right.span())
}

fn get_nullish_binary_check<'e, 'a>(
    expr: &'e Expression<'a>,
    ctx: &LintContext<'a>,
) -> Option<(NullishTest<'e, 'a>, NullishKind)> {
    let Expression::BinaryExpression(binary_expr) = expr.without_parentheses() else {
        return None;
    };
    let is_true_when_nullish = match binary_expr.operator {
        BinaryOperator::Equality | BinaryOperator::StrictEquality => true,
        BinaryOperator::Inequality | BinaryOperator::StrictInequality => false,
        _ => return None,
    };
    let (reference, literal_kind) = match (
        nullish_literal_kind(&binary_expr.left, ctx),
        nullish_literal_kind(&binary_expr.right, ctx),
    ) {
        (Some(kind), None) => (&binary_expr.right, kind),
        (None, Some(kind)) => (&binary_expr.left, kind),
        _ => return None,
    };
    let kind =
        if matches!(binary_expr.operator, BinaryOperator::Equality | BinaryOperator::Inequality) {
            NullishKind::Nullish
        } else {
            literal_kind
        };

    Some((NullishTest { reference, is_true_when_nullish }, kind))
}

fn nullish_literal_kind(expr: &Expression, ctx: &LintContext) -> Option<NullishKind> {
    match expr.without_parentheses() {
        Expression::NullLiteral(_) => Some(NullishKind::Null),
        // Skip a local binding named `undefined`, as in `const undefined = 0`.
        Expression::Identifier(ident)
            if ident.is_undefined() && ctx.is_reference_to_global_variable(ident) =>
        {
            Some(NullishKind::Undefined)
        }
        _ => None,
    }
}

fn preferred_test_expr<'a>(
    test: &'a Expression<'a>,
    consequent: &'a Expression<'a>,
) -> &'a Expression<'a> {
    if matches!(test, Expression::ParenthesizedExpression(_)) {
        return consequent.get_inner_expression();
    }

    test.get_inner_expression()
}

fn preferred_alternate_expr<'a>(
    test: &'a Expression<'a>,
    alternate: &'a Expression<'a>,
    ctx: &LintContext<'a>,
) -> &'a Expression<'a> {
    let Expression::UnaryExpression(outer_unary) = test else {
        return alternate;
    };
    if outer_unary.operator != UnaryOperator::LogicalNot {
        return alternate;
    }
    if !is_same_node(&outer_unary.argument, alternate, ctx) {
        return alternate;
    }
    let Expression::UnaryExpression(inner_unary) = &outer_unary.argument else {
        return alternate;
    };
    if inner_unary.operator != UnaryOperator::LogicalNot {
        return alternate;
    }

    &inner_unary.argument
}

fn wrap_logical_operand(expr: &Expression, text: &str, operator: LogicalOperator) -> String {
    if matches!(expr, Expression::ParenthesizedExpression(_)) {
        return text.to_string();
    }

    if needs_parentheses_as_logical_operand(expr, operator) {
        return format!("({text})");
    }

    text.to_string()
}

/// Whether `expr` needs parentheses when used as an operand of `operator`
/// (`||` or `??`).
///
/// Conditionals, arrow functions, assignments, `yield`, and sequences bind
/// looser than `||` and `??` (or cannot appear unparenthesized as their operand),
/// and `??` cannot mix with `||` or `&&` without parentheses.
fn needs_parentheses_as_logical_operand(expr: &Expression, operator: LogicalOperator) -> bool {
    match expr.without_parentheses() {
        Expression::ConditionalExpression(_)
        | Expression::ArrowFunctionExpression(_)
        | Expression::AssignmentExpression(_)
        | Expression::YieldExpression(_)
        | Expression::SequenceExpression(_) => true,
        Expression::LogicalExpression(logical_expr) => {
            logical_expr.operator.is_coalesce() != operator.is_coalesce()
        }
        _ => false,
    }
}

fn is_same_node(left: &Expression, right: &Expression, ctx: &LintContext) -> bool {
    if is_same_expression(left, right, ctx) {
        return true;
    }

    match (left, right) {
        (
            Expression::AwaitExpression(left_await_expr),
            Expression::AwaitExpression(right_await_expr),
        ) => return is_same_node(&left_await_expr.argument, &right_await_expr.argument, ctx),
        (
            Expression::LogicalExpression(left_await_expr),
            Expression::LogicalExpression(right_await_expr),
        ) => {
            return left_await_expr.operator == right_await_expr.operator
                && is_same_node(&left_await_expr.left, &right_await_expr.left, ctx)
                && is_same_node(&left_await_expr.right, &right_await_expr.right, ctx);
        }
        (
            Expression::UnaryExpression(left_await_expr),
            Expression::UnaryExpression(right_await_expr),
        ) => {
            return left_await_expr.operator == right_await_expr.operator
                && is_same_node(&left_await_expr.argument, &right_await_expr.argument, ctx);
        }
        (Expression::UpdateExpression(_), Expression::UpdateExpression(_)) => return false,
        (Expression::ParenthesizedExpression(left_paren_expr), _) => {
            return is_same_node(&left_paren_expr.expression, right, ctx);
        }
        (_, Expression::ParenthesizedExpression(right_paren_expr)) => {
            return is_same_node(left, &right_paren_expr.expression, ctx);
        }
        _ => {}
    }

    left.span().source_text(ctx.source_text()) == right.span().source_text(ctx.source_text())
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        "foo ? foo1 : bar;",
        "foo.bar ? foo.bar1 : foo.baz",
        "foo.bar ? foo1.bar : foo.baz",
        "++foo ? ++foo : bar;",
        "!!bar ? foo : bar;",
        "foo == null ? foo : bar;",
        "foo == undefined ? foo : bar;",
        "foo == null ? foo : foo.bar;",
        "foo == undefined ? foo : foo.bar;",
        "foo === null ? bar : foo;",
        "foo === undefined ? bar : foo;",
        "foo !== null ? foo : bar;",
        "foo !== undefined ? foo : bar;",
        "foo === null || bar === undefined ? baz : foo;",
        "foo !== null && bar !== undefined ? foo : baz;",
        "foo === null && foo === undefined ? bar : foo;",
        "foo !== null || foo !== undefined ? foo : bar;",
        "foo === null || foo === null ? bar : foo;",
        "foo == null || foo == undefined ? bar : foo;",
        "foo == bar ? baz : foo;",
        "const undefined = 0; foo == undefined ? bar : foo;",
        "const undefined = 0; foo === null || foo === undefined ? bar : foo;",
        "-foo == null ? bar : +foo;",
        "-foo ? +foo : bar;",
        "a && b ? a || b : c;",
        "foo?.bar === null || foo.bar === undefined ? baz : foo?.bar;",
        "foo.bar === null || foo?.bar === undefined ? baz : foo.bar;",
    ];

    let fail = vec![
        "foo ? foo : bar;",
        "foo.bar ? foo.bar : foo.baz",
        "foo?.bar ? foo.bar : baz",
        "foo?.bar ? foo?.bar : baz",
        "!bar ? foo : bar;",
        "!!bar ? foo : !bar;",
        "foo() ? foo() : bar",
        "foo ? foo : a && b",
        "foo ? foo : a || b",
        "foo ? foo : a ?? b",
        "a && b ? a && b : bar",
        "a || b ? a || b : bar",
        "a ?? b ? a ?? b : bar",
        "foo ? foo : await a",
        "await a ? await a : foo",
        "await a ? (await (a)) : (foo)",
        "(await a) ? await (a) : (foo)",
        "(await a) ? (await (a)) : (foo)",
        "const foo = [];
         !+a ? b : +a",
        "const foo = [];
         a && b ? a && b : 1",
        "foo ? foo : bar ? 1 : 2",
        "foo ? foo : () => {}",
        "foo ? foo : bar = baz",
        "function* g() { foo ? foo : yield bar; }",
        "!foo ? bar ? 1 : 2 : foo",
        "!foo ? () => bar : foo",
        "(foo = bar) ? foo = bar : baz",
        "(foo ? 1 : 2) ? foo ? 1 : 2 : bar",
        "foo == null ? bar : foo;",
        "foo == undefined ? bar : foo;",
        "null == foo ? bar : foo;",
        "undefined == foo ? bar : foo;",
        "foo != null ? foo : bar;",
        "null != foo ? foo : bar;",
        "foo != undefined ? foo : bar;",
        "undefined != foo ? foo : bar;",
        "foo === null || foo === undefined ? bar : foo;",
        "foo === undefined || foo === null ? bar : foo;",
        "foo === null || undefined === foo ? bar : foo;",
        "null === foo || undefined === foo ? bar : foo;",
        "foo !== null && foo !== undefined ? foo : bar;",
        "foo !== undefined && foo !== null ? foo : bar;",
        "foo !== null && undefined !== foo ? foo : bar;",
        "null !== foo && undefined !== foo ? foo : bar;",
        "foo.bar == null ? baz : foo.bar;",
        "foo?.bar === null || foo?.bar === undefined ? baz : foo?.bar;",
        "(foo == null) ? bar : foo;",
        "foo == null ? /* keep */ bar : foo;",
        "foo == null ? a || b : foo;",
        "(a || b) == null ? c : a || b;",
        "foo == null ? bar ? 1 : 2 : foo;",
        "foo == null ? () => bar : foo;",
        "function f() { return(foo == null) ? bar : foo }",
        "const foo = []
         null == (a, b) ? c : (a, b)",
    ];

    let fix = vec![
        ("foo ? foo : bar;", "foo || bar;"),
        ("foo.bar ? foo.bar : foo.baz", "foo.bar || foo.baz"),
        ("foo?.bar ? foo.bar : baz", "foo?.bar || baz"),
        ("foo?.bar ? foo?.bar : baz", "foo?.bar || baz"),
        ("!bar ? foo : bar;", "bar || foo;"),
        ("!!bar ? foo : !bar;", "bar || foo;"),
        ("foo() ? foo() : bar", "foo() || bar"),
        ("foo ? foo : a && b", "foo || a && b"),
        ("foo ? foo : a || b", "foo || a || b"),
        ("foo ? foo : a ?? b", "foo || (a ?? b)"),
        ("a && b ? a && b : bar", "a && b || bar"),
        ("a || b ? a || b : bar", "a || b || bar"),
        ("a ?? b ? a ?? b : bar", "(a ?? b) || bar"),
        ("foo ? foo : await a", "foo || await a"),
        ("await a ? await a : foo", "await a || foo"),
        ("await a ? (await (a)) : (foo)", "await a || (foo)"),
        ("(await a) ? await (a) : (foo)", "await (a) || (foo)"),
        ("(await a) ? (await (a)) : (foo)", "await (a) || (foo)"),
        ("foo ? foo : bar ? 1 : 2", "foo || (bar ? 1 : 2)"),
        ("foo ? foo : () => {}", "foo || (() => {})"),
        ("foo ? foo : bar = baz", "foo || (bar = baz)"),
        ("function* g() { foo ? foo : yield bar; }", "function* g() { foo || (yield bar); }"),
        ("!foo ? bar ? 1 : 2 : foo", "foo || (bar ? 1 : 2)"),
        ("!foo ? () => bar : foo", "foo || (() => bar)"),
        ("(foo = bar) ? foo = bar : baz", "(foo = bar) || baz"),
        ("(foo ? 1 : 2) ? foo ? 1 : 2 : bar", "(foo ? 1 : 2) || bar"),
        ("foo == null ? bar : foo;", "foo ?? bar;"),
        ("undefined == foo ? bar : foo;", "foo ?? bar;"),
        ("foo != null ? foo : bar;", "foo ?? bar;"),
        ("null != foo ? foo : bar;", "foo ?? bar;"),
        ("foo === null || foo === undefined ? bar : foo;", "foo ?? bar;"),
        ("null === foo || undefined === foo ? bar : foo;", "foo ?? bar;"),
        ("foo !== null && foo !== undefined ? foo : bar;", "foo ?? bar;"),
        ("foo.bar == null ? baz : foo.bar;", "foo.bar ?? baz;"),
        ("(foo == null) ? bar : foo;", "foo ?? bar;"),
        ("foo == null ? a || b : foo;", "foo ?? (a || b);"),
        ("(a || b) == null ? c : a || b;", "(a || b) ?? c;"),
        ("foo == null ? bar ? 1 : 2 : foo;", "foo ?? (bar ? 1 : 2);"),
        ("foo == null ? () => bar : foo;", "foo ?? (() => bar);"),
        ("const foo = []\n null == (a, b) ? c : (a, b)", "const foo = []\n ;(a, b) ?? c"),
        ("function f() { return(foo == null) ? bar : foo }", "function f() { return foo ?? bar }"),
        // should not get fixed
        ("foo == null ? /* keep */ bar : foo;", "foo == null ? /* keep */ bar : foo;"),
    ];

    Tester::new(
        PreferLogicalOperatorOverTernary::NAME,
        PreferLogicalOperatorOverTernary::PLUGIN,
        pass,
        fail,
    )
    .expect_fix(fix)
    .test_and_snapshot();
}
