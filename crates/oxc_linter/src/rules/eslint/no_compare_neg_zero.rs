use oxc_ast::{AstKind, ast::Expression};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_str::static_ident;
use oxc_syntax::operator::{BinaryOperator, UnaryOperator};

use crate::{AstNode, ast_util::iter_outer_expressions, context::LintContext, rule::Rule};

fn no_compare_neg_zero_diagnostic(operator: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Do not use the {operator} operator to compare against -0."))
        .with_help("Use Object.is(x, -0) to test equality with -0 and use 0 for other cases")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct NoCompareNegZero;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallow comparing against `-0`
    ///
    /// ### Why is this bad?
    ///
    /// The rule should warn against code that tries to compare against `-0`,
    /// since that will not work as intended. That is, code like `x === -0` will
    /// pass for both `+0` and `-0`. The author probably intended `Object.is(x, -0)`.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// if (x === -0) {
    ///     // doSomething()...
    /// }
    /// ```
    ///
    /// ```javascript
    /// if (-0 > x) {
    ///     // doSomething()...
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// if (x === 0) {
    ///     // doSomething()...
    /// }
    /// ```
    ///
    /// ```javascript
    /// if (Object.is(x, -0)) {
    ///     // doSomething()...
    /// }
    /// ```
    ///
    /// ```javascript
    /// if (0 > x) {
    ///     // doSomething()...
    /// }
    /// ```
    NoCompareNegZero,
    eslint,
    correctness,
    recommended,
    conditional_fix_suggestion,
    version = "0.0.3",
    short_description = "Disallow comparing against `-0`",
);

impl Rule for NoCompareNegZero {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::UnaryExpression(unary) = node.kind() else {
            return;
        };
        if unary.operator != UnaryOperator::UnaryNegation {
            return;
        }
        let Some(AstKind::BinaryExpression(expr)) =
            iter_outer_expressions(ctx.nodes(), node.id()).next()
        else {
            return;
        };
        if Self::should_check(expr.operator) {
            let op = expr.operator.as_str();
            let is_left_neg_zero = is_neg_zero(&expr.left);
            let is_right_neg_zero = is_neg_zero(&expr.right);
            if is_left_neg_zero || is_right_neg_zero {
                let neg_zero = if is_left_neg_zero {
                    expr.left.get_inner_expression_in(ctx.row_context())
                } else {
                    expr.right.get_inner_expression_in(ctx.row_context())
                };
                // When both operands are negative zero, report only from the left operand.
                if neg_zero.span() != unary.span {
                    return;
                }
                let can_use_object_is = expr.operator == BinaryOperator::StrictEquality
                    && !ctx.has_comments_between(expr.span)
                    && ctx
                        .scoping()
                        .find_binding(node.scope_id(), static_ident!("Object"))
                        .is_none();
                if can_use_object_is {
                    ctx.diagnostic_with_suggestion(
                        no_compare_neg_zero_diagnostic(op, expr.span),
                        |fixer| {
                            // replace `x === -0` with `Object.is(x, -0)`
                            let value = if is_left_neg_zero {
                                ctx.source_range(expr.right.span())
                            } else {
                                ctx.source_range(expr.left.span())
                            };
                            fixer.replace(expr.span, format!("Object.is({value}, -0)"))
                        },
                    );
                } else {
                    // <https://tc39.es/ecma262/#%E2%84%9D>
                    // <https://tc39.es/ecma262/#sec-numeric-types-number-lessThan>
                    // The mathematical value of +0𝔽 and -0𝔽 is the mathematical value 0.
                    // It's safe to replace -0 with 0
                    ctx.diagnostic_with_fix(
                        no_compare_neg_zero_diagnostic(op, expr.span),
                        |fixer| {
                            let start = neg_zero.span().start;
                            let span = Span::new(start, start + 1);
                            fixer.delete(&span)
                        },
                    );
                }
            }
        }
    }
}

impl NoCompareNegZero {
    fn should_check(operator: BinaryOperator) -> bool {
        operator.is_compare() || operator.is_equality()
    }
}

