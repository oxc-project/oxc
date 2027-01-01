use oxc_span::SourceType;

use crate::{
    CompressOptions, CompressOptionsKeepNames, CompressOptionsUnused, TreeShakeOptions,
    default_options, test, test_options, test_options_once_with_iterations,
    test_options_source_type, test_options_with_iterations, test_same, test_same_options,
    test_same_options_source_type, test_same_smallest, test_smallest,
};

#[test]
fn test_inline_single_use_function_declaration() {
    test(
        "function o() { function filter() {} r.filter = (filter); }",
        "function o() { r.filter = function() {}; }",
    );
    test(
        "function c() { function b() { return 1; } function e() { return b(); } r.e = e; }",
        "function c() { r.e = function() { return 1; }; }",
    );
    test(
        "function c() { function f() {} r.a = f; r.b = f; }",
        "function c() { function f() {} r.a = f, r.b = f; }",
    );
    test(
        "function c() { function a() { g() } function b() { h() } r.a = a; r.b = b; }",
        "function c() { r.a = function() { g(); }, r.b = function() { h(); }; }",
    );
    test(
        "function c() { function a() { g() } function b() { h() } r.b = b; r.a = a; }",
        "function c() { r.b = function() { h(); }, r.a = function() { g(); }; }",
    );
    test(
        "function c() { function f() { g() } k(); r.f = f; }",
        "function c() { k(), r.f = function() { g(); }; }",
    );
    test(
        "function c() { function f() {} r.a = r.b = f; }",
        "function c() { r.a = r.b = function() {}; }",
    );
    test(
        "function c() { function a() { g() } function b() { a() } r.b = b; }",
        "function c() { r.b = function() { g(); }; }",
    );
    test(
        "function c() { function f() { g() } for (const x of k()) h(x); r.f = f; }",
        "function c() { for (let x of k()) h(x); r.f = function() { g(); }; }",
    );
    test("function c() { r.f = f; function f() {} }", "function c() { r.f = function() {}; }");
    test("function c() { function f() {} r.f += f; }", "function c() { r.f += function() {}; }");
    test_same("function c(o) { function f() {} with (o) r.f = f; }");
    test_same("function c() { function f() {} function n() { eval('f'); } r.f = f; }");
    test("function c() { { function f() {} r.f = f; } }", "function c() { r.f = function() {}; }");
    test("function f() {} r.f = f;", "r.f = function() {};");
    test_smallest(
        "(function(a) { var b = function() { return 1; }; function moved() { return b(); } a.moved = moved; })(a);",
        "{ let a$1 = a; a$1.moved = function() { return 1; }; }",
    );
    // regression test for symbol liveliness
    test_options_source_type(
        "(function (f) { function a(p) { return {}; } function b(p) { return c(p); } f['a'] = b; })(); (function() { function r() { return r(); } })()",
        "(function(f) { f.a = function(p) { return c(p); }; })();",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
    // regression test script mode
    test_same_options_source_type(
        "function f() {} r.f = f;",
        SourceType::script(),
        &CompressOptions::default(),
    );
    test_options_source_type(
        "function c() { { function f() {} r.f = f; } }",
        "function c() { r.f = function() {}; }",
        SourceType::script(),
        &CompressOptions::default(),
    );
    // Sloppy block functions with another name, or inside a nested function body,
    // do not write this var binding.
    test_options_source_type(
        "function main(x) { function f() { return 1; } if (x) { function g() { return 2; } } r.f = f; }",
        "function main(x) { r.f = function() { return 1; }; }",
        SourceType::script(),
        &CompressOptions::default(),
    );
    test_options_source_type(
        "function main() { function f() { return 1; } function h() { { function f() { return 2; } } } r.h = h; r.f = f; }",
        "function main() { r.h = function() {}, r.f = function() { return 1; }; }",
        SourceType::script(),
        &CompressOptions::default(),
    );
}

#[test]
fn test_inline_function_declaration_preserves_annex_b_aliases() {
    let cases = [
        (
            "function main() { var f; { function f() { return 1; } r.f = f; } return f(); } main();",
            "(function() { var f; { function f() { return 1; } r.f = f; } return f(); })();",
        ),
        (
            "function main() { { function f() { return 1; } r.a = f; } { function f() { return 2; } r.b = f; } return f(); } main();",
            "(function() { { function f() { return 1; } r.a = f; } { function f() { return 2; } r.b = f; } return f(); })();",
        ),
        // The block declaration overwrites the outer `f` before the assignment reads it.
        (
            "function main() { function f() { return 1; } { function f() { return 2; } } r.f = f; } main();",
            "(function() { function f() { return 1; } { function f() { return 2; } } r.f = f; })();",
        ),
        (
            "function main(x) { function f() { return 1; } if (x) { function f() { return 2; } } r.f = f; } main(1);",
            "(function(x) { function f() { return 1; } if (x) { function f() { return 2; } } r.f = f; })(1);",
        ),
        (
            "function main(x) { function f() { return 1; } for (;;) { if (x === 1) { function f() { return 2; } } break; } r.f = f; } main(1);",
            "(function(x) { function f() { return 1; } for (;;) { if (x === 1) { function f() { return 2; } } break; } r.f = f; })(1);",
        ),
        (
            "function main(x) { function f() { return 1; } l: for (; x;) { try { function f() { return 2; } } catch {} for (; x;) break l; } r.f = f; } main(1);",
            "(function(x) { function f() { return 1; } l: for (; x;) { try { function f() { return 2; } } catch {} for (; x;) break l; } r.f = f; })(1);",
        ),
        (
            "function main(x) { function f() { return 1; } switch (x) { case 1: function f() { return 2; } break; default: g(); } r.f = f; } main(1);",
            "(function(x) { function f() { return 1; } switch (x) { case 1: function f() { return 2; } break; default: g(); } r.f = f; })(1);",
        ),
        // A direct eval outside the block can read the hoisted var binding.
        (
            "function main() { { function f() { return 1; } r.f = f; } return eval('typeof f'); } main();",
            "function main() { { function f() { return 1; } r.f = f; } return eval('typeof f'); } main();",
        ),
    ];
    for unused in [
        CompressOptionsUnused::Keep,
        CompressOptionsUnused::KeepAssign,
        CompressOptionsUnused::Remove,
    ] {
        let options = CompressOptions { unused, ..CompressOptions::smallest() };
        for (source, cjs_expected) in cases {
            test_same_options_source_type(source, SourceType::script(), &options);
            test_options_source_type(source, cjs_expected, SourceType::cjs(), &options);
        }
    }
}

#[test]
fn annex_b_in_nested_function_does_not_block_outer_inlining() {
    test_options_source_type(
        "function main(x) { function f() { return 1; } sink(function() { if (x) { function f() { return 2; } } r.g = f; }); r.f = f; } main(1);",
        "(function(x) { sink(function() { if (x) { function f() { return 2; } } r.g = f; }), r.f = function() { return 1; }; })(1);",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
}

#[test]
fn same_scope_basic() {
    test_smallest("function f(a) { return g(a); } console.log(f(1));", "console.log(g(1));");
    test_smallest(
        "function Foo(x) { this.x = x; } console.log(new Foo(1));",
        "console.log(new function(x) { this.x = x; }(1));",
    );
    test_smallest(
        "function f(x) { return g(x); } use(f(new Foo())); function Foo() { this.x = h(); }",
        "use(function(x) { return g(x); }(new function() { this.x = h(); }()));",
    );
    test_smallest(
        "function cb(x) { return x + 1; } arr.map(cb);",
        "arr.map(function(x) { return x + 1; });",
    );
    test_smallest(
        "function f() { sideEffect(); } export const x = f;",
        "export const x = function() { sideEffect(); };",
    );
    test_smallest(
        "export function outer() { function f() { return g(); } return f; }",
        "export function outer() { return function() { return g(); }; }",
    );
    test_smallest("console.log(f(1)); function f(a) { return g(a); }", "console.log(g(1));");
    test_smallest(
        "async function f(a) { return await g(a); } console.log(f(1));",
        "console.log(async function(a) { return await g(a); }(1));",
    );
    test_smallest(
        "function* f(a) { yield g(a); } console.log(f(1));",
        "console.log(function*(a) { yield g(a); }(1));",
    );
    test_smallest(
        "async function* f(a) { yield await g(a); } console.log(f(1));",
        "console.log(async function*(a) { yield await g(a); }(1));",
    );
    test_smallest(
        "function f({ a = 1 }, ...rest) { return g(a, rest); } console.log(f(x, 2));",
        "console.log(function({ a = 1 }, ...rest) { return g(a, rest); }(x, 2));",
    );
    test_smallest(
        "function f() { return g(); } console.log({ f });",
        "console.log({ f: function() { return g(); } });",
    );
}

#[test]
fn same_scope_skips() {
    // Reassigned function binding cannot be inlined.
    test_same_smallest("function f() { return g(); } f = h, console.log(f());");

    // Exported bindings are externally observable.
    test_same_smallest("export function f() { return g(); } console.log(f());");
    test_same_smallest("export default function f() { return g(); } console.log(f());");
    test_same_smallest("function f() { return g(); } export { f };");
    test_same_smallest("function f() { return g(); } export default f;");

    // Shorthand `__proto__` defines an own property; expanding it to `__proto__: expr`
    // would instead mutate `[[Prototype]]`.
    test_same_smallest("function __proto__() { return g(); } console.log({ __proto__ });");

    test_options_source_type(
        "function outer() { function f() { return g(); } return delete f; } console.log(outer());",
        "function outer() { return !1; } console.log(outer());",
        SourceType::script(),
        &CompressOptions::smallest(),
    );

    // Direct eval in the declaration scope can reference or overwrite `f`.
    test_same_smallest("function f() { return g(); } eval('x'), console.log(f());");

    // Script-root declarations are globals observable across scripts.
    test_same_options_source_type(
        "function f() { return g(); } console.log(f());",
        SourceType::script(),
        &CompressOptions::smallest(),
    );
    // Inside a function body in script mode, the declaration is local and safe to inline.
    test_options_source_type(
        "function outer() { function f() { return g(); } return f(); } console.log(outer());",
        "function outer() { return g(); } console.log(outer());",
        SourceType::script(),
        &CompressOptions::smallest(),
    );
    // CommonJS top-level is wrapper-scoped, not global.
    test_options_source_type(
        "function f() { return g(); } console.log(f());",
        "console.log(g());",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );

    // Sloppy block function declarations with Annex B outer var-binding side effects.
    test_same_options_source_type(
        "function outer() { var f = 1; { function f() { return g(); } console.log(f()); } return f; }",
        SourceType::script(),
        &CompressOptions::smallest(),
    );
    test_same_options_source_type(
        "{ function f() { return g(); } console.log(f()); }",
        SourceType::script(),
        &CompressOptions::smallest(),
    );

    // Self-recursion is not inlined.
    test_same_smallest(
        "function fact(n) { return n <= 1 ? 1 : n * fact(n - 1); } console.log(fact(5));",
    );
    test_smallest(
        "function f() { return g(); } for (let i = 0; i < 10; i++) console.log(f());",
        "for (let i = 0; i < 10; i++) console.log(g());",
    );
    test_same_smallest("function f(){return i}for(let i=0;i<10;i++)use(f())");
}

#[test]
fn keep_names_and_annotations() {
    let keep_fn = CompressOptions {
        keep_names: CompressOptionsKeepNames::function_only(),
        ..CompressOptions::smallest()
    };
    test_same_options("var helper = function() { return value }; run = () => helper()", &keep_fn);
    test_same_options(
        "const helper = () => value; export function run() { return helper() }",
        &keep_fn,
    );
    test_same_options(
        "export function outer(value) {
            function get() { return value(); }
            return () => { var value = get(); return value ||= function() {}; };
        }",
        &keep_fn,
    );
    test_options(
        "function foo() { return g(); } console.log(foo());",
        "console.log(g());",
        &keep_fn,
    );
    test_options(
        "function foo() { return g(); } console.log(foo);",
        "console.log(function foo() { return g(); });",
        &keep_fn,
    );
    // `async function await() {}` and `function* yield() {}` are valid sloppy declarations
    // but SyntaxErrors as named FunctionExpressions.
    test_same_options_source_type(
        "async function await() { return g(); } console.log(await());",
        SourceType::cjs(),
        &keep_fn,
    );
    test_same_options_source_type(
        "function* yield() { yield g(); } console.log(yield());",
        SourceType::cjs(),
        &keep_fn,
    );

    // `manual_pure_functions` matches by callee identifier name; keep declaration intact.
    let manual_pure = CompressOptions {
        treeshake: TreeShakeOptions {
            manual_pure_functions: vec!["foo".into()],
            ..TreeShakeOptions::default()
        },
        ..CompressOptions::smallest()
    };
    test_same_options("function foo() { return g(); } console.log(foo());", &manual_pure);
    test_options("function foo() { return g(); } foo();", "", &manual_pure);

    // `/*#__NO_SIDE_EFFECTS__*/` propagates purity to the inlined call/new site.
    test_smallest("/*#__NO_SIDE_EFFECTS__*/ function f() { return g(); } f();", "");
    test_smallest("/*#__NO_SIDE_EFFECTS__*/ function f() { this.x = g(); } new f();", "");
    test_smallest(
        "/*#__NO_SIDE_EFFECTS__*/ function f(x) { return g(x); } f(sideEffect());",
        "sideEffect();",
    );
    test_smallest(
        "/*#__NO_SIDE_EFFECTS__*/ function f() { return g(); } export const x = f();",
        "export const x = /* @__PURE__ */ g();",
    );
    test_smallest(
        "/*#__NO_SIDE_EFFECTS__*/ function f() { return g(); } export const x = f;",
        "export const x = /*#__NO_SIDE_EFFECTS__*/ function() { return g(); };",
    );

    // Pure function summary is preserved when inlined into an unused IIFE.
    test_smallest("function f() {} f();", "");
    test_smallest("function f(a) { return a; } f(sideEffect());", "sideEffect();");
    test_smallest("function f() { return 1; } f();", "");
}

#[test]
fn unused_keep_still_inlines_single_use() {
    test("function f() { return g(); } console.log(f());", "console.log(g());");
    let options = CompressOptions { unused: CompressOptionsUnused::Keep, ..default_options() };
    test_options("function f() { return g(); } console.log(f());", "console.log(g());", &options);
}

#[test]
fn inline_into_unwrapped_block_statement() {
    // Unwrapping `if (cond) { r.x = f; }` leaves `f`'s Reference::scope_id on
    // the removed block scope; inlining must still fire so a second pass is
    // idempotent.
    test(
        "function f() { return this; } if (cond) { r.x = f; }",
        "cond && (r.x = function() { return this; });",
    );
}

#[test]
fn inline_into_nested_blocks() {
    test_smallest(
        "export function run(a, b) { function helper() { return log(); } if (a) if (b) use(helper); else return fail(); done(); }",
        "export function run(a, b) { if (a) { if (b) use(function() { return log(); }); else return fail(); } done(); }",
    );
    test_smallest(
        "function helper(x) { return log(x); } if (cond) { let item = getItem(); use(helper(item)); }",
        "if (cond) { let item = getItem(); use(log(item)); }",
    );
    test_smallest(
        "{ let item = getItem(); use({ helper }, item); } function helper(item) { return log(item); }",
        "{ let item = getItem(); use({ helper: function(item) { return log(item); } }, item); }",
    );
    test_smallest(
        "function f() { return log(); } if (a) { let x = get(); if (b) { let y = get(); use(x, y, f); } }",
        "if (a) { let x = get(); if (b) { let y = get(); use(x, y, function() { return log(); }); } }",
    );
    test_smallest(
        "function f() { return log(); } if (cond) { let log; let x = get(); use(x, f); }",
        "if (cond) { let x = get(); use(x, function() { return log(); }); }",
    );
    test_smallest(
        "function f() { return x => x; } if (cond) { let x = get(); use(x, f); }",
        "if (cond) { let x = get(); use(x, function() { return x => x; }); }",
    );
    test_options_source_type(
        "function outer() { function f() { return log(); } if (cond) { let x = get(); use(x, f); } }",
        "function outer() { if (cond) { let x = get(); use(x, function() { return log(); }); } }",
        SourceType::script(),
        &CompressOptions::smallest(),
    );
}

#[test]
fn block_placement_preserves_free_references() {
    test_same_smallest(
        "function f() { return log(); } if (cond) { let log = get(); use(log, f()); }",
    );
    test_same_smallest(
        "export function outer(log) { function f() { return log(); } if (cond) { let log = get(); use(log, f()); } }",
    );
    test_same_smallest(
        "function f(x = log()) { return x; } if (cond) { let log = get(); use({ f }, log); }",
    );
    test_same_smallest(
        "function f() { return () => log(); } if (a) { let log = get(); if (b) { let y = get(); use(log, y, f); } }",
    );
    test_same_smallest("function f() { log = 1; } if (cond) { let log = f(); use(log); }");
    test_same_smallest(
        "function f() { return log(); } if (cond) { let { method: log } = get(); use(log, f); }",
    );
    test_same_smallest(
        "function f() { return new Log(); } if (cond) { class Log {} use(Log, f); }",
    );
    test_same_options_source_type(
        "function outer() { function f() { return log(); } if (cond) { function log() { return local(); } use(log, f); } }",
        SourceType::script(),
        &CompressOptions::smallest(),
    );
    test_smallest(
        "function f() { return log(); } function g() { return log(); } if (cond) { let log = get(); use(log, f); } else { let x = get(); use(x, g); }",
        "function f() { return log(); } if (cond) { let log = get(); use(log, f); } else { let x = get(); use(x, function() { return log(); }); }",
    );
}

#[test]
fn block_placement_boundaries() {
    test_same_smallest("function f() { return g(); } for (; cond;) { let x = get(); use(x, f); }");
    test_same_smallest("function f() { return g(); } try { use(f); } catch {}");
    test_same_smallest("function f() { return g(); } try { run(); } catch { use(f); }");
    test_same_smallest(
        "function f() { return g(); } switch (x) { case 1: { let x = get(); use(x, f); } break; case 2: h(); }",
    );
    test_same_options_source_type(
        "function outer(obj) { function f() { return g(); } with (obj) { let x = get(); use(x, f); } }",
        SourceType::script(),
        &CompressOptions::smallest(),
    );
    test_same_smallest("function f() { return g(); } if (cond) { let x = get(); eval(x, f); }");
}

#[test]
fn nested_direct_calls() {
    test_options_with_iterations(
        "export function run(a,b) {
            function check(v) { return v === a || v === b }
            return [function(obj) { var x = obj.x; return check(x) || fail(x) },
                    function() { var y = read(); if (!check(y)) fail() }]
        }",
        "export function run(a,b) {
            return [function(obj) { var x = obj.x; return x === a || x === b || fail(x) },
                    function() { var v$1; (v$1 = read()) === a || v$1 === b || fail() }]
        }",
        3,
        &CompressOptions::default(),
    );
    test_options_with_iterations(
        "export function run(x) { return outer(x); }
        function outer(x) { return inner(x); }
        function inner(x) { return read(x); }",
        "export function run(x) { return read(x); }",
        3,
        &CompressOptions::smallest(),
    );
    test_smallest(
        "function helper(x) { return transform(x) + 1; } export function run(items) { return items.map(item => helper(item)); }",
        "export function run(items) { return items.map(item => transform(item) + 1); }",
    );
    test_smallest(
        "function f(x) { return g(x); } export function outer(a) { return f(a); }",
        "export function outer(a) { return g(a); }",
    );
    test_smallest(
        "function f(t) { return normalize(t); } export function run(t) { if (!t) return; var item = f(t); use(item, item.a); }",
        "export function run(t) { if (t) { var item = normalize(t); use(item, item.a); } }",
    );
    test_smallest(
        "export const run = x => f(x); function f(x) { return g(x); }",
        "export const run = x => g(x);",
    );
    test_smallest(
        "function f() { return log(); } export function run() { let log; if (ok) { let item = get(); use(item, f()); } }",
        "export function run() { if (ok) { let item = get(); use(item, log()); } }",
    );
    test_smallest(
        "/*#__NO_SIDE_EFFECTS__*/ function f(x) { return g(x); } export const run = () => { f(side()); };",
        "export const run = () => { side(); };",
    );
    test_smallest(
        "function a(x) { return b(x); } function b(x) { return a(x); } export function run(x) { return a(x); }",
        "function a(x) { return a(x); } export function run(x) { return a(x); }",
    );
    test_smallest(
        "function f() { return g(); } function h() { return k(); } export const run = () => use(f(), h);",
        "function h() { return k(); } export const run = () => use(g(), h);",
    );
}

