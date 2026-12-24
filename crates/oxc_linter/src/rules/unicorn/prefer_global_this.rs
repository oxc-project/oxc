use oxc_ast::{AstKind, ast::Expression};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_syntax::operator::UnaryOperator;

use crate::{AstNode, ast_util::iter_outer_expressions, context::LintContext, rule::Rule};

fn prefer_global_this_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Prefer `globalThis` over environment-specific global aliases like `window`, `self`, and `global`.")
        .with_help("Replace the alias with `globalThis`.")
        .with_note("https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/globalThis")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct PreferGlobalThis;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Enforces the use of [`globalThis`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/globalThis) instead of
    /// environment‑specific global object aliases (`window`, `self`, or `global`).
    ///
    /// Using the standard `globalThis` makes your code portable across browsers, Web Workers, Node.js,
    /// and future JavaScript runtimes.
    ///
    /// ### Why is this bad?
    ///
    /// **Portability** – `window` is only defined in browser main threads, `self` is used in Web Workers,
    /// and `global` is Node‑specific. Choosing the wrong alias causes runtime crashes when the code is
    /// executed outside of its original environment.
    ///
    /// **Clarity** – `globalThis` clearly communicates that you are referring to the global object itself
    /// rather than a particular platform.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// // Browser‑only
    /// window.alert("Hi");
    ///
    /// // Node‑only
    /// if (typeof global.Buffer !== "undefined") {}
    ///
    /// // Web Worker‑only
    /// self.postMessage("done");
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// globalThis.alert("Hi");
    ///
    /// if (typeof globalThis.Buffer !== "undefined") {}
    ///
    /// globalThis.postMessage("done");
    /// ```
    PreferGlobalThis,
    unicorn,
    style,
    recommended,
    suggestion,
    version = "0.16.12",
    short_description = "Prefer `globalThis` over environment-specific global aliases like `window`, `self`, and `global`.",
);

impl Rule for PreferGlobalThis {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::IdentifierReference(ident) = node.kind() else { return };

        if !matches!(ident.name.as_str(), "window" | "self" | "global")
            || is_typeof_operand(node, ctx)
            || is_computed_member_expression_object(node, ctx)
            || !ctx.is_reference_to_global_variable(ident)
        {
            return;
        }

        if let AstKind::StaticMemberExpression(e) = ctx.nodes().parent_kind(node.id())
            && let Expression::Identifier(ident) = &e.object
            && ctx.row_context().read(ident).name == "window"
            && WINDOW_SPECIFIC_APIS.contains(&e.property.name.as_str())
        {
            if matches!(
                e.property.name.as_str(),
                "addEventListener" | "removeEventListener" | "dispatchEvent"
            ) {
                let Some(AstKind::CallExpression(call_expr)) =
                    ctx.nodes().ancestor_kinds(node.id()).nth(1)
                else {
                    return;
                };
                if call_expr.callee.span_in(ctx.row_context()) != e.span() {
                    return;
                }
                if let Some(Expression::StringLiteral(lit)) =
                    call_expr.arguments.first().and_then(|arg| arg.as_expression())
                    && lit
                        .value
                        .as_str()
                        .is_some_and(|value| WINDOW_SPECIFIC_EVENTS.contains(&value))
                {
                    return;
                }
            } else {
                return;
            }
        }

        ctx.diagnostic_with_suggestion(prefer_global_this_diagnostic(ident.span), |fixer| {
            fixer.replace(ident.span, "globalThis")
        });
    }
}

fn is_typeof_operand(node: &AstNode<'_>, ctx: &LintContext<'_>) -> bool {
    matches!(
        iter_outer_expressions(ctx.nodes(), node.id()).next(),
        Some(AstKind::UnaryExpression(unary)) if unary.operator == UnaryOperator::Typeof
    )
}

