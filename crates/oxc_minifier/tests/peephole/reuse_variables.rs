use oxc_compat::EngineTargets;
use oxc_span::SourceType;

use crate::{
    CompressOptions, CompressOptionsUnused, test_options_source_type, test_same_options,
    test_same_options_source_type, test_same_smallest, test_smallest,
};

#[test]
fn reuse_parameters() {
    test_smallest(
        "export function update(fiber, props) {
            let child = clone(fiber.child, props);
            child.return = fiber;
            let next = child.sibling;
            return next.x = 1, next;
        }",
        "export function update(fiber, props) {
            return props = clone(fiber.child, props), props.return = fiber, fiber = props.sibling, fiber.x = 1, fiber;
        }",
    );
    // Without the declarations, the block can become an expression.
    test_smallest(
        "export function f(a) { if (a.x) { let b = g(a); use(b, b) } }",
        "export function f(a) { a.x && (a = g(a), use(a, a)) }",
    );
    test_smallest(
        "export const f = a => { let b = g(a); return [b, b] };",
        "export const f = a => (a = g(a), [a, a]);",
    );
}

#[test]
fn reuse_locals() {
    test_smallest(
        "export function f() { let a = g(); use(a, a); let b = h(); use(b, b) }",
        "export function f() { let a = g(); use(a, a), a = h(), use(a, a) }",
    );
    // The first one is not in scope for the second, so they are declared in front of both.
    test_smallest(
        "export function f() { if (x) { let a = g(); use(a, a) } else { let b = h(); use(b, b) } }",
        "export function f() { let a; x ? (a = g(), use(a, a)) : (a = h(), use(a, a)) }",
    );
    // That must not capture the name of something else.
    test_smallest(
        "let a = init(); export function f() { if (a) { let a = g(); use(a, a) } else { let b = h(); use(b, b) } }",
        "let a = init(); export function f() { let _0; a ? (_0 = g(), use(_0, _0)) : (_0 = h(), use(_0, _0)) }",
    );
}

#[test]
fn remove_copies() {
    test_smallest(
        "export function f(a) { let b = a; b = g(b); return [b, b] }",
        "export function f(a) { return a = g(a), [a, a] }",
    );
    test_smallest(
        "export function f(x) { let y; return y = g(x), x = y, use(x, x), x }",
        "export function f(x) { return x = g(x), use(x, x), x }",
    );
}

#[test]
fn remove_dead_assignments() {
    test_smallest(
        "export function f(a) { a = g(a), a = h(); return [a, a] }",
        "export function f(a) { return g(a), a = h(), [a, a] }",
    );
    test_smallest(
        "export function f(a) { for (; x();) use(a), a = g(), a = h() }",
        "export function f(a) { for (; x();) use(a), g(), a = h() }",
    );
    test_same_smallest("export function f(a) { for (; x();) use(a), a = g() }");
    test_same_smallest("export function f(a) { try { a = g(), a = h() } catch { use(a) } }");
    test_same_smallest("export function f(a) { return use(() => a), a = g(), x }");
}

#[test]
fn expand_shorthand() {
    test_smallest(
        "export function f(a) { let b = g(a); return [b, { b }] }",
        "export function f(a) { return a = g(a), [a, { b: a }] }",
    );
}

#[test]
fn keep_variables_that_are_needed_at_the_same_time() {
    test_same_smallest("export function f(a) { let b = g(a); return [a, b, b] }");
    // The assigned value is unused, but writing it would destroy the other one.
    test_same_smallest("export function f(a, b) { let c = g(a); return b(c, c), a }");
    for (operator, skipped) in [("&&", "a"), ("||", "a"), ("??", "a")] {
        test_same_smallest(&format!(
            "export function f(a) {{ let b; return x {operator} (b = g(), use(b, b)), {skipped} }}"
        ));
    }
    test_same_smallest(
        "export function f(a, o) { let b; return o?.[b = g(), use(b, b), 1], use(o), a }",
    );
    test_same_smallest("export function f(a) { let b = a; return b++, [a, b] }");
    // `b += a` doesn't make them equal.
    test_same_smallest("export function f(a) { let b = g(); return use(b += a), a }");
    test_same_smallest("export function f(a) { let b = g(); return use(b ??= a), a }");
}

