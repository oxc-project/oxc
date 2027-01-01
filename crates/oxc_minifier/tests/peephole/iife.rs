use oxc_span::SourceType;

use crate::{
    CompressOptions, CompressOptionsKeepNames, default_options, test, test_options,
    test_options_once_with_iterations, test_options_source_type, test_options_with_iterations,
    test_same, test_same_options_source_type, test_smallest, test_target_same,
};

#[test]
fn resolve_iife_defaults() {
    test(
        r#"export function foo(args) { function inlineme(arg0 = "") { console.log(arg0) } return inlineme(undefined) }"#,
        r#"export function foo(args) { console.log("") }"#,
    );
    test("use(((x = 1) => x)())", "use(1)");
    test("use(((x = init()) => x)(1))", "use(1)");
    test("use(((x = 1, y = 2) => [x, y])(null))", "use([null, 2])");
    test("use(((x = 1, y = 2) => x + y)())", "use(3)");
    test("use(((x = 1) => x)(void 0, side()))", "use((side(), 1))");
    test("use(((x, y = 2) => [y, y])())", "use([2, 2])");
    test("use(((x = 1, y = x) => y)(4))", "use(4)");
    test("use(((x = 2, y = x + 1) => x * y)())", "use(6)");
    test("use(((x = init()) => x)(void side(), extra()))", "use((side(), extra(), init()))");
    test("use(((x = {}) => x)())", "use({})");
    test("use(((x = 1) => log(x))(void side()))", "use((side(), log(1)))");
    test_same("use((function(x = this.x) { return x })())");
    test_same("use((function(x = arguments.length) { return x })())");
    test_same("use(((x = () => x) => x)())");
    test_same("export function f(undefined) { return ((x = 1) => x)(undefined) }");
    test_same("use(((x = 1) => x)(unknown))");
    test("use(((x = 1) => x)(void side()))", "use((side(), 1))");
    test_same("use((function(x = 1) { return arguments.length })())");
}

#[test]
fn immediate_bind() {
    test_smallest(
        r#"window["run"]=function(obj,x){return (function(a,b){return a+b+this.x}).bind(obj,7)(x)}"#,
        "window.run = function(obj, x) { return 7 + x + obj.x }",
    );
    test(
        "function f(obj, x) { return (function(a) { return this.x + a }).call(obj, x) }",
        "function f(obj, x) { return obj.x + x }",
    );
    test("use((function() { return this.x }).bind(null)())", "use(null.x)");
    test(
        "function f(obj) { return (function() { return this.method }).bind(obj)()() }",
        "function f(obj) { return (0, obj.method)() }",
    );
    test(
        "use((function(a) { return arguments[1] + this.x }).bind(get(), first())(last()))",
        "use((function(a) { return arguments[1] + this.x }).call(get(), first(), last()))",
    );
    test("use((() => this).bind(get())())", "use((() => this).call(get()))");
    test(
        "use((function() { return () => this }).bind(1)())",
        "use((function() { return () => this }).call(1))",
    );
    test(
        "use((function() { return new.target }).bind(1)())",
        "use((function() { return new.target }).call(1))",
    );
    test(
        "function f(obj, x) { return (function(a) { return a + this.x }).bind(obj)(obj = x) }",
        "function f(obj, x) { return (function(a) { return a + this.x }).call(obj, obj = x) }",
    );
    test_options_source_type(
        "use((function() { return this }).bind(null)())",
        "use((function() { return this }).call(null))",
        SourceType::script(),
        &default_options(),
    );
    for source in [
        "use(fn.bind(obj, 7)(x))",
        "use(fn.call(obj, 7, x))",
        "use((function() { return this }).bind()())",
        "use((function() { return this }).bind(...args)())",
        "use((function() { return this }).bind(obj)(...args))",
        "use((function() { return this }).bind(obj)?.())",
        "use((function() { return this }).bind(obj))",
        "use((function() { return this }).call(get()))",
        "use((function(a = read()) { return this }).call(1, void 0))",
        "use((function() { return arguments }).call(1))",
        "use((function() { return this + this }).call(1))",
        "use((async function() { return this }).call(1))",
        "use((function*() { return this }).call(1))",
    ] {
        test_same(source);
    }
}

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
fn unwrap_iife_statement_block() {
    test_smallest(
        "(function() { const x = read(); log(x, x) })()",
        "{ let x = read(); log(x, x) }",
    );
    test(
        "(() => { let x = read(); return save(x, x) })(); next()",
        "{ let x = read(); save(x, x) } next()",
    );
    test(
        "(function() { let x = read(); throw fail(x, x) })()",
        "{ let x = read(); throw fail(x, x) }",
    );
    test(
        "if (ok) (() => { let x = read(); log(x, x) })()",
        "if (ok) { let x = read(); log(x, x) }",
    );
    test(
        "let x = outer(); (function() { let x = read(); log(x, x) })(); log(x)",
        "let x = outer(); { let x = read(); log(x, x) } log(x)",
    );
    test(
        "for (;;) (() => { let x = read(); save(() => x) })()",
        "for (;;) { let x = read(); save(() => x) }",
    );
    test(
        "(function() { let x = read(); save(function() { return this[x] }) })()",
        "{ let x = read(); save(function() { return this[x] }) }",
    );
    test(
        "function f() { (() => { let x = read(); log(x, x, this, arguments, new.target) })() }",
        "function f() { { let x = read(); log(x, x, this, arguments, new.target) } }",
    );
    test_options(
        "(function() { first(); return second() })()",
        "first(); second()",
        &CompressOptions { sequences: false, ..default_options() },
    );
    test("/* @__PURE__ */ (() => { let x = read(); log(x, x) })()", "");
}

#[test]
fn unwrap_iife_loop() {
    test(
        "(function () { do {} while (true) })(console.log('before')); console.log('after');",
        "console.log('before'); do; while (1); console.log('after');",
    );
    test("(() => { do; while (1) })()", "do; while (1)");
    test_same("(function () { do work(); while (this.more) })()");
    test_same("(function () { do return stop(); while (more()) })()");
    test_same("(function () { do var x = read(); while (more()) })()");
    test(
        "(() => { let x = read(); do log(x); while (x) })(start(x))",
        "start(x); { let x = read(); do log(x); while (x) }",
    );
    test_same("(() => { do; while (1) })(...args)");
}

#[test]
fn unwrap_iife_control_flow() {
    test_smallest(
        "export function run(value) { (function() { if (value === undefined) throw Error(); for (const item of value) console.log(item) })() }",
        "export function run(value) { if (value === void 0) throw Error(); for (let item of value) console.log(item) }",
    );
    test(
        "(() => { for (let item of items) { if (skip(item)) continue; if (stop(item)) break; save(item) } })()",
        "for (let item of items) if (!skip(item)) { if (stop(item)) break; save(item) }",
    );
    test(
        "(function() { switch (kind) { case 1: run(); break; case 2: wait(); break; default: throw fail() } })()",
        "switch (kind) { case 1: run(); break; case 2: wait(); break; default: throw fail() }",
    );
    test(
        "(() => { try { run() } catch (err) { log(err) } finally { cleanup() } return finish() })()",
        "try { run() } catch (err) { log(err) } finally { cleanup() } finish()",
    );
    test(
        "(function() { if (bad) throw fail(); save(() => { var x = read(); return x + x }) })()",
        "if (bad) throw fail(); save(() => { var x = read(); return x + x })",
    );
}

#[test]
fn unwrap_iife_statement_parameters() {
    test_smallest(
        "export var obj = {}; (function(a) { a.x = obj; function obj() {} })(obj);",
        "export var obj = {}; obj.x = function() {};",
    );
    test_smallest(
        "export function run(value) {
            function assertDefined(value) { if (value === undefined) throw Error() }
            assertDefined(value);
        }",
        "export function run(value) { if (value === void 0) throw Error() }",
    );
    test("(function(x) { log(x) })(arg())", "{ let x = arg(); log(x) }");
    test(
        "(x => { let y = read(); log(x, y, y) })(arg())",
        "{ let x = arg(), y = read(); log(x, y, y) }",
    );
    test(
        "((x, y) => { if (x === y) throw Error(); save(x, y) })(first(), second())",
        "{ let x = first(), y = second(); if (x === y) throw Error(); save(x, y) }",
    );
    test(
        "((x, y) => { if (x === y) throw Error(); save(x, y) })(y, x)",
        "{ let x$1 = y, y$2 = x; if (x$1 === y$2) throw Error(); save(x$1, y$2) }",
    );
    test(
        "((x, range, y) => { if (x) throw fail(range); save(y) })(x, { start: read() }, y)",
        "{ let x$1 = x, range = { start: read() }, y$2 = y; if (x$1) throw fail(range); save(y$2) }",
    );
    test(
        "for (;;) (x => { if (!x) throw Error(); save(() => x++) })(next())",
        "for (;;) { let x = next(); if (!x) throw Error(); save(() => x++) }",
    );
    test(
        "function f(x) { (x => { if (!x) throw Error(); save(() => ({x}), function() { return x }) })(x) }",
        "function f(x) { { let x$1 = x; if (!x$1) throw Error(); save(() => ({x: x$1}), function() { return x$1 }) } }",
    );
    test(
        "function f(x) { ((x, y) => { if (!x) throw Error(); save(x, y) })(read(), x) }",
        "function f(x) { { let x$1 = read(), y = x; if (!x$1) throw Error(); save(x$1, y) } }",
    );
    test(
        "(x => { if (typeof x == 'string') throw Error() })(missing)",
        "{ let x = missing; if (typeof x == 'string') throw Error() }",
    );
    test(
        "(x => { let y = read(); log(x, y, y) })(y)",
        "{ let x = y; { let y = read(); log(x, y, y) } }",
    );
    test(
        "(x => { let y = read(); log(x, y, y) })(wrap(() => y))",
        "{ let x = wrap(() => y); { let y = read(); log(x, y, y) } }",
    );
    test_smallest(
        "export function f(y) { (x => { let y = 1; if (x) throw Error(); save(x) })(y) }",
        "export function f(y) { if (y) throw Error(); save(y) }",
    );
    test_smallest(
        "export function f(y) { (x => { let y = read(); if (x) throw Error(); save(x, y, y) })(y) }",
        "export function f(y) { { let x = y; { let y = read(); if (x) throw Error(); save(x, y, y) } } }",
    );
}

