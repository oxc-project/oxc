use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{AssignmentExpression, Expression},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};

use crate::{
    AstNode,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

fn no_cond_assign_diagnostic(span: Span, mode: NoCondAssignConfig) -> OxcDiagnostic {
    OxcDiagnostic::warn("Expected a conditional expression and instead saw an assignment")
        .with_help(match mode {
            NoCondAssignConfig::ExceptParens => {
                "Consider wrapping the assignment in additional parentheses"
            }
            NoCondAssignConfig::Always => {
                "Move the assignment out of the condition or use a comparison"
            }
        })
        .with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct NoCondAssign(NoCondAssignConfig);

#[derive(Debug, Default, Clone, Copy, Eq, PartialEq, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum NoCondAssignConfig {
    /// Allow assignments in conditional expressions only if they are
    /// enclosed in parentheses.
    #[default]
    ExceptParens,
    /// Disallow all assignments in conditional expressions.
    Always,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallow assignment operators in conditional expressions.
    ///
    /// ### Why is this bad?
    ///
    /// In conditional statements, it is very easy to mistype a comparison
    /// operator (such as `==`) as an assignment operator (such as `=`).
    ///
    /// There are valid reasons to use assignment operators in conditional
    /// statements. However, it can be difficult to tell whether a specific
    /// assignment was intentional.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// <!-- oxfmt-ignore-start -->
    /// ```js
    /// // Check the user's job title
    /// if (user.jobTitle = "manager") {
    ///     // user.jobTitle is now incorrect
    /// }
    /// ```
    /// <!-- oxfmt-ignore-end -->
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// // Check the user's job title
    /// if (user.jobTitle === "manager") {
    ///     // correctly compared `jobTitle`
    /// }
    /// ```
    NoCondAssign,
    eslint,
    correctness,
    recommended,
    config = NoCondAssignConfig,
    version = "0.0.5",
    short_description = "Disallow assignment operators in conditional expressions.",
);

impl Rule for NoCondAssign {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::IfStatement(stmt) => self.check_expression(ctx, &stmt.test),
            AstKind::WhileStatement(stmt) => self.check_expression(ctx, &stmt.test),
            AstKind::DoWhileStatement(stmt) => self.check_expression(ctx, &stmt.test),
            AstKind::ForStatement(stmt) => {
                if let Some(expr) = &stmt.test {
                    self.check_expression(ctx, expr);
                }
            }
            AstKind::ConditionalExpression(expr) => {
                // A ternary test needs two pairs of parentheses to mark an intentional assignment.
                if let Expression::ParenthesizedExpression(paren) = &expr.test
                    && matches!(paren.expression, Expression::ParenthesizedExpression(_))
                {
                    return;
                }
                self.check_expression(ctx, expr.test.get_inner_expression());
            }
            AstKind::AssignmentExpression(expr) if self.0 == NoCondAssignConfig::Always => {
                let assignment_span = node.span();
                for ancestor in ctx.nodes().ancestors(node.id()) {
                    let Some(conditional_span) = (match ancestor.kind() {
                        AstKind::IfStatement(if_stmt) => Some(if_stmt.test.span()),
                        AstKind::WhileStatement(while_stmt) => Some(while_stmt.test.span()),
                        AstKind::DoWhileStatement(do_while_stmt) => Some(do_while_stmt.test.span()),
                        AstKind::ForStatement(for_stmt) => {
                            for_stmt.test.as_ref().map(GetSpan::span)
                        }
                        AstKind::ConditionalExpression(cond_expr) => Some(cond_expr.test.span()),
                        AstKind::Function(_)
                        | AstKind::ArrowFunctionExpression(_)
                        | AstKind::Program(_) => break,
                        _ => None,
                    }) else {
                        continue;
                    };

                    // Only report the diagnostic if the assignment is in a span where it should
                    // not be. For example, report `if (a = b) { ... }`, not `if (...) { a = b }`.
                    if conditional_span.contains_inclusive(assignment_span) {
                        self.emit_diagnostic(ctx, expr);
                        return;
                    }
                }
            }
            _ => {}
        }
    }
}

impl NoCondAssign {
    #[expect(clippy::cast_possible_truncation)]
    fn emit_diagnostic(&self, ctx: &LintContext<'_>, expr: &AssignmentExpression<'_>) {
        let operator = expr.operator.as_str();
        let mut operator_span = Span::new(expr.left.span().end, expr.right.span().start);
        let start = ctx
            .find_next_token_within(operator_span.start, operator_span.end, operator)
            .expect("assignment expression operands must contain the assignment operator token");
        operator_span.start += start;
        operator_span.end = operator_span.start + operator.len() as u32;

        ctx.diagnostic(no_cond_assign_diagnostic(operator_span, self.0));
    }