#[test]
fn nested_conditional_callees() {
    test_smallest(
        "function left() { return a(); } function right() { return b(); } export const run = flag => (flag ? left : right)();",
        "export const run = flag => (flag ? function() { return a(); } : function() { return b(); })();",
    );
    test_smallest(
        "function check() { return ready(); } function helper() { return work(); } export const run = flag => (check() ? other : flag ? fallback : helper)();",
        "export const run = flag => (ready() ? other : flag ? fallback : function() { return work(); })();",
    );
    test_smallest(
        "/*#__NO_SIDE_EFFECTS__*/ function helper() { return work(); } export function run(flag) { (flag ? helper : other)(); }",
        "export function run(flag) { (flag ? /*#__NO_SIDE_EFFECTS__*/ function() { return work(); } : other)(); }",
    );
    test_smallest(
        "function left() { return value; } var right = function(x) { return log(x); }; run = value => (value ? left : right)(next());",
        "function left() { return value; } run = value => (value ? left : function(x) { return log(x); })(next());",
    );
    test_same_smallest(
        "function f() { return g(); } export const run = flag => (flag ? f : other)?.();",
    );
    test_same_smallest(
        "function f() { return g(); } export const run = flag => new (flag ? f : other)();",
    );
}

#[test]
fn nested_calls_to_function_initializers() {
    test_smallest(
        r"export function install() {
            var classifyRE = /(?:^|[-_])(\w)/g, classify = function(str) {
                return str.replace(classifyRE, function(c) { return c.toUpperCase() }).replace(/[-_]/g, '');
            };
            setup();
            formatComponentName = function(name) { return name ? classify(name) : '<Anonymous>' };
        }",
        r"export function install() {
            var classifyRE = /(?:^|[-_])(\w)/g;
            setup(), formatComponentName = function(name) {
                return name ? name.replace(classifyRE, function(c) { return c.toUpperCase() }).replace(/[-_]/g, '') : '<Anonymous>';
            };
        }",
    );
    test_smallest(
        "var helper = function() { return value }; run = () => helper()",
        "run = () => value",
    );
    test_smallest(
        "var helper = function() { return value }; run = () => helper() + helper()",
        "run = () => value + value",
    );
    for source in [
        "var helper = function() { return value }; export function run() { return helper() }",
        "run = () => helper(); var helper = function() { return value }",
        "var helper = function() { return value }; run = value => helper()",
        "var helper = function() { return value }; run = () => helper",
    ] {
        test_same_smallest(source);
    }
}

