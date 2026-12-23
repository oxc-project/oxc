use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{AstKind, ast::Expression};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_syntax::{
    operator::{BinaryOperator, UnaryOperator},
    symbol::SymbolFlags,
};

use crate::{
    AstNode,
    ast_util::get_symbol_id_of_variable,
    context::LintContext,
    fixer::{RuleFix, RuleFixer},
    rule::{DefaultRuleConfig, Rule},
};

fn no_typeof_undefined_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Compare with `undefined` directly instead of using `typeof`.")
        .with_label(span)
}

#[derive(Debug, Default, Clone, JsonSchema, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct NoTypeofUndefined {
    /// If set to `true`, also report `typeof x === "undefined"` when `x` may be a global
    /// variable that is not declared (commonly checked via `typeof foo === "undefined"`), or
    /// that is only declared with `declare`.
    check_global_variables: bool,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallow `typeof` comparisons with `undefined`.
    ///
    /// ### Why is this bad?
    ///
    /// Checking if a value is `undefined` by using `typeof value === 'undefined'` is needlessly verbose. It's generally better to compare against `undefined` directly. The only time `typeof` is needed is when a global variable potentially does not exists, in which case, using `globalThis.value === undefined` may be better.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// typeof foo === 'undefined';
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// foo === undefined;
    /// ```
    ///
    /// Variables that are only declared with `declare` are ignored by default, because they may
    /// not exist at runtime:
    /// ```typescript
    /// declare const __DEV__: boolean;
    /// typeof __DEV__ === 'undefined';
    /// ```
    NoTypeofUndefined,
    unicorn,
    pedantic,
    recommended,
    fix_or_suggestion,
    config = NoTypeofUndefined,
    version = "0.0.18",
    short_description = "Disallow `typeof` comparisons with `undefined`.",
);

impl Rule for NoTypeofUndefined {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::BinaryExpression(bin_expr) = node.kind() else {
            return;
        };

        let operator = match bin_expr.operator {
            BinaryOperator::StrictEquality | BinaryOperator::Equality => "===",
            BinaryOperator::StrictInequality | BinaryOperator::Inequality => "!==",
            _ => return,
        };

        let Expression::UnaryExpression(unary_expr) = &bin_expr.left else {
            return;
        };

        if unary_expr.operator != UnaryOperator::Typeof {
            return;
        }

        if !bin_expr.right.is_specific_string_literal("undefined") {
            return;
        }

        let may_not_exist = may_not_exist(&unary_expr.argument, ctx);

        if !self.check_global_variables && may_not_exist {
            return;
        }

        if may_not_exist {
            ctx.diagnostic_with_suggestion(
                no_typeof_undefined_diagnostic(bin_expr.span),
                |fixer| generate_fix(fixer, &unary_expr.argument, operator, bin_expr.span, ctx),
            );
        } else {
            ctx.diagnostic_with_fix(no_typeof_undefined_diagnostic(bin_expr.span), |fixer| {
                generate_fix(fixer, &unary_expr.argument, operator, bin_expr.span, ctx)
            });
        }
    }

    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }
}

/// Whether `operand` is a variable that is not declared, or only with `declare`, which emits no code.
/// `typeof foo` is safe then, but `foo === undefined` can throw a `ReferenceError`.
fn may_not_exist(operand: &Expression, ctx: &LintContext) -> bool {
    let Expression::Identifier(ident) = operand.get_inner_expression() else {
        return false;
    };

    get_symbol_id_of_variable(ident, ctx).is_none_or(|symbol_id| {
        let scoping = ctx.scoping();
        // `A` in `enum Foo { A, B = A }` compiles to `Foo.A`, which cannot throw.
        !scoping.has_runtime_declaration(symbol_id)
            && !scoping.symbol_flags(symbol_id).contains(SymbolFlags::EnumMember)
    })
}

