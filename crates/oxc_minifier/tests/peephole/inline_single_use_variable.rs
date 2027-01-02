use oxc_minifier::{CompressOptions, CompressOptionsKeepNames};
use oxc_span::SourceType;

use crate::{
    default_options, test, test_options, test_options_source_type, test_same, test_same_options,
};

#[track_caller]
fn test_script_same(source_text: &str) {
    test_script(source_text, source_text);
}

#[track_caller]
fn test_script(source_text: &str, expected: &str) {
    test_options_source_type(
        source_text,
        expected,
        SourceType::cjs().with_script(true),
        &default_options(),
    );
}

#[track_caller]
fn test_keep_names(source_text: &str, expected: &str) {
    test_options(
        source_text,
        expected,
        &CompressOptions { keep_names: CompressOptionsKeepNames::all_true(), ..default_options() },
    );
}

#[test]
fn test_inline_into_builtin_call_and_constructor() {
    test(
        "function f() { let x = read(); return parseInt(x, 10) }",
        "function f() { return parseInt(read(), 10) }",
    );
    test(
        "function f() { let x = read(); return Math.max(0, Number(x)) }",
        "function f() { return Math.max(0, Number(read())) }",
    );
    test(
        "function f() { let x = read(); return new Set(x) }",
        "function f() { return new Set(read()) }",
    );
    test(
        "function f() { let x = read(); return new RegExp(x, 'g') }",
        "function f() { return new RegExp(read(), 'g') }",
    );
    test_same("function f() { let x = read(); return parseInt(other(), x) }");
    test_same("function f() { let x = read(); return new RegExp(other(), x) }");
    test_same("function f() { let x = read(); return new Iterator(x) }");
    test_same("function f() { let x = read(); return fetch(x) }");
    test_same("function f() { let x = read(); return Number?.(x) }");
    test_same("function f(Number) { let x = Number = read(); return Number(x) }");
    test_same("function f(Set) { let x = Set = read(); return new Set(x) }");
}

#[test]
fn test_inline_into_numeric_literal_method_argument() {
    test(
        "function f() { let x = read(); return (123).toString(x) }",
        "function f() { return (123).toString(read()) }",
    );
    test(
        "function f() { let x = read(); return (1.25).toFixed(x) }",
        "function f() { return (1.25).toFixed(read()) }",
    );
    test_same("function f() { let x = read(); return (123).toString(other(), x) }");
    test_same("function f() { let x = read(); return (123).custom(x) }");
    test_same("function f(n) { let x = read(); return n.toFixed(x) }");
}

#[test]
fn test_inline_into_string_literal_method_argument() {
    test(
        "function f() { let x = read(); return 'abc'.includes(x) }",
        "function f() { return 'abc'.includes(read()) }",
    );
    test(
        "function f() { let x = read(); return 'abc'.replace('a', x) }",
        "function f() { return 'abc'.replace('a', read()) }",
    );
    test_same("function f() { let x = read(); return 'abc'.replace(other(), x) }");
    test_same("function f() { let x = read(); return 'abc'.custom(x) }");
    test_same("function f(s) { let x = read(); return s.includes(x) }");
}

#[test]
fn test_inline_into_static_builtin_method_argument() {
    test(
        "function f() { let x = read(); return JSON.parse(x) }",
        "function f() { return JSON.parse(read()) }",
    );
    test(
        "function f() { let x = read(); return Math.max(0, x) }",
        "function f() { return Math.max(0, read()) }",
    );
    test(
        "function f() { let x = read(); return Object.keys(x) }",
        "function f() { return Object.keys(read()) }",
    );
    test(
        "function f() { let x = read(); return Array.isArray(x) }",
        "function f() { return Array.isArray(read()) }",
    );
    test_same("function f(JSON) { let x = read(); return JSON.parse(x) }");
    test_same("function f() { let x = read(); return Math.custom(x) }");
    test_same("function f() { let x = read(); return Math.max(other(), x) }");
    test_same("function f() { let x = read(); return console.log(x) }");
    test_same("function f() { let x = read(); return JSON.parse?.(x) }");
}

#[test]
fn test_inline_into_regexp_method_argument() {
    test(
        r"function f(node) { let selector = getStaticStringValue(node.arguments[0]); if (/^#[\-A-Z_a-z][\w\-]*$/v.test(selector)) return node }",
        r"function f(node) { if (/^#[\-A-Z_a-z][\w\-]*$/v.test(getStaticStringValue(node.arguments[0]))) return node }",
    );
    test(
        "function f() { let x = read(); return /a/g.exec(x) }",
        "function f() { return /a/g.exec(read()) }",
    );
    test_same("function f(re) { let x = read(); return re.test(x) }");
    test_same("function f() { let x = read(); return /a/.custom(x) }");
    test_same("function f() { let x = read(); return /a/.test(other(), x) }");
}

