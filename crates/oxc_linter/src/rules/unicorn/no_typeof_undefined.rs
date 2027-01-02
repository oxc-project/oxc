use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{AstKind, ast::Expression};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_syntax::operator::{BinaryOperator, UnaryOperator};
use oxc_syntax::symbol::SymbolFlags;

use crate::{
    AstNode,
    ast_util::{get_declaration_of_variable, get_symbol_id_of_variable},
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
    /// variable that is not declared (commonly checked via `typeof foo === "undefined"`).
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

        // An ambient declaration (`declare const foo`) emits no code, so the variable may
        // not exist at runtime. `typeof` is the only safe way to reference it, so never
        // report, even with `checkGlobalVariables: true`.
        if let Expression::Identifier(ident) = &unary_expr.argument
            && let Some(symbol_id) = get_symbol_id_of_variable(ident, ctx)
            && ctx.scoping().symbol_flags(symbol_id).contains(SymbolFlags::Ambient)
        {
            return;
        }

        let is_global_variable = is_global_variable(&unary_expr.argument, ctx);

        if !self.check_global_variables && is_global_variable {
            return;
        }

        if is_global_variable {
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

fn is_global_variable<'a>(ident: &Expression<'a>, ctx: &LintContext<'a>) -> bool {
    let Expression::Identifier(ident) = ident else {
        return false;
    };

    get_declaration_of_variable(ident, ctx).is_none()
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
        (r#"declare var foo: number; typeof foo !== "undefined""#, None),
        (r#"declare function foo(): void; typeof foo === "undefined""#, None),
        (
            r#"declare const foo: unknown; typeof foo === "undefined""#,
            Some(serde_json::json!([{ "checkGlobalVariables": true }])),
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
    ];

    Tester::new(NoTypeofUndefined::NAME, NoTypeofUndefined::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