#[test]
fn single_use_arrow_initializers() {
    test_smallest(
        r#"const totalAmount = records => records.reduce((sum, r) => sum + r.amount, 0);
           const formatDate = value => value.slice(5).replace("-", "/");
           export function render(records, date) {
               return totalAmount(records) + " on " + formatDate(date);
           }"#,
        r#"export function render(records, date) {
               return records.reduce((sum, r) => sum + r.amount, 0) + " on " + date.slice(5).replace("-", "/");
           }"#,
    );
    test_smallest(
        "const first = () => a(), keep = b(), last = () => c();
         export function run() { return last() + keep + first(); }",
        "const keep = b(); export function run() { return c() + keep + a(); }",
    );
    test_smallest(
        "let read = x => { return x.value }; export const run = y => read(y)",
        "export const run = y => y.value",
    );
    test_smallest("var read = () => value; run = () => read()", "run = () => value");
    test_smallest("const read = () => value; setup(); use(read())", "setup(), use(value)");
    test_smallest(
        "const twice = x => x + x; export function run() { return twice(next()); }",
        "export function run() { return (x => x + x)(next()); }",
    );
}

#[test]
fn single_use_literal_defaults() {
    test_smallest(
        "const read = (x = 2) => x * x; export function run() { return read(); }",
        "export function run() { return 4; }",
    );
    test_smallest(
        "function log(x = '') { console.log(x) } export function run() { return log(undefined); }",
        "export function run() { console.log(''); }",
    );
}

