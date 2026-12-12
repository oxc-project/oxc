use oxc_span::SourceType;

use crate::{CompressOptions, test, test_same, test_same_options_source_type, test_smallest};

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

    test_same("var a = (function () { b() })()");
    test_same("var a = (function () { return b() })()");
    test_same("var a = (function () { return this })()");
    test_same("var a = (function () { return arguments })()");
    test_same("var a = (function () { return new.target })()");
    test_same("var a = (function () { return !0 })()");
    test_same("a((function () { return !0 })());");
    test("(function() {})()", "");
    test("(function*() {})()", "");
    test("(async function() {})()", "");
    test_same("(function() { a() })()");
    test_same("(function*() { a() })()");
    test_same("(async function() { a() })()");

    test("(() => x)()", "x;");
    test("(() => { return x })()", "x;");
    test_same("(function () { return x })()");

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