/// `window[foo]`, `self[bar]`, etc. are allowed.
fn is_computed_member_expression_object(node: &AstNode<'_>, ctx: &LintContext<'_>) -> bool {
    let AstKind::ComputedMemberExpression(member_expr) = ctx.nodes().parent_kind(node.id()) else {
        return false;
    };
    let Expression::Identifier(obj_ident) =
        &member_expr.object.get_inner_expression_in(ctx.row_context())
    else {
        return false;
    };
    obj_ident.span == node.kind().span()
}

const WINDOW_SPECIFIC_APIS: &[&str] = &[
    // Properties and methods
    // https://html.spec.whatwg.org/multipage/nav-history-apis.html#the-window-object
    "name",
    "locationbar",
    "menubar",
    "personalbar",
    "scrollbars",
    "statusbar",
    "toolbar",
    "status",
    "close",
    "closed",
    "stop",
    "focus",
    "blur",
    "frames",
    "length",
    "top",
    "opener",
    "parent",
    "frameElement",
    "open",
    "originAgentCluster",
    "postMessage",
    // Events commonly associated with "window"
    "onresize",
    "onblur",
    "onfocus",
    "onload",
    "onscroll",
    "onscrollend",
    "onwheel",
    "onbeforeunload",
    "onmessage",
    "onmessageerror",
    "onpagehide",
    "onpagereveal",
    "onpageshow",
    "onpageswap",
    "onunload",
    // To add/remove/dispatch events that are commonly associated with "window"
    // https://www.w3.org/TR/DOM-Level-2-Events/events.html#Events-flow
    "addEventListener",
    "removeEventListener",
    "dispatchEvent",
    // https://dom.spec.whatwg.org/#idl-index
    "event", // Deprecated and quirky, best left untouched
    // https://drafts.csswg.org/cssom-view/#idl-index
    "screen",
    "visualViewport",
    "moveTo",
    "moveBy",
    "resizeTo",
    "resizeBy",
    "innerWidth",
    "innerHeight",
    "outerWidth",
    "outerHeight",
    "scrollX",
    "pageXOffset",
    "scrollY",
    "pageYOffset",
    "scroll",
    "scrollTo",
    "scrollBy",
    "screenX",
    "screenLeft",
    "screenY",
    "screenTop",
    "screenWidth",
    "screenHeight",
    "devicePixelRatio",
];