#[test]
fn test_inline_single_use_variable() {
    test_same("function wrapper(arg0, arg1) {using x = foo; return x}");
    test_same("async function wrapper(arg0, arg1) { await using x = foo; return x}");
    test_same("function wrapper(arg0) { eval('x'); var x = arg0; return x }");

    test("{ let _; eval('_ = () => 1'); _() }", "{ let _; eval('_ = () => 1'), _() }");
    test("{ let x = 1; eval('x = 2'); log(x) }", "{ let x = 1; eval('x = 2'), log(x) }");
    test(
        "function f() { let x; eval('x = 1'); return x }",
        "function f() { let x; return eval('x = 1'), x }",
    );
    test(
        "function f() { { let y; var x; } eval('x = 1'); return x }",
        "function f() { { let y; var x; } return eval('x = 1'), x }",
    );

    test(
        "
        class Foo {
            #foo;
            static {
                let v = this;
                let r = #foo in v;
                console.log(r);
            }
        }
        ",
        "
        class Foo {
            #foo;
            static {
                let r = #foo in this;
                console.log(r);
            }
        }
    ",
    );
    // Ideally we should merge it to `this.#foo = foo;`
    test_same(
        "
        class Foo {
            #foo;
            static {
                let x = foo;
                this.#foo = x;
            }
        }
        ",
    );
    test(
        "
        class Foo {
            #foo;
            static {
                let x = this;
                let y = x.#foo;
                console.log(y);
            }
        }
        ",
        "
        class Foo {
            #foo;
            static {
                let y = this.#foo;
                console.log(y);
            }
        }
    ",
    );
    // need to avoid merging to `this.value = await ...` to avoid ReferenceError (https://github.com/oxc-project/oxc/issues/21296)
    test(
        "
        class Base {
            constructor(obj) {
                obj.start()
            }
        }
        class Wrapped extends Base {
            constructor() {
                super({
                    start: async () => {
                        let result = await new Promise(resolve => { setTimeout(() => { resolve(0) }, 0) })
                        this.value = result
                    }
                })
            }
        }
        let wrapped = new Wrapped()
        setTimeout(() => { console.log('value', wrapped.value) }, 10)
    ",
        "
        class Base {
            constructor(obj) {
                obj.start()
            }
        }
        class Wrapped extends Base {
            constructor() {
                super({
                    start: async () => {
                        let result = await new Promise(resolve => { setTimeout(() => { resolve(0) }, 0) })
                        this.value = result
                    }
                })
            }
        }
        let wrapped = new Wrapped()
        setTimeout(() => { console.log('value', wrapped.value) }, 10)
    ",
    );
    test(
        "function wrapper(arg0, arg1) { let x = arg0; return new arg1(...x);}",
        "function wrapper(arg0, arg1) { return new arg1(...arg0);}",
    );
    test(
        "function wrapper(arg0, arg1) { let x = arg0; return new arg1(x, ...arg1);}",
        "function wrapper(arg0, arg1) { return new arg1(arg0, ...arg1);}",
    );
    test_same("function wrapper(arg0, arg1) { let x = arg0; return new arg1(...arg1, x);}");
    test(
        "function wrapper(arg0, arg1) { let x = arg0; new arg1(x);}",
        "function wrapper(arg0, arg1) { new arg1(arg0);}",
    );
    test(
        "function wrapper(arg0, arg1) { let x = arg0; new x()}",
        "function wrapper(arg0, arg1) { new arg0();}",
    );
    test(
        "function wrapper(arg0, arg1) { let x = arg0; new (0, x)()}",
        "function wrapper(arg0, arg1) { new arg0();}",
    );
    test(
        "function wrapper(arg0, arg1) { let x = arg0.foo; new x.bar()}",
        "function wrapper(arg0, arg1) { new arg0.foo.bar();}",
    );
    test(
        "function wrapper(arg0, arg1) { let x = arg0.foo; new x[bar]()}",
        "function wrapper(arg0, arg1) { new arg0.foo[bar]();}",
    );
    test(
        "function wrapper(arg0, arg1) { let x = arg0.foo; new x()}",
        "function wrapper(arg0, arg1) { new arg0.foo();}",
    );
    test(
        "function wrapper(arg0, arg1) { let x = arg0[foo]; new x()}",
        "function wrapper(arg0, arg1) { new arg0[foo]();}",
    );
    test(
        "function wrapper(arg0, arg1) { let x = arg0?.foo; new x()}",
        "function wrapper(arg0, arg1) { new (arg0?.foo)();}",
    );
    test(
        "function wrapper(arg0, arg1) { let x = arg0?.[foo]; new x()}",
        "function wrapper(arg0, arg1) { new (arg0?.[foo])();}",
    );
    test(
        "function wrapper(arg0, arg1) { let x = arg0.foo; new (0, x)()}",
        "function wrapper(arg0, arg1) { new arg0.foo();}",
    );
    test(
        "function wrapper(arg0, arg1) { let x = arg0[foo]; new (0, x)()}",
        "function wrapper(arg0, arg1) { new arg0[foo]();}",
    );
    test(
        "function wrapper(arg0, arg1) { let x = arg0?.foo; new (0, x)()}",
        "function wrapper(arg0, arg1) { new (arg0?.foo)();}",
    );
    test(
        "function wrapper(arg0, arg1) { let x = arg0?.[foo]; new (0, x)()}",
        "function wrapper(arg0, arg1) { new (arg0?.[foo])();}",
    );
    test(
        "function wrapper(arg0, arg1) { let x = arg0; return (x(), 1);}",
        "function wrapper(arg0, arg1) { return (arg0(), 1);}",
    );
    test_same("function wrapper(arg0, arg1) { let x = arg0; return (foo(), x(), 1);}");
    test(
        "function wrapper() { let x = [0, 1, 2]; return foo.bar(x);}",
        "function wrapper() { return foo.bar([0, 1, 2]);}",
    );
    test(
        "function wrapper() { let x = () => { console.log() }; foo(x) }",
        "function wrapper() { foo(() => { console.log() }) }",
    );
    test(
        "function wrapper() { let x = function () { console.log() }; foo(x) }",
        "function wrapper() { foo(function() { console.log() }) }",
    );

    test(
        "function wrapper() { var x = 1; for (var i = x; i < 10; i++) console.log(i) }",
        "function wrapper() { for (var i = 1; i < 10; i++) console.log(i) }",
    );
    test(
        "function wrapper() { var x = 1; for (let i = x; i < 10; i++) console.log(i) }",
        "function wrapper() { for (let i = 1; i < 10; i++) console.log(i) }",
    );
    test(
        "function wrapper() { var x = function () { return console.log(i), 1 }; for (let i = x(); i < 10; i++) console.log(i) }",
        "function wrapper() { var x = function () { return console.log(i), 1 }; for (let i = x(); i < 10; i++) console.log(i) }",
    );
    // this is fine because `let j` inside the block cannot be referenced from `var i = j`
    test(
        "function wrapper() { var x = j; for (var i = x; i < 10; i++) { let j; console.log(i) } }",
        "function wrapper() { for (var i = j; i < 10; i++) { let j; console.log(i) } }",
    );
    test(
        "function wrapper() { var i, x = 1; for (i = x; i < 10; i++) console.log(i) }",
        "function wrapper() { for (var i = 1; i < 10; i++) console.log(i) }",
    );
    test(
        "function wrapper() { var x = i; for (var i = x; i < 10; i++) console.log(i) }",
        "function wrapper() { for (var i = i; i < 10; i++) console.log(i) }",
    );
    test(
        "function wrapper() { var x = i; for (let i = x; i < 10; i++) console.log(i) }",
        "function wrapper() { var x = i; for (let i = x; i < 10; i++) console.log(i) }",
    );
    test(
        "function wrapper() { var x = {}; for (var a in x) console.log(a) }",
        "function wrapper() { for (var a in {}) console.log(a) }",
    );
    test(
        "function wrapper() { var x = a; for (var a in x) console.log(a) }",
        "function wrapper() { for (var a in a) console.log(a) }",
    );
    test(
        "function wrapper() { var x = a; for (let a in x) console.log(a) }",
        "function wrapper() { var x = a; for (let a in x) console.log(a) }",
    );
    test(
        "function wrapper() { var x = {}; for (var a = 0 in x) console.log(a) }",
        "function wrapper() { var x = {}; for (var a = 0 in x) console.log(a) }",
    );
    test(
        "function wrapper() { var x = []; for (var a of x) console.log(a) }",
        "function wrapper() { for (var a of []) console.log(a) }",
    );
    test(
        "function wrapper() { var x = a; for (var a of x) console.log(a) }",
        "function wrapper() { for (var a of a) console.log(a) }",
    );
    test(
        "function wrapper() { var x = a; for (let a of x) console.log(a) }",
        "function wrapper() { var x = a; for (let a of x) console.log(a) }",
    );

    test(
        "function wrapper() { var __proto__ = []; return { __proto__: __proto__ } }",
        "function wrapper() { return { __proto__: [] } }",
    );
    test(
        "function wrapper() { var __proto__ = []; return { __proto__ } }",
        "function wrapper() { return { ['__proto__']: [] } }",
    );

    // cannot be compressed to `function wrapper() { var foo; globalThis[console.log(foo)] = (() => { foo = 1 })() }`
    test(
        "function wrapper() { var foo; var bar = (() => { foo = 1 })(); globalThis[console.log(foo)] = bar }",
        "function wrapper() { var foo = 1, bar = void 0; globalThis[console.log(foo)] = bar }",
    );
    // cannot be compressed to `function wrapper() { let foo; return foo.bar = (() => { foo = {} })(), foo }`
    test(
        "function wrapper() { let foo; const bar = (() => { foo = {} })(); foo.bar = bar; return foo }",
        "function wrapper() { let foo = {}, bar; return foo.bar = void 0, foo }",
    );
    test(
        "function wrapper() { let foo = {}; const bar = (() => { console.log() })(); foo.bar = bar; return foo }",
        "function wrapper() { let foo = {}, bar = (console.log(), void 0); return foo.bar = void 0, foo; }",
    );
    test(
        "function wrapper() { const bar = (() => { console.log() })(); this.bar = bar; return this }",
        "function wrapper() { let bar = (console.log(), void 0); return this.bar = void 0, this; }",
    );
}