#[test]
fn single_use_arrow_boundaries() {
    test_smallest(
        "const read = () => value; export function run() { return read() + read(); }",
        "export function run() { return value + value; }",
    );
    for source in [
        "var read = () => value; export function run() { return read(); }",
        "run(); var read = () => value; export function run() { return read(); }",
        "run = () => read(); var read = () => value",
        "let read = () => value; export function run() { return read = other, read(); }",
        "const read = () => value; export function run(value) { return read(); }",
        "const read = () => value; export function run() { return read; }",
        "export const read = () => value; export function run() { return read(); }",
        "export function outer() { let read = () => this.x; return function() { return read(); }; }",
        "export function outer() { let read = () => arguments[0]; return function() { return read(); }; }",
        "export function outer() { let read = () => new.target; return function() { return read(); }; }",
        "export class C extends B { m() { let read = () => super.x; return function() { return read(); }; } }",
        "const read = () => eval('value'); export function run() { return read(); }",
        "const read = async () => value; export function run() { return read(); }",
        "const read = (x = next()) => x; export function run() { return read(); }",
    ] {
        test_same_smallest(source);
    }
}

#[test]
fn nested_direct_calls_with_control_flow() {
    test_smallest(
        "function _classCallCheck(instance, Constructor) {
             if (!(instance instanceof Constructor)) throw TypeError('Cannot call a class as a function');
         }
         export function VictoryArea() { return _classCallCheck(this, VictoryArea), render(this); }",
        "export function VictoryArea() {
             return function(instance, Constructor) {
                 if (!(instance instanceof Constructor)) throw TypeError('Cannot call a class as a function');
             }(this, VictoryArea), render(this);
         }",
    );
    test_smallest(
        "function check(value) { if (value === void 0) throw ReferenceError(); return value; }
         export const run = item => check(item);",
        "export const run = item => function(value) { if (value === void 0) throw ReferenceError(); return value; }(item);",
    );
    test_smallest(
        "function fail() { throw TypeError(); } export const run = () => read() || fail();",
        "export const run = () => read() || function() { throw TypeError(); }();",
    );
    test_smallest(
        "function read(x) { try { return parse(x); } catch { return null; } }
         export const run = value => read(value);",
        "export const run = value => function(x) { try { return parse(x); } catch { return null; } }(value);",
    );
    test_smallest(
        "function f(x) { switch (x) { case 1: return a(); case 2: return b(); default: return c(); } }
         export const run = x => f(x);",
        "export const run = x => x === 1 ? a() : x === 2 ? b() : c();",
    );
    test_smallest(
        "function check(x) { if (x < 0) throw low(); if (x > 10) throw high(); if (x === 5) throw invalid(); return x; }
         export const run = x => check(x);",
        "export const run = x => function(x) { if (x < 0) throw low(); if (x > 10) throw high(); if (x === 5) throw invalid(); return x; }(x);",
    );
}

