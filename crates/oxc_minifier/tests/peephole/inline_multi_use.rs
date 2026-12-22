use std::fmt::Write;

use oxc_span::SourceType;

use crate::{
    CompressOptions, CompressOptionsKeepNames, CompressOptionsUnused, default_options, test,
    test_options, test_same_options, test_same_options_source_type, test_same_smallest,
    test_smallest,
};

#[test]
fn inline_returned_expression() {
    test_smallest(
        "function mergeLanes(a, b) { return a | b }
        export function update(fiber, root, lane) {
            fiber.lanes = mergeLanes(fiber.lanes, lane);
            root.pendingLanes = mergeLanes(root.pendingLanes, lane);
        }",
        "export function update(fiber, root, lane) { fiber.lanes |= lane, root.pendingLanes |= lane }",
    );
    test_smallest(
        "function getState() { return state }
        let state = 0;
        export function next() { return state++, getState() + getState() }",
        "let state = 0; export function next() { return ++state + state }",
    );
    test_smallest(
        "function isObject(value) { return typeof value == 'object' && value !== null }
        export function f(a, b) { return isObject(a) || isObject(b) }",
        "export function f(a, b) { return typeof a == 'object' && !!a || typeof b == 'object' && !!b }",
    );
    test_smallest(
        "const add = function(a, b) { return a + b };
        export function f(a, b) { return add(a, 1) * add(b, 2) }",
        "export function f(a, b) { return (a + 1) * (b + 2) }",
    );
}

#[test]
fn inline_statement_expression() {
    // The value of a call to a function without `return` is `undefined`.
    test_smallest(
        "function setPriority(priority) { internals.p = priority }
        const internals = {};
        export function f(node) { setPriority(2), setPriority(8); node && setPriority(node); use(internals) }",
        "const internals = {};
        export function f(node) { internals.p = 2, internals.p = 8, node && (internals.p = node), use(internals) }",
    );
    test_smallest(
        "function set(value) { state.current = value } const state = init();
        export function f(a) { return set(a), use(set(1)), state }",
        "const state = init();
        export function f(a) { return state.current = a, use((state.current = 1, void 0)), state }",
    );
}

#[test]
fn inline_nested_calls() {
    test_smallest(
        "function merge(a, b) { return a | b }
        export function f(a, b, c) { return merge(merge(a, b), c) }",
        "export function f(a, b, c) { return a | b | c }",
    );
    // One function is inlined into the next, which is then inlined itself.
    test_smallest(
        "function a(x) { return b(x) } function b(x) { return c(x) } function c(x) { return x.y }
        export function f(x, y) { return a(x) + a(y) + b(x) + c(y) }",
        "export function f(x, y) { return x.y + y.y + x.y + y.y }",
    );
}

#[test]
fn missing_and_unused_arguments() {
    test_smallest(
        "function get(a, b) { return a === b } export function f(a, c) { return [get(a), get(c)] }",
        "export function f(a, c) { return [a === void 0, c === void 0] }",
    );
    test_smallest(
        "function get(a, b) { return a.b } export function f(a, c) { return [get(a, 1), get(c, 2, 3)] }",
        "export function f(a, c) { return [a.b, c.b] }",
    );
    // The unused argument can't be dropped.
    test_same_smallest(
        "function get(a, b) { return a.b } export function f(a, c) { return [get(a, g()), get(c, h())] }",
    );
}

#[test]
fn keep_when_a_reference_would_remain() {
    test_same_smallest(
        "function get(a) { return a.b } export function f(a, b) { return [get(a), get(b), get] }",
    );
    test_same_smallest("export function get(a) { return a.b } use(get(x), get(y));");
    test_same_smallest(
        "function get(a) { return a.b } export function f(a, b) { return [get(a), get(b), get?.(a), new get(b)] }",
    );
    test_same_smallest(
        "function get(a) { return a.b } export function f(a, b) { return [get(a), get(...b)] }",
    );
    test_same_smallest(
        "let get = a => a.b; export function f(a, b) { return get = other, [get(a), get(b)] }",
    );
    // Nothing is removed, so inlining would only add code.
    test_same_options(
        "function get(a) { return a.b } export function f(a, b) { return [get(a), get(b)] }",
        &CompressOptions { unused: CompressOptionsUnused::Keep, ..CompressOptions::smallest() },
    );
}

