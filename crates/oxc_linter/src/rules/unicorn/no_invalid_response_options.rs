use oxc_ast::{
    AstKind,
    ast::{Expression, ObjectPropertyKind},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_ecmascript::{
    StringToNumber, ToInt32, ToJsString, ToNumber, WithoutGlobalReferenceInformation,
};
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_str::static_ident;
use oxc_syntax::operator::UnaryOperator;

use crate::{
    AstNode,
    ast_util::{get_declaration_of_variable, variable_declaration_kind},
    context::{ContextHost, LintContext},
    rule::Rule,
};

#[derive(Debug, Default, Clone)]
pub struct NoInvalidResponseOptions;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Checks status codes in `new Response()`, `Response.json()`, and
    /// `Response.redirect()`. Also reports bodies supplied with status
    /// codes 204, 205, or 304.
    ///
    /// ### Why is this bad?
    ///
    /// These APIs throw when the status is outside the allowed range or
    /// when a response that must be empty has a body. Even an empty string
    /// creates a body.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// new Response("", { status: 204 });
    /// Response.json(data, { status: 600 });
    /// Response.redirect(url, 200);
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// new Response(null, { status: 204 });
    /// Response.json(data, { status: 200 });
    /// Response.redirect(url, 302);
    /// ```
    NoInvalidResponseOptions,
    unicorn,
    correctness,
    recommended,
    suggestion,
    version = "next",
    short_description = "Disallow invalid options in `new Response()`, `Response.json()`, and `Response.redirect()`.",
);

impl Rule for NoInvalidResponseOptions {
    fn should_run(&self, ctx: &ContextHost) -> bool {
        ctx.semantic().scoping().root_unresolved_references().contains_key("Response")
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let (receiver, method, args) = match node.kind() {
            AstKind::NewExpression(new) => (&new.callee, None, &new.arguments),
            AstKind::CallExpression(call) if !call.optional => {
                let Expression::StaticMemberExpression(member) = call.callee.without_parentheses()
                else {
                    return;
                };
                let name = member.property.name.as_str();
                if member.optional || !matches!(name, "json" | "redirect") {
                    return;
                }
                (&member.object, Some(name), &call.arguments)
            }
            _ => return,
        };
        let [first, second, ..] = args.as_slice() else { return };
        let Expression::Identifier(id) = receiver.without_parentheses() else { return };
        if id.name != "Response" || !ctx.is_reference_to_global_variable(id) {
            return;
        }
        let (Some(body), Some(options)) = (first.as_expression(), second.as_expression()) else {
            return;
        };
        if method == Some("redirect") {
            if let Some(status) = status_code(options, ctx)
                && !matches!(status, 301 | 302 | 303 | 307 | 308)
            {
                ctx.diagnostic(
                    OxcDiagnostic::warn(
                        "`Response.redirect()` status must be 301, 302, 303, 307, or 308.",
                    )
                    .with_label(options.span()),
                );
            }
            return;
        }
        let Some(value) = status_property(options, ctx) else { return };
        let Some(status) = status_code(value, ctx) else { return };
        match status {
            204 | 205 | 304 if method == Some("json") => {
                ctx.diagnostic(body_diagnostic(status, value.span()));
            }
            204 | 205 | 304 => check_body(body, status, node, ctx),
            200..=599 => {}
            _ => ctx.diagnostic(
                OxcDiagnostic::warn("Response status must be in the range 200 to 599.")
                    .with_label(value.span()),
            ),
        }
    }
}

fn body_diagnostic(status: i32, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("A response with status {status} cannot have a body."))
        .with_label(span)
}

fn resolve<'a>(expr: &'a Expression<'a>, ctx: &LintContext<'a>) -> &'a Expression<'a> {
    let expr = expr.get_inner_expression();
    if let Expression::Identifier(id) = expr
        && let Some(declaration) = get_declaration_of_variable(id, ctx)
        && let AstKind::VariableDeclarator(decl) = declaration.kind()
        && decl.span.end <= id.span.start
        && decl.id.is_binding_identifier()
        && variable_declaration_kind(decl, ctx.nodes())
            .is_some_and(oxc_ast::ast::VariableDeclarationKind::is_const)
        && let Some(init) = &decl.init
    {
        return init.get_inner_expression();
    }
    expr
}