#[test]
fn test_inline_past_readonly_variable() {
    test(
        "function wrapper() { var x = foo, y = bar; return [x, y] }",
        "function wrapper() { return [foo, bar] }",
    );
    test(
        "function wrapper() { function x() {} var y = bar; return [x, y] }",
        "function wrapper() { return [function() {}, bar] }",
    );
    test_same(
        "function wrapper(bar) { Object.defineProperty(globalThis, 'foo', { value: () => { y = 1 } }); var x = foo, y = bar; return [x, y] }",
    );
    test_same(
        "function wrapper(foo) { Object.defineProperty(globalThis, 'bar', { value: () => { x = 1 } }); var x = foo, y = bar; return [x, y] }",
    );
    test(
        "function wrapper(bar) { var foo = { get bar() { y = 1 } }, x = foo.bar, y = bar; return [x, y] }",
        "function wrapper(bar) { var x = { get bar() { y = 1 } }.bar, y = bar; return [x, y] }",
    );
    test(
        "function wrapper(foo) { var bar = { get baz() { x = 1 } }, x = foo, y = bar.baz; return [x, y] }",
        "function wrapper(foo) { var bar = { get baz() { x = 1 } }, x = foo, y = bar.baz; return [x, y] }",
    );
}

#[test]
fn keep_object_spread_with_getter_in_place() {
    // Spreading an object calls its getters, so the spread must not move past `r`.
    test_same("function f() { let r = 0, o = { ...{ get p() { r = 1 } } }; log(r, o) }");
    test(
        "function f() { let r = 0, o = { ...{ ...{ get p() { r = 1 } } } }; log(r, o) }",
        "function f() { let r = 0, o = { ...{ get p() { r = 1 } } }; log(r, o) }",
    );
    // A spread setter is not called.
    test(
        "function f() { let r = 0, o = { ...{ set p(v) { r = 1 } } }; log(r, o) }",
        "function f() { let r = 0; log(r, { ...{ set p(v) { r = 1 } } }) }",
    );
}

