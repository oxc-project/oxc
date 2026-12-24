use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use oxc_allocator::ArenaRow;
use oxc_ast::{
    AstKind,
    ast::{Argument, CallExpression, Expression, FormalParameters},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};

use crate::{
    AstNode,
    ast_util::{could_be_error, is_method_call_in, outermost_paren_parent},
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

fn prefer_promise_reject_errors_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Expected the Promise rejection reason to be an Error")
        .with_help("Only pass an Error object to the reject() function for user-defined errors in Promises.")
        .with_label(span)
}

#[derive(Debug, Default, Clone, JsonSchema, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct PreferPromiseRejectErrors {
    /// Whether to allow calls to `Promise.reject()` with no arguments.
    allow_empty_reject: bool,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Require using Error objects as Promise rejection reasons.
    ///
    /// ::: warning
    /// This rule is not as accurate as the type-aware
    /// [typescript/prefer-promise-reject-errors](https://oxc.rs/docs/guide/usage/linter/rules/typescript/prefer-promise-reject-errors.html)
    /// rule. We recommend using the TypeScript rule when type information is available.
    /// :::
    ///
    /// ### Why is this bad?
    ///
    /// It is considered good practice to only pass instances of the built-in `Error` object to the
    /// `reject()` function for user-defined errors in Promises. `Error` objects automatically
    /// store a stack trace, which can be used to debug an error by determining where it came
    /// from. If a Promise is rejected with a non-`Error` value, it can be difficult to
    /// determine where the rejection occurred.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// Promise.reject("something bad happened");
    ///
    /// Promise.reject(5);
    ///
    /// Promise.reject();
    ///
    /// new Promise(function(resolve, reject) {
    ///     reject("something bad happened")
    /// });
    ///
    /// new Promise(function(resolve, reject) {
    ///     reject();
    /// });
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// Promise.reject(new Error("something bad happened"));
    ///
    /// Promise.reject(new TypeError("something bad happened"));
    ///
    /// new Promise(function(resolve, reject) {
    ///     reject(new Error("something bad happened"));
    /// });
    ///
    /// var foo = getUnknownValue();
    /// Promise.reject(foo);
    /// ```
    PreferPromiseRejectErrors,
    eslint,
    pedantic,
    none,
    config = PreferPromiseRejectErrors,
    version = "0.15.7",
    short_description = "Require using Error objects as Promise rejection reasons.",
);

