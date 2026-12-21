use crate::{
    CompressOptions, default_options, test, test_options, test_options_source_type, test_same,
    test_same_options,
};

#[test]
fn test_while() {
    // Verify while loops are converted to FOR loops.
    test("while(c < b) foo()", "for(; c < b;) foo()");
}

#[test]
fn test_const_to_let() {
    test_same("const x = 1"); // keep top-level (can be replaced with "let" if it's ESM and not exported)
    test("{ const x = 1 }", "{ let x = 1 }");
    test_same("{ const x = 1; x = 2 }"); // keep assign error
    test_same("{ const x = 1; eval('x = 2') }"); // keep assign error
    test("{ const x = 1, y = 2 }", "{ let x = 1, y = 2 }");
    test("{ const { x } = { x: 1 } }", "{ let { x } = { x: 1 } }");
    test("{ const [x] = [1] }", "{ let [x] = [1] }");
    test("{ const [x = 1] = [] }", "{ let [x = 1] = [] }");
    test("for (const x in y);", "for (let x in y);");
    // TypeError: Assignment to constant variable.
    test_same("for (const i = 0; i < 1; i++);");
    test_same("{ const { a, ...b } = foo; b = 123; }");
    test_same("{ const [a, ...b] = foo; b = 123; }");
    test_same("for (const x in [1, 2, 3]) x++");
    test_same("for (const x of [1, 2, 3]) x++");
    test("{ let foo; const bar = undefined; }", "{ let foo, bar; }");
}

#[test]
fn test_void_ident() {
    test("var x; void x", "var x");
    test("void x", "x"); // reference error
}

// Leak regression: Normalize runs before the peephole fixed-point loop, but
// `PassChanges` is live from `MinifierState::new`, so Normalize's typed-helper
// drops are recorded like any pass's and consumed by
// `finish_normalize_pass`. A leaked read makes `x` look referenced, blocking
// unused-declaration removal.
#[test]
fn test_void_ident_does_not_leak_reference() {
    let options = CompressOptions::smallest();
    test_options("let x = 1; void x; console.log(2);", "console.log(2);", &options);
}

#[test]
fn parens() {
    test("(((x)))", "x");
    test("(((a + b))) * c", "(a + b) * c");
}

#[test]
fn drop_console() {
    let options = CompressOptions { drop_console: true, ..default_options() };
    test_options("console.log()", "", &options);
    test_options("(() => console.log())()", "", &options);
    // After `console.log()` is dropped the IIFE body is side-effect-free, so
    // the whole dead call is removed. An empty result still proves the
    // return-position `console.*` call was dropped (otherwise the call would
    // keep the IIFE alive).
    test_options("(() => { try { return console.log() } catch {} })()", "", &options);
    // Keep the bind call and its arguments, while replacing the console method with a no-op.
    test_options(
        "const log = console.log.bind(console); log('hello');",
        "/* @__NO_SIDE_EFFECTS__ */ (() => {}).bind(console)('hello');",
        &options,
    );
    test_options(
        "const error = console['error'].bind(console); error('hello');",
        "/* @__NO_SIDE_EFFECTS__ */ (() => {}).bind(console)('hello');",
        &options,
    );
    // A shadowed `console` is not the global console.
    test_same_options("function f(console) { console.log('x') }", &options);
    test_options(
        "{ let console = { log() {} }; console.log('x') }",
        "({ log() {} }).log('x');",
        &options,
    );
    test_same_options("const console = foo(); console.log.bind(console)", &options);
}

// Same leak class as `test_void_ident_does_not_leak_reference`: dropped
// `console.*` calls (statement position and expression position) contain
// argument subtrees whose resolved references must be deleted from scoping.
#[test]
fn drop_console_does_not_leak_references() {
    let options = CompressOptions { drop_console: true, ..CompressOptions::smallest() };
    // Statement position.
    test_options("let x = 1; console.log(x); foo(2);", "foo(2);", &options);
    // Expression position: the call is replaced with `void 0`.
    test_options("let x = 1; foo(console.log(x));", "foo(void 0);", &options);
}

