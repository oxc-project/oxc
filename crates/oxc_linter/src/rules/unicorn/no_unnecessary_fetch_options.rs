use indexmap::IndexMap;
use rustc_hash::FxBuildHasher;

use oxc_ast::{
    AstKind, StaticPropertyName,
    ast::{Expression, ObjectExpression, ObjectPropertyKind, PropertyKey, VariableDeclarationKind},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_syntax::line_terminator::is_line_terminator;

use crate::{
    AstNode,
    ast_util::{get_declaration_of_variable, variable_declaration_kind},
    context::{ContextHost, LintContext},
    rule::Rule,
    utils::static_string_value,
};

#[derive(Debug, Default, Clone)]
pub struct NoUnnecessaryFetchOptions;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Reports empty options and redundant settings in `fetch()` and `new Request()`.
    ///
    /// ### Why is this bad?
    ///
    /// Explicit defaults make it harder to see which settings change a request.
    /// For example, a URL uses `GET` by default. When the input may be a
    /// `Request`, the same setting can override its method, so the rule keeps it.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// fetch("/items", { method: "GET", headers: {} });
    /// new Request(url, {});
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// fetch("/items");
    /// new Request(url);
    /// fetch(existingRequest, { method: "GET", headers: {} });
    /// ```
    NoUnnecessaryFetchOptions,
    unicorn,
    style,
    recommended,
    conditional_fix,
    version = "next",
    short_description = "Disallow unnecessary options in `fetch()` and `new Request()`.",
);

impl Rule for NoUnnecessaryFetchOptions {
    fn should_run(&self, ctx: &ContextHost) -> bool {
        let globals = ctx.semantic().scoping().root_unresolved_references();
        globals.contains_key("fetch") || globals.contains_key("Request")
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let (callee, name, args) = match node.kind() {
            AstKind::CallExpression(call) if !call.optional => {
                (&call.callee, "fetch", &call.arguments)
            }
            AstKind::NewExpression(new) => (&new.callee, "Request", &new.arguments),
            _ => return,
        };
        let [input, options, rest @ ..] = args.as_slice() else { return };
        if !is_global(callee, name, ctx) {
            return;
        }
        let Some(input) = input.as_expression() else { return };
        let Some(Expression::ObjectExpression(object)) =
            options.as_expression().map(Expression::get_inner_expression)
        else {
            return;
        };
        let final_arg = rest.is_empty().then(|| Span::new(input.span().end, node.span().end - 1));
        if object.properties.is_empty() {
            if let Some(span) = final_arg {
                let diagnostic = OxcDiagnostic::warn("Remove unnecessary empty fetch options.")
                    .with_label(object.span);
                report(diagnostic, span, ctx);
            }
            return;
        }
        let known_url = match input.get_inner_expression() {
            Expression::StringLiteral(_) | Expression::TemplateLiteral(_) => true,
            Expression::NewExpression(new) => {
                !new.arguments.is_empty() && is_global(&new.callee, "URL", ctx)
            }
            _ => false,
        };
        check_options(object, known_url, final_arg, ctx);
    }
}

fn is_global(expr: &Expression<'_>, name: &str, ctx: &LintContext<'_>) -> bool {
    expr.get_identifier_reference()
        .is_some_and(|id| id.name == name && ctx.is_reference_to_global_variable(id))
}