impl Rule for PreferPromiseRejectErrors {
    fn from_configuration(value: Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::CallExpression(call_expr) => {
                if !is_method_call_in(
                    ctx.row_context(),
                    call_expr,
                    Some(&["Promise"]),
                    Some(&["reject"]),
                    None,
                    None,
                ) {
                    return;
                }
                if !call_expr.callee.get_member_expr_in(ctx.row_context()).is_some_and(|member| {
                    is_global_promise(
                        member
                            .object_in(ctx.row_context())
                            .get_inner_expression_in(ctx.row_context()),
                        ctx,
                    )
                }) {
                    return;
                }

                check_reject_call(call_expr, ctx, self.allow_empty_reject);
            }
            AstKind::NewExpression(new_expr) => {
                let Expression::Identifier(ident) = &new_expr.callee else {
                    return;
                };

                if ctx.row_context().read(ident).name != "Promise"
                    || !ctx.is_reference_to_global_variable(ident)
                    || new_expr.arguments.is_empty()
                {
                    return;
                }

                let Some(arg) =
                    new_expr.arguments[0].as_expression().map(Expression::get_inner_expression)
                else {
                    return;
                };

                match arg {
                    Expression::FunctionExpression(func) => {
                        check_reject_in_function(&func.params, ctx, self.allow_empty_reject);
                    }
                    Expression::ArrowFunctionExpression(func) => {
                        check_reject_in_function(&func.params, ctx, self.allow_empty_reject);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

fn check_reject_call(call_expr: &CallExpression, ctx: &LintContext, allow_empty_reject: bool) {
    if call_expr.arguments.is_empty() && allow_empty_reject {
        return;
    }

    if call_expr.arguments.is_empty()
        || matches!(&call_expr.arguments[0], Argument::SpreadElement(_))
        || call_expr.arguments[0].as_expression().is_some_and(|e| !could_be_error(e))
        || is_undefined(&call_expr.arguments[0], ctx)
    {
        ctx.diagnostic(prefer_promise_reject_errors_diagnostic(call_expr.span));
    }
}

#[expect(clippy::float_cmp, clippy::cast_precision_loss)]
fn check_reject_in_function(
    params: &ArenaRow<'_, FormalParameters<'_>>,
    ctx: &LintContext,
    allow_empty_reject: bool,
) {
    if params.items.len() >= 2 {
        let Some(reject_arg) = params.items[1].pattern.get_binding_identifier() else {
            return;
        };

        ctx.symbol_references(reject_arg.symbol_id()).for_each(|reference| {
            if let AstKind::CallExpression(call_expr) = ctx.nodes().parent_kind(reference.node_id())
            {
                let ref_node = ctx.nodes().get_node(reference.node_id());

                if call_expr.callee.span().contains_inclusive(ref_node.span()) {
                    check_reject_call(call_expr, ctx, allow_empty_reject);
                }
            }
        });
        return;
    }

    let Some(rest_param) = &params.rest else { return };
    let Some(rest_arg) = rest_param.rest.argument.get_binding_identifier() else { return };
    let rest_index = (1 - params.items.len()) as f64;
    for reference in ctx.symbol_references(rest_arg.symbol_id()) {
        let node = ctx.nodes().get_node(reference.node_id());

        if !matches!(node.kind(), AstKind::IdentifierReference(_)) {
            continue;
        }

        let parent = ctx.nodes().parent_node(reference.node_id());
        let AstKind::ComputedMemberExpression(member_expr) = parent.kind() else {
            continue;
        };

        let Expression::NumericLiteral(literal) = &member_expr.expression else {
            continue;
        };

        if literal.value != rest_index {
            continue;
        }

        let Some(parent) = outermost_paren_parent(parent, ctx) else { continue };

        if let AstKind::CallExpression(call_expr) = parent.kind()
            && call_expr.callee.span().contains_inclusive(member_expr.span)
        {
            check_reject_call(call_expr, ctx, allow_empty_reject);
        }
    }
}

fn is_global_promise(expr: &Expression, ctx: &LintContext) -> bool {
    matches!(
        expr,
        Expression::Identifier(ident)
            if ident.name == "Promise" && ctx.is_reference_to_global_variable(ident)
    )
}

fn is_undefined(arg: &Argument, ctx: &LintContext) -> bool {
    match arg.as_expression().map(Expression::get_inner_expression) {
        Some(Expression::Identifier(ident)) => {
            ident.is_undefined() && ctx.is_reference_to_global_variable(ident)
        }
        _ => false,
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("Promise.resolve(5)", None),
        ("Foo.reject(5)", None),
        ("Promise.reject(foo)", None),
        ("Promise.reject(foo.bar)", None),
        ("Promise.reject(foo.bar())", None),
        ("Promise.reject(new Error())", None),
        ("Promise.reject(new TypeError)", None),
        ("Promise.reject(new Error('foo'))", None),
        ("function foo(undefined) { Promise.reject(undefined); }", None),
        (
            "declare const error: Error | undefined; new Promise((_, reject) => { if (error) reject(error); });",
            None,
        ),
        ("Promise.reject(foo || 5)", None),
        ("Promise.reject(5 && foo)", None),
        ("new Foo((resolve, reject) => reject(5))", None),
        ("new Promise(function(resolve, reject) { return function(reject) { reject(5) } })", None),
        (
            "new Promise(function(resolve, reject) { if (foo) { const reject = somethingElse; reject(5) } })",
            None,
        ),
        ("new Promise(function(resolve, {apply}) { apply(5) })", None),
        ("new Promise(function(resolve, reject) { resolve(5, reject) })", None),
        ("async function foo() { Promise.reject(await foo); }", None),
        ("Promise.reject()", Some(serde_json::json!([{ "allowEmptyReject": true }]))),
        (
            "new Promise(function(resolve, reject) { reject() })",
            Some(serde_json::json!([{ "allowEmptyReject": true }])),
        ),
        ("Promise.reject(obj?.foo)", None),
        ("Promise.reject(obj?.foo())", None),
        ("Promise.reject(foo = new Error())", None),
        ("Promise.reject(foo ||= 5)", None),
        ("Promise.reject(foo.bar ??= 5)", None),
        ("Promise.reject(foo[bar] ??= 5)", None),
        ("class C { #reject; foo() { Promise.#reject(5); } }", None),
        ("class C { #error; foo() { Promise.reject(this.#error); } }", None),
        ("new Promise(function (resolve, ...rest) { rest[0](new Error('')); });", None),
        ("new Promise(function (...rest) { rest[0](new Error('')); });", None),
        ("new Promise(function (...rest) { rest[1](new Error('')); });", None),
        ("new Promise(function (...rest) { foo(5, (rest[1])); });", None),
        // This is fundamentally false, but we can not recognize the value of `i`.
        ("new Promise(function (resolve, ...rest) { rest[i](5); });", None),
        ("function f() { Promise.reject('x'); var Promise; }", None),
        ("function f(Promise) { return Promise.reject('x'); }", None),
        ("{ class Promise { static reject(x) { return x; } } Promise.reject('x'); }", None),
        (
            "function g(Promise) { return new Promise((resolve, reject) => { reject('x'); }); }",
            None,
        ),
        ("function f(Promise) { return Promise?.reject('x'); }", None),
    ];

    let fail = vec![
        ("Promise.reject(5)", None),
        ("Promise.reject('foo')", None),
        ("Promise.reject(`foo`)", None),
        ("Promise.reject(!foo)", None),
        ("Promise.reject(void foo)", None),
        ("Promise.reject()", None),
        ("Promise.reject(undefined)", None),
        ("Promise.reject({ foo: 1 })", None),
        ("Promise.reject([1, 2, 3])", None),
        ("Promise.reject()", Some(serde_json::json!([{ "allowEmptyReject": false }]))),
        (
            "new Promise(function(resolve, reject) { reject() })",
            Some(serde_json::json!([{ "allowEmptyReject": false }])),
        ),
        ("Promise.reject(undefined)", Some(serde_json::json!([{ "allowEmptyReject": true }]))),
        ("Promise.reject('foo', somethingElse)", None),
        ("new Promise(function(resolve, reject) { reject(5) })", None),
        ("new Promise((resolve, reject) => { reject(5) })", None),
        ("new Promise((resolve, reject) => reject(5))", None),
        ("new Promise((resolve, reject) => reject())", None),
        ("new Promise(function(yes, no) { no(5) })", None),
        (
            "
            new Promise((resolve, reject) => {
                fs.readFile('foo.txt', (err, file) => {
                if (err) reject('File not found')
                else resolve(file)
                })
            })
            ",
            None,
        ),
        ("new Promise(({foo, bar, baz}, reject) => reject(5))", None),
        ("new Promise(function(reject, reject) { reject(5) })", None),
        ("new Promise(function(foo, arguments) { arguments(5) })", None),
        ("new Promise((foo, arguments) => arguments(5))", None),
        ("new Promise(function({}, reject) { reject(5) })", None),
        ("new Promise(({}, reject) => reject(5))", None),
        ("new Promise((resolve, reject, somethingElse = reject(5)) => {})", None),
        // Optional chaining
        ("Promise.reject?.(5)", None),
        ("Promise?.reject(5)", None),
        ("Promise?.reject?.(5)", None),
        ("(Promise?.reject)(5)", None),
        ("(Promise?.reject)?.(5)", None),
        // Assignments with mathematical operators will either evaluate to a primitive value or throw a TypeError
        ("Promise.reject(foo += new Error())", None),
        ("Promise.reject(foo -= new Error())", None),
        ("Promise.reject(foo **= new Error())", None),
        ("Promise.reject(foo <<= new Error())", None),
        ("Promise.reject(foo |= new Error())", None),
        ("Promise.reject(foo &= new Error())", None),
        // evaluates either to a falsy value of `foo` (which, then, cannot be an Error object), or to `5`
        ("Promise.reject(foo && 5)", None),
        ("Promise.reject(foo &&= 5)", None),
        // Spread arguments
        ("Promise.reject(...args)", None),
        (
            "new Promise((resolve, reject) => {
                somePromise.catch((...args) => reject(...args));
            })",
            None,
        ),
        ("new Promise(function (resolve, ...rest) { rest[0](5); });", None),
        ("new Promise(function (...rest) { rest[1](5); });", None),
        ("new Promise(function (...rest) { (rest[1])(5); });", None),
        ("new Promise(function (...rest) { ((rest[1]))(5); });", None),
    ];

    Tester::new(PreferPromiseRejectErrors::NAME, PreferPromiseRejectErrors::PLUGIN, pass, fail)
        .test_and_snapshot();
}