#[test]
fn test_inline_into_tag_keeps_this() {
    test("function f(a) { let c = a?.b; return c`` }", "function f(a) { return (0, a?.b)`` }");
    test("function f(a) { let c = a[b]; return c`` }", "function f(a) { return (0, a[b])`` }");
    test(
        "function f(a, t) { let c = a.b; return t`${c}` }",
        "function f(a, t) { return t`${a.b}` }",
    );
    test("function f(a) { let c = a; return c.b`` }", "function f(a) { return a.b`` }");
}

#[test]
fn test_inline_into_call_arguments() {
    test_same("function f(x) { let a = x; return [import('m', (x = 3, {})), a] }");
    test_same(
        "function f(x) { let a = x; return [import('m', {get with(){return x = 3, {}}}), a] }",
    );
    test_same(
        "function f(x) { let k = {get toString(){return x = 3, () => 'm'}}, a = x; return [import(k), a] }",
    );
    test(
        "import {x} from 'x'; function f() { let a = x; return [import('m'), a] }",
        "import {x} from 'x'; function f() { return [import('m'), x] }",
    );

    test("function f(o, g) { var a = o.a; return g(a) }", "function f(o, g) { return g(o.a) }");
    test(
        "function f(o, g) { var a = o.a; return g(a, o.c) }",
        "function f(o, g) { return g(o.a, o.c) }",
    );
    test(
        "function f(o, g) { var a = o.a, b = o.b; return g(a, b) }",
        "function f(o, g) { return g(o.a, o.b) }",
    );
    test(
        "function f(o, g) { let a = o.a; return g(a, o.c) }",
        "function f(o, g) { return g(o.a, o.c) }",
    );
    test(
        "function f(o, g) { var a = o.a; return g(...a) }",
        "function f(o, g) { return g(...o.a) }",
    );
    // Earlier member reads could run getters that change `o.a`.
    test_same("function f(o, g) { var a = o.a; return g(o.b, a) }");
    test_same("function f(o, g) { var a = o.a; return g.h(a) }");
    // An optional call can skip evaluating its arguments.
    test_same("function f(o, g) { var a = o.a; return g?.(a) }");
}