fn generate_fix<'a>(
    fixer: RuleFixer<'_, 'a>,
    argument: &Expression<'a>,
    operator: &str,
    span: Span,
    ctx: &LintContext<'a>,
) -> RuleFix {
    let argument_text = ctx.source_range(argument.span());
    fixer.replace(span, format!("{argument_text} {operator} undefined"))
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (r"typeof a.b", None),
        (r#"typeof a.b > "undefined""#, None),
        (r#"a.b === "undefined""#, None),
        (r#"void a.b === "undefined""#, None),
        (r#"+a.b === "undefined""#, None),
        (r#"++a.b === "undefined""#, None),
        (r#"a.b++ === "undefined""#, None),
        (r"foo === undefined", None),
        (r#"typeof a.b === "string""#, None),
        (r#"typeof foo === "undefined""#, None),
        (r#"foo = 2; typeof foo === "undefined""#, None),
        (r#"/* globals foo: readonly */ typeof foo === "undefined""#, None),
        (r#"/* globals globalThis: readonly */ typeof globalThis === "undefined""#, None),
        (r#""undefined" === typeof a.b"#, None),
        (r#"const UNDEFINED = "undefined"; typeof a.b === UNDEFINED"#, None),
        (r"typeof a.b === `undefined`", None),
        (r#"declare const foo: unknown; typeof foo === "undefined""#, None),
        (r#"declare let foo: unknown; typeof foo !== "undefined""#, None),
        (r#"declare var foo: unknown; declare var foo: unknown; typeof foo === "undefined""#, None),
        (
            r#"declare const foo: unknown; function bar() { return typeof foo === "undefined"; }"#,
            None,
        ),
        (r#"declare const foo: unknown; typeof (foo as unknown) === "undefined""#, None),
        (r#"declare const foo: unknown; typeof foo! === "undefined""#, None),
        (r#"interface Foo {} declare const Foo: unknown; typeof Foo === "undefined""#, None),
        (r#"declare function foo(): void; typeof foo === "undefined""#, None),
        (r#"declare class Foo {} typeof Foo === "undefined""#, None),
        (r#"declare enum Foo { A } typeof Foo === "undefined""#, None),
        (r#"declare namespace Foo { function bar(): void; } typeof Foo === "undefined""#, None),
        (r#"typeof (foo as unknown) === "undefined""#, None),
        (r#"declare const foo: unknown; typeof (foo satisfies unknown) === "undefined""#, None),
        (r#"declare const foo: <T,>() => T; typeof foo<string> === "undefined""#, None),
        (r#"typeof foo<string> === "undefined""#, None),
        (
            r#"declare const Foo: unknown; function bar() { interface Foo {} return typeof Foo === "undefined"; }"#,
            None,
        ),
    ];

    let fail = vec![
        (r#"typeof a.b === "undefined""#, None),
        (r#"typeof a.b !== "undefined""#, None),
        (r#"typeof a.b == "undefined""#, None),
        (r#"typeof a.b != "undefined""#, None),
        (r"typeof a.b == 'undefined'", None),
        (r#"let foo; typeof foo === "undefined""#, None),
        (r#"const foo = 1; typeof foo === "undefined""#, None),
        (r#"var foo; typeof foo === "undefined""#, None),
        (r#"var foo; var foo; typeof foo === "undefined""#, None),
        (r#"for (const foo of bar) typeof foo === "undefined";"#, None),
        (r#"function foo() {typeof foo === "undefined"}"#, None),
        (r#"function foo(bar) {typeof bar === "undefined"}"#, None),
        (r#"function foo({bar}) {typeof bar === "undefined"}"#, None),
        (r#"function foo([bar]) {typeof bar === "undefined"}"#, None),
        (r#"typeof foo.bar === "undefined""#, None),
        (
            r#"let foo; typeof foo === "undefined""#,
            Some(serde_json::json!([{ "checkGlobalVariables": false }])),
        ),
        (
            r#"typeof foo === "undefined""#,
            Some(serde_json::json!([{ "checkGlobalVariables": true }])),
        ),
        (r#"declare var foo: unknown; var foo: unknown; typeof foo === "undefined""#, None),
        (
            r#"declare const foo: unknown; function bar(foo: unknown) { return typeof foo === "undefined"; }"#,
            None,
        ),
        (r#"declare const foo: { bar?: string }; typeof foo.bar === "undefined""#, None),
        (r#"import foo from "foo"; typeof foo === "undefined""#, None),
        (
            r#"declare const foo: unknown; typeof foo === "undefined""#,
            Some(serde_json::json!([{ "checkGlobalVariables": true }])),
        ),
        (r#"interface Foo {} const Foo = 1; typeof Foo === "undefined""#, None),
        (
            r#"typeof (foo as unknown) === "undefined""#,
            Some(serde_json::json!([{ "checkGlobalVariables": true }])),
        ),
        (r#"enum Foo { A = 1, B = typeof A === "undefined" ? 0 : 1 }"#, None),
    ];

    let fix = vec![
        (r#"typeof a.b === "undefined""#, r"a.b === undefined", None),
        (r#"typeof a.b !== "undefined""#, r"a.b !== undefined", None),
        (r#"typeof a.b == "undefined""#, r"a.b === undefined", None),
        (r#"typeof a.b != "undefined""#, r"a.b !== undefined", None),
        (r"typeof a.b == 'undefined'", r"a.b === undefined", None),
        (r#"let foo; typeof foo === "undefined""#, r"let foo; foo === undefined", None),
        (r#"const foo = 1; typeof foo === "undefined""#, r"const foo = 1; foo === undefined", None),
        (r#"var foo; typeof foo === "undefined""#, r"var foo; foo === undefined", None),
        (r#"typeof foo.bar === "undefined""#, r"foo.bar === undefined", None),
        (
            r#"typeof foo === "undefined""#,
            r"foo === undefined",
            Some(serde_json::json!([{ "checkGlobalVariables": true }])),
        ),
        (
            r#"declare const foo: unknown; typeof foo === "undefined""#,
            r"declare const foo: unknown; foo === undefined",
            Some(serde_json::json!([{ "checkGlobalVariables": true }])),
        ),
        (
            r#"enum Foo { A = 1, B = typeof A === "undefined" ? 0 : 1 }"#,
            r"enum Foo { A = 1, B = A === undefined ? 0 : 1 }",
            None,
        ),
    ];

    Tester::new(NoTypeofUndefined::NAME, NoTypeofUndefined::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