#[test]
fn unwrap_iife_missing_arguments() {
    test(
        "((x, y) => { if (!x) throw Error(); save(x, y) })(arg())",
        "{ let x = arg(), y; if (!x) throw Error(); save(x, y) }",
    );
    test(
        "for (;;) ((x, y) => { save(() => [x, y++]); use(y) })(next())",
        "for (;;) { let x = next(), y; save(() => [x, y++]), use(y) }",
    );
    test(
        "((x, y) => { let z = read(); use(x, y, z, z) })(y)",
        "{ let x = y, y$1, z = read(); use(x, y$1, z, z) }",
    );
}

#[test]
fn unwrap_iife_extra_arguments() {
    test(
        "(x => { if (!x) throw Error(); save(x) })(arg(), extra())",
        "{ let x = arg(); if (extra(), !x) throw Error(); save(x) }",
    );
    test("(() => { let x = read(); log(x, x) })(arg())", "{ arg(); let x = read(); log(x, x) }");
    test(
        "(x => { let y = read(); use(x, y, y) })(first(), second(x), third(y))",
        "{ let x$1 = first(); second(x), third(y); { let y = read(); use(x$1, y, y) } }",
    );
    test(
        "(x => { let y = read(); use(x, y, y) })(first(), second(), third())",
        "{ let x = first(); second(), third(); let y = read(); use(x, y, y) }",
    );
}

#[test]
fn unwrap_returned_iife_block() {
    test_smallest(
        "export function jsx(type, key, props) {
            return (function(type, key, props, owner, debugStack, debugTask) {
                let ref = props.ref;
                return {type, key, props, ref: ref === undefined ? null : ref};
            })(type, key, props)
        }",
        "export function jsx(type, key, props) {
            { let ref = props.ref; return {type, key, props, ref: ref === void 0 ? null : ref} }
        }",
    );
    test(
        "function f() { return (function(x) { if (!x) throw fail(); return x })(read(), extra()) }",
        "function f() { { let x = read(); if (extra(), !x) throw fail(); return x } }",
    );
    test(
        "function f() { return (function(x) { return [x, () => x] })(read()) }",
        "function f() { { let x = read(); return [x, () => x] } }",
    );
    test(
        "function f() { return (function() { let x = read(); use(x, x) })() }",
        "function f() {{let x=read();use(x,x)}}",
    );
    test(
        "function f(x) { return (function(a, b) { let y = read(); if (a) return y; use(y, b) })(x) }",
        "function f(x) {{let a=x,b,y=read();if(a)return y;use(y,b)}}",
    );
    test_same("async function* f() { return (function() { let x = read(); return use(x, x) })() }");
}

#[test]
fn preserve_iife_statement_parameters() {
    for source in [
        "((x, y) => { if (x === y) throw Error(); save(x, y++) })(y, x)",
        "(x => { if (!x) throw Error(); save(x.name) })(() => {})",
        "(x => { if (!x) throw Error(); save(x) })(eval('x'))",
        "(x => { if (!x) throw Error(); eval('x') })(arg())",
        "(x => { if (!x) throw Error(); save(x) })(...args)",
        "((x, y) => { if (!x) throw Error(); save(x, y) })(...args)",
        "(() => { let x = read(); use(x, x) })(eval(code))",
        "(function(x) { let y = read(); use(x, y, arguments) })(arg(), extra())",
        "((x, y = init()) => { let z = read(); use(x, y, z) })(arg())",
        "/*#__NOINLINE__*/ (x => { if (!x) throw Error(); save(x) })(arg(), extra())",
        "((x = init()) => { if (!x) throw Error(); save(x) })(arg())",
        "(({x}) => { if (!x) throw Error(); save(x) })(arg())",
        "((...xs) => { if (!xs.length) throw Error(); save(xs) })(arg())",
        "(function(x) { if (!x) throw Error(); save(arguments) })(arg())",
        "(x => { if (!x) throw Error(); save(() => x++) })(x)",
    ] {
        test_same(source);
    }
    test_target_same("(function(x) { if (!x) throw Error(); save(x) })(arg())", "chrome49");
    for source in [
        "(function(x) { if (!x) throw Error(); save(x) })(arg())",
        "(let => { if (!let) throw Error(); save(let) })(arg())",
        "with (obj) (x => { if (x()) throw Error() })(method)",
    ] {
        test_same_options_source_type(source, SourceType::cjs(), &default_options());
    }
}

#[test]
fn preserve_iife_statement_scope() {
    for source in [
        "use((() => { let x = read(); return save(x, x) })())",
        "(function() { var x = read(); log(x, x) })()",
        "(() => { using x = read(); log(x, x) })()",
        "(function() { let x = read(); log(x, x, this) })()",
        "(function() { let x = read(); save(() => arguments[x]) })()",
        "(function() { let x = read(); save(() => new.target[x]) })()",
        "(function f() { let x = read(); log(x, x, f) })()",
        "(() => { let x = read(); eval('x') })()",
        "(function() { let x = read(); eval('x') })()",
        "(() => { 'use cache'; let x = read(); log(x, x) })()",
        "(async () => { let x = read(); log(x, x) })()",
        "(function*() { let x = read(); log(x, x) })()",
        "(() => { if (stop) return; let x = read(); log(x, x) })()",
        "(() => { try { if (stop) return } finally { cleanup() } next() })()",
        "(() => { for (var item of items) save(item) })()",
        "(() => { for (var i = 0; i < n; i++) save(i) })()",
        "(() => { if (ok) { var x = read(); log(x, x) } })()",
        "(() => { if (ok) { function f() {} use(f, f) } })()",
        "(function() { if (bad) throw fail(); save(() => this) })()",
        "(function() { if (bad) throw fail(); return report(arguments) })()",
        "(() => { outer: for (;;) for (let item of items) if (stop(item)) break outer })()",
    ] {
        test_same(source);
    }
    for source in [
        "async function f() { (function() { let await = read(); log(await, await) })() }",
        "function* f() { (() => { let yield = read(); log(yield, yield) })() }",
        "(function() { 'use strict'; let x = read(); log(x, x) })()",
        "(function() { with (obj) run() })()",
    ] {
        test_same_options_source_type(source, SourceType::cjs(), &default_options());
    }
}

#[test]
fn iife_scope_is_dissolved_in_the_same_pass() {
    let source = "function f() { log() } (function() { f() })()";
    let options = CompressOptions::smallest();
    test_options_with_iterations(source, "log()", 2, &options);
    test_options_with_iterations("(x => (() => log(x))())(1)", "log(1)", 1, &options);

    let first_pass = CompressOptions { max_iterations: Some(0), ..options };
    test_options_once_with_iterations(source, "(function() { log() })()", 0, &first_pass);
}