#[test]
fn test_inline_eval_alias_stays_indirect() {
    for kind in ["const", "let", "var"] {
        test(
            &format!("function f(a) {{ {kind} e = eval; return e('typeof a'); }}"),
            "function f(a) { return (0, eval)('typeof a'); }",
        );
    }
    test_same("function f(a) { return (0, eval)('typeof a'); }");
    test_same("const e = eval; function f(a) { return e('typeof a'); }");
    test(
        "function f(a) { const e = eval; return e?.('typeof a'); }",
        "function f(a) { return eval?.('typeof a'); }",
    );
    test("function f() { const e = eval; return e``; }", "function f() { return eval``; }");
    test_script(
        "function f(a, eval) { const e = eval; return e('typeof a'); }",
        "function f(a, eval) { return (0, eval)('typeof a'); }",
    );
}

#[test]
fn test_inline_into_callee_keeps_this() {
    test("function f(o) { var c = o.m; return c(1) }", "function f(o) { return (0, o.m)(1) }");
    test("function f(o) { var c = o?.m; return c(1) }", "function f(o) { return (0, o?.m)(1) }");
    test("function f(o) { var c = o.m; return c?.(1) }", "function f(o) { return (0, o.m)?.(1) }");
    test("function f(o) { var c = o?.(); return c(1) }", "function f(o) { return (o?.())(1) }");
    test(
        "function f(o) { var c = o.m; return c.call(o, 1) }",
        "function f(o) { return o.m.call(o, 1) }",
    );
    test(
        "function f(o) { var c = o.m, a = o.a; return c(a) }",
        "function f(o) { return (0, o.m)(o.a) }",
    );
    test(
        "function f(o) { var a = o.a, c = o.m; return c(a) }",
        "function f(o) { var a = o.a; return (0, o.m)(a) }",
    );
}

#[test]
fn test_inline_into_new_arguments() {
    test(
        "function f(o, C) { var a = o.a; return new C(a) }",
        "function f(o, C) { return new C(o.a) }",
    );
    test(
        "function f(o) { var C = o.C, a = o.a; return new C(a) }",
        "function f(o) { return new o.C(o.a) }",
    );
}

#[test]
fn test_inline_read_before_await_tdz() {
    // https://github.com/rolldown/rolldown/issues/9959
    // Merging `let num = await foo(); bar(v, num)` into `bar(v, await foo())`
    // moves the read of read-only lexical `v` *before* the await. If `init`
    // runs while `v` is still in its TDZ (called before `let v` initializes),
    // the original reads `v` after the await (initialized) while the merged
    // form throws `ReferenceError: Cannot access 'v' before initialization`.
    // `let`/`const`/`class` bindings are TDZ-subject, so do not reorder.
    //
    // Mirrors the upstream repro shape: `init` is called in an earlier
    // declaration's initializer (`let p = init(), v = ...`), before `v` is
    // initialized, so `v` is in its TDZ when `init` runs.
    test(
        "import { bar } from 'x'; let p = init(bar), v = ext(); async function init(fn) { let num = await foo(); fn(v, num) } export { p }",
        "import { bar } from 'x'; let p = async function(fn) { let num = await foo(); fn(v, num); }(bar), v = ext(); export { p };",
    );
    test_same(
        "let v = ext(); export async function init(fn) { let num = await foo(); fn(v, num) }",
    );
    test_same(
        "const v = ext(); export async function init(fn) { let num = await foo(); fn(v, num) }",
    );
    test_same("export async function init(fn) { let num = await foo(); fn(C, num) } class C {}");
    // A member assignment target reads the object before the await, so a
    // closed-over lexical object must not be reordered either.
    test_same("let v = ext(); export async function init() { let num = await foo(); v.x = num }");
    test_same("let v = ext(); export async function init() { let num = await foo(); v[0] = num }");
    // A computed member assignment target also evaluates its key before the
    // right-hand side. Moving the key read before the await would observe its
    // TDZ, while the original resumes after `key` has been initialized.
    // `+ext()` gives the key a known primitive type, while the export keeps the
    // binding read in place so this exercises the TDZ guard itself.
    test(
        "let p = init({}); export let key = +ext(); async function init(obj) { let num = await foo(); obj[key] = num } export { p }",
        "let p = async function(obj) { let num = await foo(); obj[key] = num; }({}); export let key = +ext(); export { p };",
    );
    // A yielded value has the same ordering hazard.
    test(
        "let iter = init({}), first = iter.next(); export let key = +ext(); function* init(obj) { let num = yield foo(); obj[key] = num } iter.next(0); export { first }",
        "let iter = function*(obj) { let num = yield foo(); obj[key] = num; }({}), first = iter.next(); export let key = +ext(); iter.next(0); export { first };",
    );
    // The outer `var` initializer can run during suspension.
    test_same("export async function init(fn) { let num = await foo(); fn(v, num) } var v = ext()");
    test_same("export function* init() { let num = yield foo(); v.x = num } var v = {}");
    // Same-function `var` and parameter bindings are safe to read before suspension.
    test(
        "export async function init(fn, v) { let num = await foo(); fn(v, num) }",
        "export async function init(fn, v) { fn(v, await foo()) }",
    );
    test(
        "export async function init(fn) { var v = ext(); let num = await foo(); fn(v, num) }",
        "export async function init(fn) { fn(ext(), await foo()) }",
    );
    test(
        "export async function init(v) { let num = await foo(); v.x = num }",
        "export async function init(v) { v.x = await foo() }",
    );
    // Same-function lexical is always initialized at the read, so it still merges.
    test(
        "export function outer(fn) { const v = ext(); return fn(v, ext2()) }",
        "export function outer(fn) { return fn(ext(), ext2()) }",
    );
    // `using` is block-scoped too.
    test_same(
        "using v = ext(); export async function init(fn) { let num = await foo(); fn(v, num) }",
    );
    // `yield` is a suspension point like `await`.
    test_same("let v = ext(); export function* init(fn) { let num = yield foo(); fn(v, num) }");
    // Closed over across two function boundaries.
    test_same(
        "let v = ext(); export function outer(fn) { return async function () { let num = await foo(); fn(v, num) } }",
    );
}

