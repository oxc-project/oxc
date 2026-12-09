use oxc_allocator::Allocator;
use oxc_codegen::Codegen;
use oxc_minifier::{MangleOptions, Minifier, MinifierOptions};
use oxc_parser::Source;
use oxc_span::SourceType;

use crate::{
    CompressOptions, CompressOptionsKeepNames, CompressOptionsUnused, TreeShakeOptions,
    default_options, test, test_options, test_options_source_type, test_options_with_iterations,
    test_same, test_same_options, test_same_options_source_type, test_same_smallest, test_smallest,
};

fn minify_with_mangle(source_text: &str, source_type: SourceType) -> String {
    let allocator = Allocator::default();
    let ret = Source::from_str(source_text, source_type, &allocator).parse();
    assert!(ret.diagnostics.is_empty(), "parse errors for:\n{source_text}");
    let mut program = ret.program;
    let options = MinifierOptions {
        mangle: Some(MangleOptions::default()),
        compress: Some(CompressOptions::smallest()),
        ..MinifierOptions::default()
    };
    let ret = Minifier::new(options).minify(&allocator, &mut program);
    Codegen::new().with_scoping(ret.scoping).build(&program).code
}

#[test]
fn test_inline_single_use_function_declaration() {
    test(
        "function o() { function filter() {} r.filter = (filter); }",
        "function o() { r.filter = function() {}; }",
    );
    test(
        "function c() { function b() { return 1; } function e() { return b(); } r.e = e; }",
        "function c() { r.e = function() { return function() { return 1; }(); }; }",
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
        "function c() { r.b = function() { (function() { g(); })(); }; }",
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
        "(function(a) { var b = function() { return 1; }; a.moved = function() { return b(); }; })(a);",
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
fn same_scope_basic() {
    test_smallest(
        "function f(a) { return g(a); } console.log(f(1));",
        "console.log(function(a) { return g(a); }(1));",
    );
    test_smallest(
        "function Foo(x) { this.x = x; } console.log(new Foo(1));",
        "console.log(new function(x) { this.x = x; }(1));",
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
    test_smallest(
        "console.log(f(1)); function f(a) { return g(a); }",
        "console.log(function(a) { return g(a); }(1));",
    );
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
    // Multiple uses stay as declaration.
    test_same_smallest("function f() { return g(); } console.log(f(), f());");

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

    // `delete f` cannot take a FunctionExpression operand.
    test_same_options_source_type(
        "function outer() { function f() { return g(); } return delete f; } console.log(outer());",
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
        "function outer() { return function() { return g(); }(); } console.log(outer());",
        SourceType::script(),
        &CompressOptions::smallest(),
    );
    // CommonJS top-level is wrapper-scoped, not global.
    test_options_source_type(
        "function f() { return g(); } console.log(f());",
        "console.log(function() { return g(); }());",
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
}

#[test]
fn keep_names_and_annotations() {
    let keep_fn = CompressOptions {
        keep_names: CompressOptionsKeepNames::function_only(),
        ..CompressOptions::smallest()
    };
    test_options(
        "function foo() { return g(); } console.log(foo());",
        "console.log(function foo() { return g(); }());",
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
        "export const x = /* @__PURE__ */ function() { return g(); }();",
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
fn cross_scope_single_run_control_flow() {
    test_smallest(
        "function f(a) { return g(a); } if (cond) console.log(f(1));",
        "cond && console.log(function(a) { return g(a); }(1));",
    );
    test_smallest(
        "function f() { return g(); } { console.log(f()); }",
        "console.log(function() { return g(); }());",
    );
    test_smallest(
        "function f() { return g(); } switch (x) { case 1: console.log(f()); break; case 2: bar(); }",
        "switch (x) { case 1: console.log(function() { return g(); }()); break; case 2: bar(); }",
    );
    test_smallest(
        "function f() { return g(); } try { console.log(f()); } catch (e) { log(e); }",
        "try { console.log(function() { return g(); }()); } catch (e) { log(e); }",
    );
    test_smallest(
        "function f() { return g(); } try { work(); } catch (e) { console.log(f(), e); }",
        "try { work(); } catch (e) { console.log(function() { return g(); }(), e); }",
    );
    test_smallest(
        "function f() { return g(); } try { work(); } finally { console.log(f()); }",
        "try { work(); } finally { console.log(function() { return g(); }()); }",
    );

    // Class heritage, static fields, and static blocks execute once.
    test_smallest(
        "function Base() { this.x = g(); } export class C extends Base {}",
        "export class C extends function() { this.x = g(); } {}",
    );
    test_smallest(
        "function f() { return g(); } export class C { static x = f; }",
        "export class C { static x = function() { return g(); }; }",
    );
    test_smallest(
        "function f() { return g(); } export class C { static { console.log(f()); } }",
        "export class C { static { console.log(function() { return g(); }()); } }",
    );

    // Functions referencing private members are not moved into nested class scopes.
    test_same_smallest(
        "export class Outer { #x = 1; m(o) { function f() { return o.#x; } return class { #x = 2; static y = f(); n() { return this.#x; } }; } }",
    );
}

#[test]
fn cross_scope_single_run_loops_with_and_shadowing() {
    // Loop heads that execute once (`for` init, `for-in` / `for-of` right) allow inlining.
    test_smallest(
        "function f() { return g(); } for (let i = f(); i < 10; i++) log(i);",
        "for (let i = function() { return g(); }(); i < 10; i++) log(i);",
    );
    test_smallest(
        "function f() { return g(); } for (let k in f()) log(k);",
        "for (let k in function() { return g(); }()) log(k);",
    );
    test_smallest(
        "function f() { return g(); } for (let v of f()) log(v);",
        "for (let v of function() { return g(); }()) log(v);",
    );

    // Loop bodies / tests / updates do NOT inline.
    test_same_smallest(
        "function f() { return g(); } for (let i = 0; i < 10; i++) console.log(f());",
    );
    test_same_smallest("function f() { return g(); } for (let i = 0; f(); i++) log(i);");
    test_same_smallest("function f() { return g(); } for (let i = 0; i < 10; i += f()) log(i);");
    test_smallest(
        "function f() { return g(); } while (cond) console.log(f());",
        "function f() { return g(); } for (; cond;) console.log(f());",
    );
    test_same_smallest("function f() { return g(); } do console.log(f()); while (cond);");

    // `with` object expression executes outside the `with` scope; body does not inline.
    test_options_source_type(
        "function f() { return g(); } with (f()) log(x);",
        "with (function() { return g(); }()) log(x);",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
    test_same_options_source_type(
        "function f() { return g(); } with (obj) console.log(f());",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );

    // Sloppy declaration must not be moved into a strict-mode scope.
    test_same_options_source_type(
        "function f() { return g(); } module.exports = class extends f {};",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );

    // Shadowing local bindings in intervening blocks are alpha-renamed so inlining stays sound
    // and idempotent under compress + mangle.
    test_smallest(
        "let x = g(); function f() { return x; } if (cond) { let x = h(); console.log(f(), x); }",
        "let x = g(); if (cond) { let _x = h(); console.log(function() { return x; }(), _x); }",
    );
    test_smallest(
        "let x = g(); function f() { return x; } if (cond) { let x = h(); console.log(f(), { x }); }",
        "let x = g(); if (cond) { let _x = h(); console.log(function() { return x; }(), { x: _x }); }",
    );
    test_smallest(
        "let x = g(); function f() { return x; } if (cond) { let { x } = h(); ({ x } = k()); console.log(f(), x); }",
        "let x = g(); if (cond) { let { x: _x } = h(); ({ x: _x } = k()), console.log(function() { return x; }(), _x); }",
    );
    test_smallest(
        "let x = g(); function f() { return x; } if (a) { let x = h(); if (b) { let x = k(); console.log(f(), x); } log(x); }",
        "let x = g(); if (a) { let _x = h(); if (b) { let _x2 = k(); console.log(function() { return x; }(), _x2); } log(_x); }",
    );
    test_smallest(
        "let x = g(); function f() { return x; } try { work(); } catch (x) { console.log(f(), x); }",
        "let x = g(); try { work(); } catch (_x) { console.log(function() { return x; }(), _x); }",
    );

    // Non-renameable shadows skip inlining safely.
    let keep_names = CompressOptions {
        keep_names: CompressOptionsKeepNames::all_true(),
        ..CompressOptions::smallest()
    };
    test_same_options(
        "let x = g(); function f() { return x; } if (cond) { let x = h(); console.log(f(), x); }",
        &keep_names,
    );
    test_same_smallest(
        "let x = g(); function f() { return x; } if (cond) { let x = h(); eval('x'), console.log(f(), x); }",
    );
    test_same_smallest(
        "let x = g(); function f() { return x; } try { work(); } catch (x) { var x = h(); console.log(f(), x); }",
    );
    // Sloppy Annex B block function shadows the outer var binding at block entry.
    test_same_options_source_type(
        "module.exports = function(cond) { function readF() { return f; } if (cond) { var x = readF(); function f() {} return x; } };",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );

    // Full compress + mangle must remain idempotent when alpha-renaming resolves shadowing.
    let source =
        "let x = g(); function f() { return x; } if (cond) { let x = h(); console.log(f(), x); }";
    let first = minify_with_mangle(source, SourceType::mjs());
    let second = minify_with_mangle(&first, SourceType::mjs());
    assert_eq!(
        first, second,
        "compress+mangle idempotency failed:\nfirst:\n{first}\nsecond:\n{second}"
    );
    test_options_source_type(
        "function f() { return g(); } function strict() { 'use strict'; return f(); } module.exports = strict;",
        "function f() { return g(); } module.exports = function() { 'use strict'; return f(); };",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
}

#[test]
fn cross_scope_nested_functions_and_classes() {
    // Direct call inside a nested function/arrow in strict mode is inlined.
    test_smallest(
        "function f(x) { return g(x); } export function outer(a) { return f(a); }",
        "export function outer(a) { return function(x) { return g(x); }(a); }",
    );
    test_smallest(
        "function f(x) { return g(x); } export const outer = (a) => f(a);",
        "export const outer = (a) => function(x) { return g(x); }(a);",
    );

    // Non-call value reference inside a repeatable function is NOT inlined
    // (would allocate a fresh closure per call).
    test_same_smallest("function f(x) { return g(x); } export function outer() { return f; }");
    test_same_smallest("function f(x) { return g(x); } export const outer = () => f;");

    // Optional call and `new` inside a repeatable function are NOT inlined.
    test_same_smallest("function f(x) { return g(x); } export function outer() { return f?.(1); }");
    test_same_smallest(
        "function Foo(x) { this.x = x; } export function outer() { return new Foo(1); }",
    );

    // Generators are NOT inlined into repeatable functions.
    test_same_smallest("function* f() { yield g(); } export function outer() { return f(); }");

    // Sloppy function declarations are NOT inlined into repeatable functions.
    test_same_options_source_type(
        "function f() { return g(); } module.exports = function() { return f(); };",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );

    // Instance fields and methods are repeatable: direct strict calls inline, values do not.
    test_smallest(
        "function f() { return g(); } export class C { x = f(); }",
        "export class C { x = function() { return g(); }(); }",
    );
    test_same_smallest("function f() { return g(); } export class C { x = f; }");
    test_smallest(
        "function f() { return g(); } export class C { m() { return f(); } }",
        "export class C { m() { return function() { return g(); }(); } }",
    );
    test_same_smallest("function f() { return g(); } export class C { m() { return f; } }");

    // Shadowing parameter in nested function is alpha-renamed so inlining stays sound and idempotent.
    test_smallest(
        "let x = g(); function f() { return x; } export function outer(x) { return [f(), x]; }",
        "let x = g(); export function outer(_x) { return [function() { return x; }(), _x]; }",
    );
    let source = "let x = g(); function f() { return x; } export function outer(x) { return console.log(f(), x); }";
    let first = minify_with_mangle(source, SourceType::mjs());
    let second = minify_with_mangle(&first, SourceType::mjs());
    assert_eq!(
        first, second,
        "compress+mangle idempotency failed:\nfirst:\n{first}\nsecond:\n{second}"
    );

    // A function declaration owns its own `arguments`, so moving it into a nested function does not conflict.
    test_smallest(
        "export function outer() { function f() { return arguments; } return function() { return f(); }; }",
        "export function outer() { return function() { return function() { return arguments; }(); }; }",
    );

    // Functions referencing private members are not moved across nested class scopes.
    test_same_smallest(
        "export class Outer { #x = 1; m(o) { function f() { return o.#x; } return class { #x = 2; n() { return [this.#x, f()]; } }; } }",
    );
    test_same_smallest(
        "export class Outer { #x = 1; m(o) { function f() { return o.#x; } return class { #y = 2; n() { return [this.#y, f()]; } }; } }",
    );
}

#[test]
fn chains_and_recursion() {
    // Single-pass chain resolution (declaration order and reverse order).
    test_options_with_iterations(
        "function a() { return b(); } function b() { return c(); } function c() { return g(); } console.log(a());",
        "console.log(function() { return function() { return function() { return g(); }(); }(); }());",
        1,
        &CompressOptions::smallest(),
    );
    test_options_with_iterations(
        "function c() { return g(); } function b() { return c(); } function a() { return b(); } console.log(a());",
        "console.log(function() { return function() { return function() { return g(); }(); }(); }());",
        1,
        &CompressOptions::smallest(),
    );

    // Phase 2: unplaced candidate (e.g. used inside a loop) still receives its single-use helper.
    test_smallest(
        "function helper() { return g(); } function runner() { return helper(); } for (let i = 0; i < 3; i++) console.log(runner());",
        "function runner() { return function() { return g(); }(); } for (let i = 0; i < 3; i++) console.log(runner());",
    );

    // Self-recursion is never inlined.
    test_same_smallest(
        "function fact(n) { return n <= 1 ? 1 : n * fact(n - 1); } console.log(fact(5));",
    );

    // Mutual recursion: `b` inlines into `a`, leaving `a` self-recursive and uninlined.
    test_smallest(
        "function a(n) { return n > 0 ? b(n - 1) : 0; } function b(n) { return a(n - 1); } console.log(a(5));",
        "function a(n) { return n > 0 ? function(n) { return a(n - 1); }(n - 1) : 0; } console.log(a(5));",
    );
}

#[test]
fn unused_keep_still_inlines_single_use() {
    test(
        "function f() { return g(); } console.log(f());",
        "console.log(function() { return g(); }());",
    );
    let options = CompressOptions { unused: CompressOptionsUnused::Keep, ..default_options() };
    test_options(
        "function f() { return g(); } console.log(f());",
        "console.log(function() { return g(); }());",
        &options,
    );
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
fn same_scope_positions_and_scoping() {
    // Single-run class positions inline.
    test_smallest(
        "function f() { return g(); } export class A extends f {}",
        "export class A extends function() { return g(); } {}",
    );
    test_smallest(
        "function f() { return g(); } export class A { static x = f; }",
        "export class A { static x = function() { return g(); }; }",
    );
    test_smallest(
        "function f() { return g(); } export class A { static { console.log(f()); } }",
        "export class A { static { console.log(function() { return g(); }()); } }",
    );
    test_smallest(
        "function f() { return g(); } export class A { [f()]() {} }",
        "export class A { [function() { return g(); }()]() {} }",
    );

    // Statement heads and single-run blocks inline; repeatable loop bodies stay.
    test_smallest(
        "function f() { return g(); } switch (f()) { case 1: h(); break; case 2: k(); }",
        "switch (function() { return g(); }()) { case 1: h(); break; case 2: k(); }",
    );
    test_options_source_type(
        "function outer() { function f() { return g(); } with (f()) h(); } outer();",
        "(function() { with (function() { return g(); }()) h(); })();",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
    test_smallest(
        "function f() { return g(); } for (var i = f; cond();) h(i);",
        "for (var i = function() { return g(); }; cond();) h(i);",
    );
    test_same_smallest("function f() { return g(); } do h(f); while (cond());");
    test_same_smallest(
        "function f() { return g(); } loop: for (; cond();) for (; cond2();) { h(f); break loop; }",
    );
    test_smallest(
        "function f() { return g(); } try { a(); } finally { h(f); }",
        "try { a(); } finally { h(function() { return g(); }); }",
    );

    // Expression forms.
    test_smallest(
        "function f() { return g(); } console.log(f?.());",
        "console.log(function() { return g(); }());",
    );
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
        "(function() { return function() { return g(); }(); })();",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
    test_options_source_type(
        "function c(o) { with (o) { function f() { return g(); } console.log(f()); } } c(x);",
        "(function(o) { with (o) console.log(function() { return g(); }()); })(x);",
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
        "console.log(
             function() { return g(0); }(),
             function() { return g(1); }(),
             function() { return g(2); }(),
             function() { return g(3); }(),
             function() { return g(4); }(),
             function() { return g(5); }(),
             function() { return g(6); }(),
             function() { return g(7); }(),
             function() { return g(8); }()
         );",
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
         console.log(
             function() { return g(0); }(),
             function() { return g(1); }(),
             function() { return g(2); }(),
             function() { return g(3); }(),
             function() { return g(4); }(),
             function() { return g(5); }(),
             function() { return g(6); }(),
             function() { return g(7); }()
         );
         export default f8;",
    );
}
