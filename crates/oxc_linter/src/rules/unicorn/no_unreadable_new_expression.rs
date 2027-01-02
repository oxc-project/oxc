use oxc_ast::{AstKind, MemberExpressionKind, ast::Expression};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};

use crate::{AstNode, context::LintContext, rule::Rule};

fn member_access_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Do not access members directly from a `new` expression.")
        .with_help("Assign the `new` expression to a variable first, then access its members.")
        .with_label(span)
}

fn complex_constructor_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Do not use a complex expression as a constructor.")
        .with_help("Assign the constructor to a variable first, then call `new` on it.")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct NoUnreadableNewExpression;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallow accessing members directly on a `new` expression and using complex expressions as constructors.
    ///
    /// ### Why is this bad?
    ///
    /// `new` is unusually precedence-sensitive: `new` _with_ an argument list and `new` _without_ one parse at [different levels](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence), so a pair of parentheses can change the meaning.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// const bar = new Foo().getBar();
    ///
    /// const bar = new (foo().Bar)();
    ///
    /// const Bar = new Foo().Bar;
    ///
    /// const key = 'Bar';
    /// const bar = new foo[key]();
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// const foo = new Foo();
    /// const bar = foo.getBar();
    ///
    /// const { Bar } = foo();
    /// const bar = new Bar();
    ///
    /// const foo = new Foo();
    /// const Bar = foo.Bar;
    ///
    /// const key = 'Bar';
    /// const Bar = foo[key];
    /// const bar = new Bar();
    ///
    /// const bar = new foo.Bar();
    /// ```
    NoUnreadableNewExpression,
    unicorn,
    pedantic,
    version = "next",
    short_description = "Disallow accessing members directly on a `new` expression and using complex expressions as constructors.",
);

impl Rule for NoUnreadableNewExpression {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            member_expr if member_expr.is_member_expression_kind() => {
                let Some(member_expr_kind) = member_expr.as_member_expression_kind() else {
                    return;
                };

                let Expression::NewExpression(_) = member_expr_kind.object().get_inner_expression()
                else {
                    return;
                };

                let span = match member_expr_kind {
                    MemberExpressionKind::Static(expr) => expr.property.span,
                    MemberExpressionKind::Computed(expr) => expr.expression.span(),
                    MemberExpressionKind::PrivateField(expr) => expr.field.span,
                };

                ctx.diagnostic(member_access_diagnostic(span));
            }
            AstKind::NewExpression(new_expr) => {
                if is_simple_constructor(&new_expr.callee) {
                    return;
                }

                ctx.diagnostic(complex_constructor_diagnostic(
                    new_expr.callee.without_parentheses().span(),
                ));
            }
            _ => {}
        }
    }
}

fn is_simple_constructor(expr: &Expression) -> bool {
    match expr.without_parentheses() {
        Expression::Identifier(_) => true,
        Expression::StaticMemberExpression(static_member_expr) => {
            is_simple_constructor(&static_member_expr.object)
        }
        _ => false,
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        "const foo = new Foo();",
        "const foo = new Foo;",
        "const foo = new Foo(bar);",
        "const foo = new Foo(...bar);",
        "const foo = new Foo.Bar;",
        "const bar = new foo.Bar();",
        "const bar = new foo.bar.Baz();",
        r#"const formatter = new Intl.ListFormat("en-US", {type: "disjunction"});"#,
        "const foo = Foo().Bar;",
        "const foo = Foo().Bar();",
        "const foo = Foo.Bar();",
        "const foo = new Foo(); foo.getBar();",
        "const foo = new Foo(); const Bar = foo.Bar;",
        "const {Bar} = foo; const bar = new Bar();",
        "const Bar = foo.Bar; const bar = new Bar();",
        "const bar = Foo ? new Foo() : foo.Bar;",
        "const foo = new Foo<Type>();",
        "const foo = new Foo<Type>;",
    ];

    let fail = vec![
        "const bar = new Foo().getBar();",
        "const bar = (new Foo()).getBar();",
        "const Bar = new Foo().Bar;",
        "const Bar = (new Foo()).Bar;",
        "const Bar = (new Foo).Bar;",
        "const Bar = new Foo()[Bar];",
        "const Bar = (new Foo())[Bar];",
        "const bar = (new Foo)?.getBar();",
        "const baz = new Foo().bar.baz;",
        "new Foo().bar`x`;",
        "const Bar = new (Foo().Bar);",
        "const bar = new foo[Bar]();",
        "const bar = (new foo).Bar();",
        "const bar = new foo().Bar();",
        "const bar = new (foo().Bar)();",
        "const bar = new (foo())();",
        "const bar = new (foo ? Foo : Bar)();",
        "const bar = new class {}();",
        "const timestamp = new Date().getTime();",
        r#"const formatted = new Intl.ListFormat("en-US", {type: "disjunction"}).format(words);"#,
        "const foo = new (Foo as typeof Bar)();",
        "const bar = (new Foo<Type>()).bar;",
        // Additional tests
        "const foo = new Foo().#bar;",
        // Note: This behavior differs to `eslint-plugin-unicorn(no-unreadable-new-expression)` as it "passes" there.
        "const foo = (new Foo() as Bar).baz",
    ];

    Tester::new(NoUnreadableNewExpression::NAME, NoUnreadableNewExpression::PLUGIN, pass, fail)
        .test_and_snapshot();
}