#[test]
fn function_iife_scope() {
    test_same_options_source_type(
        "function f() { let x; return (() => eval('var x'))() }",
        SourceType::script(),
        &default_options(),
    );
    test("use((() => eval(code))())", "use(eval(code))");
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
fn unwrap_iife_with_unused_parameters() {
    test("(function() { log() })(arg())", "arg(), log()");
    test("(() => { foo() })(a)", "a, foo()");
    test_options_source_type(
        "(function(unused) { log() })(arg())",
        "arg(), log()",
        SourceType::script(),
        &default_options(),
    );
    test("(function(x, y) { log() })(first(), 2, last())", "first(), last(), log()");
    test("use(((x, y) => value())(first()))", "use((first(), value()))");
    test("use((function(x) { body() })(arg()))", "use((arg(), body(), void 0))");
    test("use((x => { body() })())", "use((body(), void 0))");
    test("use((function(x) { return result() })())", "use(result())");
    test("(x => log())(1, null, 's')", "log()");
    test("(x => log())(unknown, obj.key)", "unknown, obj.key, log()");
    test("use((x => x => x)(arg()))", "use((arg(), x => x))");
    test_smallest("function f(x) { log() } f(arg())", "arg(), log()");
    test_options(
        "use((x => body())(first(), second()))",
        "use((first(), second(), body()))",
        &CompressOptions { sequences: false, ..default_options() },
    );
}

#[test]
fn unwrap_iife_preserves_argument_and_result_semantics() {
    test("(x => obj.method)(arg())()", "(arg(), obj.method)()");
    test("(function(x) { return obj.method })(1)()", "(0, obj.method)()");
    test("(x => eval)(arg())(code)", "(arg(), eval)(code)");
    test("v = typeof (x => missing)(1)", "v = typeof (0, missing)");
    test("/* @__PURE__ */ (x => body())(first(), second())", "first(), second()");
    test("/* @__PURE__ */ ((x, y) => f(x, y))(1, 2, first(), second())", "first(), second()");
    test_smallest("const x = /* @__PURE__ */ (function(y) { return f() })(arg())", "arg()");
    test("use(/* @__PURE__ */ (x => f())(arg()))", "use((arg(), /* @__PURE__ */ f()))");
    test_options(
        "var f = (x => () => 1)(42)",
        "var f = (0, () => 1)",
        &CompressOptions { keep_names: CompressOptionsKeepNames::all_true(), ..default_options() },
    );
}

#[test]
fn unwrap_iife_returning_parameter() {
    test_options_source_type(
        "use((function(x) { return x })(arg()))",
        "use(arg())",
        SourceType::script(),
        &default_options(),
    );
    test("use((x => x)(arg()))", "use(arg())");
    test("use((x => x && x)(arg()))", "use(arg())");
    test("use((function(x) { return x || x })(obj.key))", "use(obj.key)");
    test("(x => x ?? x)(obj.method)()", "(0, obj.method)()");
    test("(x => x || x)(obj.method)``", "(0, obj.method)``");
    test("(x => x && x)(eval)(code)", "(0, eval)(code)");
    test("v = typeof (x => x ?? x)(missing)", "v = typeof (0, missing)");
    test("delete (x => x || x)(obj.key)", "obj.key");
    test("use((function(x) { return x })(arg()))", "use(arg())");
    test("use((x => { return x })())", "use(void 0)");
    test("use(((x, y) => y)(first(), second()))", "use((first(), second()))");
    test("use(((x, y) => y)(first()))", "use((first(), void 0))");
    test("use((x => x)(1, last()))", "use((last(), 1))");
    test("(x => x)(obj.method)()", "(0, obj.method)()");
    test("(x => x)(obj?.method)()", "(0, obj?.method)()");
    test("(x => x)(eval)(code)", "(0, eval)(code)");
    test("(x => x)(obj.method)``", "(0, obj.method)``");
    test("v = typeof (x => x)(missing)", "v = typeof (0, missing)");
    test("delete (x => x)(obj.key)", "obj.key");
    test("/* @__PURE__ */ (x => x)(arg())", "arg()");
    test("use(/* @__PURE__ */ (x => x)(arg()))", "use(arg())");
    test_options(
        "var f = (x => x)(() => 1)",
        "var f = (0, () => 1)",
        &CompressOptions { keep_names: CompressOptionsKeepNames::all_true(), ..default_options() },
    );
}

#[test]
fn unwrap_iife_with_literal_arguments() {
    test("(x => console.log(x))(1)", "console.log(1)");
    test("((x, y) => foo(y, x))(1, 2)", "foo(2, 1)");
    test("use((function(x) { log(x) })(1))", "use((log(1), void 0))");
    test("((x, y, z) => foo(y))(first(), 's', last())", "first(), last(), foo('s')");
    test("(x => log({ x }))(1)", "log({ x: 1 })");
    test("use((__proto__ => ({ __proto__ }))(1))", "use({ ['__proto__']: 1 })");
    test("(x => log(x, x => x))(1)", "log(1, x => x)");
    test("(x => (() => log(x))())(1)", "log(1)");
    test("use((x => class { field = x })(1))", "use(class { field = 1 })");
    test("use(((x, y) => [{x}, class { field = y }])(1, 2))", "use([{x: 1}, class { field = 2 }])");
    test(
        "use((function(x) { return class { static field = x; method(x) { return x } } })(1))",
        "use(class { static field = 1; method(x) { return x } })",
    );
    test("use((x => class { [x]() {} })(2))", "use(class { 2() {} })");
    test("use((x => obj[x])('key'))", "use(obj.key)");
    test("(x => log(x))(-0)", "log(-0)");
    test("((a,b,c,d) => log(a,b,c,d))(true, null, -1, 2n)", "log(!0, null, -1, 2n)");
}

#[test]
fn unwrap_iife_with_first_argument_read() {
    test("function f(v) { return (x => typeof x)(v) }", "function f(v) { return typeof v }");
    test_same("use((x => typeof x)((missing)))");
    test_same("function f() { use((x => typeof x)(later)); let later }");
    test_smallest(
        "const isString = x => typeof x === 'string'; export const isInteger = s => isString(s) && parseInt(s, 10) == s;",
        "export const isInteger = s => typeof s == 'string' && parseInt(s, 10) == s;",
    );
    test("use((x => x.value)(read()))", "use(read().value)");
    test("use((x => x[key()])(read()))", "use(read()[key()])");
    test("(x => x.method(next()))(read())", "read().method(next())");
    test("use((function(x) { return x + offset })(read()))", "use(read() + offset)");
    test("use((function(x) { x.run() })(read()))", "use((read().run(), void 0))");
    test("use((x => !x)(read()))", "use(!read())");
    test("use((x => x && next())(read()))", "use(read() && next())");
    test("use((x => x ? yes() : no())(read()))", "use(read() ? yes() : no())");
    test("use((x => (x.run(), end()))(read()))", "use((read().run(), end()))");
    test("use(((unused, x) => x.value)(before(), read(), 1))", "use((before(), read().value))");
    test("(x => x.method)(read())()", "(0, read().method)()");
    test("use((x => x.value)(obj?.key))", "use((obj?.key).value)");
    test("/* @__PURE__ */ (x => x.run())(read())", "read()");
}

#[test]
fn unwrap_iife_with_call_arguments() {
    test_smallest(
        "export function f(obj) { if (obj.ok) { var n = read(); return [obj.right, (x => list.includes(x))(n)] } }",
        "export function f(obj) { if (obj.ok) { var n = read(); return [obj.right, list.includes(n)] } }",
    );
    test_same("function f(n) { return (x => list.includes(x))(n = read()) }");
    test_smallest(
        "export function f() { let n = read(); return (x => list.includes(x))(n) }",
        "export function f() { let n = read(); return list.includes(n) }",
    );
    test("function f(cb) { return (x => cb(x))(read()) }", "function f(cb) { return cb(read()) }");
    test_same("function f(cb) { return (x => cb(x))(cb = read()) }");
    test_same("function f(cb) { return (x => cb?.(x))(read()) }");
    test_same("function f(obj) { return (x => obj.method(x))(read()) }");
}

#[test]
fn unwrap_iife_with_first_read_in_object() {
    test("use((function(x) { return { current: x } })([]))", "use({ current: [] })");
    test(
        "use((x => ({ kind: 'comment', value: x }))(obj.text))",
        "use({ kind: 'comment', value: obj.text })",
    );
    test("use((x => ({ x, after: next() }))(read()))", "use({ x: read(), after: next() })");
    test("use((x => ({ a: { b: x.value } }))(read()))", "use({ a: { b: read().value } })");
    test_same("use((x => ({ a: next(), b: x }))(read()))");
    test_same("use((x => ({ [key()]: x }))(read()))");
    test_same("use((x => ({ ...obj, b: x }))(read()))");
    test_same("use((x => ({ a: x }))(() => 1))");
    test("use((__proto__ => ({ __proto__ }))(read()))", "use({ ['__proto__']: read() })");
    test_same("function f(n) { return (x => ({ before: n, x }))(n++) }");
}

#[test]
fn unwrap_iife_with_member_assignment() {
    test(
        "hasProto ? function(target, src) { target.__proto__ = src; }(value, arrayMethods) : copyAugment(value, arrayMethods, arrayKeys)",
        "hasProto ? value.__proto__ = arrayMethods : copyAugment(value, arrayMethods, arrayKeys)",
    );
    test(
        "use((function(obj, val) { obj.prop = val })(getObj(), getVal()))",
        "use((getObj().prop = getVal(), void 0))",
    );
    test("use(((obj, val) => obj.prop = val)(first(), second()))", "use(first().prop = second())");
    test_smallest(
        "export function run(val) { const obj = {}; ((a, b) => a.x = b)(obj, val); obj.y = 2 }",
        "export function run(val) {}",
    );
    test_smallest(
        "export function run(proto) { const obj = {}; ((a, b) => a.__proto__ = b)(obj, proto); obj.y = 2 }",
        "export function run(proto) { let obj = {}; obj.__proto__ = proto, obj.y = 2 }",
    );

    for source in [
        "use(((obj, val) => val.prop = obj)(first(), second()))",
        "use(((obj, val) => obj.prop += val)(first(), second()))",
        "use(((obj, val) => obj[key()] = val)(first(), second()))",
        "use(((obj, val) => obj.prop = val)(first(), second(), extra()))",
        "use(/* @__PURE__ */ ((obj, val) => obj.prop = val)(first(), second()))",
    ] {
        test_same(source);
    }
    test_same_options_source_type(
        "use((function(obj, val) { obj.prop = val })(first(), second()))",
        SourceType::script(),
        &default_options(),
    );
}

#[test]
fn unwrap_iife_with_repeated_reads() {
    test_options(
        "function deserializeTemplateElement(pos) {
            let tail = uint8[pos + 12] === 1,
                value = (function deserializeTemplateElementValue(pos) {
                    return {
                        raw: deserializeStr(pos),
                        cooked: (function deserializeOptionJSStr(pos) {
                            return uint8[pos + 12] === 2 ? null : deserializeJSStr(pos);
                        })(pos + 16),
                    };
                })(pos + 16);
            return [tail, value];
        }",
        "function deserializeTemplateElement(pos) {
            var pos$1, pos$2;
            return [uint8[pos + 12] === 1, (pos$1 = pos + 16, {
                    raw: deserializeStr(pos$1),
                    cooked: (pos$2 = pos$1 + 16, uint8[pos$2 + 12] === 2 ? null : deserializeJSStr(pos$2)),
                })];
        }",
        &CompressOptions {
            sequences: false,
            keep_names: CompressOptionsKeepNames::all_true(),
            ..default_options()
        },
    );
    test(
        "function f(x$1) { return ok && (function(x) { return use(x$1, x, x) })(x$$1()) }",
        "function f(x$1) { var x$$$1; return ok && (x$$$1 = x$$1(), use(x$1, x$$$1, x$$$1)) }",
    );
    test(
        "function f() { return (function(__proto__) { return {__proto__, other: __proto__} })(read()) }",
        "function f() { var __proto__$1 = read(); return {['__proto__']: __proto__$1, other: __proto__$1} }",
    );
}