#[test]
fn test_inline_computed_key_before_side_effecting_replacement() {
    test_same(
        "export function init(x) { let obj = {get a(){return x = 3, 2}, set a(v){log(v)}}, old = x; obj.a += old }",
    );
    test_same(
        "export function init(x, obj) { let key = {get toString(){return x = 3, () => 'a'}}, old = x; obj[key] ||= old }",
    );
    test_same(
        "import { value } from 'x'; export function init() { let old = value; target ??= old }",
    );
    test(
        "export function init(x, obj) { let old = x; obj.a += old }",
        "export function init(x, obj) { obj.a += x }",
    );

    // The RHS can reassign a computed-key binding, so the ordinary
    // reference-stability guard applies too. This parameter has no TDZ.
    test_same("export function init(obj, key) { let num = (key = 'y', foo()); obj[key] = num }");
    // `ToPropertyKey` happens after the assignment RHS. A stable key binding
    // remains safe to read earlier even if the referenced object is mutated
    // while the async function is suspended.
    test(
        "export async function init(obj, key) { let num = await mutate(key); obj[key] = num }",
        "export async function init(obj, key) { obj[key] = await mutate(key) }",
    );
    // A literal is scope-independent, so the existing optimization remains
    // available too.
    test(
        "export async function init(obj) { let num = await foo(); obj[0] = num }",
        "export async function init(obj) { obj[0] = await foo() }",
    );
    // Module bindings cannot be changed by another module, so the Script-root
    // guard must not block this safe substitution.
    test(
        "var key = 'x'; export function init(obj) { let num = mutate(); obj[key] = num }",
        "var key = 'x'; export function init(obj) { obj.x = mutate() }",
    );
    // Non-simple key expressions remain conservative because evaluating the
    // expression itself moves before the replacement.
    test_same(
        "export function init(obj, key) { let num = (key = 1, value()); obj[key === 0] = num }",
    );
    // ESM imports are live bindings. A call in the replacement can update
    // either assignment-target part even though this module never writes it.
    test_same(
        "import { key, mutate } from 'x'; export function init(obj) { let num = mutate(); obj[key] = num }",
    );
    test_same(
        "import { target, mutate } from 'x'; export function init() { let num = mutate(); target.x = num }",
    );
    test_same(
        "import { value, mutate } from 'x'; export function init(consume) { let num = mutate(); consume(value, num) }",
    );
    // A pure replacement can move without observing changes to imported
    // bindings, so it bypasses the reorder-stability walk.
    test(
        "import { consume } from 'x'; export function init(value) { let result = !value; consume(result) }",
        "import { consume } from 'x'; export function init(value) { consume(!value) }",
    );
    // A later script can likewise update any binding in this script's global
    // scope while a call in the replacement runs.
    test_script_same("var key = 'x'; function init(obj) { let num = mutate(); obj[key] = num }");
    test_script_same("var target = {}; function init() { let num = mutate(); target.x = num }");
    test_script_same(
        "var value = 0; function init(consume) { let num = mutate(); consume(value, num) }",
    );
}

