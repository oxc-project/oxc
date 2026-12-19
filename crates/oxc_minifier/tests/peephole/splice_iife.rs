use crate::{
    CompressOptions, test, test_same, test_same_smallest, test_smallest, test_target_same,
};

#[test]
fn splice_discarded_result() {
    test(
        "function f() { a(), (x => { let y = x.y; use(x, y, y) })(b()), c() }",
        "function f() { a(); let x = b(), y = x.y; use(x, y, y), c(); }",
    );
    test(
        "function f() { ok && (x => { use(x, x) })(b()) }",
        "function f() { if (ok) { let x = b(); use(x, x) } }",
    );
    test(
        "function f() { ok || (x => { use(x, x) })(b()) }",
        "function f() { if (!ok) { let x = b(); use(x, x) } }",
    );
    test(
        "function f() { ok ? (x => { use(x, x) })(b()) : c() }",
        "function f() { if (ok) { let x = b(); use(x, x) } else c() }",
    );
    // An `else` must not attach to the inner `if`.
    test(
        "function f() { ok ? (() => { if (a) for (;;) b() })() : c() }",
        "function f() { if (ok) { if (a) for (;;) b() } else c() }",
    );
}

#[test]
fn splice_returned_result() {
    // Any `return` in the function can return from the caller too.
    test(
        "function f() { return (x => { if (x.a) return x.b; for (let y of x) if (y) return y })(g()) }",
        "function f() { let x = g(); if (x.a) return x.b; for (let y of x) if (y) return y; }",
    );
    test(
        "function f() { return a(), ok ? (x => { for (let y of x) if (y) return y; return x })(g()) : b() }",
        "function f() { if (a(), ok) { let x = g(); for (let y of x) if (y) return y; return x } return b() }",
    );
    // The function returns `undefined` at its end, so the caller must not continue.
    test(
        "function f() { if (ok) return (x => { for (let y of x) if (y) return y })(g()); after() }",
        "function f() { if (ok) { let x = g(); for (let y of x) if (y) return y } else after() }",
    );
}

#[test]
fn splice_assigned_result() {
    test(
        "function f(v) { v = (x => { let y = x.y; return use(x, x), [y, y] })(g()); return [v, v] }",
        "function f(v) { let x = g(), y = x.y; return v = (use(x, x), [y, y]), [v, v]; }",
    );
    test(
        "function f(v) { v = (x => { use(x, x) })(g()); return [v, v] }",
        "function f(v) { let x = g(); return use(x, x), v = void 0, [v, v]; }",
    );
    test(
        "function f(v) { v = ok ? (x => { use(x, x); throw x })(g()) : h(); return [v, v] }",
        "function f(v) { if (ok) { let x = g(); throw use(x, x), x; } return v = h(), [v, v]; }",
    );
    // Later initializers run after the statements.
    test(
        "function f() { let a = g(), v = (x => { let y = x.y; return use(x, x), [y, y] })(a), b = h(); return [a, v, v, b, b] }",
        "function f() { let a = g(), v, x = a, y = x.y; v = (use(x, x), [y, y]); let b = h(); return [ a, v, v, b, b ]; }",
    );
}

#[test]
fn argument_count() {
    test(
        "function f() { ((x, y) => { y ||= g(), use(x, x, y) })(h()) }",
        "function f() { let x = h(), y; y ||= g(), use(x, x, y); }",
    );
    test(
        "function f() { (x => { use(x, x) })(h(), 1, 2) }",
        "function f() { let x = h(); use(x, x); }",
    );
    test_same("function f() { (x => { use(x, x) })(h(), g()) }");
}

#[test]
fn keep_functions_that_need_to_stay() {
    for source in [
        // There is no place for statements.
        "function f() { g((x => { let y = x.y; return [x, y, y] })(h())) }",
        "function f() { return (x => { let y = x.y; return [x, y, y] })(h()) + 1 }",
        "function f(o) { o.p = (x => { let y = x.y; return [x, y, y] })(h()) }",
        "function f() { return a && (x => { let y = x.y; return [x, y, y] })(h()) }",
        // `return` would leave the caller.
        "function f() { (x => { for (let y of x) if (y) return y })(h()), g() }",
        "function f(v) { return v = (x => { for (let y of x) if (y) return y })(h()), [v, v] }",
        "function f() { return (function(x) { let y = this.y; return [x, y, y] })(h()) }",
        "function f() { return (function(x) { let y = arguments[1]; return [x, y, y] })(h()) }",
        "function f() { return (async x => { let y = await x.y; return [x, y, y] })(h()) }",
        "function f() { return (function*(x) { let y = yield x.y; return [x, y, y] })(h()) }",
        "function f() { return (x => { var y = x.y; return [x, y, y] })(h()) }",
        "function f() { return (x => { let y = eval('x'); return [x, y, y] })(h()) }",
        "function f() { return (({ x }) => { let y = x.y; return [x, y, y] })(h()) }",
        // The target would be looked up later.
        "function f() { global = (x => { let y = x.y; return [x, y, y] })(h()) }",
    ] {
        test_same(source);
    }
    test_target_same(
        "function f() { (function(x) { for (; x;) x = use(x, x) })(h()) }",
        "chrome48",
    );
}