#[test]
fn nested_call_liveness_after_branch_folding() {
    test_smallest(
        "function left() { return left(); }
         function right() { return right(); }
         function helper(flag) { return flag ? left() : right(); }
         export function run() { return helper(false); }",
        "function right() { return right(); } export function run() { return right(); }",
    );
}

#[test]
fn nested_call_conflicts_in_one_pass() {
    let options = CompressOptions::smallest();
    let source = "function report(x, range, y) {
            let diag = make(range.start, range.end, y);
            x ? error(diag) : warn(diag);
        }
        export function run(x, y) { report(x, {start: read(), end: end()}, y) }";
    test_options_with_iterations(
        source,
        "export function run(x, y) {
            {
                let range = {start: read(), end: end()}, diag = make(range.start, range.end, y);
                x ? error(diag) : warn(diag);
            }
        }",
        2,
        &options,
    );
    let first_pass = CompressOptions { max_iterations: Some(0), ..options };
    test_options_once_with_iterations(
        source,
        "export function run(x, y) {
            {
                let x$1 = x, range = {start: read(), end: end()}, y$2 = y,
                    diag = make(range.start, range.end, y$2);
                x$1 ? error(diag) : warn(diag);
            }
        }",
        0,
        &first_pass,
    );
    test_options_once_with_iterations(
        "function report(x, data, y) { data && each(data, y, () => use(x, data)); }
        export function run(x, y) { report(x, read(), y); }",
        "export function run(x, y) {
            {
                let x$1 = x, data = read(), y$2 = y;
                data && each(data, y$2, () => use(x$1, data));
            }
        }",
        0,
        &first_pass,
    );
    test_options_once_with_iterations(
        "export function outer(value) {
            function get() { return value(); }
            return () => { var value = get(); value++; return {value}; };
        }",
        "export function outer(value) {
            return () => { var value$1 = value(); return value$1++, {value: value$1}; };
        }",
        0,
        &first_pass,
    );
    test_options_once_with_iterations(
        source,
        "export function run(x, y) {
            {
                let x$1 = x, range = {start: read(), end: end()}, y$2 = y;
                let diag = make(range.start, range.end, y$2);
                x$1 ? error(diag) : warn(diag);
            }
        }",
        0,
        &CompressOptions { join_vars: false, ..first_pass },
    );
}