#[test]
fn unwrap_iife_with_repeated_reads_and_no_return() {
    test(
        "function activate(vm) { mounted ? function(vm) { vm._inactive = !1, activatedChildren.push(vm); }(vm) : activateChildComponent(vm, !0) }",
        "function activate(vm) { mounted ? (vm._inactive = !1, activatedChildren.push(vm)) : activateChildComponent(vm, !0) }",
    );
    test(
        "function f(value) { use((function(x) { x.a = 1, save(x) })(value)) }",
        "function f(value) { use((value.a = 1, save(value), void 0)) }",
    );
    for source in [
        "function f() { ok && function(x) { x.a = 1, save(x) }(read()) }",
        "function f(vm) { return () => ok && function(x) { x.a = 1, save(x) }(vm) }",
        "function f(vm) { ok && function(x) { x.a = 1, vm = other, save(x) }(vm) }",
        "function f(vm) { ok && function(x) { x.__proto__ = other, save(x) }(vm) }",
        "function f(vm) { ok && function(x) { x.a = this, save(x) }(vm) }",
        "function f(obj) { ok && function(x) { x.a = 1, x.b = 2 }(obj) }",
        "function f(vm) { ok && function(x) { x.a = 1, save(() => x) }(vm) }",
    ] {
        test_same(source);
    }
}

#[test]
fn unwrap_iife_with_body_locals() {
    let options = CompressOptions {
        sequences: false,
        keep_names: CompressOptionsKeepNames::all_true(),
        ..CompressOptions::smallest()
    };
    test_options(
        "function child(pos) {
            const node = { start: read(pos), body: null };
            node.body = parse(pos + 16);
            return node;
        }
        export function run(node, pos) { node.body = child(next(pos)); return node }",
        "export function run(node, pos) {
            var pos$1, node$2;
            node.body = (pos$1 = next(pos), node$2 = { start: read(pos$1), body: null }, node$2.body = parse(pos$1 + 16), node$2);
            return node;
        }",
        &options,
    );
    test_options(
        "function range(pos) {
            let start, end;
            return { start: start = read(pos), end: end = read(pos + 1), range: [start, end] };
        }
        export function run(pos) { return pos ? range(pos) : null }",
        "export function run(pos) {
            var start$1, end$2;
            return pos ? { start: start$1 = read(pos), end: end$2 = read(pos + 1), range: [start$1, end$2] } : null;
        }",
        &options,
    );
    test(
        "function f(pos) { return (function(x) { let start, end, node = { start: start = read(x), end: end = read(x + 1), range: [start, end] }; node.body = parse(x); return node })(pos) }",
        "function f(pos) { var start$1, end$2, node$3 = { start: start$1 = read(pos), end: end$2 = read(pos + 1), range: [start$1, end$2] }; return node$3.body = parse(pos), node$3 }",
    );
    test(
        "function f(item) { return (function(p) { let item = read(p); return {p, item, pair: [p, item]} })(item) }",
        "function f(item) { var item$1 = read(item); return {p: item, item: item$1, pair: [item, item$1]} }",
    );
}

#[test]
fn preserve_iife_body_local_scope() {
    test(
        "function f(x) { for (;;) use((function(p) { let item; return [p, item, item = p] })(x)) }",
        "function f(x){for(var p$1,item$2;;)use((p$1=x,item$2=void 0,[p$1,item$2,item$2=p$1]))}",
    );

    for source in [
        "function f(x) { return [(function(p) { let item = read(p, item); return [p, item, item] })(x)] }",
        "function f(x) { return [(function(p) { let item = read(p, later), later = get(p); return [item, item, later, later] })(x)] }",
        "function f(x) { return [(function(p) { let item = read(p); return [p, item, () => item] })(x)] }",
        "function f(x) { return (function(p) { let item = read(this, p); return [p, item, item] })(x) }",
        "function f(x) { return [(function(p) { let item = read(p); return [p, {item} = obj, item] })(x)] }",
        "function f(x) { return [(function(p) { const item = read(p); return [p, item = get(), item] })(x)] }",
        "function f(x) { return [(function(p) { let item; return [p, item = () => 1, item.name, p] })(x)] }",
    ] {
        test_same(source);
    }
}

#[test]
fn iife_temporary_names_are_unique_across_functions() {
    test(
        "export function first() { return (function(x) { return use(x, x) })(read()) }
         export function second(x$3) { return (function(x) { return use(x$3, x, x) })(read()) }",
        "export function first() { var x$$1 = read(); return use(x$$1, x$$1) }
         export function second(x$3) { var x$$2 = read(); return use(x$3, x$$2, x$$2) }",
    );
    test(
        "function f() { return (function(x) { return use(x, x) })(x$4294967295()) }",
        "function f() { var x$$1 = x$4294967295(); return use(x$$1, x$$1) }",
    );
}

#[test]
fn reuse_stable_iife_arguments() {
    for source in [
        "export function f(x) { return (a => a * a)(x) }",
        "export function f(x) { return (a => { return a * a })(x) }",
        "export function f(x) { return (function(a) { return a * a })(x) }",
    ] {
        test_smallest(source, "export function f(x) { return x * x }");
    }
    test("function f(x) { return (a => a * a + 1)(x) }", "function f(x) { return x * x + 1 }");
    test("function f(x) { return (a => a * a * a)(x) }", "function f(x) { return x * x * x }");
    test("function f(x) { return (a => a && a.key)(x) }", "function f(x) { return x && x.key }");
    test(
        "function f(x) { return (a => (console.log(''), a * a))(x) }",
        "function f(x) { return console.log(''), x * x }",
    );
    test(
        "function f(x) { return (a => (log(a), a * a))(x) }",
        "function f(x) { return log(x), x * x }",
    );
    test(
        "function f(x) { return (a => [a, {a}, use(a, a)])(x) }",
        "function f(x) { return [x, {a: x}, use(x, x)] }",
    );
    test(
        "function f(x) { return (__proto__ => ({__proto__, other: __proto__}))(x) }",
        "function f(x) { return {['__proto__']: x, other: x} }",
    );
    test(
        "function f(x) { return (a => a[a.key])(x)() }",
        "function f(x) { return (0, x[x.key])() }",
    );
    test(
        "function f(x) { return (a => [this, arguments, a, a])(x) }",
        "function f(x) { return [this, arguments, x, x] }",
    );
    test_options_with_iterations(
        "function f(e) { return `ease${(function(x) { return x && x[0].toUpperCase() + x.slice(1) })(e)}` }",
        "function f(e) { return `ease${e && e[0].toUpperCase() + e.slice(1)}` }",
        1,
        &default_options(),
    );
    test(
        "function f(value) { return (function(value) { return {value, other: value} })(value) }",
        "function f(value) { return {value, other: value} }",
    );
    test(
        "function f() { const value = read(); return (function(x) { return {x, value, other: x} })(value) }",
        "function f() { let value = read(); return {x: value, value, other: value} }",
    );
    test(
        "function f(obj) { return (function(x) { return x[x.key] })(obj)() }",
        "function f(obj) { return (0, obj[obj.key])() }",
    );
    test(
        "function f(arg) { return (function(x) { return [x, (function(y) { return [y, y] })(x)] })(arg) }",
        "function f(arg) { return [arg, [arg, arg]] }",
    );
}

#[test]
fn reuse_captured_iife_arguments() {
    test_smallest(
        "export function wrap(cb) { return value => (function(f, x) { return typeof f === 'function' ? f(x) : f })(cb, value) }",
        "export function wrap(cb) { return value => typeof cb == 'function' ? cb(value) : cb }",
    );
    test(
        "function f(x) { return () => (a => a && a.id)(x) }",
        "function f(x) { return () => x && x.id }",
    );
    test_same("function f(x) { return () => (a => [a, x++, a])(x) }");
    test_same("function f(x) { return () => (a => [a, () => a])(x) }");
    test_same("function f() { return () => (a => a && a.id)(x); var x }");
}

