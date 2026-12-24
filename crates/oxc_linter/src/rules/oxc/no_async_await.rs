use oxc_ast::AstKind;
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};

use crate::{AstNode, context::LintContext, rule::Rule};

fn no_async_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("async is not allowed")
        .with_help("Remove the `async` keyword")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct NoAsyncAwait;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallows the use of `async`/`await`.
    ///
    /// This rule should generally not be used in modern JavaScript/TypeScript
    /// codebases without good reason.
    ///
    /// ### Why is this bad?
    ///
    /// This rule is useful for environments that don't support `async`/`await` syntax,
    /// or when you want to enforce the use of promises or other asynchronous
    /// patterns instead. It can also be used to maintain consistency in codebases
    /// that use alternative async patterns.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// async function foo() {
    ///    await bar();
    ///    return baz();
    /// }
    /// ```
    NoAsyncAwait,
    oxc,
    restriction,
    version = "0.4.2",
    short_description = "Disallows the use of `async`/`await`.",
);

impl Rule for NoAsyncAwait {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::Function(func_decl) if func_decl.r#async => {
                let parent_kind = ctx.nodes().parent_kind(node.id());
                let async_span = match &func_decl.id {
                    // named function like `async function run() {}`
                    Some(id) => Span::new(func_decl.span.start, id.span.end),
                    // anonymous function like `async function() {}`
                    None => match parent_kind {
                        // Actually part of a method definition like:
                        // ```
                        // class Foo {
                        //     async bar() {}
                        // }
                        // ```
                        AstKind::MethodDefinition(method_def) => Span::new(
                            method_def.span.start,
                            method_def.key.span_in(ctx.row_context()).start,
                        ),
                        // The function is part of an object property like:
                        // ```
                        // const obj = {
                        //     async foo() {}
                        // };
                        // ```
                        AstKind::ObjectMethodProperty(obj_prop) => Span::new(
                            obj_prop.span.start,
                            obj_prop.key.span_in(ctx.row_context()).start,
                        ),
                        _ => func_decl.span,
                    },
                };
                report_on_async_span(async_span, ctx);
            }
            AstKind::ArrowFunctionExpression(arrow_expr) if arrow_expr.r#async => {
                let async_span = Span::new(
                    arrow_expr.span.start,
                    ctx.row_context().read(&arrow_expr.params).span.start,
                );
                report_on_async_span(async_span, ctx);
            }
            _ => {}
        }
    }
}

/// "async".len()
const ASYNC_LEN: u32 = 5;

fn report_on_async_span(async_span: Span, ctx: &LintContext<'_>) {
    // find the `async` keyword within the span and report on it
    let Some(async_keyword_offset) =
        ctx.find_next_token_within(async_span.start, async_span.end, "async")
    else {
        return;
    };
    let async_keyword_span = Span::sized(async_span.start + async_keyword_offset, ASYNC_LEN);
    ctx.diagnostic(no_async_diagnostic(async_keyword_span));
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        "function foo () {}",
        "const foo = () => {}",
        "function foo () { return bar(); }",
        "class Foo { foo() {} }",
        "class async { }",
        "const async = {};",
        "class async { async() { async(); } }",
        "function /* async */ foo() {}",
        "function async() {}",
    ];

    let fail = vec![
        "async function foo() {}",
        "const foo = async () => {}",
        "async () => {}",
        "const test = async () => {};",
        "
            const test = {
                async test() {}
            };
        ",
        "
        class Foo {
            async foo() {}
        }
        ",
        "
        class Foo {
            public async foo() {}
        }
        ",
        "
        const obj = {
            async foo() {}
        }
        ",
        "
        class async {
            async async() {
                async();
            }
        }
        ",
        "
        class async {
            async async() {
                function async() {
                    const async = {
                        async: async () => {},
                    }
                }
            }
        }
        ",
        "/* async */ async function foo() {}",
        "class Foo { /* async */ async bar() {} }",
    ];

    Tester::new(NoAsyncAwait::NAME, NoAsyncAwait::PLUGIN, pass, fail).test_and_snapshot();
}
