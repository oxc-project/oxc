use oxc_ast::{
    AstKind,
    ast::{ChainElement, Expression, IdentifierReference},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{AstNode, context::LintContext, rule::Rule};

fn throw_new_error_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Require `new` when throwing an error.")
        .with_help("Using `new` ensures the error is correctly initialized.")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct ThrowNewError;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// This rule makes sure you always use `new` when throwing an error.
    ///
    /// ### Why is this bad?
    ///
    /// In JavaScript, omitting `new` (e.g., `throw Error('message')`) is allowed,
    /// but it does not properly initialize the error object. This can lead to missing
    /// stack traces or incorrect prototype chains. Using `new` makes the intent clear,
    /// ensures consistent behavior, and helps avoid subtle bugs.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// throw Error('🦄');
    /// throw TypeError('unicorn');
    /// throw lib.TypeError('unicorn');
    /// const e = Error('message');
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// throw new Error('🦄');
    /// throw new TypeError('unicorn');
    /// throw new lib.TypeError('unicorn');
    /// const e = new Error('message');
    /// ```
    ThrowNewError,
    unicorn,
    style,
    recommended,
    fix,
    version = "0.0.14",
    short_description = "This rule makes sure you always use `new` when throwing an error.",
);

impl Rule for ThrowNewError {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::CallExpression(call_expr) = node.kind() else {
            return;
        };

        // Skip decorator callees (e.g. @RegisterServiceError()).
        // `new` is not appropriate there.
        let parent_kind = ctx.nodes().parent_kind(node.id());
        if matches!(parent_kind, AstKind::Decorator(_)) {
            return;
        }

        if is_data_tagged_error(call_expr.callee.without_parentheses()) {
            return;
        }

        let name = match call_expr.callee.without_parentheses() {
            Expression::Identifier(v) => v.name,
            Expression::StaticMemberExpression(v) => v.property.name,
            _ => return,
        };

        if name.len() >= 5 && name.as_bytes()[0].is_ascii_uppercase() && name.ends_with("Error") {
            // `new` cannot be applied to an optional-chained call
            // (e.g. `Error?.()`, `lib?.Error()`, `getGlobalThis?.().Error()`).
            if call_expr.optional || has_optional_chain_element(&call_expr.callee) {
                return;
            }

            if let Expression::Identifier(ident) = call_expr.callee.without_parentheses() {
                // A `*Error`-named identifier that resolves to an arrow function,
                // async function, or generator cannot be invoked with `new`.
                if is_non_constructible_function(ident, ctx) {
                    return;
                }
            }

            if matches!(parent_kind, AstKind::Class(_)) {
                ctx.diagnostic(throw_new_error_diagnostic(call_expr.span));
                return;
            }

            ctx.diagnostic_with_fix(throw_new_error_diagnostic(call_expr.span), |fixer| {
                fixer.insert_text_before_range(call_expr.span, "new ")
            });
        }
    }
}

fn is_data_tagged_error(callee: &Expression<'_>) -> bool {
    callee.is_specific_member_access("Data", "TaggedError")
}

/// Returns `true` if the expression is or contains an optional chain element,
/// e.g. `Error?.()`, `lib?.Error()`, `getGlobalThis?.().Error()`.
fn has_optional_chain_element(expr: &Expression<'_>) -> bool {
    match expr.get_inner_expression() {
        Expression::ChainExpression(chain) => match &chain.expression {
            ChainElement::CallExpression(call) => {
                call.optional || has_optional_chain_element(&call.callee)
            }
            element => {
                let Some(member) = element.as_member_expression() else {
                    return false;
                };
                member.optional() || has_optional_chain_element(member.object())
            }
        },
        Expression::CallExpression(call) => {
            call.optional || has_optional_chain_element(&call.callee)
        }
        expr => {
            let Some(member) = expr.as_member_expression() else {
                return false;
            };
            member.optional() || has_optional_chain_element(member.object())
        }
    }
}

/// Returns `true` if the identifier is declared in this file as an arrow function,
/// an async function, or a generator function, none of which can be invoked with `new`.
fn is_non_constructible_function(ident: &IdentifierReference<'_>, ctx: &LintContext<'_>) -> bool {
    let Some(symbol_id) = ctx.scoping().get_reference(ident.reference_id()).symbol_id() else {
        return false;
    };

    // Ambiguous declarations or variables that are written after their
    // initialization cannot be resolved to a single function.
    if ctx.scoping().symbol_is_mutated(symbol_id)
        || ctx.scoping().symbol_declarations(symbol_id).nth(1).is_some()
    {
        return false;
    }

    let declaration = ctx.nodes().get_node(ctx.scoping().symbol_declaration(symbol_id));
    match declaration.kind() {
        AstKind::Function(function) => function.r#async || function.generator,
        AstKind::VariableDeclarator(declarator) => declarator.init.as_ref().is_some_and(|init| {
            is_non_constructible_function_expression(init.get_inner_expression())
        }),
        _ => false,
    }
}

