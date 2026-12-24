use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{AstKind, ast::Expression};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span, best_match};
use oxc_syntax::operator::UnaryOperator;

use crate::{
    AstNode,
    ast_util::outermost_paren_parent,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

fn not_string(help: Option<&'static str>, span: Span) -> OxcDiagnostic {
    let mut d =
        OxcDiagnostic::warn("`typeof` comparisons should be to string literals.").with_label(span);
    if let Some(x) = help {
        d = d.with_help(x);
    }
    d
}

fn invalid_value(help: Option<String>, span: Span) -> OxcDiagnostic {
    let mut d = OxcDiagnostic::warn("Invalid `typeof` comparison value.").with_label(span);
    if let Some(x) = help {
        d = d.with_help(x);
    }
    d
}

#[derive(Debug, Clone, Default, JsonSchema, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct ValidTypeof {
    /// The `requireStringLiterals` option when set to `true`, allows the comparison of `typeof`
    /// expressions with only string literals or other `typeof` expressions, and disallows
    /// comparisons to any other value. Default is `false`.
    ///
    /// With `requireStringLiterals` set to `true`, the following are examples of **incorrect** code:
    /// ```js
    /// typeof foo === undefined
    /// typeof bar == Object
    /// typeof baz === "strnig"
    /// typeof qux === "some invalid type"
    /// typeof baz === anotherVariable
    /// typeof foo == 5
    /// ```
    ///
    /// With `requireStringLiterals` set to `true`, the following are examples of **correct** code:
    /// ```js
    /// typeof foo === "undefined"
    /// typeof bar == "object"
    /// typeof baz === "string"
    /// typeof bar === typeof qux
    /// ```
    require_string_literals: bool,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Enforce comparing `typeof` expressions against valid strings.
    ///
    /// ### Why is this bad?
    ///
    /// For a vast majority of use cases, the result of the `typeof` operator is one of the
    /// following string literals: `"undefined"`, `"object"`, `"boolean"`, `"number"`, `"string"`,
    /// `"function"`, `"symbol"`, and `"bigint"`. It is usually a typing mistake to compare the
    /// result of a `typeof` operator to other string literals.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// typeof foo === "strnig"
    /// typeof foo == "undefimed"
    /// typeof bar != "nunber"
    /// typeof bar !== "fucntion"
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// typeof foo === "string"
    /// typeof bar == "undefined"
    /// typeof foo === baz
    /// typeof bar === typeof qux
    /// ```
    ValidTypeof,
    eslint,
    correctness,
    recommended,
    conditional_suggestion,
    config = ValidTypeof,
    version = "0.0.3",
    short_description = "Enforce comparing `typeof` expressions against valid strings.",
);

impl Rule for ValidTypeof {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        // match on `typeof` unary expression for better performance
        let unary_expr = match node.kind() {
            AstKind::UnaryExpression(unary_expr)
                if unary_expr.operator == UnaryOperator::Typeof =>
            {
                unary_expr
            }
            _ => return,
        };

        let binary_expr = match outermost_paren_parent(node, ctx).map(AstNode::kind) {
            Some(AstKind::BinaryExpression(binary_expr)) if binary_expr.operator.is_equality() => {
                binary_expr
            }
            _ => return,
        };

        let sibling = if binary_expr.left.without_parentheses().span_in(ctx.row_context())
            == unary_expr.span
        {
            &binary_expr.right
        } else {
            &binary_expr.left
        }
        .without_parentheses();

        if let Expression::StringLiteral(lit) = sibling {
            if ctx
                .row_context()
                .read(lit)
                .value
                .as_str()
                .is_none_or(|value| !VALID_TYPES.contains(&value))
            {
                let help = lit
                    .value
                    .as_str()
                    .and_then(get_typo_suggestion)
                    .map(|suggestion| format!("Did you mean `\"{suggestion}\"`?"));
                ctx.diagnostic(invalid_value(help, sibling.span()));
            }
            return;
        }

        if let Expression::TemplateLiteral(template) = sibling
            && let Some(quasi) = template.single_quasi()
        {
            if quasi.as_str().is_none_or(|value| !VALID_TYPES.contains(&value)) {
                let help = quasi
                    .as_str()
                    .and_then(get_typo_suggestion)
                    .map(|suggestion| format!("Did you mean `\"{suggestion}\"`?"));
                ctx.diagnostic(invalid_value(help, sibling.span()));
            }
            return;
        }

        if sibling.is_literal() {
            ctx.diagnostic(invalid_value(None, sibling.span()));
            return;
        }

        if let Expression::Identifier(ident) = sibling
            && ident.is_undefined()
            && ctx.is_reference_to_global_variable(ident)
        {
            ctx.diagnostic_with_suggestion(
                if self.require_string_literals {
                    not_string(Some("Use `\"undefined\"` instead of `undefined`."), sibling.span())
                } else {
                    invalid_value(
                        Some("Use `\"undefined\"` instead of `undefined`.".to_string()),
                        sibling.span(),
                    )
                },
                |fixer| fixer.replace(sibling.span(), "\"undefined\""),
            );
            return;
        }

        if self.require_string_literals
            && !matches!(sibling, Expression::UnaryExpression(unary) if unary.operator == UnaryOperator::Typeof)
        {
            ctx.diagnostic(not_string(None, sibling.span()));
        }
    }
}

const VALID_TYPES: [&str; 8] =
    ["bigint", "boolean", "function", "number", "object", "string", "symbol", "undefined"];