#[test]
fn drop_debugger() {
    let options = CompressOptions { drop_debugger: true, ..default_options() };

    test_options("debugger", "", &options);
    test_options(
        "export function f(x) { debugger; if (x) debugger; return x }",
        "export function f(x) { return x }",
        &options,
    );
    test_options(
        "export function f(x) { debugger; if (x) { debugger; } return x }",
        "export function f(x) { return x }",
        &options,
    );
    test_options("if (foo()) debugger", "foo()", &options);
    test_options("if (x) debugger; else foo()", "x || foo()", &options);
    test_options("if (x) foo(); else debugger", "x && foo()", &options);
    test_options("while (foo()) debugger", "for (; foo(););", &options);
    test_options("do debugger; while (foo())", "do; while (foo());", &options);
    test_options("for (foo(); bar(); baz()) debugger", "for (foo(); bar(); baz());", &options);
    test_options("for (var x in foo()) debugger", "for (var x in foo());", &options);
    test_options("for (var x of foo()) debugger", "for (var x of foo());", &options);
    test_options("label: debugger", "", &options);
}

#[test]
fn keep_debugger() {
    test_same("export function f(x) { debugger; if (x) debugger; return x }");
    test_same("if (x) debugger; else debugger;");
    test_same("for (; foo();) debugger;");
}

#[test]
fn fold_number_nan() {
    test("foo(Number.NaN)", "foo(NaN)");
    test(
        "function f(NaN) { return [Number.NaN, Number['NaN'], NaN]; }",
        "function f(NaN) { return [0 / 0, 0 / 0, NaN]; }",
    );
    test_same("var Number; foo(Number.NaN)");
    test_same("let Number; foo((void 0).NaN)");
}

