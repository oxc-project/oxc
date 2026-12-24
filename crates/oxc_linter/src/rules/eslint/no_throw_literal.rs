use oxc_ast::{AstKind, ast::Expression};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};

use crate::{AstNode, ast_util::could_be_error, context::LintContext, rule::Rule};

fn no_throw_literal_diagnostic(span: Span, is_undef: bool) -> OxcDiagnostic {
    let message =
        if is_undef { "Do not throw undefined" } else { "Expected an error object to be thrown" };

    OxcDiagnostic::warn(message)
        .with_help("Throwing literals or non-Error objects is not recommended. Use an Error object instead.")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct NoThrowLiteral;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallows throwing literals or non-Error objects as exceptions.
    ///
    /// ::: warning
    /// This rule has been deprecated, please instead use [typescript/only-throw-error](https://oxc.rs/docs/guide/usage/linter/rules/typescript/only-throw-error.html).
    /// The TypeScript rule is more reliable than the JavaScript version, as it has less false positive, and can catch more cases.
    /// :::
    ///
    /// ### Why is this bad?
    ///
    /// It is considered good practice to only throw the Error object itself or an object using
    /// the Error object as base objects for user-defined exceptions. The fundamental benefit of
    /// Error objects is that they automatically keep track of where they were built and originated.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// throw "error";
    ///
    /// throw 0;
    ///
    /// throw undefined;
    ///
    /// throw null;
    ///
    /// var err = new Error();
    /// throw "an " + err;
    /// // err is recast to a string literal
    ///
    /// var err = new Error();
    /// throw `${err}`
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// throw new Error();
    ///
    /// throw new Error("error");
    ///
    /// var e = new Error("error");
    /// throw e;
    ///
    /// try {
    ///     throw new Error("error");
    /// } catch (e) {
    ///     throw e;
    /// }
    /// ```
    NoThrowLiteral,
    eslint,
    pedantic,
    conditional_suggestion,
    version = "0.9.10",
    short_description = "Disallow throwing literals or non-Error objects as exceptions.",
);

impl Rule for NoThrowLiteral {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::ThrowStatement(stmt) = node.kind() else {
            return;
        };

        let expr = &stmt.argument;

        match expr.get_inner_expression_in(ctx.row_context()) {
            Expression::StringLiteral(_) | Expression::TemplateLiteral(_) => {
                let span = expr.span();
                ctx.diagnostic_with_suggestion(no_throw_literal_diagnostic(span, false), |fixer| {
                    fixer.replace(
                        span,
                        format!("new Error({})", span.source_text(ctx.source_text())),
                    )
                });
            }
            Expression::Identifier(id)
                if id.is_undefined() && ctx.is_reference_to_global_variable(id) =>
            {
                ctx.diagnostic(no_throw_literal_diagnostic(expr.span(), true));
            }
            expr if !could_be_error(expr) => {
                ctx.diagnostic(no_throw_literal_diagnostic(expr.span(), false));
            }
            _ => {}
        }
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        "throw new Error();",
        "throw new Error('error');",
        "throw Error('error');",
        "var e = new Error(); throw e;",
        "function foo(undefined) { throw undefined; }",
        "try {throw new Error();} catch (e) {throw e;};",
        "throw a;",
        "throw Infinity;",
        "throw NaN;",
        "throw foo();",
        "throw new foo();",
        "throw foo.bar;",
        "throw foo[bar];",
        "class C { #field; foo() { throw foo.#field; } }", // { "ecmaVersion": 2022 },
        "throw foo = new Error();",
        "throw foo.bar ||= 'literal'",  // { "ecmaVersion": 2021 },
        "throw foo[bar] ??= 'literal'", // { "ecmaVersion": 2021 },
        "throw 1, 2, new Error();",
        "throw 'literal' && new Error();",
        "throw new Error() || 'literal';",
        "throw foo ? new Error() : 'literal';",
        "throw foo ? 'literal' : new Error();",
        "throw tag `${foo}`;", // { "ecmaVersion": 6 },
        "function* foo() { var index = 0; throw yield index++; }", // { "ecmaVersion": 6 },
        "async function foo() { throw await bar; }", // { "ecmaVersion": 8 },
        "throw obj?.foo",      // { "ecmaVersion": 2020 },
        "throw obj?.foo()",    // { "ecmaVersion": 2020 }
        "throw obj?.foo() as string",
        "throw obj?.foo() satisfies Direction",
        // ESLint considers any identifier capable of containing an Error.
        "const err = new Error(); throw err;",
        "let err: Error | null = null; err = new Error('My error'); throw err;",
        "let err: Error | null = null; throw err; err = new Error('My error');",
        "let err: Error | undefined; err = new Error('My error'); throw err;",
        "let err; err = new Error('My error'); throw err;",
        "declare let err: Error; throw err;",
        "let err: Error | undefined; if (err) { throw err; }",
        "let err: Error | undefined; throw err; err = new Error('My error');",
        "let err: Error | undefined; err = 'foo' as unknown as Error; throw err;",
        "let foo = 'foo'; throw foo;",
        "let foo = 'foo' as unknown as Error; throw foo;",
        "function foo() {}; throw foo;",
        "const foo = () => {}; throw foo;",
        "class Foo {}\nthrow Foo;",
        "function main(x) { throw x; }", // cannot determine type of x
        "function main(x: any) { throw x; }",
        "function main(x: TypeError) { throw x; }",
        "function main(x: number) { throw x; }",
        "function main(x: string) { throw x; }",
        "function main(x: string | number) { throw x; }",
        "async function json(stream) { try { } catch (_err) { const err = err; throw err; } }",
    ];

    let fail = vec![
        "throw 'error';",
        "throw 0;",
        "throw false;",
        "throw null;",
        "throw {};",
        "throw undefined;",
        "throw 'a' + 'b';",
        "var b = new Error(); throw 'a' + b;",
        "throw foo = 'error';",
        "throw foo += new Error();",
        "throw foo &= new Error();",
        "throw foo &&= 'literal'", // { "ecmaVersion": 2021 },
        "throw new Error(), 1, 2, 3;",
        "throw 'literal' && 'not an Error';",
        "throw foo && 'literal'",
        "throw foo ? 'not an Error' : 'literal';",
        "throw `${err}`;", // { "ecmaVersion": 6 }
        "throw 0 as number",
        "throw 'error' satisfies Error",
    ];

    let fix = vec![
        ("throw 'error';", "throw new Error('error');"),
        ("throw `${err}`;", "throw new Error(`${err}`);"),
        ("throw 'error' satisfies Error", "throw new Error('error' satisfies Error)"),
    ];

    Tester::new(NoThrowLiteral::NAME, NoThrowLiteral::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