/// Check for common misspellings of typeof values and return a suggestion.
fn get_typo_suggestion(value: &str) -> Option<&'static str> {
    const THRESHOLD: usize = 2;
    best_match(value, VALID_TYPES, THRESHOLD)
}

#[test]
fn test() {
    use crate::{fixer::FixKind, tester::Tester};

    let pass = vec![
        ("typeof foo === 'string'", None),
        ("typeof foo === 'object'", None),
        ("typeof foo === 'function'", None),
        ("typeof foo === 'undefined'", None),
        ("typeof foo === 'boolean'", None),
        ("typeof foo === 'number'", None),
        ("typeof foo === 'bigint'", None),
        ("'string' === typeof foo", None),
        ("'object' === typeof foo", None),
        ("'function' === typeof foo", None),
        ("'undefined' === typeof foo", None),
        ("'boolean' === typeof foo", None),
        ("'number' === typeof foo", None),
        ("typeof foo === typeof bar", None),
        ("typeof foo === baz", None),
        ("typeof foo !== someType", None),
        ("typeof bar != someType", None),
        ("someType === typeof bar", None),
        ("someType == typeof bar", None),
        ("typeof foo == 'string'", None),
        ("typeof(foo) === 'string'", None),
        ("typeof(foo) !== 'string'", None),
        ("typeof(foo) == 'string'", None),
        ("typeof(foo) != 'string'", None),
        ("var oddUse = typeof foo + 'thing'", None),
        ("function f(undefined) { typeof x === undefined }", None),
        ("typeof foo === 'number'", Some(serde_json::json!([{ "requireStringLiterals": true }]))),
        ("typeof foo === \"number\"", Some(serde_json::json!([{ "requireStringLiterals": true }]))),
        (
            "var baz = typeof foo + 'thing'",
            Some(serde_json::json!([{ "requireStringLiterals": true }])),
        ),
        ("typeof foo === typeof bar", Some(serde_json::json!([{ "requireStringLiterals": true }]))),
        ("typeof foo === `string`", Some(serde_json::json!([{ "requireStringLiterals": true }]))),
        ("`object` === typeof foo", Some(serde_json::json!([{ "requireStringLiterals": true }]))),
        ("typeof foo === `str${somethingElse}`", None), // { "ecmaVersion": 6 }
        (
            "function f(x, u) { const undefined = u; return typeof x === undefined; }; var y = undefined;",
            None,
        ),
        ("(typeof value) === ('string')", None),
        ("(typeof a) === (typeof b)", Some(serde_json::json!([{ "requireStringLiterals": true }]))),
    ];

    let fail = vec![
        ("typeof foo === 'strnig'", None),
        ("'strnig' === typeof foo", None),
        ("if (typeof bar === 'umdefined') {}", None),
        ("typeof foo !== 'strnig'", None),
        ("'strnig' !== typeof foo", None),
        ("if (typeof bar !== 'umdefined') {}", None),
        ("typeof foo != 'strnig'", None),
        ("'strnig' != typeof foo", None),
        ("if (typeof bar != 'umdefined') {}", None),
        ("typeof foo == 'strnig'", None),
        ("'strnig' == typeof foo", None),
        ("if (typeof bar == 'umdefined') {}", None),
        ("if (typeof bar === `umdefined`) {}", None),
        (
            "typeof foo == 'invalid string'",
            Some(serde_json::json!([{ "requireStringLiterals": true }])),
        ),
        ("if (typeof bar !== undefined) {}", None),
        ("typeof foo == Object", Some(serde_json::json!([{ "requireStringLiterals": true }]))),
        ("typeof foo === undefined", Some(serde_json::json!([{ "requireStringLiterals": true }]))),
        ("undefined === typeof foo", Some(serde_json::json!([{ "requireStringLiterals": true }]))),
        ("undefined == typeof foo", Some(serde_json::json!([{ "requireStringLiterals": true }]))),
        (
            "typeof foo === `undefined${foo}`",
            Some(serde_json::json!([{ "requireStringLiterals": true }])),
        ),
        (
            "typeof foo === `${string}`",
            Some(serde_json::json!([{ "requireStringLiterals": true }])),
        ),
        // Typo suggestions for each valid typeof type
        ("typeof foo === 'biigint'", None),
        ("typeof foo === 'bolean'", None),
        ("typeof foo === 'fucntion'", None),
        ("typeof foo === 'nunber'", None),
        ("typeof foo === 'obejct'", None),
        ("typeof foo === 'symol'", None),
        ("(typeof value) === 'strnig'", None),
        ("typeof value === ('strnig')", None),
        ("((typeof value)) === (('strnig'))", None),
        ("(typeof value) === (undefined)", None),
        ("typeof value === 5", None),
        ("typeof value === true", None),
        ("typeof value === null", None),
        ("typeof value === 1n", None),
        ("typeof value === /a/", None),
        ("!flag === typeof value", Some(serde_json::json!([{ "requireStringLiterals": true }]))),
        ("typeof value === !flag", Some(serde_json::json!([{ "requireStringLiterals": true }]))),
    ];

    let fix = vec![
        ("typeof foo === undefined", r#"typeof foo === "undefined""#, None, FixKind::Suggestion),
        // `typeof missing === undefined` is `false`, so this must not be applied automatically
        ("typeof foo === undefined", "typeof foo === undefined", None, FixKind::SafeFix),
    ];

    Tester::new(ValidTypeof::NAME, ValidTypeof::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