#[test]
fn reuse_consecutive_iife_operands() {
    for op in [
        "+",
        "-",
        "*",
        "/",
        "%",
        "**",
        "<<",
        ">>",
        ">>>",
        "|",
        "^",
        "&",
        "==",
        "!=",
        "===",
        "!==",
        "<",
        "<=",
        ">",
        ">=",
        "in",
        "instanceof",
    ] {
        test(
            &format!("function f(x) {{ return [(a => a {op} a)(x), x++] }}"),
            &format!("function f(x) {{ return [x {op} x, x++] }}"),
        );
    }
    for source in [
        "import { x } from 'mod'; export function f() { return (a => a * a)(x) }",
        "import { x } from 'mod'; export function f() { return function(a) { return a * a }(x) }",
    ] {
        test_smallest(source, "import { x } from 'mod'; export function f() { return x * x }");
    }
    test("function f(x) { return () => (a => a * a)(x) }", "function f(x) { return () => x * x }");
    test_smallest(
        "export function f() { let x = read(); return [() => (a => a * a)(x), v => x = v] }",
        "export function f() { let x = read(); return [() => x * x, v => x = v] }",
    );
    test_smallest(
        "export let x = read(); export function f() { return (a => a * a)(x) }",
        "export let x = read(); export function f() { return x * x }",
    );
    test(
        "function f(x) { return () => (function(a) { return a + a })(x) }",
        "function f(x) { return () => x + x }",
    );
    test_options_source_type(
        "function f(x) { return (a => a * a)(x) }",
        "function f(x) { return x * x }",
        SourceType::script(),
        &default_options(),
    );
    test_same_options_source_type(
        "function f(x) { with (obj) return (a => a * a)(x) }",
        SourceType::script(),
        &default_options(),
    );
}

#[test]
fn snapshot_unstable_iife_arguments() {
    test_smallest(
        "export let longVariable = read(); export function f() { return (function(a) { return a * a })(longVariable) }",
        "export let longVariable = read(); export function f() { var a$1 = longVariable; return a$1 * a$1 }",
    );
    test(
        "import { x } from 'mod'; function f() { return (function(a) { return run(), a * a })(x) }",
        "import { x } from 'mod'; function f() { var a$1 = x; return run(), a$1 * a$1 }",
    );
    test_smallest(
        "export function f(obj, proto) { (function(x) { return x.__proto__ = proto, x.a = 2 })(obj) }",
        "export function f(obj, proto) { obj.__proto__ = proto, obj.a = 2 }",
    );
    test(
        "function f(value) { return (function(x) { return [x, value = other, x] })(value) }",
        "function f(value) { var x$1 = value; return [x$1, value = other, x$1] }",
    );
    test(
        "function f() { return (function(x) { return ok && use(x, x) })(missing) }",
        "function f() { var x$1 = missing; return ok && use(x$1, x$1) }",
    );
    test(
        "function f() { const value = (function(x) { return ok && use(x, x) })(value); return value }",
        "function f() { var x$1 = value; let value = ok && use(x$1, x$1); return value }",
    );
    test(
        "function f(value) { return (function(x) { return [x, run(() => value++), x] })(value) }",
        "function f(value) { var x$1 = value; return [x$1, run(() => value++), x$1] }",
    );
    test(
        "import {value} from 'mod'; function f() { return (function(x) { return [x, run(), x] })(value) }",
        "import {value} from 'mod'; function f() { var x$1 = value; return [x$1, run(), x$1] }",
    );
}

#[test]
fn merge_iife_locals_in_the_same_pass() {
    for source in [
        "const f = () => (function(x) { return x + x })(read())",
        "const f = () => { return (function(x) { return x + x })(read()) }",
    ] {
        test_options_with_iterations(
            source,
            "const f = () => { var x$1 = read(); return x$1 + x$1 }",
            1,
            &default_options(),
        );
    }
    test_options_with_iterations(
        "function f(props, key) { if ((function(x) { return x && x.valid })(props[key])) log() }",
        "function f(props, key) { var x$1 = props[key]; x$1 && x$1.valid && log() }",
        1,
        &default_options(),
    );
    test_options_with_iterations(
        "function f() { var state = check(); return state.ok && (function(x) { return x + x })(state.value) }",
        "function f() { var x$1, state = check(); return state.ok && (x$1 = state.value) + x$1 }",
        1,
        &default_options(),
    );
}

#[test]
fn reuse_iife_argument_expressions() {
    for callee in ["(a => a*a)", "(function(a) { return a*a })"] {
        for (argument, expected) in [
            ("this", "this*this"),
            ("(log(), x)", "log(), x*x"),
            ("(first(), last(), x)", "first(), last(), x*x"),
            ("(log(), this)", "log(), this*this"),
            ("x = read()", "(x = read())*x"),
            ("(log(), x = read())", "log(), (x = read())*x"),
        ] {
            test(
                &format!("function f(x) {{ return {callee}({argument}) }}"),
                &format!("function f(x) {{ return {expected} }}"),
            );
        }
    }
    test(
        "function f(x) { return (a => a + a)(x = read()) }",
        "function f(x) { return (x = read()) + x }",
    );
    for source in [
        "function f(x) { return (a => a*a)(x.key = read()) }",
        "function f(x) { return (a => a*a)((log(), x.key)) }",
        "function f() { return (a => a*a)((log(), unknown)) }",
        "function f() { return (a => a*a)(unknown = read()) }",
        "function f(x) { return (a => (run(), a*a))(x = read()) }",
        "function f(x) { return (a => a + a.key)(x = read()) }",
        "function f(x) { return (a => a*a)((log(), x++)) }",
        "function f(x) { return (a => a*a)(x += read()) }",
        "function f(x) { return (a => a*a)((log(), read())) }",
        "function f(longParameter) { return (a => a*a)(longParameter = read()) }",
    ] {
        test_same(source);
    }
    test_same_options_source_type(
        "function f(x) { with (obj) return (a => a*a)(x = read()) }",
        SourceType::script(),
        &default_options(),
    );
}

#[test]
fn forward_iife_callbacks() {
    test_smallest(
        "export function run(a,b){function h(f,x){return f(x)}function g(x){return x*2}return h(g,a)}",
        "export function run(a,b){return a*2}",
    );
    test("use(((x,y)=>x(y))(o.method,b()))", "use((0,o.method)(b()))");
    test("use(((x,y)=>x(y))(o?.method,b()))", "use((0,o?.method)(b()))");
    test("use(((x,y)=>x(y))(eval,b()))", "use((0,eval)(b()))");
    test("use(((x,y)=>x(y))(getCallback(),b()))", "use(getCallback()(b()))");
}

#[test]
fn reuse_multiple_iife_arguments() {
    test(
        "function f(n){return ((x,y)=>y|x.flags)(read(),n)}",
        "function f(n){return n|read().flags}",
    );
    test("use(((x,y)=>x+y)(a(),b()))", "use(a()+b())");
    test("use((function(x,y){return x-y})(a(),b()))", "use(a()-b())");
    test("use(((x,y)=>x+y)(missing,b()))", "use(missing+b())");
    test("use(((x,y)=>x[y])(a(),b())())", "use((0,a()[b()])())");
    test("use(((u,x,y)=>x+y)(log(),a(),b()))", "use((log(),a()+b()))");
    for source in [
        "use(((x,y)=>y-x)(a(),b()))",
        "use(((x,y)=>x.p+y)(a(),b()))",
        "use(((x,y)=>x&&y)(a(),b()))",
        "use(((x,y)=>typeof x+y)(missing,b()))",
        "use(((x,y)=>y(x))(a(),o.method))",
        "use(((x,y,u)=>x+y)(a(),b(),log()))",
        "use(/* @__PURE__ */ ((x,y)=>x+y)(a(),b()))",
    ] {
        test_same(source);
    }
    for call in
        ["(a => a * a)(x, 0)", "((a, b) => a * a)(x)", "(function(a, b) { return a * a })(x, 0)"]
    {
        test(&format!("function f(x) {{ return {call} }}"), "function f(x) { return x * x }");
    }
    test("function f(x) { return ((a,b) => a*a+b)(x,2) }", "function f(x) { return x*x+2 }");
    test("function f(x) { return ((a,b) => [a*a,b])(x) }", "function f(x) { return [x*x,void 0] }");
    test(
        "function f(x) { return (a => a*a)(x, change()) }",
        "function f(x) { return change(), x*x }",
    );
    test(
        "function f(x) { return ((unused,a) => a*a)(log(),x) }",
        "function f(x) { return log(),x*x }",
    );
    test(
        "function f(x,y) { return ((a,b) => a*a+b*b)(x,y) }",
        "function f(x,y) { return x*x+y*y }",
    );
    test(
        "function f(x,y) { return (function(a,b) {return a*a+b*b})(x,y) }",
        "function f(x,y) { return x*x+y*y }",
    );
    test(
        "function f(x,y) { return (function(a,b) { if (b) { return a*a } return a+b })(x,y) }",
        "function f(x,y) { return y ? x*x : x+y }",
    );
    test(
        "function f(longParameter,offset) { return ((a,offset) => a*a+offset)(longParameter,offset) }",
        "function f(longParameter,offset) { return longParameter*longParameter+offset }",
    );
    test(
        "function f(x,y) { return ((_,a,b) => ({a,b,n:a*b}))(first(),x,y,last()) }",
        "function f(x,y) { return first(),last(),{a:x,b:y,n:x*y} }",
    );
    for source in [
        "function f(x) { return (a => a*a)(x, x++) }",
        "function f(x) { return ((a,b) => a*a+b)(x, read()) }",
        "function f(x) { return ((a,b) => a*a+b)(x, x.value) }",
        "function f(x) { return ((a,b) => [a, () => a, b])(x, 2) }",
        "function f(x) { return ((a,b) => [a, class { field = a }, b])(x, 2) }",
        "function f(x) { return ((a,b) => [a, a++, b])(x, 2) }",
        "function f(x) { return ((a,b) => [a, eval(code), b])(x, 2) }",
        "function f(x) { return ((a,b) => a*a+b)(x, ...args) }",
        "function f(longParameter) { return (a => a*a)(longParameter, 0) }",
        "import {x} from 'mod'; function f() { return (a => a*a)(x, change()) }",
    ] {
        test_same(source);
    }
}