fn report(diagnostic: OxcDiagnostic, span: Span, ctx: &LintContext<'_>) {
    if ctx.has_comments_between(span) {
        ctx.diagnostic(diagnostic);
    } else {
        ctx.diagnostic_with_fix(diagnostic, |fixer| fixer.delete_range(span));
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Keep,
    Report,
    Remove,
}

fn check_options<'a>(
    object: &'a ObjectExpression<'a>,
    known_url: bool,
    final_arg: Option<Span>,
    ctx: &LintContext<'a>,
) {
    let mut options: IndexMap<StaticPropertyName<'a>, _, FxBuildHasher> = IndexMap::default();
    for entry in &object.properties {
        // Removing a property can expose an earlier value or an inherited option.
        let ObjectPropertyKind::ObjectProperty(property) = entry else { return };
        let Some((name, safe_key)) = key_name(&property.key, ctx) else { return };
        let Some(key) = name.as_str() else { return };
        if key == "__proto__" {
            return;
        }
        let action = option_action(key, &property.value, known_url, safe_key, ctx);
        if options.insert(name, (property.key.span(), action)).is_some() {
            return;
        }
    }
    let mut end = 0;
    for (i, (name, &(key, action))) in options.iter().enumerate() {
        if action == Action::Keep {
            continue;
        }
        let diagnostic =
            OxcDiagnostic::warn(format!("Remove unnecessary `{}` fetch option.", name.display()))
                .with_label(key);
        if action == Action::Report || i < end || ctx.has_comments_between(object.span) {
            ctx.diagnostic(diagnostic);
            continue;
        }
        // Remove adjacent defaults together so edits never compete for a comma.
        end = i + 1;
        while end < options.len() && options[end].1 == Action::Remove {
            end += 1;
        }
        if i == 0 && end == options.len() {
            if let Some(span) = final_arg {
                report(diagnostic, span, ctx);
            } else {
                ctx.diagnostic_with_fix(diagnostic, |fixer| fixer.replace(object.span, "{}"));
            }
        } else {
            report(diagnostic, removal_range(object, i, end, ctx), ctx);
        }
    }
}

fn removal_range(
    object: &ObjectExpression<'_>,
    start: usize,
    end: usize,
    ctx: &LintContext<'_>,
) -> Span {
    let properties = &object.properties;
    let last = properties[end - 1].span().end;
    let Some(next) = properties.get(end) else {
        return Span::new(properties[start - 1].span().end, last);
    };
    let first = properties[start].span().start;
    let next = next.span().start;
    let gap = ctx.source_range(Span::new(last, next));
    if start > 0 && gap.contains(is_line_terminator) {
        let previous = properties[start - 1].span().end;
        let before = ctx.source_range(Span::new(previous, first));
        if !before.contains(is_line_terminator) {
            return Span::new(previous, last);
        }
    }
    Span::new(first, next)
}

fn key_name<'a>(
    key: &'a PropertyKey<'a>,
    ctx: &LintContext<'a>,
) -> Option<(StaticPropertyName<'a>, bool)> {
    if matches!(key, PropertyKey::RegExpLiteral(_)) {
        return None;
    }
    if let Some(name) = key.static_name() {
        return Some((name, true));
    }
    let (value, safe) = resolve(key.as_expression()?, ctx);
    Some((static_string_value(value, ctx.allocator())?.into(), safe))
}

// A sequence or a read before initialization can have observable behavior
// even when the final value is known.
fn resolve<'a>(value: &'a Expression<'a>, ctx: &LintContext<'a>) -> (&'a Expression<'a>, bool) {
    let value = value.get_inner_expression();
    match value {
        Expression::SequenceExpression(seq) => {
            (seq.expressions.last().unwrap().get_inner_expression(), false)
        }
        Expression::Identifier(id)
            if let Some(declaration) = get_declaration_of_variable(id, ctx)
                && let AstKind::VariableDeclarator(decl) = declaration.kind()
                && decl.id.is_binding_identifier()
                && variable_declaration_kind(decl, ctx.nodes())
                    .is_some_and(VariableDeclarationKind::is_const)
                && let Some(init) = &decl.init =>
        {
            // A hoisted function may run before its enclosing const is initialized.
            // Switch cases also share a scope without guaranteeing execution order.
            let safe = decl.span.end <= id.span.start
                && declaration.scope_id()
                    == ctx.scoping().get_reference(id.reference_id()).scope_id()
                && ctx
                    .nodes()
                    .ancestors(declaration.id())
                    .nth(1)
                    .is_some_and(|parent| parent.span().contains_inclusive(id.span));
            (init.get_inner_expression(), safe)
        }
        _ => (value, true),
    }
}