#[test]
fn pure_constructors() {
    test("new AggregateError", "AggregateError()");
    test("new ArrayBuffer", "");
    test("new Boolean", "");
    test("new DataView", "new DataView()");
    test("new Date", "");
    test("new Error", "");
    test("new EvalError", "");
    test("new Map", "");
    test("new Number", "");
    test("new Object", "");
    test("new RangeError", "");
    test("new ReferenceError", "");
    // RegExp with no arguments is valid (returns /(?:)/) and can be removed
    test("new RegExp", "");
    test("new Set", "");
    test("new String", "");
    test("new SyntaxError", "");
    test("new TypeError", "");
    test("new URIError", "");
    test("new WeakMap", "");
    test("new WeakSet", "");

    test("new AggregateError(null)", "AggregateError(null)");
    test("new ArrayBuffer(null)", "");
    test("new Boolean(null)", "");
    test_same("new DataView(null)");
    test("new Date(null)", "");
    test("new Error(null)", "");
    test("new EvalError(null)", "");
    test("new Map(null)", "");
    test("new Number(null)", "");
    test("new Object(null)", "");
    test("new RangeError(null)", "");
    test("new ReferenceError(null)", "");
    // null is not a string literal, can't statically validate
    test("new RegExp(null)", "RegExp(null)");
    test("new Set(null)", "");
    test("new String(null)", "");
    test("new SyntaxError(null)", "");
    test("new TypeError(null)", "");
    test("new URIError(null)", "");
    test("new WeakMap(null)", "");
    test("new WeakSet(null)", "");

    test("new AggregateError(undefined)", "AggregateError(void 0)");
    test("new ArrayBuffer(undefined)", "");
    test("new Boolean(undefined)", "");
    test_same("new DataView(void 0)");
    test("new Date(undefined)", "");
    test("new Error(undefined)", "");
    test("new EvalError(undefined)", "");
    test("new Map(undefined)", "");
    test("new Number(undefined)", "");
    test("new Object(undefined)", "");
    test("new RangeError(undefined)", "");
    test("new ReferenceError(undefined)", "");
    // undefined is not a string literal, can't statically validate
    test("new RegExp(undefined)", "RegExp(void 0)");
    test("new Set(undefined)", "");
    test("new String(undefined)", "");
    test("new SyntaxError(undefined)", "");
    test("new TypeError(undefined)", "");
    test("new URIError(undefined)", "");
    test("new WeakMap(undefined)", "");
    test("new WeakSet(undefined)", "");

    test("new AggregateError(0)", "AggregateError(0)");
    test("new ArrayBuffer(0)", "");
    test("new Boolean(0)", "");
    test_same("new DataView(0)");
    test("new Date(0)", "");
    test("new Error(0)", "");
    test("new EvalError(0)", "");
    test_same("new Map(0)");
    test("new Number(0)", "");
    test("new Object(0)", "");
    test("new RangeError(0)", "");
    test("new ReferenceError(0)", "");
    // 0 is not a string literal, can't statically validate
    test("new RegExp(0)", "RegExp(0)");
    test_same("new Set(0)");
    test("new String(0)", "");
    test("new SyntaxError(0)", "");
    test("new TypeError(0)", "");
    test("new URIError(0)", "");
    test_same("new WeakMap(0)");
    test_same("new WeakSet(0)");

    test("new AggregateError(10n)", "AggregateError(10n)");
    test_same("new ArrayBuffer(10n)");
    test("new Boolean(10n)", "");
    test_same("new DataView(10n)");
    test_same("new Date(10n)");
    test("new Error(10n)", "");
    test("new EvalError(10n)", "");
    test_same("new Map(10n)");
    test("new Number(10n)", "");
    test("new Object(10n)", "");
    test("new RangeError(10n)", "");
    test("new ReferenceError(10n)", "");
    // 10n is not a string literal, can't statically validate
    test("new RegExp(10n)", "RegExp(10n)");
    test_same("new Set(10n)");
    test("new String(10n)", "");
    test("new SyntaxError(10n)", "");
    test("new TypeError(10n)", "");
    test("new URIError(10n)", "");
    test_same("new WeakMap(10n)");
    test_same("new WeakSet(10n)");

    test("new AggregateError('')", "");
    test("new ArrayBuffer('')", "");
    test("new Boolean('')", "");
    test_same("new DataView('')");
    test("new Date('')", "");
    test("new Error('')", "");
    test("new EvalError('')", "");
    test("new Map('')", "");
    test("new Number('')", "");
    test("new Object('')", "");
    test("new RangeError('')", "");
    test("new ReferenceError('')", "");
    // Empty string is a valid pattern (matches everything)
    test("new RegExp('')", "");
    test("new Set('')", "");
    test("new String('')", "");
    test("new SyntaxError('')", "");
    test("new TypeError('')", "");
    test("new URIError('')", "");
    test("new WeakMap('')", "");
    test("new WeakSet('')", "");

    test("new AggregateError(!0)", "AggregateError(!0)");
    test("new ArrayBuffer(!0)", "");
    test("new Boolean(!0)", "");
    test_same("new DataView(!0)");
    test("new Date(!0)", "");
    test("new Error(!0)", "");
    test("new EvalError(!0)", "");
    test_same("new Map(!0)");
    test("new Number(!0)", "");
    test("new Object(!0)", "");
    test("new RangeError(!0)", "");
    test("new ReferenceError(!0)", "");
    // !0 is not a string literal, can't statically validate
    test("new RegExp(!0)", "RegExp(!0)");
    test_same("new Set(!0)");
    test("new String(!0)", "");
    test("new SyntaxError(!0)", "");
    test("new TypeError(!0)", "");
    test("new URIError(!0)", "");
    test_same("new WeakMap(!0)");
    test_same("new WeakSet(!0)");

    test("new AggregateError([])", "");
    test("new ArrayBuffer([])", "");
    test("new Boolean([])", "");
    test_same("new DataView([])");
    test("new Date([])", "");
    test("new Error([])", "");
    test("new EvalError([])", "");
    test("new Map([])", "");
    test("new Number([])", "");
    test("new Object([])", "");
    test("new RangeError([])", "");
    test("new ReferenceError([])", "");
    // Array arguments are object type, so conversion doesn't happen
    test_same("new RegExp([])");
    test("new Set([])", "");
    test("new String([])", "");
    test("new SyntaxError([])", "");
    test("new TypeError([])", "");
    test("new URIError([])", "");
    test("new WeakMap([])", "");
    test("new WeakSet([])", "");

    test("new AggregateError(a)", "AggregateError(a)");
    test_same("new ArrayBuffer(a)");
    test("new Boolean(a)", "a");
    test_same("new DataView(a)");
    test_same("new Date(a)");
    test("new Error(a)", "Error(a)");
    test("new EvalError(a)", "EvalError(a)");
    test_same("new Map(a)");
    test_same("new Number(a)");
    test("new Object(a)", "a");
    test("new RangeError(a)", "RangeError(a)");
    test("new ReferenceError(a)", "ReferenceError(a)");
    test_same("new RegExp(a)");
    test_same("new Set(a)");
    test_same("new String(a)");
    test("new SyntaxError(a)", "SyntaxError(a)");
    test("new TypeError(a)", "TypeError(a)");
    test("new URIError(a)", "URIError(a)");
    test_same("new WeakMap(a)");
    test_same("new WeakSet(a)");

    test("new DataView(new ArrayBuffer(8))", "");
    test("new DataView(new Set())", "new DataView(/* @__PURE__ */ new Set())");
    test("new Set(new Date())", "new Set(/* @__PURE__ */ new Date())");
    test("new Map(new Set([1]))", "new Map(/* @__PURE__ */ new Set([1]))");
    test("new WeakSet([{}])", "");
    test("new WeakMap([[{}, value()]])", "value()");
    test_same("new String([Symbol()])");

    for expr in
        ["new WeakSet([1])", "new WeakMap([[1, 2]])", "new Int8Array(-1)", "new Date(2025, 1n)"]
    {
        test(&format!("if ({expr}) after()"), &format!("{expr}, after()"));
    }
}