fn status_property<'a>(
    options: &'a Expression<'a>,
    ctx: &LintContext<'a>,
) -> Option<&'a Expression<'a>> {
    let Expression::ObjectExpression(object) = options.get_inner_expression() else { return None };
    // A spread or dynamic key can only override properties to its left.
    for property in object.properties.iter().rev() {
        let key = property.key()?;
        let status = if key.is_computed() {
            match resolve(key.as_expression()?, ctx) {
                Expression::StringLiteral(lit) => lit.value == "status",
                Expression::TemplateLiteral(template) => template.single_quasi()? == "status",
                Expression::NumericLiteral(_) => false,
                _ => return None,
            }
        } else {
            key.is_specific_static_name("status")
        };
        if status {
            let ObjectPropertyKind::ObjectProperty(property) = property else { return None };
            return Some(&property.value);
        }
    }
    None
}

fn primitive_number(expr: &Expression<'_>, ctx: &LintContext<'_>) -> Option<f64> {
    match expr {
        Expression::Identifier(id) if ctx.is_reference_to_global_variable(id) => {
            match id.name.as_str() {
                "Infinity" => Some(f64::INFINITY),
                "NaN" | "undefined" => Some(f64::NAN),
                _ => None,
            }
        }
        Expression::NullLiteral(_)
        | Expression::NumericLiteral(_)
        | Expression::BooleanLiteral(_)
        | Expression::StringLiteral(_) => expr.to_number(&WithoutGlobalReferenceInformation),
        _ => None,
    }
}

// Both defaults (200 for ResponseInit and 302 for redirects) are valid.
fn status_code<'a>(expr: &'a Expression<'a>, ctx: &LintContext<'a>) -> Option<i32> {
    let expr = resolve(expr, ctx);
    let number = match expr {
        Expression::Identifier(id) if id.is_undefined() => return None,
        Expression::UnaryExpression(unary) => {
            let operand = primitive_number(unary.argument.get_inner_expression(), ctx)?;
            match unary.operator {
                UnaryOperator::UnaryPlus => operand,
                UnaryOperator::UnaryNegation => -operand,
                _ => return None,
            }
        }
        Expression::TemplateLiteral(template)
            if template
                .expressions
                .iter()
                .all(|part| is_primitive_literal(part.get_inner_expression())) =>
        {
            let mut text = String::new();
            for (index, quasi) in template.quasis.iter().enumerate() {
                text.push_str(quasi.value.cooked?.as_str()?);
                if let Some(part) = template.expressions.get(index) {
                    text.push_str(
                        &part
                            .get_inner_expression()
                            .to_js_string(&WithoutGlobalReferenceInformation)?,
                    );
                }
            }
            text.as_str().string_to_number()
        }
        _ => primitive_number(expr, ctx)?,
    };
    // Web IDL converts status to an unsigned short before Fetch validates it.
    Some(number.to_int_32().rem_euclid(65_536))
}

fn is_primitive_literal(expr: &Expression<'_>) -> bool {
    expr.is_literal() && !matches!(expr, Expression::RegExpLiteral(_))
}

fn check_body<'a>(
    body: &'a Expression<'a>,
    status: i32,
    node: &AstNode<'a>,
    ctx: &LintContext<'a>,
) {
    let value = resolve(body, ctx);
    let removable = match value {
        Expression::NullLiteral(_) => return,
        Expression::TemplateLiteral(template) => template
            .expressions
            .iter()
            .all(|part| is_primitive_literal(part.get_inner_expression())),
        Expression::ObjectExpression(_)
        | Expression::ArrayExpression(_)
        | Expression::NewExpression(_)
        | Expression::RegExpLiteral(_) => false,
        _ if is_primitive_literal(value) => true,
        _ => return,
    };
    let diagnostic = body_diagnostic(status, body.span());
    if removable && !ctx.has_comments_between(body.span()) {
        ctx.diagnostic_with_suggestion(diagnostic, |fixer| {
            let replacement = if ctx
                .scoping()
                .find_binding(node.scope_id(), static_ident!("undefined"))
                .is_some()
            {
                "void 0"
            } else {
                "undefined"
            };
            fixer.replace(body.span(), replacement)
        });
    } else {
        ctx.diagnostic(diagnostic);
    }
}