fn is_neg_zero(expr: &Expression) -> bool {
    let Expression::UnaryExpression(unary) = expr.get_inner_expression() else {
        return false;
    };
    if unary.operator != UnaryOperator::UnaryNegation {
        return false;
    }
    match unary.argument.without_parentheses() {
        Expression::NumericLiteral(number) => number.value == 0.0,
        _ => false,
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("x === 0", None),
        ("0 === x", None),
        ("x == 0", None),
        ("0 == x", None),
        ("x === '0'", None),
        ("'0' === x", None),
        ("x == '0'", None),
        ("'0' == x", None),
        ("x === '-0'", None),
        ("'-0' === x", None),
        ("x == '-0'", None),
        ("'-0' == x", None),
        ("x === -1", None),
        ("-1 === x", None),
        ("x < 0", None),
        ("0 < x", None),
        ("x <= 0", None),
        ("0 <= x", None),
        ("x > 0", None),
        ("0 > x", None),
        ("x >= 0", None),
        ("0 >= x", None),
        ("x != 0", None),
        ("0 != x", None),
        ("x !== 0", None),
        ("0 !== x", None),
        ("Object.is(x, -0)", None),
        ("x === -(-0)", None),
        ("-0 + x", None),
        // BigInt has only one zero value, so there is no negative zero to distinguish.
        ("x === -0n", None),
        ("-0n === x", None),
        ("x !== -0n", None),
        ("-0n !== x", None),
        ("x == -0n", None),
        ("-0n == x", None),
        ("x != -0n", None),
        ("-0n != x", None),
        ("x < -0n", None),
        ("-0n < x", None),
        ("x <= -0n", None),
        ("-0n <= x", None),
        ("x > -0n", None),
        ("-0n > x", None),
        ("x >= -0n", None),
        ("-0n >= x", None),
        ("0n === -0n", None),
        ("-0n === -0n", None),
        ("-0n <= -0n", None),
        ("x <= (-0n)", None),
        ("x === -0x0n", None),
        ("x === (-0n as bigint)", None),
    ];

    let fail = vec![
        ("x === -0", None),
        ("-0 === x", None),
        ("x == -0", None),
        ("-0 == x", None),
        ("x > -0", None),
        ("-0 > x", None),
        ("x >= -0", None),
        ("-0 >= x", None),
        ("x < -0", None),
        ("-0 < x", None),
        ("x <= -0", None),
        ("-0 <= x", None),
        ("-0n === -0", None),
        ("-0 === -0n", None),
        ("-0 === -0", None),
        ("(-0 as number) < (-0 satisfies number)", None),
        ("x === -(0)", None),
        ("function isZero(Object, x) { return x === -0; }", None),
        ("x /* signed zero */ === -0", None),
    ];

    let fix = vec![
        ("x === -0", "Object.is(x, -0)", None),
        ("-0 === x", "Object.is(x, -0)", None),
        ("x == -0", "x == 0", None),
        ("-0 == x", "0 == x", None),
        ("x > -0", "x > 0", None),
        ("-0 > x", "0 > x", None),
        ("x >= -0", "x >= 0", None),
        ("-0 >= x", "0 >= x", None),
        ("x < -0", "x < 0", None),
        ("-0 < x", "0 < x", None),
        ("x <= -0", "x <= 0", None),
        ("-0 <= x", "0 <= x", None),
        ("x > (-0)", "x > (0)", None),
        ("(-0) > x", "(0) > x", None),
        ("x > (-0 as number)", "x > (0 as number)", None),
        ("(-0 satisfies number) > x", "(0 satisfies number) > x", None),
        ("-0 === -0", "Object.is(-0, -0)", None),
        ("-0n === -0", "Object.is(-0n, -0)", None),
        ("-0 === -0n", "Object.is(-0n, -0)", None),
        ("0n === -0", "Object.is(0n, -0)", None),
        ("-0n <= -0", "-0n <= 0", None),
        ("-0 <= -0n", "0 <= -0n", None),
        ("-0 < -0", "0 < -0", None),
        ("-1 > -0", "-1 > 0", None),
        ("(-0 as number) < (-0 satisfies number)", "(0 as number) < (-0 satisfies number)", None),
        ("x === -(0)", "Object.is(x, -0)", None),
        ("x > -(0)", "x > (0)", None),
        (
            "function isZero(Object, x) { return x === -0; }",
            "function isZero(Object, x) { return x === 0; }",
            None,
        ),
        ("x /* signed zero */ === -0", "x /* signed zero */ === 0", None),
    ];

    Tester::new(NoCompareNegZero::NAME, NoCompareNegZero::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