#[test]
fn keep_captured_variables() {
    test_same_smallest("export function f(a) { let b = g(a); return [() => a, b, b] }");
    test_same_smallest("export function f(a) { let b = g(a); return [() => b, b] }");
    test_same_smallest("export function f(a) { let b = g(a); return [class { x = b }, b] }");
    test_same_smallest("export function f(a) { let b = g(a); return eval('a'), [b, b] }");
    test_same_options_source_type(
        "module.exports = function(a) { var b = g(a); return [arguments, b, b] };",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
}

#[test]
fn loops() {
    // `a` is needed again in the next iteration.
    test_same_smallest("export function f(a) { for (; x();) { let b = g(a); use(b, b) } }");
    test_same_smallest("export function f(a) { do { let b = g(a); use(b, b) } while (x()) }");
    test_same_smallest("export function f(a) { for (let k of xs) { let b = g(a, k); use(b, b) } }");
    // `last` keeps its value between iterations.
    test_same_smallest(
        "export function f(xs) { let last; for (let x of xs) { let y = g(x, last, xs); use(y, y), last = y.z } }",
    );
    test_same_smallest(
        "export function f(a) { for (;;) { if (x()) continue; let b = g(); if (use(b, b)) break } return a }",
    );
    test_smallest(
        "export function f(a) { a = g(a); for (; x();) { let b = h(); use(b, b) } }",
        "export function f(a) { for (g(a); x();) a = h(), use(a, a) }",
    );
}

#[test]
fn labels() {
    test_same_smallest(
        "export function f(a) { x: { let b = g(); if (use(b, b)) break x; return b } return a }",
    );
    test_same_smallest(
        "export function f(a) { x: for (;;) for (;;) { let b = g(); if (use(b, b)) continue x; if (h(b)) break x } return a }",
    );
}

#[test]
fn switches() {
    // A case can fall through, and no case has to match.
    test_same_smallest(
        "export function f(a, k) { switch (k) { case 1: { let b = g(); use(b, b) } case 2: use(a, k) } }",
    );
    test_same_smallest(
        "export function f(a, k) { switch (k) { case 1: { let b = g(); use(b, b) } case 2: h() } return [a, k] }",
    );
    test_smallest(
        "export function f(a, k) { switch (k) { case 1: { let b = g(); return use(b, b) } case 2: return use(a, k) } }",
        "export function f(a, k) { switch (k) { case 1: return a = g(), use(a, a); case 2: return use(a, k) } }",
    );
}

#[test]
fn exceptions() {
    // `g` or `use` can throw, and then `a` is read.
    test_same_smallest(
        "export function f(a) { try { let b = g(); use(b, b) } catch { return a } }",
    );
    test_same_smallest(
        "export function f(a) { try { let b = g(); return use(b, b) } finally { use(a) } }",
    );
    test_same_smallest(
        "export function f(a) { for (;;) try { let b = g(); if (use(b, b)) break; continue } finally { use(a) } }",
    );
    // The `finally` block throws or returns, so the inner `try` never completes.
    test_same_smallest(
        "export function f() { let a = g(1); use(a); try { try { a = g(2) } finally { return h() } } catch {} return a }",
    );
    // The caller of a generator can end it at any `yield`.
    test_same_smallest(
        "export function* f(a) { try { let b = yield 1; yield use(b, b) } finally { use(a) } }",
    );
    test_smallest(
        "export function f(a) { try { use(a) } catch { let b = g(); return use(b, b) } }",
        "export function f(a) { try { use(a) } catch { return a = g(), use(a, a) } }",
    );
}

#[test]
fn keep_variables_that_start_out_undefined() {
    // The declaration resets `b` in each iteration.
    test_same_smallest(
        "export function f(a) { for (use(a); x();) { let b; y() && (b = g()), use(b, b) } }",
    );
    test_same_smallest("export function f(a) { if (use(a), x) var b = g(); return [b, b] }");
}

#[test]
fn keep_syntax_that_is_not_modelled() {
    test_same_smallest("export function f(a) { let { b } = g(a); return [b, b] }");
    test_same_smallest("export function f({ a }) { let b = g(a); return [b, b] }");
    test_same_smallest("export function f(a) { let b; return [b] = g(a), [b, b] }");
    test_same_smallest("export function f(a, ...rest) { let b = g(a, rest); return [b, b] }");
    test_same_options_source_type(
        "module.exports = function(a, o) { with (o) { var b = g(a); return use(b, b) } };",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
}

#[test]
fn many_variables() {
    // Only the first 128 variables are considered. Each of these is needed until the end.
    let names = (1..200).map(|i| format!("v{i}")).collect::<Vec<_>>();
    let declarations = names.iter().map(|name| format!("{name} = g()")).collect::<Vec<_>>();
    let (names, declarations) = (names.join(", "), declarations.join(", "));
    test_smallest(
        &format!(
            "export function f(a) {{ let v0 = g(), {declarations}; return use(v0, {names}), [v0, {names}] }}",
        ),
        // `a` is free, so the first one can have it.
        &format!(
            "export function f(a) {{ a = g(); let {declarations}; return use(a, {names}), [a, {names}] }}",
        ),
    );
}

#[test]
fn keep_assignments_that_throw() {
    // `const` stays if there is an assignment to it.
    test_same_smallest("export function f(a) { use(a); const b = g(); use(b, b), b = 5 }");
}

#[test]
fn keep_variables_used_before_their_declaration() {
    // `b` can't be declared before `a` is assigned to it.
    test_same_smallest(
        "export function f() { a = g(), use(a, a); let b = g(); use(b, b); var a; return b }",
    );
}

#[test]
fn keep_variables_assigned_by_block_functions() {
    let options = CompressOptions::smallest();
    test_same_options_source_type(
        "exports.f = function(a) { var h = g(1); use(h, h); var q = g(2); { function h() { return 3 } use(a, h()) } return q };",
        SourceType::cjs(),
        &options,
    );
}

#[test]
fn keep_meaning_of_callees() {
    test_smallest(
        "export function f(a) { let b = g(a); return use(b, b), (b = a.b)() }",
        "export function f(a) { let b = g(a); return use(b, b), (0, a.b)() }",
    );
    test_smallest(
        "export function f(a) { let b = g(a); return use(b, b), typeof (b = missing) }",
        "export function f(a) { return a = g(a), use(a, a), typeof (0, missing) }",
    );
}

#[test]
fn rename_hosts() {
    // Two hosts with the same name move to the start of the function.
    test_smallest(
        "export function f(list) {
            for (let x of list) { let item = g(x); keep(item, item) }
            for (let x of list) {
                let key = g(x);
                for (let y of list) { let item = g(y); keep(item, item) }
                keep(key);
            }
            return list;
        }",
        "export function f(list) { let _0, item; for (let x of list) _0 = g(x), keep(_0, _0); for (let x of list) { _0 = g(x); for (let y of list) item = g(y), keep(item, item); keep(_0); } return list; }",
    );
    // A closure captures the inner `n`.
    test_smallest(
        "export function f(n, xs) {
            use(n);
            let v = g();
            for (let x of xs) { let n = h(x); keep(() => n), use(v, v) }
            return v;
        }",
        "export function f(_0, xs) {
            use(_0), _0 = g();
            for (let x of xs) { let n = h(x); keep(() => n), use(_0, _0) }
            return _0;
        }",
    );
}

