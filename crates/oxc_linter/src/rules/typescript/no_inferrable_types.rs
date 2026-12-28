use schemars::JsonSchema;
use serde::Deserialize;

use oxc_allocator::ArenaVec;
use oxc_ast::{
    AstKind,
    ast::{
        ChainElement, Expression, FormalParameter, TSType, TSTypeAnnotation, TSTypeName,
        UnaryOperator,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};

use crate::{
    AstNode,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

fn no_inferrable_types_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Type can be trivially inferred from the initializer")
        .with_help("Remove the type annotation")
        .with_label(span)
}

#[derive(Debug, Default, Clone, JsonSchema, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct NoInferrableTypes {
    /// When set to `true`, ignores type annotations on function parameters.
    ignore_parameters: bool,
    /// When set to `true`, ignores type annotations on class properties.
    ignore_properties: bool,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallow explicit type declarations for variables or parameters initialized to a number, string, or boolean.
    ///
    /// ### Why is this bad?
    ///
    /// Explicitly typing variables or parameters that are initialized to a literal value is unnecessary because TypeScript can infer the type from the value.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```ts
    /// const a: number = 5;
    /// const b: string = 'foo';
    /// const c: boolean = true;
    /// const fn = (a: number = 5, b: boolean = true, c: string = 'foo') => {};
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```ts
    /// const a = 5;
    /// const b = 'foo';
    /// const c = true;
    /// const fn = (a = 5, b = true, c = 'foo') => {};
    /// ```
    NoInferrableTypes,
    typescript,
    style,
    suggestion,
    config = NoInferrableTypes,
    version = "0.14.0",
    short_description = "Disallow explicit type declarations for variables or parameters initialized to a number, string, or boolean.",
);

impl Rule for NoInferrableTypes {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::VariableDeclarator(variable_decl) => {
                if let (Some(init), Some(type_annotation)) =
                    (&variable_decl.init, &variable_decl.type_annotation)
                    && is_inferrable_type(type_annotation, init)
                {
                    let delete_span =
                        get_delete_span(ctx, type_annotation.span(), variable_decl.definite, false);
                    report(ctx, type_annotation.span(), delete_span);
                }
            }
            AstKind::Function(function) => {
                self.check_formal_parameters(&function.params.items, ctx);
            }
            AstKind::ArrowFunctionExpression(arrow_function_expression) => {
                self.check_formal_parameters(&arrow_function_expression.params.items, ctx);
            }
            AstKind::PropertyDefinition(property_definition) => {
                // We ignore `readonly` because of Microsoft/TypeScript#14416
                // Essentially a readonly property without a type
                // will result in its value being the type, leading to
                // compile errors if the type is stripped.
                if self.ignore_properties
                    || property_definition.readonly
                    || property_definition.optional
                {
                    return;
                }
                if let (Some(init), Some(type_annotation)) =
                    (&property_definition.value, &property_definition.type_annotation)
                    && is_inferrable_type(type_annotation, init)
                {
                    let delete_span = get_delete_span(
                        ctx,
                        type_annotation.span(),
                        property_definition.definite,
                        false,
                    );
                    report(ctx, type_annotation.span(), delete_span);
                }
            }
            AstKind::AccessorProperty(accessor_property) => {
                if self.ignore_properties {
                    return;
                }
                if let (Some(init), Some(type_annotation)) =
                    (&accessor_property.value, &accessor_property.type_annotation)
                    && is_inferrable_type(type_annotation, init)
                {
                    let delete_span = get_delete_span(
                        ctx,
                        type_annotation.span(),
                        accessor_property.definite,
                        false,
                    );
                    report(ctx, type_annotation.span(), delete_span);
                }
            }
            _ => {}
        }
    }
}

impl NoInferrableTypes {
    fn check_formal_parameters<'a>(
        &self,
        params: &ArenaVec<'a, FormalParameter<'a>>,
        ctx: &LintContext<'a>,
    ) {
        if self.ignore_parameters {
            return;
        }

        for param in params {
            if let Some(init) = &param.initializer
                && let Some(type_annotation) = &param.type_annotation
                && is_inferrable_type(type_annotation, init)
            {
                let delete_span =
                    get_delete_span(ctx, type_annotation.span(), false, param.optional);
                report(ctx, type_annotation.span(), delete_span);
            }
        }
    }
}