fn option_action<'a>(
    name: &str,
    expr: &'a Expression<'a>,
    known_url: bool,
    safe_key: bool,
    ctx: &LintContext<'a>,
) -> Action {
    if !matches!(
        name,
        "attributionReporting"
            | "body"
            | "browsingTopics"
            | "cache"
            | "credentials"
            | "duplex"
            | "headers"
            | "integrity"
            | "keepalive"
            | "method"
            | "mode"
            | "priority"
            | "redirect"
            | "referrer"
            | "referrerPolicy"
            | "signal"
            | "window"
    ) {
        return Action::Keep;
    }
    let (value, safe_value) = resolve(expr, ctx);
    let redundant = if value.is_void() || is_global(value, "undefined", ctx) {
        true
    } else if !known_url {
        // A nonempty init can reset an existing Request's referrer even for body: null.
        false
    } else {
        match name {
            "body" => value.is_null(),
            "headers" => match expr.get_inner_expression() {
                Expression::ObjectExpression(headers) => headers.properties.is_empty(),
                Expression::ArrayExpression(headers) => headers.elements.is_empty(),
                Expression::NewExpression(headers) => {
                    headers.arguments.is_empty() && is_global(&headers.callee, "Headers", ctx)
                }
                _ => false,
            },
            "keepalive" => matches!(value, Expression::BooleanLiteral(literal) if !literal.value),
            _ => static_string_value(value, ctx.allocator())
                .and_then(oxc_str::JSStr::as_str)
                .is_some_and(|text| match name {
                    "method" => text.eq_ignore_ascii_case("GET"),
                    "cache" => text == "default",
                    "credentials" => text == "same-origin",
                    "integrity" | "referrerPolicy" => text.is_empty(),
                    "mode" => text == "cors",
                    "redirect" => text == "follow",
                    "referrer" => text == "about:client",
                    _ => false,
                }),
        }
    };
    if !redundant {
        Action::Keep
    } else if !safe_key || !safe_value || (value.is_void() && !value.is_void_0()) {
        Action::Report
    } else {
        Action::Remove
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        "fetch(url)",
        "fetch(url, options)",
        "fetch(url, {}, extraArgument)",
        "new Request(url)",
        "new Request(url, options)",
        "new Request(url, {}, extraArgument)",
        r#"fetch(url, {method: "POST"})"#,
        r#"fetch(url, {method: "GET"})"#,
        r#"fetch(url, {method: "HEAD"})"#,
        r#"const modes = new Set(["foo"]); modes.clear(); fetch(url, {body: modes.size ? undefined : value})"#,
        r#"const modes = new Set(["foo"]); modes.clear(); fetch(url, {body: modes.size && undefined})"#,
        r#"const modes = new Set(["foo"]); modes.clear(); fetch(url, {keepalive: (modes.size && false) || value})"#,
        r#"let condition = true; condition = false; fetch(url, {method: condition ? "GET" : value})"#,
        "let condition = true; condition = false; fetch(url, {signal: condition ? undefined : value})",
        r#"const alias = condition; var condition = true; fetch(url, {method: alias ? "GET" : value})"#,
        "const alias = condition; var condition = true; fetch(url, {signal: alias ? undefined : value})",
        r#"const condition = true; let value; fetch(url, {method: condition ? "GET" : value, body})"#,
        r#"const object = {value: true}; Object.defineProperty(object, "value", {get() { return false; }}); fetch(url, {method: object.value ? "GET" : value})"#,
        r#"const object = {value: "GET"}; Object.defineProperty(object, "value", {get() { return "POST"; }}); fetch("/", {method: object.value})"#,
        r#"fetch("/", {method: ({get value() { return "POST"; }}).value})"#,
        r#"const object = {value: "GET"}; Object.defineProperty(object, "value", {get() { return "POST"; }}); fetch("/", {method: String(object.value)})"#,
        r#"const object = {value: "GET"}; Object.defineProperty(object, "value", {get() { return "POST"; }}); fetch("/", {method: ({...object}).value})"#,
        r#"const object = {value: "GET"}; Object.defineProperty(object, "value", {get() { return "POST"; }}); fetch("/", {method: ({value: object.value}).value})"#,
        r#"const object = {value: "GET"}; Object.defineProperty(object, "value", {get() { return "POST"; }}); fetch("/", {method: [object.value][0]})"#,
        r#"const prototype = {value: "GET"}; Object.defineProperty(prototype, "value", {get() { return "POST"; }}); fetch("/", {method: ({__proto__: prototype}).value})"#,
        r#"fetch(url, {method: (sideEffect(), "GET")})"#,
        "fetch(url, {method})",
        r#"let method = "GET"; method = "POST"; fetch(url, {method})"#,
        r#"fetch(url, {mode: "cors"})"#,
        r#"fetch(url, {mode: "same-origin"})"#,
        r#"fetch(url, {credentials: "include"})"#,
        r#"fetch(url, {cache: "reload"})"#,
        r#"fetch(url, {redirect: "manual"})"#,
        r#"fetch(url, {referrer: ""})"#,
        r#"fetch(url, {referrerPolicy: "no-referrer"})"#,
        r#"fetch(url, {integrity: "sha256-abc"})"#,
        "fetch(url, {keepalive: true})",
        r#"fetch(url, {headers: {"x-custom": "value"}})"#,
        "fetch(url, {headers: {}})",
        r#"fetch(url, {headers: new Headers([["x-custom", "value"]])})"#,
        "fetch(url, {headers})",
        r#"fetch(url, {body: ""})"#,
        r#"Array.prototype.join = () => "x"; fetch(url, {referrer: String([])});"#,
        r#"Array.prototype.join = () => "x"; const referrer = String([]); fetch(url, {referrer});"#,
        r#"fetch(url, {priority: "auto"})"#,
        "fetch(url, {window: null})",
        r#"fetch(url, {duplex: "half"})"#,
        r#"fetch(url, {...options, method: "GET"})"#,
        r#"fetch(url, {[key]: value, method: "GET"})"#,
        r#"fetch(url, {method: "POST", method: "GET"})"#,
        r#"fetch(url, {method: "GET", method: "POST"})"#,
        r#"fetch(url, {method: "GET", ["method"]: "POST"})"#,
        r#"fetch(url, {[method]: "POST"})"#,
        r#"fetch(request, {method: "GET"})"#,
        r#"fetch(new Request(url, {method: "POST"}), {method: "GET"})"#,
        r#"fetch(request, {mode: "cors"})"#,
        "fetch(request, {headers: {}})",
        r#"new Request(request, {method: "GET"})"#,
        r#"new Request(url, {method: "GET"})"#,
        "new Request(url, {headers: {}})",
        r#"new Request(new Request(url, {method: "POST"}), {method: "GET"})"#,
        "new fetch(url, {})",
        "Request(url, {})",
        "notFetch(url, {})",
        "new NotRequest(url, {})",
        "const fetch = () => {}; fetch(url, {})",
        "const Request = class {}; new Request(url, {})",
        r#"const URL = class {}; fetch(new URL(url), {method: "GET"})"#,
        r#"const Headers = class {}; fetch("/", {headers: new Headers()})"#,
        r#"fetch(url, {method: "POST" as const})"#,
        "fetch(url, {method: (method satisfies string)})",
        "fetch(url, {body: null})",
        "new Request(url, {body: null})",
        "fetch(request, {body: null})",
        "fetch(url, {body: (sideEffect(), null)})",
        "fetch('/', {method: 'GET', ...options})",
        "fetch('/', {...options, method: 'GET'})",
        "fetch('/', {method: 'GET', ['method']: 'POST'})",
        "fetch('/', {__proto__: defaults, method: 'GET'})",
        "fetch('/', {method: 'GET', [key]: value})",
        "fetch('/', {method: ' GET'})",
        "fetch('/', {mode: 'CORS'})",
        "fetch('/', {headers: new Headers({'X-Id': '1'})})",
        "fetch(new Request('/'), {headers: [], method: 'GET', body: null})",
        "new Request(request, {headers: new Headers(), method: 'GET'})",
        "function f(fetch) { fetch('/', {method: 'GET'}) }",
        "function f(undefined) { fetch('/', {signal: undefined}) }",
        "declare const input: Request | string; fetch(input, {method:'GET'})",
        "declare const request: Request; new Request(request, {headers: []})",
        "fetch('/', {headers: {authorization: token}, method: 'POST'})",
        "fetch('/', {method: 'POST', method: 'GET'})",
        "fetch('/', {method: 'GET', method: 'POST'})",
        "fetch('/', {get method() { return 'GET'; }})",
        "fetch('/', {custom: undefined})",
        "fetch?.('/', {})",
        "fetch(...args, {})",
        "const headers = {}; headers.x = '1'; fetch('/', {headers})",
    ];

    let fail = vec![
        "fetch(url, {})",
        "fetch(url, {},)",
        "new Request(url, {})",
        r#"fetch("https://example.com", {method: "GET"})"#,
        r#"new Request("https://example.com", {method: "GET"})"#,
        r#"fetch(`https://example.com`, {method: "get"})"#,
        r#"fetch(new URL(url), {method: "Get"})"#,
        r#"const method = "GET"; fetch("/", {method})"#,
        r#"fetch("/", {method: `GET`})"#,
        r#"fetch("/", {"method": "GET"})"#,
        r#"fetch("/", {["method"]: "GET"})"#,
        r#"fetch("/", {method: "GET", "": value})"#,
        r#"fetch("/", {headers: {"x-custom": "value"}, method: "GET"})"#,
        r#"fetch("/", {method}); const method = "GET";"#,
        r#"fetch("/", {mode: "cors"})"#,
        r#"new Request("/", {credentials: "same-origin"})"#,
        r#"fetch("/", {credentials: "same-origin"})"#,
        r#"fetch("/", {cache: "default"})"#,
        r#"fetch("/", {redirect: "follow"})"#,
        r#"fetch("/", {referrer: "about:client"})"#,
        r#"fetch("/", {referrerPolicy: ""})"#,
        r#"fetch("/", {integrity: ""})"#,
        r#"fetch("/", {keepalive: false})"#,
        r#"fetch("/", {headers: {}})"#,
        r#"fetch("/", {headers: []})"#,
        r#"new Request("/", {headers: []})"#,
        r#"fetch("/", {headers: new Headers()})"#,
        "fetch(url, {method: undefined})",
        "const signal = undefined; fetch(url, {signal})",
        r#"fetch("/", {signal}); const signal = undefined;"#,
        "fetch(url, {headers: undefined})",
        "fetch(url, {signal: undefined})",
        "fetch(url, {duplex: undefined})",
        "fetch(url, {priority: undefined})",
        "fetch(url, {window: undefined})",
        r#"fetch("/", {body: null},)"#,
        "fetch(request, {method: undefined})",
        r#"fetch("/", {method: "GET"}, extraArgument)"#,
        "fetch(url, /* keep */ {})",
        "fetch(url, {/* keep */})",
        "fetch(url, {}, /* keep */)",
        r#"fetch("/", {method: "GET"} /* keep */)"#,
        "fetch('/', {
                method: 'GET',
                headers: {
                    accept: 'application/json',
                },
            });",
        "fetch('/', {
                method: 'GET',
                credentials: 'same-origin',
            });",
        "fetch('/', {
                // Keep this comment.
                method: 'GET',
            });",
        "fetch('/', {
                method: /* keep */ 'GET',
            });",
        "fetch('/', {
                method: 'GET', // Keep this comment.
                headers: {
                    accept: 'application/json',
                },
            });",
        r#"fetch("/", {method: (sideEffect(), "GET")})"#,
        "fetch(url, {method: void sideEffect()})",
        r#"fetch("/", {[(sideEffect(), "method")]: "GET"})"#,
        r#"fetch("/", {[method]: "GET"}); const method = "method";"#,
        r#"fetch("/", {body: void [, later]}); const later = 1;"#,
        "fetch('/', {
                method:
                    'GET',
                body,
            });",
        "fetch('/', {
                method: 'GET'
                , body,
            });",
        "fetch('/', {
                method: 'GET', body,
            });",
        "fetch('/', {
                body,
                method: 'GET'
            });",
        "fetch('/', {body,
                method: 'GET'});",
        r#"fetch("/", {body, method: "GET",})"#,
        "fetch('/', {body, method: 'GET'
            });",
        "fetch('/', {
                method: 'GET',
                credentials: 'same-origin',
            });",
        "new Request('/', {
                method: 'GET',
                credentials: 'same-origin',
            });",
        r#"fetch("/", {method, credentials: "same-origin"}); const method = "GET";"#,
        "fetch('/', {
                mode: 'no-cors', method: 'GET',
                body: 'payload',
            });",
        "fetch('/', { method: 'GET', body })",
        "fetch('/', {mode: 'no-cors', method: 'GET', body})",
        r#"fetch("/", {method: ("GET" as const)})"#,
        r#"fetch("/", {method: (<const>"GET")})"#,
        r#"fetch("/", {method: ("GET" satisfies string)})"#,
        r#"fetch("/", {method: ("GET"!)})"#,
        r#"fetch("/", {body: (null as null)})"#,
        r#"fetch("/", ({} as const))"#,
        r#"new Request("/", ({} as const))"#,
        r#"fetch("/", ({method: "GET"} as const))"#,
        r#"fetch("/", ({method: "GET"} satisfies RequestInit))"#,
        r#"fetch("/", {body: void {key: 1}})"#,
        r#"fetch("/", {signal: signal<string>}); const signal = undefined;"#,
        r#"const signal = undefined; fetch("/", {signal: signal<string>});"#,
        "fetch('/', {method: 'gEt', headers: new Headers()})",
        "new Request('/', {body: null, cache: 'default'})",
        "fetch('/', {body: (sideEffect(), null)})",
        "fetch('/', {method: 'GET', headers: [], signal, redirect: 'follow'})",
    ];

    let fix = vec![
        (
            "function f(fetch) { return new Request(url, {}); }",
            "function f(fetch) { return new Request(url); }",
        ),
        (
            "fetch('/', {
                method: 'GET',
                credentials: 'same-origin',
            });",
            "fetch('/');",
        ),
        (
            "new Request('/', {
                method: 'GET',
                credentials: 'same-origin',
            });",
            "new Request('/');",
        ),
        (
            r#"fetch("/", {method, credentials: "same-origin"}); const method = "GET";"#,
            r#"fetch("/", {method}); const method = "GET";"#,
        ),
        (
            "fetch('/', {
                mode: 'no-cors', method: 'GET',
                body: 'payload',
            });",
            "fetch('/', {
                mode: 'no-cors',
                body: 'payload',
            });",
        ),
        ("fetch('/', { method: 'GET', body })", "fetch('/', { body })"),
        (
            "fetch('/', {mode: 'no-cors', method: 'GET', body})",
            "fetch('/', {mode: 'no-cors', body})",
        ),
        ("fetch('/', {method: 'gEt', headers: new Headers()})", "fetch('/')"),
        (
            "fetch('/', {method: 'GET', headers: [], signal, redirect: 'follow'})",
            "fetch('/', {signal})",
        ),
        ("fetch('/', {method: 'GET'}, third)", "fetch('/', {}, third)"),
        ("fetch('/', {method: 'GET'},)", "fetch('/')"),
        ("fetch('/', {method: (effect(), 'GET')})", "fetch('/', {method: (effect(), 'GET')})"),
        ("fetch('/', {method: 'GET' /* keep */})", "fetch('/', {method: 'GET' /* keep */})"),
        ("fetch('/', {}, /* keep */)", "fetch('/', {}, /* keep */)"),
        (
            "fetch('/', {method}); const method = 'GET';",
            "fetch('/', {method}); const method = 'GET';",
        ),
        ("fetch('/', {headers: {x: 'y'}, method:'get'})", "fetch('/', {headers: {x: 'y'}})"),
        (
            "fetch(request, {headers: {}, method: 'GET', signal: undefined})",
            "fetch(request, {headers: {}, method: 'GET'})",
        ),
        (
            "start(); const method = 'GET'; function start() { fetch('/', {method}) }",
            "start(); const method = 'GET'; function start() { fetch('/', {method}) }",
        ),
        (
            "start(); const key = 'method'; function start() { fetch('/', {[key]: 'GET'}) }",
            "start(); const key = 'method'; function start() { fetch('/', {[key]: 'GET'}) }",
        ),
        (
            "switch (x) { case 1: const method = 'GET'; break; case 2: fetch('/', {method}) }",
            "switch (x) { case 1: const method = 'GET'; break; case 2: fetch('/', {method}) }",
        ),
    ];

    Tester::new(NoUnnecessaryFetchOptions::NAME, NoUnnecessaryFetchOptions::PLUGIN, pass, fail)
        .change_rule_path_extension("ts")
        .expect_fix(fix)
        .test_and_snapshot();
}