#[test]
fn test_within_same_variable_declarations() {
    test_same("function wrapper() { eval('a'); for (var a = foo, b = a; bar;) return b }");

    test_script(
        "var a = foo, b = a; for (; bar;) console.log(b)",
        "for (var a = foo, b = a; bar;) console.log(b)",
    );
    test(
        "function wrapper() { var a = foo, b = a; for (; bar;) return b }",
        "function wrapper() { for (var b = foo; bar;) return b }",
    );
    test(
        "function wrapper() { let a = foo, b = a; for (; bar;) return b }",
        "function wrapper() { let b = foo; for (; bar;) return b }",
    );
    test_same("function wrapper() { using a = foo, b = a; for (; bar;) return b }");
    test(
        "function wrapper() { var a = foo, b = a, c = bar, d = c; for (; baz;) return [b, d] }",
        "function wrapper() { for (var b = foo, d = bar; baz;) return [b, d] }",
    );

    test_script_same("for (var a = foo, b = a; bar;) console.log(b)");
    test(
        "function wrapper() { for (var a = foo, b = a; bar;) return b }",
        "function wrapper() { for (var b = foo; bar;) return b }",
    );
    test(
        "function wrapper() { for (let a = foo, b = a; bar;) return b }",
        "function wrapper() { for (let b = foo; bar;) return b }",
    );
    test_same("function wrapper() { for (using a = foo, b = a; bar;) return b }");
    test(
        "function wrapper() { for (var a = foo, b = a, c = bar, d = c; baz;) return [b, d] }",
        "function wrapper() { for (var b = foo, d = bar; baz;) return [b, d] }",
    );
}

#[test]
fn test_collapse_vars_disabled() {
    let options = CompressOptions { collapse_vars: false, ..default_options() };

    // Into a statement
    test("function f() { let x = foo(); return [x] }", "function f() { return [foo()] }");
    test_same_options("function f() { let x = foo(); return [x] }", &options);
    test(
        "function f() { let x = foo(); return { a: 1, x } }",
        "function f() { return { a: 1, x: foo() } }",
    );
    test_same_options("function f() { let x = foo(); return { a: 1, x } }", &options);

    // Within a declaration
    test(
        "function f() { let x = foo(), y = [x]; for (; bar;) return y }",
        "function f() { let y = [foo()]; for (; bar;) return y }",
    );
    test_same_options("function f() { let x = foo(), y = [x]; for (; bar;) return y }", &options);
}

#[test]
fn keep_exposed_variables() {
    test_same("var x = foo; x(); export { x }");
    test("var x = foo; x()", "foo()");
    test_script_same("var x = foo; x()");
    test_script("{ let x = foo; x() }", "foo()");
    test(
        "var b = 'b', l = { '-a': 'a', b }; export { l }",
        "var l = { '-a': 'a', b: 'b' }; export { l }",
    );
}

#[test]
fn keep_script_root_var_in_nested_statement() {
    // A `var` nested in a statement still declares a Script-root binding that
    // later scripts can read.
    test_script_same("try { var x = foo(); throw x } catch {}");
    test_script_same("l: { var x = foo(); if (x) break l; bar() }");
    // The result does not depend on a function that the same run removes.
    test_script(
        "(function (a) {})(1); try { var x = foo(); throw x } catch {}",
        "try { var x = foo(); throw x } catch {}",
    );
}

#[test]
fn keep_block_var_read_by_outer_direct_eval() {
    test(
        "function f(a, b) { { var x = a; b(x); } return eval('x') }",
        "function f(a, b) { var x = a; return b(x), eval('x') }",
    );
    test_same("function f(a, b) { if (a) { var x = a; b(x); } return eval('x') }");
    test(
        "function f(a, b) { switch (a) { case 0: break; default: var x = a; b(x); } return eval('x') }",
        "function f(a, b) { if (a !== 0) { var x = a; b(x); } return eval('x') }",
    );
    test(
        "function f(a, b) { { var x = a, y = x; b(y); } return eval('x') }",
        "function f(a, b) { var x = a, y = x; return b(y), eval('x') }",
    );
    test(
        "function f(a, b) { { var x = a; b(x); } return () => eval('x') }",
        "function f(a, b) { var x = a; return b(x), () => eval('x') }",
    );
    // A block-scoped `let` is not visible to an eval outside the block.
    test(
        "function f(a, b) { { let x = a; b(x); } return eval('x') }",
        "function f(a, b) { return b(a), eval('x') }",
    );
}

#[test]
fn keep_names() {
    test(
        "var x = function() {}; var y = x; console.log(y.name)",
        "console.log(function() {}.name)",
    );
    test_keep_names(
        "var x = function() {}; var y = x; console.log(y.name)",
        "var x = function() {}; console.log(x.name)",
    );
    test_keep_names(
        "var x = (function() {}); var y = x; console.log(y.name)",
        "var x = (function() {}); console.log(x.name)",
    );
    test_keep_names(
        "var x = function foo() {}; var y = x; console.log(y.name)",
        "console.log(function foo() {}.name)",
    );

    test("var x = class {}; var y = x; console.log(y.name)", "console.log(class {}.name)");
    test_keep_names(
        "var x = class {}; var y = x; console.log(y.name)",
        "var x = class {}; console.log(x.name)",
    );
    test_keep_names(
        "var x = (class {}); var y = x; console.log(y.name)",
        "var x = (class {}); console.log(x.name)",
    );
    test_keep_names(
        "var x = class Foo {}; var y = x; console.log(y.name)",
        "console.log(class Foo {}.name)",
    );
}

