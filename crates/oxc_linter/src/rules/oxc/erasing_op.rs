// Based on https://github.com/rust-lang/rust-clippy//blob/00e9372987755dece96561ef2eef0785c8742e55/clippy_lints/src/operators/erasing_op.rs
use oxc_ast::{
    AstKind,
    ast::{BinaryExpression, Expression},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;
use oxc_syntax::operator::BinaryOperator;

use crate::{AstNode, context::LintContext, rule::Rule};

fn erasing_op_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Unexpected erasing operation. This expression will always evaluate to zero.")
        .with_help("This is most likely not the intended outcome. Consider removing the operation, or directly assigning zero to the variable")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct ErasingOp;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Checks for erasing operations, e.g., `x * 0`.
    ///
    /// Based on https://rust-lang.github.io/rust-clippy/master/#/erasing_op
    ///
    /// ### Why is this bad?
    ///
    /// The whole expression can be replaced by zero. This is most likely not the intended outcome and should probably be corrected.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// let x = 1;
    /// let y = x * 0;
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// let x = 1;
    /// let y = 0;
    /// ```
    ErasingOp,
    oxc,
    correctness,
    recommended,
    dangerous_fix,
    version = "0.1.1",
    short_description = "Checks for erasing operations, e.g., `x * 0`.",
);

impl Rule for ErasingOp {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::BinaryExpression(binary_expression) = node.kind() else {
            return;
        };

        match binary_expression.operator {
            BinaryOperator::Multiplication | BinaryOperator::BitwiseAnd => {
                check_op(binary_expression, &binary_expression.left, ctx);
                check_op(binary_expression, &binary_expression.right, ctx);
            }
            BinaryOperator::Division => {
                if binary_expression.right.get_inner_expression_in(ctx.row_context()).is_number_0()
                {
                    return;
                }
                check_op(binary_expression, &binary_expression.left, ctx);
            }
            _ => (),
        }
    }
}

fn check_op<'a, 'b>(
    binary_expression: &'b BinaryExpression<'a>,
    op: &'b Expression<'a>,
    ctx: &LintContext<'a>,
) {
    if op.get_inner_expression_in(ctx.row_context()).is_number_0() {
        ctx.diagnostic_with_dangerous_fix(erasing_op_diagnostic(binary_expression.span), |fixer| {
            fixer.replace(binary_expression.span, "0")
        });
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        "x * 1;",
        "x * 1e-320;",
        "1 * x;",
        "5 & x;",
        "x / 1;",
        "1 / x;",
        "x / 0;",
        "0 / 0;", // The result of division by zero is `NaN`, not zero.
        "0n & x;",
        "x * 0n;",
        "x | 0;",
        "x ^ 0;",
        "x % 0;",
        "x ** 0;",
        "x / (0 as number);",
    ];

    let fail = vec![
        "x * 0;",
        "0 * x;",
        "0 & x;",
        "x & 0;",
        "0 / x;",
        "0.0 * x;",
        "x + y * 0;",
        "(x + y) * 0;",
        "foo() * 0;",
        "-3 * 0;",
        "0 / -3;",
        "(x as string) * 0;",
        "x! & 0;",
        "x! & (0 as number);",
        "(0 as number) / x;",
    ];

    let fix = vec![
        ("x * 0;", "0;"),
        ("0 * x;", "0;"),
        ("x & 0;", "0;"),
        ("0 & x;", "0;"),
        ("0 / 5;", "0;"),
    ];

    Tester::new(ErasingOp::NAME, ErasingOp::PLUGIN, pass, fail).expect_fix(fix).test_and_snapshot();
}