#[test]
fn rename_hosts_captured_at_a_declaration() {
    // The `var` is declared where the inner `a` hides the parameter.
    test_smallest(
        "export function f(a) { use(a); try { throw g() } catch (a) { keep(() => a); var b = h(a) } return b }",
        "export function f(_0) { use(_0); try { throw g(); } catch (a) { keep(() => a), _0 = h(a); } return _0; }",
    );
}

#[test]
fn keep_names_for_manual_pure_functions() {
    let mut options = CompressOptions::smallest();
    options.treeshake.manual_pure_functions = vec!["styled".into()];
    test_same_options(
        "export function f(styled) { use(styled); let b = g(); b.div(), use(b) }",
        &options,
    );
}

#[test]
fn keep_es5() {
    test_options_source_type(
        "'use strict'; exports.f = function() { if (x()) { var a = g(1); use(a, a) } if (x()) { var b = g(2); use(b, b) } };",
        "'use strict'; exports.f = function() { var _0; x() && (_0 = g(1), use(_0, _0)), x() && (_0 = g(2), use(_0, _0)); };",
        SourceType::cjs(),
        &CompressOptions {
            target: EngineTargets::from_target("chrome5").unwrap(),
            ..CompressOptions::smallest()
        },
    );
}

#[test]
fn forget_properties_of_merged_objects() {
    test_smallest(
        "export function f(a) {
            let b = {
                p: 0,
                q: (() => {
                    function g(n) { switch (n) { case 1: return n * 2; default: return n } }
                    let h = n => { let w = g(2); { let z = w; return z + g(n + 1) } };
                    return h(0) > h(1);
                })(),
                m(z) { return z },
            };
            use(b.q), use(b.p);
            let c = { p: 1, q: a === 0, r: z => z + 1 };
            use(c.r(0), c.p), use(() => a);
        }",
        "export function f(a) { let b = { p: 0, q: !1, m(z) { return z; } }; use(b.q), use(b.p), b = { p: 1, q: a === 0, r: (z) => z + 1 }, use(b.r(0), b.p), use(() => a); }",
    );
}

#[test]
fn deeply_nested_loops() {
    // Loops that are nested deeper than 4 levels keep all variables apart.
    test_same_smallest(
        "export function f(a) { for (use(a); x();) for (; x();) for (; x();) for (; x();) for (; x();) { let b = g(); use(b, b) } }",
    );
}

#[test]
fn keep_names_of_functions() {
    // A function takes the name of the variable that it is assigned to.
    test_same_smallest(
        "export function f(a) { use(a); let action = function() {}; return use(action), action }",
    );
    test_same_smallest(
        "export function f(a) { use(a); let action = g(); return action ??= () => 1, use(action), action }",
    );
}

#[test]
fn options() {
    let source = "export function f(a) { let b = g(a); return [b, b] }";
    test_same_options(
        source,
        &CompressOptions { unused: CompressOptionsUnused::Keep, ..CompressOptions::smallest() },
    );
    test_options_source_type(
        "'use strict'; function f(a) { var b = g(a); return [b, b] } module.exports = f, exports = f;",
        "'use strict'; function f(a) { return a = g(a), [a, a] } module.exports = f, exports = f;",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
}