#[test]
fn preserve_iife_with_repeated_reads() {
    test_smallest(
        "export function f() { const x = read(); return (a => a * a)(x) }",
        "export function f() { return (a => a * a)(read()) }",
    );
    for source in [
        "function f() { return (a => a * a)(unknown) }",
        "function f(x) { return [(a => a * a.value)(x), x++] }",
        "function f(x) { return [(a => (run(), a * a))(x), x++] }",
        "function f(longParameter) { return (a => a * a)(longParameter) }",
        "function f(x) { return (a => a * a)(x.value) }",
        "function f(x) { return (a => a * a)(x++) }",
        "function f(x) { return (a => (x = next(), a * a))(x) }",
        "function f(x) { return (a => (run(() => x++), a * a))(x) }",
        "function f(x) { return (a => [a, a++, a])(x) }",
        "function f(x) { return (a => (a.key = 1, a))(x) }",
        "function f(x) { return (a => [a, () => a])(x) }",
        "function f(x) { return (a => [a, class { field = a }])(x) }",
        "function f(x) { return (a => [a, eval(code), a])(x) }",
        "function f(x) { return (async a => a * a)(x) }",
        "function f(x) { return /* @__NOINLINE__ */ (a => a * a)(x) }",
        "import { x } from 'mod'; function f() { return (a => (run(), a * a))(x) }",
        "use((function(x) { return x + x })(read()))",
        "function f(y = (function(x) { return x + x })(read())) { return y }",
        "function f() { return [(function(x) { return [x, () => x] })(read())] }",
        "function f() { return [(function(x) { return [x, class { field = x }] })(read())] }",
        "function f() { return [(function(x) { return [x, x++, x] })(read())] }",
        "function f() { return (function(x) { return [x, x, arguments] })(read()) }",
        "function f() { return (function(x) { return [x, x, this] })(read()) }",
        "function f() { return (function(x) { return [x, x, eval(code)] })(read()) }",
        "function f() { return [eval(code), (function(x) { return x + x })(read())] }",
        "function f() { return (function(x) { return [x.name, x] })(() => 1) }",
        "function f() { return /* @__PURE__ */ (function(x) { return x + x })(read()) }",
    ] {
        test_same(source);
    }
    test_same_options_source_type(
        "function f() { return (function(x) { return x + x })(read()) }",
        SourceType::script(),
        &default_options(),
    );
}