//  Allow `on<event>` where <event> is in the windowSpecificEvents set from reference implementation.
const WINDOW_SPECIFIC_EVENTS: &[&str] = &[
    "resize",
    "blur",
    "focus",
    "load",
    "scroll",
    "scrollend",
    "wheel",
    "beforeunload",
    "message",
    "messageerror",
    "pagehide",
    "pagereveal",
    "pageshow",
    "pageswap",
    "unload",
];

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        "globalThis",
        "globalThis.foo",
        "globalThis[foo]",
        "globalThis.foo()",
        "const { foo } = globalThis",
        "function foo (window) {}",
        "function foo (global) {}",
        "var foo = function foo (window) {}",
        "var foo = function foo (global) {}",
        "var window = {}",
        "let global = {}",
        "const global = {}",
        "function foo (window) {
                window.foo();
            }",
        "var window = {};
            function foo () {
                window.foo();
            }",
        "foo.window",
        "foo.global",
        r#"import window from "xxx""#,
        r#"import * as window from "xxx""#,
        r#"import window, {foo} from "xxx""#,
        r#"export { window }  from "xxx""#,
        r#"export * as window from "xxx";"#,
        "try {
            } catch (window) {}",
        r#"window.name = "foo""#,
        "window.addEventListener",
        "window.innerWidth",
        "window.innerHeight",
        r#"window.addEventListener("resize", () => {})"#,
        "window.onresize = function () {}",
        // TODO: Get this passing.
        // r#"'open' in window; window.open("https://example.com")"#,
        "const {window} = jsdom()
            window.jQuery = jQuery;",
        "({ foo: window.name } =  {})",
        "[window.name] = []",
        "window[foo]",
        "window[title]",
        r#"window["foo"]"#,
        "function f(fake) { const window = fake; return window.foo }; window[key]",
        "expect(window.addEventListener).toHaveBeenCalled();",
        "expect(window.removeEventListener).toHaveBeenCalled();",
        "expect(window.dispatchEvent).toHaveBeenCalled();",
        "typeof window",
        r#"typeof window !== "undefined""#,
        r#"typeof self !== "undefined""#,
        r#"typeof global !== "undefined""#,
        "typeof (window)",
        "typeof ((self))",
        "typeof (global)",
    ];

    let fail = vec![
        "global",
        "self",
        "window",
        "window.foo",
        "window.foo()",
        "window > 10",
        "10 > window",
        "window ?? 10",
        "10 ?? window",
        "window.foo = 123",
        "window = 123",
        "obj.a = window",
        "function* gen() {
              yield window
            }",
        "async function gen() {
              await window
            }",
        "window ? foo : bar",
        "foo ? window : bar",
        "foo ? bar : window",
        "function foo() {
              return window
            }",
        "new window()",
        "const obj = {
                foo: window.foo,
                bar: window.bar,
                window: window
            }",
        "function sequenceTest() {
                let x, y;
                x = (y = 10, y + 5, window);
                console.log(x, y);
            }",
        "window`Hello ${42} World`",
        "tag`Hello ${window.foo} World`",
        "var str = `hello ${window.foo} world!`",
        "delete window.foo",
        "++window",
        "++window.foo",
        "for (var attr in window) {
            }",
        "for (window.foo = 0; i < 10; window.foo++) {
            }",
        "for (const item of window.foo) {
            }",
        "for (const item of window) {
            }",
        "switch (window) {}",
        "switch (true) {
                case window:
                    break;
            }",
        "switch (true) {
                case window.foo:
                    break;
            }",
        "while (window) {
            }",
        "do {} while (window) {}",
        "if (window) {}",
        "throw window",
        "var foo = window",
        "function foo (name = window) {
            }",
        "self.innerWidth",
        "self.innerHeight",
        "window.crypto",
        r#"window.addEventListener("play", () => {})"#,
        "window.onplay = function () {}",
        "function greet({ name = window.foo }) {}",
        "({ foo: window.foo } =  {})",
        "[window.foo] = []",
        "foo[window]",
        "foo[window.foo]",
        "'foo' in window",
        "'foo' in global",
        r#"typeof window.something === "function""#,
        r#"typeof self.something === "function""#,
        r#"typeof global.something === "function""#,
        "global.global_did_not_declare_in_language_options",
        "window.window_did_not_declare_in_language_options",
        "self.self_did_not_declare_in_language_options",
        "self.location",
        "self.navigator",
        "self.name",
        r#"self.postMessage("done")"#,
        r#"self.importScripts("a.js")"#,
        "self.onconnect = function () {}",
        "self.onerror = function () {}",
        "self.onlanguagechange = function () {}",
        "self.onoffline = function () {}",
        "self.ononline = function () {}",
        r#"self.addEventListener("message", () => {})"#,
        r#"self.removeEventListener("message", () => {})"#,
        r#"self.dispatchEvent(new Event("message"))"#,
        "self.self",
        "self.onrejectionhandled = function () {}",
        "self.onunhandledrejection = function () {}",
    ];

    let fix = vec![
        ("global", "globalThis"),
        ("self", "globalThis"),
        ("window", "globalThis"),
        ("window.foo", "globalThis.foo"),
        ("window.foo()", "globalThis.foo()"),
        ("window > 10", "globalThis > 10"),
        ("10 > window", "10 > globalThis"),
        ("window ?? 10", "globalThis ?? 10"),
        ("10 ?? window", "10 ?? globalThis"),
        ("window.foo = 123", "globalThis.foo = 123"),
        ("window = 123", "globalThis = 123"),
        ("obj.a = window", "obj.a = globalThis"),
        (
            "function* gen() {
              yield window
            }",
            "function* gen() {
              yield globalThis
            }",
        ),
        (
            "async function gen() {
              await window
            }",
            "async function gen() {
              await globalThis
            }",
        ),
        ("window ? foo : bar", "globalThis ? foo : bar"),
        ("foo ? window : bar", "foo ? globalThis : bar"),
        ("foo ? bar : window", "foo ? bar : globalThis"),
        (
            "function foo() {
              return window
            }",
            "function foo() {
              return globalThis
            }",
        ),
        ("new window()", "new globalThis()"),
        (
            "const obj = {
                foo: window.foo,
                bar: window.bar,
                window: window
            }",
            "const obj = {
                foo: globalThis.foo,
                bar: globalThis.bar,
                window: globalThis
            }",
        ),
        (
            "function sequenceTest() {
                let x, y;
                x = (y = 10, y + 5, window);
                console.log(x, y);
            }",
            "function sequenceTest() {
                let x, y;
                x = (y = 10, y + 5, globalThis);
                console.log(x, y);
            }",
        ),
        ("window`Hello ${42} World`", "globalThis`Hello ${42} World`"),
        ("tag`Hello ${window.foo} World`", "tag`Hello ${globalThis.foo} World`"),
        ("var str = `hello ${window.foo} world!`", "var str = `hello ${globalThis.foo} world!`"),
        ("delete window.foo", "delete globalThis.foo"),
        ("++window", "++globalThis"),
        ("++window.foo", "++globalThis.foo"),
        (
            "for (var attr in window) {
            }",
            "for (var attr in globalThis) {
            }",
        ),
        (
            "for (window.foo = 0; i < 10; window.foo++) {
            }",
            "for (globalThis.foo = 0; i < 10; globalThis.foo++) {
            }",
        ),
        (
            "for (const item of window.foo) {
            }",
            "for (const item of globalThis.foo) {
            }",
        ),
        (
            "for (const item of window) {
            }",
            "for (const item of globalThis) {
            }",
        ),
        ("switch (window) {}", "switch (globalThis) {}"),
        (
            "switch (true) {
                case window:
                    break;
            }",
            "switch (true) {
                case globalThis:
                    break;
            }",
        ),
        (
            "switch (true) {
                case window.foo:
                    break;
            }",
            "switch (true) {
                case globalThis.foo:
                    break;
            }",
        ),
        (
            "while (window) {
            }",
            "while (globalThis) {
            }",
        ),
        ("do {} while (window) {}", "do {} while (globalThis) {}"),
        ("if (window) {}", "if (globalThis) {}"),
        ("throw window", "throw globalThis"),
        ("var foo = window", "var foo = globalThis"),
        (
            "function foo (name = window) {
            }",
            "function foo (name = globalThis) {
            }",
        ),
        ("self.innerWidth", "globalThis.innerWidth"),
        ("self.innerHeight", "globalThis.innerHeight"),
        ("window.crypto", "globalThis.crypto"),
        (
            r#"window.addEventListener("play", () => {})"#,
            r#"globalThis.addEventListener("play", () => {})"#,
        ),
        ("window.onplay = function () {}", "globalThis.onplay = function () {}"),
        (
            "function greet({ name = window.foo }) {}",
            "function greet({ name = globalThis.foo }) {}",
        ),
        ("({ foo: window.foo } =  {})", "({ foo: globalThis.foo } =  {})"),
        ("[window.foo] = []", "[globalThis.foo] = []"),
        ("foo[window]", "foo[globalThis]"),
        ("foo[window.foo]", "foo[globalThis.foo]"),
        (
            r#"typeof window.something === "function""#,
            r#"typeof globalThis.something === "function""#,
        ),
        (
            r#"typeof self.something === "function""#,
            r#"typeof globalThis.something === "function""#,
        ),
        (
            r#"typeof global.something === "function""#,
            r#"typeof globalThis.something === "function""#,
        ),
        (
            "global.global_did_not_declare_in_language_options",
            "globalThis.global_did_not_declare_in_language_options",
        ),
        (
            "window.window_did_not_declare_in_language_options",
            "globalThis.window_did_not_declare_in_language_options",
        ),
        (
            "self.self_did_not_declare_in_language_options",
            "globalThis.self_did_not_declare_in_language_options",
        ),
        ("self.location", "globalThis.location"),
        ("self.navigator", "globalThis.navigator"),
        ("self.name", "globalThis.name"),
        (r#"self.postMessage("done")"#, r#"globalThis.postMessage("done")"#),
        (r#"self.importScripts("a.js")"#, r#"globalThis.importScripts("a.js")"#),
        ("self.onconnect = function () {}", "globalThis.onconnect = function () {}"),
        ("self.onerror = function () {}", "globalThis.onerror = function () {}"),
        ("self.onlanguagechange = function () {}", "globalThis.onlanguagechange = function () {}"),
        ("self.onoffline = function () {}", "globalThis.onoffline = function () {}"),
        ("self.ononline = function () {}", "globalThis.ononline = function () {}"),
        (
            r#"self.addEventListener("message", () => {})"#,
            r#"globalThis.addEventListener("message", () => {})"#,
        ),
        (
            r#"self.removeEventListener("message", () => {})"#,
            r#"globalThis.removeEventListener("message", () => {})"#,
        ),
        (
            r#"self.dispatchEvent(new Event("message"))"#,
            r#"globalThis.dispatchEvent(new Event("message"))"#,
        ),
        ("self.self", "globalThis.self"),
        (
            "self.onrejectionhandled = function () {}",
            "globalThis.onrejectionhandled = function () {}",
        ),
        (
            "self.onunhandledrejection = function () {}",
            "globalThis.onunhandledrejection = function () {}",
        ),
        (
            r#"const root = typeof self !== "undefined" ? self : globalThis;"#,
            r#"const root = typeof self !== "undefined" ? globalThis : globalThis;"#,
        ),
    ];

    Tester::new(PreferGlobalThis::NAME, PreferGlobalThis::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}

#[test]
fn test_typeof_typescript() {
    use crate::tester::Tester;

    let pass = vec![
        "typeof (window as unknown);",
        "typeof (self as unknown);",
        "typeof (global as unknown);",
        "typeof (window satisfies unknown);",
        "typeof (self satisfies unknown);",
        "typeof (global satisfies unknown);",
        "typeof (<unknown>window);",
        "typeof (<unknown>self);",
        "typeof (<unknown>global);",
        "typeof window!;",
        "typeof self!;",
        "typeof global!;",
        "typeof (window<unknown>);",
        "typeof (self<unknown>);",
        "typeof (global<unknown>);",
        "typeof (((window as unknown)!) satisfies unknown);",
    ];

    let fail = vec![
        "typeof (window as unknown).value;",
        "typeof (<unknown>self).value;",
        "typeof (global!).value;",
        "typeof (0, window);",
        "typeof !self;",
    ];

    let fix = vec![
        ("typeof (window as unknown).value;", "typeof (globalThis as unknown).value;"),
        ("typeof (<unknown>self).value;", "typeof (<unknown>globalThis).value;"),
        ("typeof (global!).value;", "typeof (globalThis!).value;"),
        ("typeof (0, window);", "typeof (0, globalThis);"),
        ("typeof !self;", "typeof !globalThis;"),
    ];

    Tester::new(PreferGlobalThis::NAME, PreferGlobalThis::PLUGIN, pass, fail)
        .change_rule_path_extension("ts")
        .with_snapshot_suffix("typescript")
        .expect_fix(fix)
        .test_and_snapshot();
}