fn is_non_constructible_function_expression(expr: &Expression<'_>) -> bool {
    match expr {
        Expression::ArrowFunctionExpression(_) => true,
        Expression::FunctionExpression(function) => function.r#async || function.generator,
        _ => false,
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        "throw new Error()",
        "new Error()",
        "throw new TypeError()",
        "throw new EvalError()",
        "throw new RangeError()",
        "throw new ReferenceError()",
        "throw new SyntaxError()",
        "throw new URIError()",
        "throw new CustomError()",
        "throw new FooBarBazError()",
        "throw new ABCError()",
        "throw getError()",
        "throw CustomError",
        "throw getErrorConstructor()()",
        "throw lib[Error]()",
        r#"throw lib["Error"]()"#,
        "throw lib.getError()",
        "class QueryError extends Data.TaggedError('QueryError') {}",
        "function RegisterServiceError() {\n    return function <T extends new (...arguments_: any[]) => Error>(constructor: T) {\n        return constructor;\n    };\n}\n\n@RegisterServiceError()\nexport class SomeError extends Error {}",
        "@decorators.RegisterServiceError()\nexport class SomeError extends Error {}",
        "class Service {\n    @OnQueueError()\n    handle() {}\n}",
        "throw Error?.()",
        "throw errors?.EmptyError('message')",
        "throw lib?.Error('message')",
        "throw lib?.mod.Error('message')",
        "throw getGlobalThis?.().Error('message')",
        "const EmptyError = (text) => new Error(text);\nthrow EmptyError('message');",
        "let TypeError = (text) => new Error(text);\nthrow TypeError('message');",
        "const GeneratorError = function* () {};\nthrow GeneratorError('message');",
        "async function AsyncError() {}\nthrow AsyncError('message');",
        "function* GeneratorError() {}\nthrow GeneratorError('message');",
    ];

    let fail = vec![
        "throw Error()",
        "throw (Error)()",
        "throw lib.Error()",
        "throw lib.mod.Error()",
        "throw lib[mod].Error()",
        "throw (lib.mod).Error()",
        "throw Error('foo')",
        "throw CustomError('foo')",
        "throw FooBarBazError('foo')",
        "throw ABCError('foo')",
        "throw Abc3Error('foo')",
        "throw TypeError()",
        "throw EvalError()",
        "throw RangeError()",
        "throw ReferenceError()",
        "throw SyntaxError()",
        "throw URIError()",
        "throw (( URIError() ))",
        "throw (( URIError ))()",
        "throw getGlobalThis().Error()",
        "throw utils.getGlobalThis().Error()",
        "throw (( getGlobalThis().Error ))()",
        "const error = Error()",
        "throw Object.assign(Error(), {foo})",
        "new Promise((resolve, reject) => {\n        reject(Error('message'));\n    });",
        "function foo() {\n        return [globalThis][0].Error('message');\n    }",
        "@Decorator(Error())\nexport class SomeError extends Error {}",
        // Unlike the `Data.TaggedError` factory above, generic error-looking calls in `extends`
        // clauses should still match upstream `eslint-plugin-unicorn` behavior.
        "class Foo extends CustomError() {}",
        // Constructible function declarations and function expressions are still reported.
        "const CustomError = function CustomError() {};\nthrow CustomError('message');",
        "function CustomError() {}\nthrow CustomError('message');",
    ];

    let fix = vec![
        ("throw Error()", "throw new Error()"),
        ("throw (( getGlobalThis().Error ))()", "throw new (( getGlobalThis().Error ))()"),
        ("const error = Error()", "const error = new Error()"),
        ("throw Object.assign(Error(), {foo})", "throw Object.assign(new Error(), {foo})"),
        (
            "new Promise((resolve, reject) => {\n        reject(Error('message'));\n    });",
            "new Promise((resolve, reject) => {\n        reject(new Error('message'));\n    });",
        ),
        (
            "function foo() {\n        return [globalThis][0].Error('message');\n    }",
            "function foo() {\n        return new [globalThis][0].Error('message');\n    }",
        ),
        (
            "@Decorator(Error())\nexport class SomeError extends Error {}",
            "@Decorator(new Error())\nexport class SomeError extends Error {}",
        ),
    ];

    Tester::new(ThrowNewError::NAME, ThrowNewError::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
