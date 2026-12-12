use oxc_span::SourceType;

use crate::{
    CompressOptions, CompressOptionsKeepNames, default_options, test, test_options,
    test_options_once_with_iterations, test_same, test_same_options_source_type, test_smallest,
};

#[test]
fn unwrap_function_iife() {
    test("(function() { console.log() })()", "console.log()");
    test("use((function() { a(); b() })())", "use((a(), b(), void 0))");
    test("use((function() { a(); return b() })())", "use((a(), b()))");
    test("(function() { return o.f })()()", "(0, o.f)()");
    test("(function() { return o?.f })()``", "(0, o?.f)``");
    test("(function() { return eval })()(code)", "(0, eval)(code)");
    test("delete (function() { return o.f })()", "o.f");
    test("v = typeof (function() { return x })()", "v = typeof (0, x)");
    test("use(/* @__PURE__ */ (function() { return f() })())", "use(/* @__PURE__ */ f())");
    test("use(/* @__PURE__ */ (function() { return new F() })())", "use(/* @__PURE__ */ new F())");
    test_smallest("function f() { log() } (function() { (() => f())() })()", "log()");
    test_smallest("function f() { log() } (() => (function() { f() })())()", "log()");

    let keep_names =
        CompressOptions { keep_names: CompressOptionsKeepNames::all_true(), ..default_options() };
    test_options(
        "var f = (function named() { return () => 1 })()",
        "var f = (0, () => 1)",
        &keep_names,
    );
    test_options(
        "var C = (function() { return class {} })()",
        "var C = (0, class {})",
        &keep_names,
    );
}

#[test]
fn iife_scope_is_dissolved_at_pass_completion() {
    let source = "function f() { log() } (function() { f() })()";
    let options = CompressOptions { max_iterations: Some(0), ..CompressOptions::smallest() };
    test_options_once_with_iterations(source, "function f() { log() } f()", 0, &options);
    test_smallest(source, "log()");
}

#[test]
fn function_iife_scope() {
    test_same("use((function f() { return f })())");
    test_same("use((function f() { return () => f })())");
    test_same("use((function() { return eval(code) })())");
    test_same("use((function() { return () => eval(code) })())");
    test_same("use((function() { return () => this })())");
    test_same("use((function() { return () => arguments })())");
    test_same("use((function() { return () => new.target })())");
    test_same("use((function() { return class extends this {} })())");
    test_same("use((function() { return class { [arguments[0]]() {} } })())");
    test_same("use((function() { return class { [new.target] = 1 } })())");
    test(
        "use((function() { return function() { return this } })())",
        "use(function() { return this })",
    );
    test("use((function() { return class { x = this } })())", "use(class { x = this })");
    test_same("(function() { 'use cache'; log() })()");
    test_same("(function() { log() })(arg())");
    test_same("(function(x) { log(x) })(arg())");
    test_same("(function(...xs) { log(xs) })()");
    for source in [
        "(function() { 'use strict'; log() })()",
        "async function f() { return (function() { return await })() }",
        "async function f() { return (function() { return (await) => 1 })() }",
        "function* g() { return (function() { return yield })() }",
    ] {
        test_same_options_source_type(source, SourceType::cjs(), &default_options());
    }
}