    fn check_expression(&self, ctx: &LintContext<'_>, expr: &Expression<'_>) {
        if self.0 == NoCondAssignConfig::ExceptParens
            && let Expression::AssignmentExpression(expr) = expr
        {
            self.emit_diagnostic(ctx, expr);
        }
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("var x = 0; if (x == 0) { var b = 1; }", None),
        ("var x = 0; if (x == 0) { var b = 1; }", Some(serde_json::json!(["always"]))),
        ("var x = 5; while (x < 5) { x = x + 1; }", None),
        ("if ((someNode = someNode.parentNode) !== null) { }", None),
        (
            "if ((someNode = someNode.parentNode) !== null) { }",
            Some(serde_json::json!(["except-parens"])),
        ),
        ("if ((a = b));", None),
        ("while ((a = b));", None),
        ("do {} while ((a = b));", None),
        ("for (;(a = b););", None),
        ("for (;;) {}", None),
        ("if (someNode || (someNode = parentNode)) { }", None),
        ("while (someNode || (someNode = parentNode)) { }", None),
        ("do { } while (someNode || (someNode = parentNode));", None),
        ("for (;someNode || (someNode = parentNode););", None),
        (
            "if ((function(node) { return node = parentNode; })(someNode)) { }",
            Some(serde_json::json!(["except-parens"])),
        ),
        (
            "if ((function(node) { return node = parentNode; })(someNode)) { }",
            Some(serde_json::json!(["always"])),
        ),
        (
            "if ((node => node = parentNode)(someNode)) { }",
            Some(serde_json::json!(["except-parens"])),
        ),
        ("if ((node => node = parentNode)(someNode)) { }", Some(serde_json::json!(["always"]))),
        (
            "if (function(node) { return node = parentNode; }) { }",
            Some(serde_json::json!(["except-parens"])),
        ),
        (
            "if (function(node) { return node = parentNode; }) { }",
            Some(serde_json::json!(["always"])),
        ),
        ("x = 0;", Some(serde_json::json!(["always"]))),
        ("var x; var b = (x === 0) ? 1 : 0;", None),
        ("switch (foo) { case a = b: bar(); }", Some(serde_json::json!(["except-parens"]))),
        ("switch (foo) { case a = b: bar(); }", Some(serde_json::json!(["always"]))),
        ("switch (foo) { case baz + (a = b): bar(); }", Some(serde_json::json!(["always"]))),
        // not in condition
        ("if (obj.key) { (obj.key=false) }", Some(serde_json::json!(["always"]))),
        ("for (;;) { (obj.key=false) }", Some(serde_json::json!(["always"]))),
        ("while (obj.key) { (obj.key=false) }", Some(serde_json::json!(["always"]))),
        ("do { (obj.key=false) } while (obj.key)", Some(serde_json::json!(["always"]))),
        // https://github.com/oxc-project/oxc/issues/6656
        (
            "
            if (['a', 'b', 'c', 'd'].includes(value)) newValue = value;
            else newValue = 'default';
            ",
            Some(serde_json::json!(["always"])),
        ),
        ("while(true) newValue = value;", Some(serde_json::json!(["always"]))),
        (
            "
            for(;;) newValue = value;
            ",
            Some(serde_json::json!(["always"])),
        ),
        ("for (; (typeof l === 'undefined' ? (l = 0) : l); i++) { }", None),
        ("for (x = 0;x<10;x++) { x = 0 }", None),
        ("for (x = 0;x<10;(x = x + 1)) { x = 0 }", None),
        ("const nums = [1,2,3]; for(let i = 0; i < nums.length; i += 1) { dosomething(); }", None),
        (
            "for (let i = 0; i < nums.length; i += 1) { dosomething();}",
            Some(serde_json::json!(["always"])),
        ),
        ("let a = 1; a = a ? (a += 5) : 1;", Some(serde_json::json!(["always"]))),
        ("const result = ((x = y)) ? a : b;", None),
        ("((x = y)) ? a : b;", Some(serde_json::json!(["except-parens"]))),
    ];

    let fail = vec![
        ("var x; if (x = 0) { var b = 1; }", None),
        ("var x; while (x = 0) { var b = 1; }", None),
        ("var x = 0, y; do { y = x; } while (x = x + 1);", None),
        ("var x; for(; x+=1 ;){};", None),
        ("var x; if ((x) = (0));", None),
        ("if (someNode || (someNode = parentNode)) { }", Some(serde_json::json!(["always"]))),
        ("while (someNode || (someNode = parentNode)) { }", Some(serde_json::json!(["always"]))),
        (
            "do { } while (someNode || (someNode = parentNode));",
            Some(serde_json::json!(["always"])),
        ),
        (
            "for (; (typeof l === 'undefined' ? (l = 0) : l); i++) { }",
            Some(serde_json::json!(["always"])),
        ),
        ("if (x = 0) { }", Some(serde_json::json!(["always"]))),
        ("while (x = 0) { }", Some(serde_json::json!(["always"]))),
        ("do { } while (x = x + 1);", Some(serde_json::json!(["always"]))),
        ("for(; x = y; ) { }", Some(serde_json::json!(["always"]))),
        ("if ((x = 0)) { }", Some(serde_json::json!(["always"]))),
        ("while ((x = 0)) { }", Some(serde_json::json!(["always"]))),
        ("do { } while ((x = x + 1));", Some(serde_json::json!(["always"]))),
        ("for(; (x = y); ) { }", Some(serde_json::json!(["always"]))),
        ("var x; var b = (x = 0) ? 1 : 0;", None),
        ("var x; var b = x && (y = 0) ? 1 : 0;", Some(serde_json::json!(["always"]))),
        ("(((3496.29)).bkufyydt = 2e308) ? foo : bar;", None),
        // the `=` inside the comment is not the operator
        ("while (a /* = */ = b) {}", Some(serde_json::json!(["always"]))),
        ("((x = y)) ? a : b;", Some(serde_json::json!(["always"]))),
        ("if ((x = (y = z))) {}", Some(serde_json::json!(["always"]))),
        ("if (class { static { { x = 1; } } }) {}", Some(serde_json::json!(["always"]))),
    ];

    Tester::new(NoCondAssign::NAME, NoCondAssign::PLUGIN, pass, fail).test_and_snapshot();
}