#[test]
fn remove_unused_use_strict_directive() {
    use oxc_span::SourceType;
    let options = default_options();
    let source_type = SourceType::cjs();
    test_options_source_type(
        "'use strict'; function _() { 'use strict' }",
        "'use strict'; function _() {  }",
        source_type,
        &options,
    );
    test_options_source_type(
        "function _() { 'use strict'; function __() { 'use strict' } }",
        "function _() { 'use strict'; function __() { } }",
        source_type,
        &options,
    );
    test("'use strict'; function _() { 'use strict' }", "function _() {}");
    test("'use strict';", "");
}

// Legal comments anchored to a removed `"use strict"` directive are rescued
// by the same preserved-comment orphan flush used for #19750: the
// directive's `span.start` is gone, but the orphan re-anchors at the next
// surviving statement. Pin that for the legal-comment subset of #19748.
// Normal comments above a removed directive are not covered; only comments
// with file-level meaning are preserved when their anchor is removed.

#[test]
fn preserve_legal_comment_above_removed_use_strict() {
    // Both `//!` and `/*! ... */` forms.
    test(
        "//! license\n'use strict';\nexport function foo(){}",
        "//! license\nexport function foo() {}",
    );
    test(
        "/*! banner */\n'use strict';\nexport function foo(){}",
        "/*! banner */\nexport function foo() {}",
    );
}

#[test]
fn preserve_legal_comment_above_removed_inner_function_use_strict() {
    // Redundant inner `"use strict"` is dropped under a strict outer scope;
    // the comment must stay inside the function body, not escape outward.
    test(
        "//! outer\n'use strict';\nexport function f() {\n  //! inner\n  'use strict';\n  bar();\n}",
        "//! outer\nexport function f() {\n\t//! inner\n\tbar();\n}",
    );
}

#[test]
fn preserve_throwing_buffer_lengths_and_uri_arguments() {
    for expression in [
        "new ArrayBuffer(-1)",
        "new ArrayBuffer('-1')",
        "new ArrayBuffer(Infinity)",
        "new ArrayBuffer(9007199254740992)",
        "new ArrayBuffer(0, { get maxByteLength() { foo(); } })",
        "decodeURI('%')",
        "decodeURIComponent('%')",
        "decodeURIComponent('%C0%AF')",
        "decodeURIComponent('%ED%A0%80')",
        r#"encodeURI("\uD800")"#,
        r#"encodeURIComponent("\uDC00")"#,
        "decodeURIComponent(x)",
        "encodeURI(x)",
    ] {
        let expected = if expression == "new ArrayBuffer(Infinity)" {
            "new ArrayBuffer(1e400)"
        } else {
            expression
        };
        test(expression, expected);
        test_options(
            &format!("try {{ const unused = {expression}; after(); }} catch (e) {{ caught(e); }}"),
            &format!("try {{ {expected}, after(); }} catch (e) {{ caught(e); }}"),
            &CompressOptions::smallest(),
        );
    }
    for expression in [
        "new ArrayBuffer(-0.5)",
        "new ArrayBuffer(NaN)",
        "decodeURI('%23')",
        "decodeURIComponent('%F0%9F%98%80')",
        r#"encodeURI("\uD83D\uDE00")"#,
        "encodeURIComponent(123)",
    ] {
        test(expression, "");
    }
}

#[test]
fn builtin_purity_preserves_argument_evaluation() {
    // Preserve the existing conservative ArrayBuffer flagging and the RegExp
    // handler's ability to discard the invocation while keeping argument effects.
    test_same("new ArrayBuffer(void foo())");
    test("new RegExp('x', 'g', foo())", "foo()");
}