#[test]
fn keep_when_the_output_would_grow() {
    test_same_smallest(
        "function fail(code) { return 'https://example.com/errors/' + code }
        export function f() { return [fail(1), fail(2), fail(3)] }",
    );
    test_same_smallest(
        "function has(a) { return a.first.second.third === a.fourth.fifth }
        export function f(a, b, c) { return [has(a), has(b), has(c)] }",
    );
}

#[test]
fn keep_when_evaluation_order_would_change() {
    // `arg()` must run before `before()` and the global read of `x`.
    test_same_smallest(
        "function f(a) { return before() + a } export function g() { return f(arg()) + f(arg()) }",
    );
    test_same_smallest(
        "function f(a) { return x + a } export function g() { return f(arg()) + f(arg()) }",
    );
    // Both arguments have side effects, and the body reads them in the other order.
    test_same_smallest(
        "function f(a, b) { return b - a } export function g() { return f(x(), y()) * f(y(), x()) }",
    );
    test_smallest(
        "function f(a, b) { return a - b } export function g() { return f(x(), y()) * f(y(), x()) }",
        "export function g() { return (x() - y()) * (y() - x()) }",
    );
    // `state` changes before the argument would be read.
    test_same_smallest(
        "let state = 0; function f(a) { return state++, a }
        export function g() { return f(state) + f(state) }",
    );
    test_same_smallest(
        "export let state = 0; function f(a) { return state = 1, a }
        export function g(o) { return f(o.x) + f(o.y) }",
    );
}

#[test]
fn keep_when_a_late_binding_would_move_across_a_suspension() {
    // `TYPE` can be initialized while `g` waits, but is not before that.
    test_same_smallest(
        "function make(data) { return { type: TYPE, data } }
        export async function g() { return [make(await a()), make(await b())] }
        g();
        const TYPE = init();
        use(TYPE);",
    );
    test_same_smallest(
        "function make(data) { return write(data) }
        export function* g() { return [make(yield 1), make(yield 2)] }
        const write = init();",
    );
    test_same_smallest(
        "function swap(a, b) { return [b, a] }
        export async function g() { return [swap(await a(), config), swap(await b(), config)] }
        const config = init();",
    );
    test_same_smallest(
        "function swap(a, b) { return [b, a] }
        export async function g() { return [swap(config, await a()), swap(config, await b())] }
        g();
        var config = init();",
    );
    // `super()` initializes `this`.
    test_same_smallest(
        "function same(a, b) { return b === a }
        export class B extends A { constructor() { use(same(super(), this)) } }
        export class C extends A { constructor() { use(same(super(), this)) } }",
    );
    // Without a suspension, or with a binding of the same function, there is nothing to wait for.
    test_smallest(
        "function make(data) { return { type: TYPE, data } }
        export function g() { return [make(a()), make(b())] }
        const TYPE = init();",
        "export function g() { return [{ type: TYPE, data: a() }, { type: TYPE, data: b() }] }
        const TYPE = init();",
    );
    test_smallest(
        "function swap(a, b) { return [b, a] }
        export async function g(x) { return [swap(await a(), x), swap(await b(), x)] }",
        "export async function g(x) { return [[x, await a()], [x, await b()]] }",
    );
}