/// Get the span to delete, including any `!` (definite) or `?` (optional) before the type annotation.
fn get_delete_span(
    ctx: &LintContext<'_>,
    type_annotation_span: Span,
    definite: bool,
    optional: bool,
) -> Span {
    if definite || optional {
        // Check if there's a `!` or `?` before the `:` in the type annotation
        let start = type_annotation_span.start;
        if start > 0 {
            let source_bytes = ctx.source_text().as_bytes();
            let prev_char = source_bytes[(start - 1) as usize];
            if (definite && prev_char == b'!') || (optional && prev_char == b'?') {
                return Span::new(start - 1, type_annotation_span.end);
            }
        }
    }
    type_annotation_span
}

fn report(ctx: &LintContext, annotation: Span, delete_span: Span) {
    let diagnostic = no_inferrable_types_diagnostic(annotation);
    if ctx.has_comments_between(delete_span) {
        ctx.diagnostic(diagnostic);
    } else {
        ctx.diagnostic_with_suggestion(diagnostic, |fixer| fixer.delete_range(delete_span));
    }
}

fn is_inferrable_type(type_annotation: &TSTypeAnnotation, init: &Expression) -> bool {
    // Assertions can change the inferred type, even when the underlying value is a literal.
    let init = init.without_parentheses();
    match type_annotation.type_annotation.without_parenthesized() {
        TSType::TSStringKeyword(_) => {
            matches!(init, Expression::StringLiteral(_) | Expression::TemplateLiteral(_))
                || is_function_call(init, "String")
        }
        TSType::TSBigIntKeyword(_) => {
            let init = match init {
                Expression::UnaryExpression(unary)
                    if unary.operator == UnaryOperator::UnaryNegation =>
                {
                    unary.argument.without_parentheses()
                }
                _ => init,
            };
            matches!(init, Expression::BigIntLiteral(_)) || is_function_call(init, "BigInt")
        }
        TSType::TSBooleanKeyword(_) => {
            matches!(init, Expression::BooleanLiteral(_))
                || matches!(init, Expression::UnaryExpression(unary) if unary.operator == UnaryOperator::LogicalNot)
                || is_function_call(init, "Boolean")
        }
        TSType::TSNumberKeyword(_) => {
            let init = match init {
                Expression::UnaryExpression(unary)
                    if matches!(
                        unary.operator,
                        UnaryOperator::UnaryPlus | UnaryOperator::UnaryNegation
                    ) =>
                {
                    unary.argument.without_parentheses()
                }
                _ => init,
            };
            matches!(init, Expression::NumericLiteral(_))
                || matches!(init, Expression::Identifier(id) if id.name == "Infinity" || id.name == "NaN")
                || is_function_call(init, "Number")
        }
        TSType::TSNullKeyword(_) => init.is_null(),
        TSType::TSSymbolKeyword(_) => is_function_call(init, "Symbol"),
        TSType::TSTypeReference(reference) if matches!(&reference.type_name, TSTypeName::IdentifierReference(id) if id.name == "RegExp") => {
            matches!(init, Expression::RegExpLiteral(_))
                || matches!(init, Expression::NewExpression(new) if is_identifier(&new.callee, "RegExp"))
                || is_function_call(init, "RegExp")
        }
        TSType::TSUndefinedKeyword(_) => {
            matches!(init, Expression::Identifier(id) if id.is_undefined())
                || matches!(init, Expression::UnaryExpression(unary) if unary.operator.is_void())
        }
        _ => false,
    }
}

fn is_function_call(init: &Expression, name: &str) -> bool {
    let call = match init {
        Expression::CallExpression(call) => call,
        Expression::ChainExpression(chain) => {
            let ChainElement::CallExpression(call) = &chain.expression else { return false };
            call
        }
        _ => return false,
    };
    is_identifier(&call.callee, name)
}

