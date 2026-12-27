use std::fmt::Debug;

use oxc_ast::AstKind;
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_syntax::operator::BinaryOperator;

use crate::{AstNode, context::LintContext, rule::Rule};

fn no_eq_null_diagnostic(span: Span, suggested_operator: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn("Do not use `null` comparisons without type-checking operators.")
        .with_help(format!("Use '{suggested_operator}' to compare with null"))
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct NoEqNull;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallow `null` comparisons without type-checking operators.
    ///
    /// ### Why is this bad?
    ///
    /// Comparing to `null` without a type-checking operator (`==` or `!=`), can
    /// have unintended results as the comparison will evaluate to `true` when
    /// comparing to not just a `null`, but also an `undefined` value.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// if (foo == null) {
    ///     bar();
    /// }
    /// if (baz != null) {
    ///     bar();
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// if (foo === null) {
    ///     bar();
    /// }
    ///
    /// if (baz !== null) {
    ///     bar();
    /// }
    ///
    /// if (bang === undefined) {
    ///     bar();
    /// }
    /// ```
    NoEqNull,
    eslint,
    restriction,
    fix_dangerous,
    version = "0.2.14",
    short_description = "Disallow `null` comparisons without type-checking operators.",
);

impl Rule for NoEqNull {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        if let AstKind::BinaryExpression(binary_expression) = node.kind() {
            let bad_operator = matches!(
                binary_expression.operator,
                BinaryOperator::Equality | BinaryOperator::Inequality
            );

            if binary_expression.right.is_literal()
                & binary_expression.right.is_null()
                & bad_operator
                | binary_expression.left.is_literal()
                    & binary_expression.left.is_null()
                    & bad_operator
            {
                let suggested_operator = if binary_expression.operator == BinaryOperator::Equality {
                    "==="
                } else {
                    "!=="
                };
                let operator = binary_expression.operator.as_str();
                let left_end = binary_expression.left.span().end;
                let right_start = binary_expression.right.span().start;
                ctx.diagnostic_with_dangerous_fix(
                    no_eq_null_diagnostic(binary_expression.span, suggested_operator),
                    |fixer| {
                        let Some(offset) =
                            fixer.find_next_token_within(left_end, right_start, operator)
                        else {
                            return fixer.noop();
                        };
                        let start = left_end + offset;
                        #[expect(clippy::cast_possible_truncation)]
                        let end = start + operator.len() as u32;
                        fixer.replace(Span::new(start, end), suggested_operator)
                    },
                );
            }
        }
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec!["if (x === null) { }", "if (null === f()) { }"];

    let fail = vec!["if (x == null) { }", "if (x != null) { }", "do {} while (null == x)"];

    let fix = vec![
        ("if (x == null) { }", "if (x === null) { }"),
        ("if (x != null) { }", "if (x !== null) { }"),
        ("do {} while (null == x)", "do {} while (null === x)"),
        (
            "if (value == // undefined when the key is missing\nnull) { }",
            "if (value === // undefined when the key is missing\nnull) { }",
        ),
        ("if (value /* a */ != null) { }", "if (value /* a */ !== null) { }"),
    ];

    Tester::new(NoEqNull::NAME, NoEqNull::PLUGIN, pass, fail).expect_fix(fix).test_and_snapshot();
}