#[test]
fn keep_pure_calls_droppable() {
    // The call would lose its annotation, or take the side effects of the argument with it.
    test_same_smallest(
        "function run(x) { return x.run(); }
        export function g() {
            let debug = isDebug(), a = /* @__PURE__ */ run(first()), b = /* @__PURE__ */ run(second());
            debug && use(a, b);
        }",
    );
    test_smallest(
        "/* @__NO_SIDE_EFFECTS__ */ function run(x) { return x.run() }
        const no = () => !1;
        export function g() { const a = run(first()), b = run(second()); no() && use(a, b), no() && use(b) }",
        "export function g() { first(), second() }",
    );
    // Converting `source` to a string could run code, so a bundler would keep the whole `RegExp`.
    test_same_smallest(
        "/* @__NO_SIDE_EFFECTS__ */
        function anchor(source) { return RegExp(`^${source}$`); }
        export function patterns(date, time) {
            return [/* @__PURE__ */ anchor(date), /* @__PURE__ */ anchor(time)];
        }",
    );
    test_smallest(
        "import { Box } from 'box';
        /* @__NO_SIDE_EFFECTS__ */ function box(value) { return new Box(value, 1) }
        export function boxes(a, b) { return [box(a), box(b)] }",
        "import { Box } from 'box';
        export function boxes(a, b) {
            return [/* @__PURE__ */ new Box(a, 1), /* @__PURE__ */ new Box(b, 1)];
        }",
    );
}

#[test]
fn inline_long_chains() {
    // Each function only becomes a constant once the ones it calls are gone, which takes more
    // passes than the limit for transforms that undo each other.
    let mut source = String::from("const f0 = () => 1;");
    for level in 1..20 {
        let calls = (0..level).map(|i| format!("f{i}()")).collect::<Vec<_>>().join(" + ");
        write!(source, "const f{level} = () => {calls};").unwrap();
    }
    source.push_str("export const run = () => [f19(), f19()];");
    test_smallest(&source, "export const run = () => [262144, 262144];");
}

#[test]
fn estimate_does_not_depend_on_the_source_text() {
    // An arrow function costs less than a `function`, and folded numbers have stale spans.
    test_same_smallest(
        "const size = () => 7340033; export const r = () => [size(), size(), size(), size(), size(), size()];",
    );
    test_smallest(
        "const size = () => 1024 * 1024 * 7 + 1; export const r = () => [size(), size(), size(), size(), size(), size()];",
        "const size = () => 7340033; export const r = () => [size(), size(), size(), size(), size(), size()];",
    );
}

#[test]
fn keep_comments_in_dynamic_imports() {
    test_same_smallest(
        "function load() { return import('./editor.js') } export function g() { return [load(), load()] }",
    );
}

#[test]
fn keep_when_an_argument_would_be_skipped_or_repeated() {
    test_same_smallest(
        "function f(a, b) { return a && b } export function g(x) { return f(x, h()) + f(x, h()) }",
    );
    test_same_smallest(
        "function f(a, b) { return a ? b : 1 } export function g(x) { return f(x, h()) + f(x, h()) }",
    );
    test_same_smallest(
        "function f(a, b) { return a?.[b] } export function g(x) { return f(x, h()) + f(x, h()) }",
    );
    test_same_smallest(
        "function f(a, b) { return a ??= b } export function g(x) { return f(x, h()) + f(x, h()) }",
    );
    test_same_smallest(
        "function f(a) { return a * a } export function g() { return f(h()) + f(h()) }",
    );
    test_same_smallest(
        "function f(a) { return a * a } export function g(o) { return f(o.x) + f(o.y) }",
    );
}

#[test]
fn rename_shadowing_bindings() {
    // `state` means something else at the call.
    test_smallest(
        "let state = init(); function get() { return state.x }
        export function f(state) { return get() + get() + state.y }",
        "let state = init(); export function f(_0) { return state.x + state.x + _0.y }",
    );
    test_smallest(
        "function get(a) { return a in document }
        export function f(document) { return get('x') + get('y') + document }",
        "export function f(_0) { return ('x' in document) + ('y' in document) + _0 }",
    );
    test_smallest(
        "let n = 0; function next() { return ++n }
        export function f({ n }, o) { return ({ n } = o), next() + next() + g({ n }) }",
        "let n = 0; export function f({ n: _0 }, o) { return ({ n: _0 } = o), ++n + ++n + g({ n: _0 }) }",
    );
    test_smallest(
        "let n = 0; function next() { return ++n }
        export function f(o) { let { n = 1 } = o; return ({ n = 2 } = n), () => next() + next() + n }",
        "let n = 0;
        export function f(o) { let { n: _0 = 1 } = o; return ({ n: _0 = 2 } = _0), () => ++n + ++n + _0 }",
    );
    // Bindings in every scope between the two are renamed, and the result refers to the new names.
    test_smallest(
        "let n = 0; function next() { return ++n }
        export function f(n) {
            function get() { return n.x }
            return use(n => next() + next() + n), get() + get()
        }",
        "let n = 0; export function f(_1) { return use(_0 => ++n + ++n + _0), _1.x + _1.x }",
    );
    test_same_smallest(
        "let state = init(); function get() { return state.x }
        export function f(state) { return eval('state'), get() + get() }",
    );
    test_same_options(
        "let state = init(); function get() { return state.x }
        export function f(state) { return get() + get() + state.y }",
        &CompressOptions {
            keep_names: CompressOptionsKeepNames::all_true(),
            ..CompressOptions::smallest()
        },
    );
    // The argument's own names are never captured, because the body declares nothing.
    test_smallest(
        "function get(a, b) { return a[b] } export function f(b, a) { return get(b, a) + get(a, b) }",
        "export function f(b, a) { return b[a] + a[b] }",
    );
}