#[test]
fn test_fold_iife() {
    test_same("var k = () => {}");
    test_same("var k = function () {}");
    test("var a = (() => {})()", "var a = void 0;");
    test("(() => {})()", "");
    test("(() => a())()", "a();");
    test("use((() => eval(code))())", "use(eval(code))");
    test("(() => { a() })()", "a();");
    test("(() => { return a() })()", "a();");
    test("(a => {})()", "");
    test_same("((a = foo()) => {})()");
    test_same("(a => { a() })()");
    test("((...a) => {})()", "");
    test_same("((...a) => { a() })()");
    test("(() => { let b = a; b() })()", "a();");
    test("(() => { let b = a; return b() })()", "a();");
    test("(async () => {})()", "");
    test_same("(async () => { a() })()");
    test("(async () => { let b = a; b() })()", "(async () => { a() })();");
    test("var a = (function() {})()", "var a = void 0;");
    test("a((() => b())());", "a(b())");
    test("a((() => true)());", "a(!0)");
    test("a((() => { return true })());", "a(!0)");

    test("(() => { 'use strict'; return a() })()", "a()");
    test_same_options_source_type(
        "(() => { 'use strict'; return a() })()",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
    test("(() => { 'use strict'; a() })()", "a()");
    test_same_options_source_type(
        "(() => { 'use strict'; a() })()",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
    test_same("(() => { 'use cache'; return a() })()");

    test("var a = (function () { b() })()", "var a = (b(), void 0)");
    test("var a = (function () { return b() })()", "var a = b()");
    test_same("var a = (function () { return this })()");
    test_same("var a = (function () { return arguments })()");
    test_same("var a = (function () { return new.target })()");
    test("var a = (function () { return !0 })()", "var a = !0");
    test("a((function () { return !0 })());", "a(!0);");
    test("(function() {})()", "");
    test("(function*() {})()", "");
    test("(async function() {})()", "");
    test("(function() { a() })()", "a();");
    test_same("(function*() { a() })()");
    test_same("(async function() { a() })()");

    test("(() => x)()", "x;");
    test("(() => { return x })()", "x;");
    test("(function () { return x })()", "x;");

    test("(() => o.f)()()", "(0, o.f)()");
    test("(() => { return o.f })()()", "(0, o.f)()");
    test("(() => o?.f)()``", "(0, o?.f)``");
    test("(() => eval)()(x)", "(0, eval)(x)");
    test("delete (() => o.f)()", "o.f");
    test("v = typeof (() => x)()", "v = typeof (0, x)");
    test("(() => o.f())()()", "o.f()()");

    test("var a = /* @__PURE__ */ (() => x)()", "var a = x");
    test_same("var a = /* @__PURE__ */ (() => x)(y, z)");
    test("(/* @__PURE__ */ (() => !0)() ? () => x() : () => {})();", "x();");
    test("/* @__PURE__ */ (() => x)()", "");
    test("/* @__PURE__ */ (() => { return x })()", "");
    test("/* @__PURE__ */ (() => x)(y, z)", "y, z;");

    test(
        "function foo(x) { if (x) { return /* @__PURE__ */ (() => 42)() } return x }",
        "function foo(x) { return x && 42 }",
    );
    test(
        "function foo(x) { if (x) { return /* @__PURE__ */ (() => bar())() } return x }",
        "function foo(x) { return x && /* @__PURE__ */ bar() }",
    );
    test(
        "function foo(x) { if (x) { return /* @__PURE__ */ (() => { return 42 })() } return x }",
        "function foo(x) { return x && 42 }",
    );
    test("/* @__PURE__ */ (() => 42)()", "");
    test("function foo() { /* @__PURE__ */ (() => 42)() }", "function foo() {}");
    test(
        "function foo(x) { if (x) { return (/* @__PURE__ */ (() => 42)(), foo) } return x }",
        "function foo(x) { return x && foo }",
    );

    // Empty-body IIFE called with arguments: drop the wrapper, args still
    // evaluate for side effects.
    test("(() => {})(a);", "a;");
    test("((x, y) => {})(a, b);", "a, b;");
    test("((x) => {})(a, b);", "a, b;");
    test("(function(x) {})(a);", "a;");
    test("var u = (() => {})(a)", "var u = (a, void 0)");
    // Rest binding to an identifier is safe (collected array unobserved).
    test("((x, ...r) => {})(a, b)", "a, b;");
    // Spread arg kept as `[...a]` to preserve iterator-protocol invocation.
    test("(() => {})(...a)", "[...a];");
    // All-pure args → `void 0` directly (no single-element sequence).
    test("(() => {})(1, 2);", "");

    // Negative cases — wrapper must NOT drop.
    test_same("(([x]) => {})(a)");
    test_same("(({z}) => {})(a)");
    test_same("((x = side()) => {})(a)");
    test_same("((...{x}) => {})(a)");
    test_same("(async () => {})(a)");
    test_same("(function*() {})(a)");
    test_same("(() => { foo() })(a)");
    // Directive-only body: in module source the redundant `'use strict'` is
    // stripped upstream, then the empty-body path drops the wrapper.
    test("(function() { 'use strict' })(a)", "a;");
}

#[test]
fn empty_iife_preserves_rest_destructuring() {
    test_smallest(
        "var n = 0; (function (...[v = n++]) {})(); console.log(n);",
        "var n = 0; (function (...[v = n++]) {})(), console.log(n);",
    );
    test_smallest(
        "var n = 0; ((...[v = n++]) => {})(); console.log(n);",
        "var n = 0; ((...[v = n++]) => {})(), console.log(n);",
    );
    test_smallest(
        "var n = 0; (function (...{0: v = n++}) {})(); console.log(n);",
        "var n = 0; (function (...{0: v = n++}) {})(), console.log(n);",
    );
    test_smallest(
        "var n = 0; ((...{0: v = n++}) => {})(); console.log(n);",
        "var n = 0; ((...{0: v = n++}) => {})(), console.log(n);",
    );
    test_same("(function (...[[v]]) {})();");
    test_same("((...[[v]]) => {})();");
    test("(function (...args) {})();", "");
    test("((...args) => {})();", "");
    test("x = (function (...args) {})();", "x = void 0;");
    test("x = ((...args) => {})();", "x = void 0;");
}