#[test]
fn nested_call_captures() {
    test_smallest(
        "export function run(read) { return outer(read); }
        function outer(x) { return inner(x); }
        function inner(x) { return read(x); }",
        "export function run(read) { return inner(read); }
        function inner(x) { return read(x); }",
    );
    test_same_smallest(
        "export function outer(value) {
            function get() { return value(); }
            return value => () => { var value = get(); return value++, {value}; };
        }",
    );
    test_smallest(
        "export function outer(value) {
            function get() { return value(); }
            return () => { var value = get(); value++; return {value, read: () => value}; };
        }",
        "export function outer(value) {
            return () => {
                var value$1 = value();
                return value$1++, {value: value$1, read: () => value$1};
            };
        }",
    );
    test_same_smallest(
        "export function outer(value) {
            function get() { return value(); }
            return () => { var value = get(); return use(value), {value} = read(), value; };
        }",
    );
    test_same_smallest(
        "export function outer(log) { function f() { return log(); } return log => f(); }",
    );
    test_same_smallest(
        "function f() { return log(); } export function run(log) { return () => f(); }",
    );
    test_same_smallest("function f() { return log(); } export const run = ({log}) => f();");
    test_same_smallest(
        "function f() { return log(); } export function run() { let log = get(); return use(log, f()); }",
    );
    test_same_smallest(
        "function f() { return log(); } export function run() { if (ok) var log = get(); return use(log, f()); }",
    );
    test_same_smallest(
        "function f() { return log(); } export const run = function log() { return use(log, f()); };",
    );
    test_same_smallest(
        "function f() { return log(); } export function run() { if (ok) { let log = get(); use(log, f()); } }",
    );
    test_same_smallest("function f() { return () => log(); } export const run = log => f();");
    test_same_smallest("function f() { return NaN; } export const run = NaN => f();");
    test_same_smallest(
        "var x = get(); function helper() { if (x) return x; } export function run(x) { return helper(); }",
    );
    test_same_smallest(
        "function f() { if (bad) throw error; return NaN; } export const run = NaN => f();",
    );
}