#[test]
fn keep_when_the_callee_or_operand_would_change_meaning() {
    // `(a.b)()` passes `a` as `this`.
    test_same_smallest(
        "function get(a) { return a.b } export function f(a, b) { return get(a)() + get(b)() }",
    );
    test_same_smallest(
        "function get(a) { return a.b } export function f(a, b) { return get(a)`` + get(b)`` }",
    );
    test_same_smallest(
        "function get(a) { return a.b } export function f(a, b) { return get(a)?.() + get(b)?.() }",
    );
    test_same_smallest(
        "function call(f) { return f() } export function f(a) { return call(a.b) + call(a.c) }",
    );
    test_same_smallest("function call(f) { return f('x') } use(call(eval), call(eval));");
    // `typeof missing` doesn't throw.
    test_same_smallest("function type(a) { return typeof a } use(type(missing), type(missing));");
    test_same_smallest("function get() { return missing } use(typeof get(), typeof get());");
    test_smallest(
        "function call(f) { return f() } export function f(a, b) { return call(a) + call(b) }",
        "export function f(a, b) { return a() + b() }",
    );
}

#[test]
fn keep_when_the_body_belongs_to_the_function() {
    for source in [
        "function f() { return this } export function g() { return [f(), f()] }",
        "function f() { return arguments } export function g() { return [f(), f()] }",
        "function f() { return new.target } export function g() { return [f(), f()] }",
        "function f(a) { return () => a } export function g(a, b) { return [f(a), f(b)] }",
        "function f(a) { return class { x = a } } export function g(a, b) { return [f(a), f(b)] }",
        "function f(a) { return tag`x` } export function g() { return [f(), f()] }",
        "function f(a) { return eval('a') } export function g(a, b) { return [f(a), f(b)] }",
        "function f(a) { return a++ } export function g(a, b) { return [f(a), f(b)] }",
        "function f(a) { return a = a.b, g(a), a } export function g(a, b) { return [f(a), f(b)] }",
        "function f(a = 1) { return a.b } export function g(a, b) { return [f(a), f(b)] }",
        "function f({ a }) { return a.b } export function g(a, b) { return [f(a), f(b)] }",
        "function f(...a) { return a.b } export function g(a, b) { return [f(a), f(b)] }",
        "async function f(a) { return a.b } export function g(a, b) { return [f(a), f(b)] }",
        "function* f(a) { return a.b } export function g(a, b) { return [f(a), f(b)] }",
        "function f(a) { return a && f(a.b) } export function g(a, b) { return [f(a), f(b)] }",
        "function f(a) { 'use server'; return a.b } export function g(a, b) { return [f(a), f(b)] }",
    ] {
        test_same_smallest(source);
    }
    test_same_smallest(
        "export class A { #x = 1; static f(a, b) { let get = o => o.#x; return [get(a), get(b)] } }",
    );
    test_same_smallest(
        "export class A { #x = 1; static f(a, b) { let get = o => o?.#x; return [get(a), get(b)] } }",
    );
}