#[test]
fn integration() {
    test(
        "
        export function foo() {
        var args = [];
        for (var _i = 0; _i < arguments.length; _i++) {
            args[_i] = arguments[_i];
        }
        return bar(args);
        }

        function bar(args) {
        return args.concat(0)
        }
    ",
        "export function foo() { return [...arguments, 0]; }",
    );
    test(
        "
        var bar = foo.bar;
        if (typeof bar !== 'object' || bar === null) console.log('foo')
        ",
        "
        var bar = foo.bar;
        typeof bar == 'object' && bar || console.log('foo')
        ",
    );
}

// Inlining happens in the loop, after `Normalize`'s pure-flag pass, so the
// outer constructor's flag needs the loop's re-evaluation hook.
// `test_options` checks idempotency, so this fails without it.
#[test]
fn pure_comment_for_pure_global_constructors_after_inline() {
    test(
        "export function f() { var ab = new ArrayBuffer(1); var dv = new DataView(ab); foo(dv); }",
        "export function f() { var dv = /* @__PURE__ */ new DataView(/* @__PURE__ */ new ArrayBuffer(1)); foo(dv); }",
    );
}

#[test]
fn inline_single_use_variable_past_function_declarations() {
    test(
        "export function lib(exports, props) {
            var group = { props, beforeMount: function () { return 1; } };
            function record(c) { return c * 2; }
            function helper(c) { return c + 1; }
            var components = { group };
            exports.a = record;
            exports.b = record;
            exports.c = helper;
            exports.d = helper;
            exports.components = components;
        }",
        "export function lib(exports, props) {
            function record(c) { return c * 2; }
            function helper(c) { return c + 1; }
            var components = {
                group: { props, beforeMount: function () { return 1; } }
            };
            exports.a = record, exports.b = record, exports.c = helper, exports.d = helper, exports.components = components;
        }",
    );

    test(
        "export function f(p) {
            var a = { x: p };
            function h1() { return 1; }
            function h2() { return 2; }
            var b = { y: p };
            function h3() { return 3; }
            return [a, b, h1, h1, h2, h2, h3, h3];
        }",
        "export function f(p) {
            function h1() { return 1; }
            function h2() { return 2; }
            function h3() { return 3; }
            return [{ x: p }, { y: p }, h1, h1, h2, h2, h3, h3];
        }",
    );

    test(
        "export function f(p) {
            var keep = sideEffect(), a = { x: p };
            function h() { return 1; }
            return [a, keep, h, h];
        }",
        "export function f(p) {
            var keep = sideEffect();
            function h() { return 1; }
            return [{ x: p }, keep, h, h];
        }",
    );

    test(
        "var a = { x: 1 }; function h() { return 1; } use(a, h, h);",
        "function h() { return 1; } use({ x: 1 }, h, h);",
    );
    test_options_source_type(
        "var a = { x: 1 }; function h() { return 1; } use(a, h, h);",
        "function h() { return 1; } use({ x: 1 }, h, h);",
        SourceType::cjs(),
        &default_options(),
    );

    test_script(
        "function f(p) {
            var a = { x: p };
            function h() { return 1; }
            return [a, h, h];
        }",
        "function f(p) {
            function h() { return 1; }
            return [{ x: p }, h, h];
        }",
    );

    // Strict-mode block scope: block function declarations have no Annex B copy.
    test(
        "export function f(cond) {
            if (cond) {
                const a = { x: 1 };
                function h() { return 1; }
                use(a, h, h);
            }
        }",
        "export function f(cond) {
            if (cond) {
                function h() { return 1; }
                use({ x: 1 }, h, h);
            }
        }",
    );

    // Sloppy-mode block scope: Annex B copies block `f` to outer `var f` when
    // execution reaches the declaration, so `readF()` must stay before `function f`.
    test_options_source_type(
        "function outer(cond) {
            function readF() { return f; }
            if (cond) {
                var x = readF();
                function f() {}
                return x;
            }
        }
        outer(true);",
        "(function(cond) {
            function readF() { return f; }
            if (cond) {
                var x = readF();
                function f() {}
                return x;
            }
        })(!0);",
        SourceType::cjs(),
        &default_options(),
    );

    test_script_same("var a = { x: 1 }; function h() { return 1; } use(a, h);");
}