fn is_identifier(expr: &Expression, name: &str) -> bool {
    matches!(expr.without_parentheses(), Expression::Identifier(id) if id.name == name)
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("const a = 10n;", None),
        ("const a = -10n;", None),
        ("const a = BigInt(10);", None),
        ("const a = -BigInt(10);", None),
        ("const a = BigInt?.(10);", None),
        ("const a = -BigInt?.(10);", None),
        ("const a = false;", None),
        ("const a = true;", None),
        ("const a = Boolean(null);", None),
        ("const a = Boolean?.(null);", None),
        ("const a = !0;", None),
        ("const a = 10;", None),
        ("const a = +10;", None),
        ("const a = -10;", None),
        ("const a = Number('1');", None),
        ("const a = +Number('1');", None),
        ("const a = -Number('1');", None),
        ("const a = Number?.('1');", None),
        ("const a = +Number?.('1');", None),
        ("const a = -Number?.('1');", None),
        ("const a = Infinity;", None),
        ("const a = +Infinity;", None),
        ("const a = -Infinity;", None),
        ("const a = NaN;", None),
        ("const a = +NaN;", None),
        ("const a = -NaN;", None),
        ("const a = null;", None),
        ("const a = /a/;", None),
        ("const a = RegExp('a');", None),
        ("const a = RegExp?.('a');", None),
        ("const a = new RegExp('a');", None),
        (r#"const a = "str";"#, None), // Single and double-quotes both work.
        ("const a = 'str';", None),
        ("const a = `str`;", None),
        ("const a = String(1);", None),
        ("const a = String?.(1);", None),
        ("const a = Symbol('a');", None),
        ("const a = Symbol?.('a');", None),
        ("const a = undefined;", None),
        ("const a = void someValue;", None),
        ("const fn = (a = 5, b = true, c = 'foo') => {};", None),
        ("const fn = function (a = 5, b = true, c = 'foo') {};", None),
        ("function fn(a = 5, b = true, c = 'foo') {}", None),
        ("function fn(a: number, b: boolean, c: string) {}", None),
        (
            "
            class Foo {
              a = 5;
              b = true;
              c = 'foo';
            }
                ",
            None,
        ),
        ("class Foo { readonly a: number = 5; }", None),
        (
            "
            class Foo {
              accessor a = 5;
            }
                ",
            None,
        ),
        ("const a: any = 5;", None),
        ("const fn = function (a: any = 5, b: any = true, c: any = 'foo') {};", None),
        (
            "const fn = (a: number = 5, b: boolean = true, c: string = 'foo') => {};",
            Some(serde_json::json!([{ "ignoreParameters": true }])),
        ),
        (
            "function fn(a: number = 5, b: boolean = true, c: string = 'foo') {}",
            Some(serde_json::json!([{ "ignoreParameters": true }])),
        ),
        (
            "const fn = function (a: number = 5, b: boolean = true, c: string = 'foo') {};",
            Some(serde_json::json!([{ "ignoreParameters": true }])),
        ),
        (
            "
            class Foo {
              a: number = 5;
              b: boolean = true;
              c: string = 'foo';
            }
                  ",
            Some(serde_json::json!([{ "ignoreProperties": true }])),
        ),
        (
            "
            class Foo {
              accessor a: number = 5;
            }
                  ",
            Some(serde_json::json!([{ "ignoreProperties": true }])),
        ),
        (
            "
            class Foo {
              a?: number = 5;
              b?: boolean = true;
              c?: string = 'foo';
            }
                  ",
            None,
        ),
        ("class Foo { constructor(public a = true) {} }", None),
        ("let mode: 'dev' = 'dev';", None),
        ("function fail(code: 404 = 404) {}", None),
        ("class State { ready: true = true; }", None),
        ("let version: 1n = 1n;", None),
        ("let count: number = 1 as const;", None),
        ("let enabled: boolean = false satisfies boolean;", None),
        ("let count: number = Number('1') as any;", None),
        ("let count: number = (Number as any)(1);", None),
        ("let count: bigint = +1n;", None),
    ];

    let fail = vec![
        ("const a: bigint = 10n;", None),
        ("const a: bigint = -10n;", None),
        ("const a: bigint = BigInt(10);", None),
        ("const a: bigint = -BigInt(10);", None),
        ("const a: bigint = BigInt?.(10);", None),
        ("const a: bigint = -BigInt?.(10);", None),
        ("const a: boolean = false;", None),
        ("const a: boolean = true;", None),
        ("const a: boolean = Boolean(null);", None),
        ("const a: boolean = Boolean?.(null);", None),
        ("const a: boolean = !0;", None),
        ("const a: number = 10;", None),
        ("const a: number = +10;", None),
        ("const a: number = -10;", None),
        ("const a: number = Number('1');", None),
        ("const a: number = +Number('1');", None),
        ("const a: number = -Number('1');", None),
        ("const a: number = Number?.('1');", None),
        ("const a: number = +Number?.('1');", None),
        ("const a: number = -Number?.('1');", None),
        ("const a: number = Infinity;", None),
        ("const a: number = +Infinity;", None),
        ("const a: number = -Infinity;", None),
        ("const a: number = NaN;", None),
        ("const a: number = +NaN;", None),
        ("const a: number = -NaN;", None),
        ("const a: null = null;", None),
        ("const a: RegExp = /a/;", None),
        ("const a: RegExp = RegExp('a');", None),
        ("const a: RegExp = RegExp?.('a');", None),
        ("const a: RegExp = new RegExp('a');", None),
        (r#"const a: string = "str";"#, None), // This one exists to ensure single and double quotes both work.
        ("const a: string = 'str';", None),
        ("const a: string = `str`;", None),
        ("const a: string = String(1);", None),
        ("const a: string = String?.(1);", None),
        ("const a: symbol = Symbol('a');", None),
        ("const a: symbol = Symbol?.('a');", None),
        ("const a: undefined = undefined;", None),
        ("const a: undefined = void someValue;", None),
        (
            "const fn = (a?: number = 5) => {};",
            Some(serde_json::json!([ { "ignoreParameters": false, }, ])),
        ),
        (
            "
            class A {
              a: number = 1;
            }
                  ",
            Some(serde_json::json!([ { "ignoreProperties": false, }, ])),
        ),
        (
            "const fn = (a: number = 5, b: boolean = true, c: string = 'foo') => {};",
            Some(serde_json::json!([ { "ignoreParameters": false, "ignoreProperties": false, }, ])),
        ),
        (
            "
            class Foo {
              a: number = 5;
              b: boolean = true;
              c: string = 'foo';
            }",
            Some(serde_json::json!([ { "ignoreParameters": false, "ignoreProperties": false, }, ])),
        ),
        (
            "
            class Foo {
              constructor(public a: boolean = true) {}
            }
                  ",
            Some(serde_json::json!([ { "ignoreParameters": false, "ignoreProperties": false, }, ])),
        ),
        (
            "
            class Foo {
              accessor a: number = 5;
            }
                  ",
            None,
        ),
        ("let name: string = ('dev');", None),
        ("let count: (number) = (Number)(1);", None),
        ("let enabled: /* keep */ boolean = false;", None),
    ];

    let fix = vec![
        ("const a: bigint = 10n;", "const a = 10n;", None),
        ("const a: bigint = -10n;", "const a = -10n;", None),
        ("const a: bigint = BigInt(10);", "const a = BigInt(10);", None),
        ("const a: bigint = -BigInt(10);", "const a = -BigInt(10);", None),
        ("const a: bigint = BigInt?.(10);", "const a = BigInt?.(10);", None),
        ("const a: bigint = -BigInt?.(10);", "const a = -BigInt?.(10);", None),
        ("const a: boolean = false;", "const a = false;", None),
        ("const a: boolean = true;", "const a = true;", None),
        ("const a: boolean = Boolean(null);", "const a = Boolean(null);", None),
        ("const a: boolean = Boolean?.(null);", "const a = Boolean?.(null);", None),
        ("const a: boolean = !0;", "const a = !0;", None),
        ("const a: number = 10;", "const a = 10;", None),
        ("const a: number = +10;", "const a = +10;", None),
        ("const a: number = -10;", "const a = -10;", None),
        ("const a: number = Number('1');", "const a = Number('1');", None),
        ("const a: number = +Number('1');", "const a = +Number('1');", None),
        ("const a: number = -Number('1');", "const a = -Number('1');", None),
        ("const a: number = Number?.('1');", "const a = Number?.('1');", None),
        ("const a: number = +Number?.('1');", "const a = +Number?.('1');", None),
        ("const a: number = -Number?.('1');", "const a = -Number?.('1');", None),
        ("const a: number = Infinity;", "const a = Infinity;", None),
        ("const a: number = +Infinity;", "const a = +Infinity;", None),
        ("const a: number = -Infinity;", "const a = -Infinity;", None),
        ("const a: number = NaN;", "const a = NaN;", None),
        ("const a: number = +NaN;", "const a = +NaN;", None),
        ("const a: number = -NaN;", "const a = -NaN;", None),
        ("const a: null = null;", "const a = null;", None),
        ("const a: RegExp = /a/;", "const a = /a/;", None),
        ("const a: RegExp = RegExp('a');", "const a = RegExp('a');", None),
        ("const a: RegExp = RegExp?.('a');", "const a = RegExp?.('a');", None),
        ("const a: RegExp = new RegExp('a');", "const a = new RegExp('a');", None),
        ("const a: string = 'str';", "const a = 'str';", None),
        ("const a: string = `str`;", "const a = `str`;", None),
        ("const a: string = String(1);", "const a = String(1);", None),
        ("const a: string = String?.(1);", "const a = String?.(1);", None),
        ("const a: symbol = Symbol('a');", "const a = Symbol('a');", None),
        ("const a: symbol = Symbol?.('a');", "const a = Symbol?.('a');", None),
        ("const a: undefined = undefined;", "const a = undefined;", None),
        ("const a: undefined = void someValue;", "const a = void someValue;", None),
        // (
        //     "const fn = (a?: number = 5) => {};",
        //     "const fn = (a = 5) => {};",
        //     Some(serde_json::json!([ { "ignoreParameters": false, }, ])),
        // ),
        (
            "
            class A {
              a: number = 1;
            }
                  ",
            "
            class A {
              a = 1;
            }
                  ",
            Some(serde_json::json!([ { "ignoreProperties": false, }, ])),
        ),
        (
            "const fn = (a: number = 5, b: boolean = true, c: string = 'foo') => {};",
            "const fn = (a = 5, b = true, c = 'foo') => {};",
            Some(serde_json::json!([ { "ignoreParameters": false, "ignoreProperties": false, }, ])),
        ),
        (
            "
            class Foo {
              a: number = 5;
              b: boolean = true;
              c: string = 'foo';
            }
                  ",
            "
            class Foo {
              a = 5;
              b = true;
              c = 'foo';
            }
                  ",
            Some(serde_json::json!([ { "ignoreParameters": false, "ignoreProperties": false, }, ])),
        ),
        (
            "
            class Foo {
              constructor(public a: boolean = true) {}
            }
                  ",
            "
            class Foo {
              constructor(public a = true) {}
            }
                  ",
            Some(serde_json::json!([ { "ignoreParameters": false, "ignoreProperties": false, }, ])),
        ),
        (
            "
            class Foo {
              accessor a: number = 5;
            }
                  ",
            "
            class Foo {
              accessor a = 5;
            }
                  ",
            None,
        ),
        ("let name: string = ('dev');", "let name = ('dev');", None),
        ("let count: (number) = (Number)(1);", "let count = (Number)(1);", None),
        (
            "let enabled: /* keep */ boolean = false;",
            "let enabled: /* keep */ boolean = false;",
            None,
        ),
    ];

    Tester::new(NoInferrableTypes::NAME, NoInferrableTypes::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
