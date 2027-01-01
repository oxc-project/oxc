use oxc_ast::{AstKind, ast::Expression};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{AstNode, context::LintContext, rule::Rule, utils::call_uses_optional_chain};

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

        let callee = call_expr.callee.without_parentheses();
        if is_data_tagged_error(callee) {
            return;
        }

        let name = match callee {
            Expression::Identifier(v) => v.name,
            Expression::StaticMemberExpression(v) => v.property.name,
            _ => return,
        };

        if name.len() >= 5 && name.as_bytes()[0].is_ascii_uppercase() && name.ends_with("Error") {
            if call_uses_optional_chain(call_expr) || is_non_constructible_function(callee, ctx) {
                return;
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

fn is_non_constructible_function(callee: &Expression<'_>, ctx: &LintContext<'_>) -> bool {
    let Expression::Identifier(ident) = callee else {
        return false;
    };
    let scoping = ctx.scoping();
    let Some(symbol_id) = scoping.get_reference(ident.reference_id()).symbol_id() else {
        return false;
    };
    if scoping.symbol_is_mutated(symbol_id) {
        return false;
    }

    // Ignore TypeScript overload signatures when looking for a single implementation.
    let mut declarations = scoping
        .symbol_declarations(symbol_id)
        .map(|id| ctx.nodes().kind(id))
        .filter(|kind| !matches!(kind, AstKind::Function(func) if func.body.is_none()));
    let (Some(declaration), None) = (declarations.next(), declarations.next()) else {
        return false;
    };
    let function = match declaration {
        AstKind::Function(func) => func,
        AstKind::VariableDeclarator(decl) if decl.id.is_binding_identifier() => {
            match decl.init.as_ref().map(Expression::get_inner_expression) {
                Some(Expression::ArrowFunctionExpression(_)) => return true,
                Some(Expression::FunctionExpression(func)) => func,
                _ => return false,
            }
        }
        _ => return false,
    };
    function.r#async || function.generator
}

fn is_data_tagged_error(callee: &Expression<'_>) -> bool {
    callee.is_specific_member_access("Data", "TaggedError")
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
        "const EmptyError = text => new Error(text); throw EmptyError('No name');",
        "async function CustomError() {} throw CustomError();",
        "function* CustomError() {} throw CustomError();",
        "const CustomError = function* () {}; throw CustomError();",
        "throw Error?.()",
        "throw errors?.EmptyError('No name')",
        "throw lib?.mod.Error()",
        "throw getGlobalThis?.().Error()",
        "function CustomError(): Promise<Error>; async function CustomError() { return new Error(); } throw CustomError();",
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
        (
            "function CustomError() {} throw CustomError()",
            "function CustomError() {} throw new CustomError()",
        ),
        (
            "let CustomError = () => {}; CustomError = Error; throw CustomError()",
            "let CustomError = () => {}; CustomError = Error; throw new CustomError()",
        ),
    ];

    Tester::new(ThrowNewError::NAME, ThrowNewError::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