#[test]
fn place_functions_in_control_flow() {
    test_smallest(
        "function update(x) { let y = x.y; y.a = x, y.b = 1 }
        export function f(k, x) { switch (k) { case 1: return g(x); case 2: update(x); break; case 3: h(x) } done() }",
        "export function f(k, x) { switch (k) { case 1: return g(x); case 2: { let y = x.y; y.a = x, y.b = 1; } break; case 3: h(x); } done(); }",
    );
    test_smallest(
        "function run(x) { let y = x.y; y.a = x, y.b = 1 }
        export function f(x) { try { run(x) } catch { h(x) } }",
        "export function f(x) { try { let y = x.y; y.a = x, y.b = 1 } catch { h(x) } }",
    );
    test_smallest(
        "function run(x) { let y = x.y; y.a = x, y.b = 1 }
        export function f(xs) { for (let x of xs) run(x) }",
        "export function f(xs) { for (let x of xs) { let y = x.y; y.a = x, y.b = 1; } }",
    );
    // The loop declares a name that the function uses.
    test_smallest(
        "let x = init(); function run(y) { y.a = x, y.b = x.c }
        export function f(xs) { for (let x of xs) run(x) }",
        "let x = init(); function run(y) { y.a = x, y.b = x.c }
        export function f(xs) { for (let x of xs) run(x) }",
    );
    // Creating a function in each iteration would be slow.
    test_same_smallest(
        "function run(x) { let y = x.y; return y.a = x, y } export function f(xs) { for (let x of xs) g(run(x)) }",
    );
    test_same_smallest(
        "function run(x) { return x.y } export function f(xs) { for (let x of xs) x.map(run) }",
    );
    for call in [
        "total += run(x)",
        "total ??= run(x)",
        "missing = run(x)",
        "x.y ?? run(x)",
        "run(() => x)",
        "run(...x)",
        "run(x, g())",
    ] {
        test_same_smallest(&format!(
            "let total = init(); function run(x) {{ let y = x.y; return y.a = x, y }}
            export function f(xs) {{ for (let x of xs) {call}; g(total) }}",
        ));
    }
}

#[test]
fn keep_unused_option() {
    let options = CompressOptions {
        unused: crate::CompressOptionsUnused::Keep,
        ..CompressOptions::smallest()
    };
    crate::test_options(
        "export function f() { (x => { use(x, x) })(g()) }",
        "export function f() { let x = g(); use(x, x); }",
        &options,
    );
}

#[test]
fn rename_local_with_the_name_of_the_result() {
    test_smallest(
        "function next(v) { let x = v + 1; for (; x < 5;) x *= 2; return g(x), x }
        let x = 0; export function f() { for (let i = 0; i < 2; i++) x = next(i); return x }",
        "let x = 0; export function f() {
            for (let i = 0; i < 2; i++) {
                let _0 = i + 1;
                for (; _0 < 5;) _0 *= 2;
                x = (g(_0), _0);
            }
            return x;
        }",
    );
}

#[test]
fn rename_in_closures_of_spliced_functions() {
    // The function moves into a new block, where `d` is another variable.
    test_smallest(
        "export function f(c) {
            c ? (d => {
                (function() {
                    for (let x of c) if (x > 5) return;
                    k();
                    function k() { let d = c.length; g(d), d++, g(d) }
                    g(d);
                })();
            })(g(7)) : g(0);
        }",
        "export function f(c) {
            if (c) {
                let d = g(7);
                (function() {
                    for (let x of c) if (x > 5) return;
                    let _0 = c.length;
                    g(_0), _0++, g(_0), g(d);
                })();
            } else g(0);
        }",
    );
}

#[test]
fn keep_scopes_of_arguments_and_results() {
    // `y` has the value of the outer `x`.
    test_smallest(
        "export function f(a) {
            let x = g(a); keep(() => x), use(x);
            let y = x;
            return (x => { class C { y = x } return use(C, x), keep(() => C), h(x) })(y);
        }",
        "export function f(a) { let x = g(a); keep(() => x), use(x); { class C { y = x; } return use(C, x), keep(() => C), h(x); } }",
    );
    test_smallest(
        "export function f(a) {
            use(a);
            let b = (() => { class a { y = 1 } return keep(() => a), g() })();
            return use(b), b;
        }",
        "export function f(a) { use(a); let b; { class a { y = 1; } b = (keep(() => a), g()); } return use(b), b; }",
    );
}

#[test]
fn keep_await_of_returned_value() {
    // The generator awaits the returned value, and `catch` must not see its rejection.
    test_same_smallest(
        "export async function* f(a) { return (() => { try { return g(), a } catch (err) { use(err) } })() }",
    );
    test_smallest(
        "export function f(a) { return (() => { try { return g(), a } catch (err) { use(err) } })() }",
        "export function f(a) { try { return g(), a } catch (err) { use(err) } }",
    );
}

#[test]
fn keep_exports_after_throw() {
    test_smallest(
        "let a = (() => { throw g(), Error() })(); let b = h(); export { a, b }",
        "let a; throw g(), Error(); let b = h(); export { a, b }",
    );
}

#[test]
fn keep_var_of_functions_in_dead_code() {
    test_smallest(
        "let h = g(); use(h, h);
        if (false) {
            let b = (() => { for (var h = 0; x(); h++) use(h) })() ? 0 : (() => { let q = g(); use(q, q) })();
            var a = b;
        }
        export { a };",
        "let h = g(); if (use(h, h), 0) var a; export { a };",
    );
}