#[test]
fn keep_functions_that_may_be_called_before_initialization() {
    // Calling `f` before it is assigned throws a `TypeError`.
    test_same_smallest(
        "export function g(a, b) { return [f(a), f(b)] } init(g); var f = function(a) { return a.b };",
    );
}

#[test]
fn keep_in_sloppy_mode() {
    test_same_options_source_type(
        "function f(a) { return a.b } module.exports = function(a, b) { return [f(a), f(b)] };",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
}

#[test]
fn keep_names_of_arguments() {
    // `value.x = () => {}` leaves the name empty but `x = () => {}` doesn't.
    let options = CompressOptions {
        keep_names: CompressOptionsKeepNames::all_true(),
        ..CompressOptions::smallest()
    };
    let source = "let x; function set(value) { x = value } set(() => {}), set(() => {}), use(x);";
    test_same_options(source, &options);
    test_smallest(source, "let x = () => {}; x = () => {}, use(x);");
}

#[test]
fn iife_arguments_keep_evaluation_order() {
    test("use(((x, y) => x.method(y))(read(), 1))", "use(read().method(1))");
    test("use(((x, y) => y.method(x))(1, read()))", "use(read().method(1))");
    test("use(((a, b) => a - b)(x(), y()))", "use(x() - y())");
    test("use(((a, b) => [a, b])(x.a, y.b))", "use([x.a, y.b])");
    test(
        "function f(a, b) { return function(x, y) { return x === y || x.id === y.id }(a, b) }",
        "function f(a, b) { return a === b || a.id === b.id }",
    );
    test("use((x => x?.value)(read()))", "use(read()?.value)");
    test(
        "class B extends A { constructor() { super(); use((x => [x])(this)) } }",
        "class B extends A { constructor() { super(), use([this]) } }",
    );
    for source in [
        "async function g() { use((x => late(x))(await a())) } let late = init()",
        "class B extends A { constructor() { use(((a, b) => [b, a])(super(), this)) } }",
        "use(((a, b) => b - a)(x(), y()))",
        "use(((a, b) => a?.[b])(x(), y()))",
        "use(((a, b) => a?.x.y(b))(x(), y()))",
        "use(((a, b) => a && b)(x(), y()))",
        "use(((a, b) => a.x(b))(x(), y()))",
        "use(((a, b) => a + `${b}`)(x(), y(), z()))",
        "use(((a, b, c) => a + c)(x(), y(), z()))",
    ] {
        test_options(source, source, &default_options());
    }
}

#[test]
fn keep_functions_marked_noinline() {
    for calls in ["layout(a)", "layout(a) + layout(b)"] {
        test_same_smallest(&format!(
            "/** @noinline */ function layout(element) {{ return element.body.offsetWidth }}
            export function f(a, b) {{ return {calls} }}"
        ));
    }
}

#[test]
fn keep_calls_marked_noinline() {
    test_same_smallest(
        "function width(element) { return element.offsetWidth }
        export function f(a, b) { return /* @__NOINLINE__ */ width(a) + width(b) }",
    );
}

#[test]
fn keep_order_of_this_and_super() {
    // `super()` can also run in a closure.
    test_same_smallest(
        "let pair = (a, b) => [b, a];
        export class B extends A {
            constructor() {
                let init = () => super();
                init.x = 1, use(pair(init(), this), pair(init(), this))
            }
        }",
    );
    test_smallest(
        "let pair = (a, b) => [b, a];
        export function f() { return [pair(g(), this), pair(h(), this)] }",
        "export function f() { return [[this, g()], [this, h()]] }",
    );
}

#[test]
fn revisit_other_closures_after_removing_a_read() {
    // Inlining `m` removes the last read of `x`, so the assignments in the other closures are dead.
    test_smallest(
        "export function f(q) {
            let x;
            q(() => { x = 1, q(4) });
            q(() => { x = 2, q(3) });
            q(() => { function m(a) { return a === 7 } q(m(8)); if (m(9)) q(x) });
        }",
        "export function f(q) { q(() => { q(4) }), q(() => { q(3) }), q(() => { q(!1) }) }",
    );
}