#[test]
fn test() {
    use crate::tester::Tester;
    let pass = vec![
        "new Response()",
        r#"new Response("")"#,
        r#"new Response("", {})"#,
        "Response.json(data)",
        "Response.json(data, {})",
        "Response.redirect(url)",
        "Response.redirect(url, undefined)",
        "Response.redirect(url, void sideEffect())",
        r#"Response.redirect(url, "302")"#,
        "const status = +302; Response.redirect(url, status)",
        "new Response(undefined, {status: -65_336})",
        "const body = null; new Response(body, {status: 204})",
        "const body = undefined; new Response(body, {status: 204})",
        "new Response(body, {status: 204})",
        "new Response(getBody(), {status: 204})",
        r#"new Response(condition ? null : "", {status: 204})"#,
        "new Response(JSON.stringify(data), {status: 204})",
        r#"let status = 204; status = 200; new Response("", {status})"#,
        "let status = 200; status = 204; Response.json(data, {status})",
        r#"const options = {status: 204}; options.status = 200; new Response("", options)"#,
        r#"const object = {status: 204}; object.status = 200; new Response("", {status: object.status})"#,
        r#"new Response("", {status: (sideEffect(), 204)})"#,
        r#"const alias = condition; var condition = true; new Response("", {status: alias ? 204 : 200})"#,
        r#"new Response("", {status}); const status = 204;"#,
        r#"new Response(body, {status: 204}); const body = "";"#,
        r#"new Response("", {[key]: 204}); const key = "status";"#,
        r#"new Response("", {status: 204, [key]: 200}); const key = "headers";"#,
        r#"let body = ""; body = null; new Response(body, {status: 204})"#,
        "const status = getStatus(); Response.redirect(url, status)",
        "Response.redirect(url, status)",
        "Response.redirect(url, {})",
        "Response.redirect(url, 200n)",
        "Response.redirect(url, Symbol())",
        r#"Response("", {status: 204})"#,
        r#"new OtherResponse("", {status: 204})"#,
        r#"new globalThis.Response("", {status: 204})"#,
        "OtherResponse.json(data, {status: 204})",
        "globalThis.Response.json(data, {status: 204})",
        "new Response.json(data, {status: 204})",
        "Response.json?.(data, {status: 204})",
        "Response?.json(data, {status: 204})",
        r#"Response["json"](data, {status: 204})"#,
        "Response.redirect?.(url, 200)",
        "Response?.redirect(url, 200)",
        r#"Response["redirect"](url, 200)"#,
        "new Response(...bodies, {status: 204})",
        r#"new Response("", ...options)"#,
        "Response.json(...data, {status: 204})",
        "Response.json(data, ...options)",
        "Response.redirect(...urls, 200)",
        "Response.redirect(url, ...statuses)",
        r#"Response.json(data, {headers: {"invalid header": "value"}})"#,
        r#"Response.redirect("http://:", 302)"#,
        r#"new Response(true ? "" : null, {status: 204})"#,
        "const condition = true; Response.json(data, {status: condition ? 204 : 200})",
        r#"const originalStatus = 204; const status = originalStatus; new Response("", {status})"#,
        r#"const object = {}; mutate(object); new Response(true ? `${object}` : "", {status: 204})"#,
        r#"const object = {}; mutate(object); new Response((`${object}`, "body"), {status: 204})"#,
        r#"const object = {}; Object.defineProperty(object, "valueOf", {value() { return 302; }}); Response.redirect(url, +object)"#,
        r#"const object = {}; Object.defineProperty(object, "toString", {value() { return "302"; }}); Response.redirect(url, `${object}`)"#,
        r#"const object = {}; Object.defineProperty(object, "valueOf", {value() { return 302; }}); const status = +object; Response.redirect(url, status)"#,
        r#"const object = {}; Object.defineProperty(object, "valueOf", {value() { return 1; }}); new Response(+object ? null : "", {status: 204})"#,
        r#"const object = {}; Object.defineProperty(object, "toString", {value() { return "status"; }}); new Response("", {status: 204, [`${object}`]: 200})"#,
        r#"const status = undefined; new Response("", {status})"#,
        "new Response(null as BodyInit | null, {status: 204} as ResponseInit)",
        "new Response(undefined!, {status: 204})",
        "new Response(body as string, {status: 204})",
        "Response.json(data, {status: (200 as number)} satisfies ResponseInit)",
        "const status = +(302 as number); Response.redirect(url, status)",
        r#"const object = {}; Object.defineProperty(object, "toString", {value() { return "302"; }}); Response.redirect(url, `${object as string}`)"#,
        r#"new Response("", {status: 200})"#,
        r#"new Response("", {status: 299})"#,
        r#"new Response("", {status: 300})"#,
        r#"new Response("", {status: 404})"#,
        r#"new Response("", {status: 599})"#,
        r#"new Response("", {status: 599.9})"#,
        r#"new Response("", {status: 65736})"#,
        r#"new Response("", {status: undefined})"#,
        r#"new Response("", {status: void 0})"#,
        r#"new Response("", {status: "200"})"#,
        r#"new Response("", {status})"#,
        r#"new Response("", options)"#,
        r#"new Response("", {status: {valueOf() { return 204; }}})"#,
        r#"new Response("", {status: 204n})"#,
        r#"new Response("", {status: Symbol()})"#,
        r#"new Response("", {status: 204, status: 200})"#,
        r#"new Response("", {status: 204, ...options})"#,
        r#"new Response("", {status: 204, [key]: 200})"#,
        r#"new Response("", {get status() { return 204; }})"#,
        r#"new Response("", {status: 204, set status(value) {}})"#,
        r#"new Response("", {status() { return 204; }})"#,
        r#"new Response("", {status: 204, get status() { return 200; }})"#,
        r#"new Response("", {...{status: 204}})"#,
        r#"Response.json("", {status: 200})"#,
        r#"Response.json("", {status: 299})"#,
        r#"Response.json("", {status: 300})"#,
        r#"Response.json("", {status: 404})"#,
        r#"Response.json("", {status: 599})"#,
        r#"Response.json("", {status: 599.9})"#,
        r#"Response.json("", {status: 65736})"#,
        r#"Response.json("", {status: undefined})"#,
        r#"Response.json("", {status: void 0})"#,
        r#"Response.json("", {status: "200"})"#,
        r#"Response.json("", {status})"#,
        r#"Response.json("", options)"#,
        r#"Response.json("", {status: {valueOf() { return 204; }}})"#,
        r#"Response.json("", {status: 204n})"#,
        r#"Response.json("", {status: Symbol()})"#,
        r#"Response.json("", {status: 204, status: 200})"#,
        r#"Response.json("", {status: 204, ...options})"#,
        r#"Response.json("", {status: 204, [key]: 200})"#,
        r#"Response.json("", {get status() { return 204; }})"#,
        r#"Response.json("", {status: 204, set status(value) {}})"#,
        r#"Response.json("", {status() { return 204; }})"#,
        r#"Response.json("", {status: 204, get status() { return 200; }})"#,
        r#"Response.json("", {...{status: 204}})"#,
        "Response.redirect(url, 301)",
        "Response.redirect(url, 302)",
        "Response.redirect(url, 303)",
        "Response.redirect(url, 307)",
        "Response.redirect(url, 308)",
        "Response.redirect(url, 302.9)",
        "Response.redirect(url, 65838)",
        "new Response(undefined, {status: 204})",
        "new Response(null, {status: 204})",
        "new Response(void sideEffect(), {status: 204})",
        "new Response(undefined, {status: 205})",
        "new Response(null, {status: 205})",
        "new Response(void sideEffect(), {status: 205})",
        "new Response(undefined, {status: 304})",
        "new Response(null, {status: 304})",
        "new Response(void sideEffect(), {status: 304})",
        r#"new Response("", {statusText: "\n"})"#,
        r#"function f(Response) { return new Response("", {status: 204}); }"#,
        "const Response = custom; Response.json({}, {status: 600});",
        "function f(Response) { Response.redirect(url, 200); }",
        r#"new Response("", { status: 204, [Symbol.iterator]: 0, ...unknown })"#,
        r#"new Response("", {status: "0xC8"})"#,
    ];
    let fail = vec![
        "Response.json(null, {status: 304})",
        "Response.json(undefined, {status: 204})",
        r#"const body = ""; new Response(body, {status: 204})"#,
        r#"new Response("", {status: "204"})"#,
        r#"new Response("", {status: 204.9})"#,
        r#"new Response("", {status: +204})"#,
        r#"new Response("", {status: 65_740})"#,
        r#"const status = 205; new Response("", {status})"#,
        "const status = 304; Response.json(data, {status})",
        "const status = 200; Response.redirect(url, status)",
        "Response.redirect(url, null)",
        "Response.redirect(url, false)",
        "Response.redirect(url, NaN)",
        r#"Response.redirect(url, "200")"#,
        r#"const key = "status"; new Response("", {[key]: 204})"#,
        r#"new Response("", {[`status`]: 204})"#,
        r#"new Response("", {status: 204, [0]: 200})"#,
        "Response.redirect(url, 200, ...extraArguments)",
        r#"new ((Response))((("")), (({status: 204})))"#,
        "Response.json(data, {status: 304}).clone()",
        r#"consume(new Response("", {status: 204}))"#,
        r#"new Response(/* before */ "" /* after */, {status: 204})"#,
        "new Response({/* keep */}, {status: 204})",
        "new Response(`body ${object.value}`, {status: 204})",
        "new Response(`body ${sideEffect()}`, {status: 204})",
        r#"new Response("" as string, {status: 204} as ResponseInit)"#,
        r#"new Response(<string>"", <ResponseInit>{status: <number>204})"#,
        r#"new Response("" satisfies string, {status: 204} satisfies ResponseInit)"#,
        r#"new Response(""!, {status: 204}!)"#,
        r#"new Response(("" as string)!, {status: (204 as number)!})"#,
        r#"new Response("" as /* keep */ string, {status: 204})"#,
        "Response.json(data, {status: 304} as ResponseInit)",
        "Response.redirect(url, 200 as number)",
        r#"Response.json(data, {["status" as string]: 304})"#,
        r#"new Response("", {status: +(204 as number)})"#,
        "Response.json(data, {status: -(1 as number)})",
        "Response.redirect(url, `${200 as number}`)",
        r#"const status = +(204 satisfies number); new Response("", {status})"#,
        "Response.redirect(url, -(Infinity as number))",
        "new Response(undefined, {status: 0})",
        "new Response(undefined, {status: 101})",
        "new Response(undefined, {status: 103})",
        "new Response(undefined, {status: 199})",
        "new Response(undefined, {status: 600})",
        "new Response(undefined, {status: 65_536})",
        "new Response(undefined, {status: -1})",
        "new Response(undefined, {status: NaN})",
        "new Response(undefined, {status: Infinity})",
        "new Response(undefined, {status: -Infinity})",
        "new Response(undefined, {status: null})",
        "new Response(undefined, {status: false})",
        "new Response(undefined, {status: true})",
        r#"new Response(undefined, {status: "invalid"})"#,
        r#"new Response("", {status: 200, status: 204})"#,
        r#"new Response("", {get status() { return 200; }, status: 204})"#,
        r#"new Response("", {...options, status: 204})"#,
        r#"new Response("", {[key]: 200, status: 204})"#,
        r#"new Response("", {"status": 204})"#,
        r#"new Response("", {["status"]: 204})"#,
        r#"new Response("", {status: 204, headers: {}})"#,
        r#"new Response("", {status: 204}, ...extraArguments)"#,
        "Response.json(undefined, {status: 0})",
        "Response.json(undefined, {status: 101})",
        "Response.json(undefined, {status: 103})",
        "Response.json(undefined, {status: 199})",
        "Response.json(undefined, {status: 600})",
        "Response.json(undefined, {status: 65_536})",
        "Response.json(undefined, {status: -1})",
        "Response.json(undefined, {status: NaN})",
        "Response.json(undefined, {status: Infinity})",
        "Response.json(undefined, {status: -Infinity})",
        "Response.json(undefined, {status: null})",
        "Response.json(undefined, {status: false})",
        "Response.json(undefined, {status: true})",
        r#"Response.json(undefined, {status: "invalid"})"#,
        r#"Response.json("", {status: 200, status: 204})"#,
        r#"Response.json("", {get status() { return 200; }, status: 204})"#,
        r#"Response.json("", {...options, status: 204})"#,
        r#"Response.json("", {[key]: 200, status: 204})"#,
        r#"Response.json("", {"status": 204})"#,
        r#"Response.json("", {["status"]: 204})"#,
        r#"Response.json("", {status: 204, headers: {}})"#,
        r#"Response.json("", {status: 204}, ...extraArguments)"#,
        "Response.redirect(url, 200)",
        "Response.redirect(url, 300)",
        "Response.redirect(url, 304)",
        "Response.redirect(url, 305)",
        "Response.redirect(url, 306)",
        "Response.redirect(url, 309)",
        "Response.redirect(url, 600)",
        r#"new Response("", {status: 204})"#,
        "Response.json(data, {status: 204})",
        r#"new Response("", {status: 205})"#,
        "Response.json(data, {status: 205})",
        r#"new Response("", {status: 304})"#,
        "Response.json(data, {status: 304})",
        r#"new Response("body", {status: 204})"#,
        "new Response(false, {status: 204})",
        "new Response(0, {status: 204})",
        "new Response([], {status: 204})",
        "new Response({}, {status: 204})",
        "new Response(new Uint8Array(), {status: 204})",
        "new Response(new Blob([]), {status: 204})",
        "new Response(`body ${value}`, {status: 204})",
        "new Response([sideEffect()], {status: 204})",
        "new Response({value: object.value}, {status: 204})",
        "new Response([object], {status: 204})",
        "new Response(`body ${object}`, {status: 204})",
        "new Response({} as /* keep */ BodyInit, {status: 204})",
        r#"new Response({toString() { sideEffect(); return "body"; }}, {status: 204})"#,
        "new Response({get toString() { sideEffect(); return String; }}, {status: 204})",
        r#"const undefined = 204; new Response("body", {status: undefined});"#,
        "const undefined = 200; Response.redirect(url, undefined);",
        r#"function create(undefined) { return new Response("body", {status: 204}); }"#,
        r#"new Response("", {status: 204});"#,
        "new Response(`body ${1}`, {status: 204});",
        "new Response(1n, {status: 204});",
        "new Response(/body/, {status: 204});",
        r#"const object = {}; Object.defineProperty(object, "toString", {get() { sideEffect(); return String; }}); new Response(`${object}`, {status: 204})"#,
        r#"new Response("", {status: "0xCC"})"#,
        "Response.redirect(url, -65236)",
        "Response.json({}, {status: 204, unrelated: value})",
    ];
    let fix = vec![
        (r#"new Response("", {status: 204});"#, "new Response(undefined, {status: 204});"),
        ("new Response(`body ${1}`, {status: 204});", "new Response(undefined, {status: 204});"),
        ("new Response(1n, {status: 204});", "new Response(undefined, {status: 204});"),
        (
            r#"const undefined = 204; new Response("body", {status: undefined});"#,
            "const undefined = 204; new Response(void 0, {status: undefined});",
        ),
        (
            r#"function create(undefined) { return new Response("body", {status: 204}); }"#,
            "function create(undefined) { return new Response(void 0, {status: 204}); }",
        ),
        (
            r#"new Response(/* before */ "" /* after */, {status: 204})"#,
            "new Response(/* before */ undefined /* after */, {status: 204})",
        ),
        ("new Response([], {status: 204})", "new Response([], {status: 204})"),
        (
            "new Response([sideEffect()], {status: 204})",
            "new Response([sideEffect()], {status: 204})",
        ),
        ("new Response(new Blob([]), {status: 204})", "new Response(new Blob([]), {status: 204})"),
        (
            "new Response({value: object.value}, {status: 204})",
            "new Response({value: object.value}, {status: 204})",
        ),
        (
            "new Response(`body ${value}`, {status: 204})",
            "new Response(`body ${value}`, {status: 204})",
        ),
        (
            r#"new Response("" as /* keep */ string, {status: 204})"#,
            r#"new Response("" as /* keep */ string, {status: 204})"#,
        ),
        ("new Response(/body/, {status: 204})", "new Response(/body/, {status: 204})"),
        (
            "new Response({get toString() { sideEffect(); return String; }}, {status: 204})",
            "new Response({get toString() { sideEffect(); return String; }}, {status: 204})",
        ),
    ];
    Tester::new(NoInvalidResponseOptions::NAME, NoInvalidResponseOptions::PLUGIN, pass, fail)
        .change_rule_path_extension("ts")
        .expect_fix(fix)
        .test_and_snapshot();

    let jsx = r#"<Component response={new Response("", {status: 204})} />"#;
    Tester::new(
        NoInvalidResponseOptions::NAME,
        NoInvalidResponseOptions::PLUGIN,
        vec!["<Component response={new Response(null, {status: 204})} />"],
        vec![jsx],
    )
    .expect_fix(vec![(jsx, "<Component response={new Response(undefined, {status: 204})} />")])
    .test();
}