#[test]
fn preserve_iife_parameter_scope() {
    test_options_source_type(
        "use((x => delete x)(1))",
        "use(!1)",
        SourceType::script(),
        &default_options(),
    );
    test_options_source_type(
        "use(((x, y) => [x, delete y])(1, 2))",
        "use([1, !1])",
        SourceType::script(),
        &default_options(),
    );
    for source in [
        "(function(x) { log(arguments[0]) })(arg())",
        "use((function(x, x) { return x })(1, 2))",
        "with (obj) (x => x)(method)()",
    ] {
        test_same_options_source_type(source, SourceType::script(), &default_options());
    }
    for source in [
        "use((x => x)(arg(), later()))",
        "use((x => x.value)(read(), later()))",
        "use(((x, y) => x.method(y))(read(), 1))",
        "use(((x, y) => y.method(x))(1, read()))",
        "use((x => before() + x)(read()))",
        "use((x => enabled && x)(read()))",
        "use((x => enabled ? x : other)(read()))",
        "use((x => x + x)(read()))",
        "use((x => typeof x)(missing))",
        "use((x => x())(obj.method))",
        "use((x => x(code))(eval))",
        "use((x => x``)(obj.tag))",
        "use((x => x?.value)(read()))",
        "use(/* @__PURE__ */ (x => x.run())(read()))",
        "use((x => /* @__PURE__ */ x.run())(read()))",
        "use((x => foo(x))(bar()))",
        "use((x => foo(x))(obj.key))",
        "use((x => foo(x))(/a/))",
        "use((x => foo(x, x))(1))",
        "use((x => class { field = x })(read()))",
        "use((x => class { field = x })(/a/))",
        "use((x => class { method() { return x } })(1))",
        "use((x => class { field = eval('x') })(1))",
        "use((() => eval(code))(arg()))",
        "use((x => eval('x'))())",
        "use((x => eval('x'))(1))",
        "use((x => foo(x))(void side()))",
        "use((x => foo(x))((side(), 1)))",
        "use((x => foo(x))(value))",
        "use((async x => x)(arg()))",
        "use((x => x++)(1))",
        "use((x => x)(...args))",
        "use((x => () => x)(arg()))",
        "use((x => x++)(arg()))",
        "use((x => eval('x'))(arg()))",
        "use((x => () => eval('x'))(arg()))",
        "use((function(x) { return arguments[0] })(arg()))",
        "use((function(x) { return () => this })(arg()))",
        "use(((x = init()) => body())())",
        "use((({ x }) => body())(arg()))",
        "use((function([x]) { return body() })(arg()))",
        "use(((...xs) => body())(arg()))",
        "use((x => body())(...args))",
        "use((function() { return body() })(...args))",
        "use((async x => body())(arg()))",
        "use((function*(x) { return body() })(arg()))",
    ] {
        test_same(source);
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
    test("(a => { a() })()", "{ let a; a() }");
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
    test("var a = /* @__PURE__ */ (() => x)(y, z)", "var a = (y, z, x)");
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

#[test]
fn no_inline_annotation() {
    test_same("use(/* @__NOINLINE__ */ (() => work())())");
    test_smallest(
        "export function run() { let value = /* @__NOINLINE__ */ (() => 42)(); return value }",
        "export function run() { return /* @__NOINLINE__ */ (() => 42)() }",
    );
    test_same("/*#__NOINLINE__*/ (function() { let x = read(); log(x, x) })()");
    test_same(
        "function f() { return /* @__NOINLINE__ */ (function(x) { return use(x, x) })(read()) }",
    );
    test(
        "use(/* #__NOINLINE__ */ (() => 1 + 2)(), (() => 4)())",
        "use(/* #__NOINLINE__ */ (() => 3)(), 4)",
    );
    test("/* @__NOINLINE__ */ /* @__PURE__ */ (() => work())()", "");
    test("use(/* @__noinline__ */ (() => 1)())", "use(1)");
    test("use(/* #__NOINLINE__ extra */ (() => 1)())", "use(1)");
}

#[test]
fn single_use_locals_in_expressions() {
    test_smallest(
        "export function run(a,b){function h(x){let t=effect(x);return t*t}return b&&h(a)}",
        "export function run(a,b){var t$1;return b&&(t$1=effect(a))*t$1}",
    );
    test_smallest(
        "export function run(a,b){function h(x){let t=effect(x);return t*t}return use(before(),h(a),after())}",
        "export function run(a,b){var t$1;return use(before(),(t$1=effect(a))*t$1,after())}",
    );
    test_smallest(
        "export function run(a,b){const h=x=>{const t=effect(x);return t*t};return h(a)+b}",
        "export function run(a,b){var t$1;return (t$1=effect(a))*t$1+b}",
    );
    test_same("export function run(a){return [(function(x){let t=effect(x);return ()=>t*t})(a)]}");
}

#[test]
fn share_declaration_for_repeated_arrow_arguments() {
    test_smallest(
        "export function run(enabled){var base=before();return [base,enabled&&(x=>x*x)(read()),base]}",
        "export function run(enabled){var x$1,base=before();return [base,enabled&&(x$1=read())*x$1,base]}",
    );
    test_smallest(
        "export function run(o){var a=before();return [a,(x=>x+x)(o.value),a]}",
        "export function run(o){var x$1,a=before();return [a,(x$1=o.value)+x$1,a]}",
    );
    test_same("export const run=()=>(a=>a+a)(get())");
    test_smallest(
        "export function run(){var start=before();return start+(x=>x*x)(read())}",
        "export function run(){return before()+(x=>x*x)(read())}",
    );
    test_same("export function run(){var a=before();return [a,(x=>[x,()=>x])(read()),a]}");
}

#[test]
fn statement_iife_initializers() {
    test_smallest(
        "export function f(n) { let v = (function(x) { if (!x) throw Error(); let v = read(x); return v })(n); use(v); return v }",
        "export function f(n) { let v; if (!n) throw Error(); return v = read(n), use(v), v }",
    );
    test_smallest(
        "export function f(n) { let v = (function(x) { if (!x) throw Error(); return x.value })(n), b = next(v); return [v, b] }",
        "export function f(n) { let v; if (!n) throw Error(); v = n.value; let b = next(v); return [v, b] }",
    );
    test_smallest(
        "export function f(n) { var v = (function(x) { if (!x) throw Error(); return x.value })(n); return [v] }",
        "export function f(n) { let t$1; if (!n) throw Error(); return t$1 = n.value, [t$1] }",
    );
    test_smallest(
        "export function f(n) { let v = (function(x) { for (let t of x) if (t.ok) return t })(n), b = next(v); return [v, b] }",
        "export function f(n) { let v; for (let t of n) if (t.ok) { v = t; break } let b = next(v); return [v, b] }",
    );
    test_smallest(
        "export function f(n) { var v = (function(x) { try { return x() } catch { return null } })(n); return [v] }",
        "export function f(n) { let t$1; try { t$1 = n() } catch { t$1 = null } return [t$1] }",
    );
    for (body, expected) in [
        (
            "let a = first(x), b = second(x); return [b, a]",
            "let v; { let a = first(n); v = [second(n), a] } return [v]",
        ),
        (
            "if (!x) throw Error(); return x.value",
            "let v; if (!n) throw Error(); return v = n.value, [v]",
        ),
        (
            "let a = read(x); if (a.ok) return a.value",
            "let v; { let a = read(n); a.ok && (v = a.value) } return [v]",
        ),
        (
            "for (let t of x) if (t.ok) return t",
            "let v; for (let t of n) if (t.ok) { v = t; break } return [v]",
        ),
        (
            "let a = 0; for (let t of x) a += t; return a",
            "let v; { let a = 0; for (let t of n) a += t; v = a } return [v]",
        ),
        (
            "try { return x.read() } catch { return null }",
            "let v; try { v = n.read() } catch { v = null } return [v]",
        ),
        (
            "try { return x() } finally { done() }",
            "let v; try { v = n() } finally { done() } return [v]",
        ),
        (
            "switch (x) { case 1: case 2: return a(); case 3: return b(); case 4: return c(); default: return d() }",
            "let v; switch (n) { case 1: case 2: v = a(); break; case 3: v = b(); break; case 4: v = c(); break; default: v = d() } return [v]",
        ),
    ] {
        test_smallest(
            &format!(
                "export function f(n) {{ const v = (function(x) {{ {body} }})(n); return [v] }}"
            ),
            &format!("export function f(n) {{ {expected} }}"),
        );
    }
}

#[test]
fn preserve_initializer_exits() {
    for body in [
        "let v = read(x); if (v.ok) return v.value",
        "if (x) return x; if (stop) throw Error(); return fallback()",
        "for (let i of x) if (i) return i; return fallback()",
        "try { return x() } finally { if (stop) return other() }",
        "for (let i of x) try { return i } finally { if (skip()) continue }",
        "try { for (let i of x) return i } catch {}",
        "for (let v of x) if (v.ok) return v",
        "try { try { return x() } finally { cleanup() } } catch {}",
        "if (!x) throw Error(); return function() {}",
        "if (!x) throw Error(); return this.value",
    ] {
        test_smallest(
            &format!(
                "export function f(n) {{ const v = (function(x) {{ {body} }})(n); use(v); return v }}"
            ),
            &format!(
                "export function f(n) {{ let v = (function(x) {{ {body} }})(n); return use(v), v }}"
            ),
        );
    }
}

#[test]
fn guarded_iife_initializers() {
    test_smallest(
        "export function f(n) { const v = (function(x) { if (x.types.length === 1) return x.types[0] })(n); return [v] }",
        "export function f(n) { return [n.types.length === 1 ? n.types[0] : void 0] }",
    );
    test(
        "export const v = (() => { if (flag) return read() })()",
        "export const v = flag ? read() : void 0",
    );
    test(
        "export const v = (x => { if (x) return read() })(get())",
        "export const v = get() ? read() : void 0",
    );
    test_same("export const v = (x => { if (flag) return x })(get())");
    test_same("export const v = (x => { if (x) return x.p })(get())");
    test_same("export const v = (function() { if (flag) return this })()");
    test_same("export const v = (async () => { if (flag) return read() })()");
}

#[test]
fn returned_iife_with_guard() {
    test_smallest(
        "export function run(a){function h(x){if(x)return effect(1)}return h(a)}",
        "export function run(a){if(a)return effect(1)}",
    );
    test_smallest(
        "export function run(a){if(a)return (function(x){if(x)return effect(1)})(effect(a));return effect(2)}",
        "export function run(a){if(a){if(effect(a))return effect(1)}else return effect(2)}",
    );
    test_smallest(
        "export function run(a){return (function(x){if(x)throw x})(a)}",
        "export function run(a){if(a)throw a}",
    );
    test_smallest(
        "export function run(a){return (function(x){throw x})(a)}",
        "export function run(a){throw a}",
    );
}

#[test]
fn returned_iife_with_early_returns() {
    test_smallest(
        "export function run(a){function h(x){if(x<0)return low();if(!x)throw error();return high(x)}return h(a)}",
        "export function run(a){if(a<0)return low();if(!a)throw error();return high(a)}",
    );
    test_smallest(
        "export function run(a){return (x=>{if(x){let y=read();return y+y}return last()})(a)}",
        "export function run(a){if(a){let y=read();return y+y}return last()}",
    );
    test_smallest(
        "export function run(a,b){if(a)return (function(x){if(x<0)return low();if(x>0)return high()})(b);return next()}",
        "export function run(a,b){if(a){if(b<0)return low();if(b>0)return high()}else return next()}",
    );
    test_smallest(
        "export function run(a){return (function(x){if(x)return first();throw error()})(a)}",
        "export function run(a){if(a)return first();throw error()}",
    );
    for source in [
        "function f(a){return (function(x){if(x)return this;throw err()})(a)}",
        "function f(a){return (function(x){if(x)return arguments;throw err()})(a)}",
        "function f(a){(function(x){if(x)return low();throw err()})(a),done()}",
    ] {
        test_same(source);
    }
}

#[test]
fn inline_iife_loops_and_handlers() {
    test_smallest(
        "export function run(a,b){function h(x){for(let i=0;i<x;i++)effect(i)}h(a);return b}",
        "export function run(a,b){for(let i=0;i<a;i++)effect(i);return b}",
    );
    test_smallest(
        "export function run(a,b){if(a)return (function(x){for(let i=0;i<x;i++)if(check(i))return i})(b);return next()}",
        "export function run(a,b){if(a){for(let i=0;i<b;i++)if(check(i))return i}else return next()}",
    );
    test_smallest(
        "export function run(a){return (function(xs){for(let x of xs)if(check(x))return x})(a)}",
        "export function run(a){for(let x of a)if(check(x))return x}",
    );
    test_smallest(
        "export function run(a,b){function h(x){try{return effect(x)}catch(e){return b}}return h(a)}",
        "export function run(a,b){try{return effect(a)}catch{return b}}",
    );
    test_smallest(
        "export function run(a){return (function(x){try{return x}catch{return fallback()}})(read(a))}",
        "export function run(a){{let x=read(a);try{return x}catch{return fallback()}}}",
    );
    test_smallest(
        "export function run(a,b){return (function(x){try{return effect(x)}finally{if(b)return b}})(a)}",
        "export function run(a,b){try{return effect(a)}finally{if(b)return b}}",
    );
    test_smallest(
        "export function run(a){return (function(x){try{if(x)return 1}finally{clean()}return 2})(a)}",
        "export function run(a){try{if(a)return 1}finally{clean()}return 2}",
    );
    for source in [
        "function f(a){return (function(x){try{return x}catch{return arguments}})(a)}",
        "function f(a){return (function(x){for(let i of x)if(i)return this})(a)}",
        "async function* f(a){return (function(x){try{return x}finally{clean()}})(a)}",
        "function f(a){(function(x){try{return x}finally{clean()}})(a),next()}",
    ] {
        test_same(source);
    }
}

#[test]
fn initialize_namespace_before_inlined_iife() {
    test_smallest(
        "export let foo; (function(ns) { const x = ns.x = () => {}; const y = ns.y = () => {}; })(foo || (foo = {}));",
        "export let foo = {}; foo.x = () => {}, foo.y = () => {};",
    );
}

#[test]
fn promote_iife_var_locals() {
    test_smallest(
        "export function run(a,b){return 1+(function(x){var y=read(x);return y*y})(a)}",
        "export function run(a,b){var y$1;return 1+(y$1=read(a))*y$1}",
    );
    test_same("export function run(a,b){return [(function(x){var y=read(x);return ()=>y})(a)]}");
    test_same("export function run(a,b){return [(function(x){var y=read(x,y);return y*y})(a)]}");
}

#[test]
fn returned_iife_with_fallthrough() {
    test_smallest(
        "export function run(a,b){return (function(x){if(x)return a;if(b)return b;log(x)})(a)}",
        "export function run(a,b){if(a)return a;if(b)return b;log(a)}",
    );
    test_smallest(
        "export function run(a,b){return (function(x){switch(x){case 1:return a;case 2:return b}})(a)}",
        "export function run(a,b){switch(a){case 1:return a;case 2:return b}}",
    );
    test_smallest(
        "export function run(a,b){if(b)return (function(x){if(x)return a;log(b)})(a);return next()}",
        "export function run(a,b){if(b){if(a)return a;log(b)}else return next()}",
    );
}

#[test]
fn inline_iife_literals_in_closures() {
    test("use((x => () => x)(1))", "use(() => 1)");
    test_same("use((x => () => x++)(1))");
    test_same("use((x => () => x)(/a/))");
    test_smallest(
        "export function run(a,b){return [(x=>()=>x)(42)]}",
        "export function run(a,b){return [()=>42]}",
    );
    test_smallest(
        "export function run(a,b){return [(x=>function(){return x})(42)]}",
        "export function run(a,b){return [function(){return 42}]}",
    );
    test_same("export function run(a,b){return [(x=>()=>x)(f())]}");
    test_same("export function run(a,b){return [(x=>()=>x)(a)]}");
}

#[test]
fn inline_iife_in_conditional_return() {
    test_smallest(
        "export function run(a,b){return a?(function(x){if(x)throw a;return b})(f()):b}",
        "export function run(a,b){if(a){if(f())throw a;return b}return b}",
    );
    test_smallest(
        "export function run(a,b){return a?next():(function(x){if(x)throw a;return b})(f())}",
        "export function run(a,b){if(a)return next();if(f())throw a;return b}",
    );
    test_smallest(
        "export function run(a,b){return a?(function(x){if(x)throw a;return b})(f()):(function(x){if(x)throw b;return a})(g())}",
        "export function run(a,b){if(a){if(f())throw a;return b}if(g())throw b;return a}",
    );
    test_same("export function run(a,b){return a?(function(x){if(x)throw this;return b})(f()):b}");
    test_same("export function run(a,b){return a?(x=>{if(x)throw x;return x})(read()):b}");
    test_same("export function run(a,b){return a?(function(x){if(x)return a;log(x)})(read()):b}");
}

#[test]
fn save_iife_argument_in_unused_parameter() {
    test_smallest(
        "export function run(a,b){return (x=>x*x)(effect(a))}",
        "export function run(a,b){return (b=effect(a))*b}",
    );
    test_same("export function run(a,b){return [(x=>x*x)(effect(a)),()=>b]}");
    test_same("export function run(a,b){return [(x=>x*x)(effect(a)),b]}");
}

#[test]
fn forward_iife_argument_to_stable_function() {
    test_smallest(
        "export function run(a,b){function h(x){return x+a}return [h(b),function(a){return h(a)}(b)]}",
        "export function run(a,b){return [b+a,b+a]}",
    );
    test_smallest(
        "export function run(a){function h(x){return x+a}return [h, (a=>h(a))(effect())]}",
        "export function run(a){return [function(x){return x+a},effect()+a]}",
    );
    test_same("use((x=>unknown(x))(effect()))");
}

#[test]
fn stable_iife_argument_after_call() {
    test_smallest(
        "export function run(a,b){function h(){return a}function g(a){return h()+a}return [h(),g(b)]}",
        "export function run(a,b){return [a,a+b]}",
    );
    test_same("export function run(b){return (x=>(b=next())+x)(b)}");
}

#[test]
fn inline_statement_helpers_in_return_branches() {
    test_smallest(
        "export function run(a,b){function h(x){let s=0;for(let i=0;i<x;i++)s+=i;return s}return b&&h(a)}",
        "export function run(a,b){if(!b)return b;{let s=0;for(let i=0;i<a;i++)s+=i;return s}}",
    );
    test_smallest(
        "export function run(a,b){return b||(function(x){if(x<0)throw x;return x+1})(a)}",
        "export function run(a,b){if(b)return b;if(a<0)throw a;return a+1}",
    );
    test_smallest(
        "export function run(a,b){return b&&(function(x){switch(x){case 1:return a;case 2:return b}})(a)}",
        "export function run(a,b){if(!b)return b;switch(a){case 1:return a;case 2:return b}}",
    );
    test_smallest(
        "export function run(a,b){return b?(function(x){try{return effect(x)}finally{cleanup()}})(a):fallback()}",
        "export function run(a,b){if(b)try{return effect(a)}finally{cleanup()}else return fallback()}",
    );
    test_same("export function run(a){return flag&&(function(x){if(x<0)throw x;return x+1})(a)}");
    test_same(
        "export function run(o,a){return o.flag&&(function(x){if(x<0)throw x;return x+1})(a)}",
    );
    test_same("export function run(a,b){return b??(function(x){if(x<0)throw x;return x+1})(a)}");
}

#[test]
fn inline_rest_length() {
    test_smallest(
        "export function run(a,b){function h(...xs){return xs.length}return h(a,b)}",
        "export function run(a,b){return 2}",
    );
    test_smallest("use(((x,...xs)=>xs.length)(a(),b(),c()))", "use((a(),b(),c(),2))");
    test_smallest("use(((x,...xs)=>xs.length)())", "use(0)");
    test_same("use(((...xs)=>xs.length)(...args))");
}

#[test]
fn inline_wrapped_statement_result() {
    test_smallest(
        "export function run(a,b){function h(x){let s=0;for(let i=0;i<x;i++)s+=i;return s}return h(a)+b}",
        "export function run(a,b){{let s=0;for(let i=0;i<a;i++)s+=i;return s+b}}",
    );
    test_smallest(
        "export function run(a){function h(x){let s=0;for(let i=0;i<x;i++)s+=i;return s}return [h(a)]}",
        "export function run(a){{let s=0;for(let i=0;i<a;i++)s+=i;return [s]}}",
    );
    test_same(
        "export function run(a,s){return (function(x){let s=0;for(let i=0;i<x;i++)s+=i;return s})(a)+s}",
    );
    test_same(
        "export function run(a){return [(function(x){for(;x;)if(check(x))return 1;return 2})(a)]}",
    );
}

#[test]
fn inline_loop_assignment_result() {
    test_smallest(
        "export function run(a){function h(x){if(x<0)throw x;return x+1}let r=[];for(let i=0;i<2;i++)r[i]=h(effect(a));return r}",
        "export function run(a){let r=[];for(let i=0;i<2;i++){let x=effect(a);if(x<0)throw x;r[i]=x+1}return r}",
    );
    test_same(
        "export function run(a){let r=[];for(let i=0;i<2;i++)r[i]=(function(x){if(x<0)throw x;return x+1})(i++);return r}",
    );
    test_same(
        "export function run(a){let r=[];for(let i=0;i<2;i++)r[i]=(function(i){if(i<0)throw i;return i+1})(a);return r}",
    );
}

#[test]
fn inline_after_binary_prefix() {
    test_smallest(
        "export function run(a,b){function h(x){if(x<0)throw x;return x+1}return effect(b)+h(effect(a))}",
        "export function run(a,b){b=effect(b);{let x=effect(a);if(x<0)throw x;return b+(x+1)}}",
    );
    test_smallest(
        "export function run(a,b){return effect(b)+(function(x){if(x<0)throw x;return x+b})(a)}",
        "export function run(a,b){{let t$1=effect(b);if(a<0)throw a;return t$1+(a+b)}}",
    );
    test_same(
        "export function run(a,b){return effect(b)+(function(b){if(b<0)throw b;return b+1})(a)}",
    );
}

#[test]
fn inline_result_after_finally() {
    test_smallest(
        "export function run(a,b){function h(x){try{return effect(x)}finally{effect(b)}}let r=[];for(let i=0;i<2;i++)r[i]=h(effect(a));return r}",
        "export function run(a,b){let r=[];for(let i=0;i<2;i++){let x=effect(a);try{x=effect(x)}finally{effect(b)}r[i]=x}return r}",
    );
    test_same(
        "export function run(a){return [(function(x){try{return effect(x)}finally{cleanup(x)}})(a)]}",
    );
    test_same(
        "export function run(a){return [(function(x){try{return effect(x)}finally{if(flag)return 2}})(a)]}",
    );
    test_same(
        "export function run(a){return [(function(x){try{return effect(()=>x)}finally{cleanup()}})(a)]}",
    );
}

#[test]
fn inline_stable_loop_arguments() {
    test_smallest(
        "export function run(a,b){function h(m,k){const v=m.get(k);if(v)return v;return 0}const m=new Map([[0,a],[1,b]]);for(let i=0;i<2;i++){const r=h(m,i);if(r)return r}return 0}",
        "export function run(a,b){let m=/* @__PURE__ */ new Map([[0,a],[1,b]]);for(let i=0;i<2;i++){let r=m.get(i)||0;if(r)return r}return 0}",
    );
    test_same(
        "export function run(m){for(let i=0;i<2;i++)use((function(o,k){return o.get(k)})(m,i)),use(()=>i++)}",
    );
}

#[test]
fn inline_nested_argument_after_callee_and_first_argument() {
    test_smallest(
        "export function run(a,b){return effect(effect(b),(function(x){if(x<0)throw x;return x+1})(effect(a)),effect(a))}",
        "export function run(a,b){{let t$1=effect,t$2=effect(b),x=effect(a);if(x<0)throw x;return t$1(t$2,x+1,effect(a))}}",
    );
    test_same(
        "export function run(a,b){return effect(effect(b),(function(x){if(x<0)throw x;return x+1})(effect(a)),effect(x))}",
    );
    test_same(
        "export function run(a,b){return obj.method(effect(b),(function(x){if(x<0)throw x;return x+1})(effect(a)),effect(a))}",
    );
}

#[test]
fn drop_shadowing_binding_after_inlining_declaration() {
    test_smallest(
        "export function f(n) { let v = read(n); return (function(x) { if (!x) throw Error(); let v = read(x); return v })(v) }",
        "export function f(n) { let v = read(n); if (!v) throw Error(); return read(v) }",
    );
}