#[test]
fn nested_call_boundaries() {
    test_same_smallest("function* gen() { yield 1; } export function run() { return gen(); }");
    test_same_smallest("function Foo() {} export function make() { return new Foo(); }");
    test_same_smallest(
        "function identity(x) { return x; } export function getIdentity() { return identity; }",
    );
    test_same_smallest("function f() { return g(); } export const run = () => ({f});");
    test_same_smallest("function f() { return g(); } export const run = () => use(f);");
    test_same_smallest("function f() { return g(); } export const run = () => new f();");
    test_same_smallest("function f() { return g(); } export const run = () => f.call(null);");
    test_smallest(
        "function f() { return g(); } export const run = () => f?.();",
        "export const run = () => g();",
    );
    test_same_smallest("function f() { return g(); } export const run = () => f`hi`;");
    test_same_smallest("function f() { return g(); } export const run = (x = f()) => x;");
    test_same_smallest("function f() { return g(); } export const run = () => eval(f());");
    test_same_smallest("function* f() { return g(); } export const run = () => f();");
    test_same_smallest("async function f() { return g(); } export const run = () => f();");
    test_same_smallest("function f(x = g()) { return x; } export const run = () => f();");
    test_same_smallest(
        "function f() { return g(); } export const run = () => () => () => () => () => f();",
    );
    let expr = format!("{}x{}", "g(".repeat(16), ")".repeat(16));
    test_smallest(
        &format!("function f() {{ return {expr}; }} export const run = y => f();"),
        &format!("export const run = y => {expr};"),
    );
    test_same_smallest(&format!("function f() {{ return {expr}; }} export const run = x => f();"));
    test_same_options_source_type(
        "function f() { return arguments.callee; } exports.run = () => f();",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
    test_same("function f() { return f(); } use();");
    test_smallest(
        "function f() { return g(); } function g() { return f(); } export const run = () => 1;",
        "export const run = () => 1;",
    );
}

#[test]
fn class_body_direct_calls() {
    test_smallest(
        "function f() { return g(); } export class A { method() { return f(); } }",
        "export class A { method() { return g(); } }",
    );
    test_smallest(
        "function f() { return g(); } export default class { x = f(); }",
        "export default class { x = g(); }",
    );
    test_smallest(
        "function f() { return g(); } export class A { static { console.log(f()); } }",
        "export class A { static { console.log(g()); } }",
    );
    test_smallest(
        "function f() { return g(); } export class A { [f()]() {} }",
        "export class A { [g()]() {} }",
    );
    test_smallest(
        "var f = function() { return g(); }; export class A { static x = f(); }",
        "export class A { static x = g(); }",
    );
    test_same_smallest("export class A { static x = f(); } var f = function() { return g(); };");
    test_same_smallest("async function f() { return g(); } export class A { x = f(); }");
    test_same_smallest("function f() { return g(); } export class A { method(g) { return f(); } }");
    test_same_smallest(
        "function f() { return g(); } export const A = class g { x = f(); y = g; };",
    );
    test_same_smallest(
        "function f() { return g(); } export class A { static { var g = get(); use(g, f()); } }",
    );
    test_same_smallest(
        "export class A { #x; run() { function f(o) { return o.#x; } return class { #x; read(o) { return [o.#x, f(o)]; } }; } }",
    );
    test_same_options_source_type(
        "exports.outer = function() { function f() { return this; } return class { x = f(); }; };",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
    test_same_smallest("function f() { return g(); } export class A extends f {}");
    test_same_smallest("function f() { return g(); } export class A { static x = f; }");
    test_same_smallest("function f() { return g(); } export class A { x = f; }");
}

#[test]
fn same_scope_positions_and_scoping() {
    // Statement heads: switch discriminant and with object are same-scope; loops and finally stay.
    test_smallest(
        "function f() { return g(); } switch (f()) { case 1: h(); break; case 2: k(); }",
        "switch (g()) { case 1: h(); break; case 2: k(); }",
    );
    test_options_source_type(
        "function outer() { function f() { return g(); } with (f()) h(); } outer();",
        "(function() { with (g()) h(); })();",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
    test_same_smallest("function f() { return g(); } for (var i = f; cond();) h(i);");
    test_same_smallest("function f() { return g(); } do h(f); while (cond());");
    test_same_smallest(
        "function f() { return g(); } loop: for (; cond();) for (; cond2();) { h(f); break loop; }",
    );
    test_same_smallest("function f() { return g(); } try { a(); } finally { h(f); }");

    // Expression forms.
    test_smallest("function f() { return g(); } console.log(f?.());", "console.log(g());");
    test_smallest(
        "function f(s) { return g(s); } console.log(f`a`);",
        "console.log(function(s) { return g(s); }`a`);",
    );
    test_smallest(
        "function f() { return g(); } console.log(typeof f);",
        "console.log('function');",
    );
    test_same_smallest("function f() { return g(); } export const x = () => f;");
    test_same_smallest("function f() { return g(); } export const x = { m() { return f; } };");
    test_same_smallest("function f() { return g(); } f ||= 1, console.log(f);");

    // Scoping edge cases.
    test_smallest(
        "export function c(a = f) { function f() { return g(); } return a; }",
        "export function c(a = f) { return a; }",
    );
    test_same_smallest("function f() { return g(); } export function c(a = f) { return a; }");
    test_same_smallest(
        "export function c(x) { switch (x) { case 1: function f() { return g(); } break; case 2: console.log(f()); } }",
    );
    test_options_source_type(
        "function c() { function arguments() { return g(); } return arguments(); } c();",
        "g();",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
    test_options_source_type(
        "function c(o) { with (o) { function f() { return g(); } console.log(f()); } } c(x);",
        "(function(o) { with (o) console.log(g()); })(x);",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
}

#[test]
fn many_candidates_map_lookup_and_partial_placement() {
    // > INLINE_LOOKUP_LIMIT (8) candidates exercises the FxHashMap lookup branch,
    // including a mix of placed and unplaced declarations.
    test_smallest(
        "function f0() { return g(0); }
         function f1() { return g(1); }
         function f2() { return g(2); }
         function f3() { return g(3); }
         function f4() { return g(4); }
         function f5() { return g(5); }
         function f6() { return g(6); }
         function f7() { return g(7); }
         function f8() { return g(8); }
         console.log(f0(), f1(), f2(), f3(), f4(), f5(), f6(), f7(), f8());",
        "console.log(g(0), g(1), g(2), g(3), g(4), g(5), g(6), g(7), g(8));",
    );
    test_smallest(
        "function f0() { return g(0); }
         function f1() { return g(1); }
         function f2() { return g(2); }
         function f3() { return g(3); }
         function f4() { return g(4); }
         function f5() { return g(5); }
         function f6() { return g(6); }
         function f7() { return g(7); }
         function f8() { return g(8); }
         console.log(f0(), f1(), f2(), f3(), f4(), f5(), f6(), f7());
         export default f8;",
        "function f8() { return g(8); }
         console.log(g(0), g(1), g(2), g(3), g(4), g(5), g(6), g(7));
         export default f8;",
    );
}

#[test]
fn no_inline_annotation() {
    test_same_smallest("function f() { return work() } use(/* @__NOINLINE__ */ f())");
    test_same_smallest("let f = () => work(); use(/* #__NOINLINE__ */ f())");
    test_smallest(
        "function f() { return 42 } use(/* @__NOINLINE__ */ ((f())))",
        "function f() { return 42 } use(/* @__NOINLINE__ */ f())",
    );
    test_smallest(
        "function f() { return work() } use(/* @__NOINLINE__ */ (f?.()))",
        "function f() { return work() } use(/* @__NOINLINE__ */ f?.())",
    );
    test_smallest(
        "function get() { return g } use(/* @__NOINLINE__ */ (get())?.())",
        "use(/* @__NOINLINE__ */ g?.())",
    );
    test_smallest(
        "function f(x) { return x } function g() { return 1 } use(/*#__NOINLINE__*/ f(g()))",
        "function f(x) { return x } use(/*#__NOINLINE__*/ f(1))",
    );
    test_same_smallest("function f() { work() } // @__NOINLINE__\nf()");
}

#[test]
fn inline_call_with_block_result_shadowing_capture() {
    test_smallest(
        "export function run(a,b){let x=a;function h(){return x}if(!b){const x=h();return effect(x)}return b}",
        "export function run(a,b){return b||effect(a)}",
    );
}

#[test]
fn inline_anonymous_class_heritage() {
    test_smallest(
        "export function run(){function f(x){return class extends x{}}function g(x){return class extends x{}}return class extends f(g(Array)){}}",
        "export function run(){return class extends class extends class extends Array{}{}{}}",
    );
}

#[test]
fn inline_past_shadowed_var_initializer() {
    test_smallest(
        "export function run(a,b){var mod=effect;const c=function(){mod(a)};const g=function(){for(;;){c();break}};return function(){var mod=effect(mod);g()}()}",
        "export function run(a,b){var mod=effect;effect(void 0),mod(a)}",
    );
    test_same("export function run(x){var x=effect(x);return x}");
}
