use crate::{
    CompressOptions, test_options, test_options_with_iterations, test_smallest,
    test_unspanned_bindings,
};

#[test]
fn unreachable_unused_redeclarations() {
    for declarations in ["var x; var x", "var x, x", "{ var x } var x"] {
        test_smallest(
            &format!("export function f() {{ return; {declarations} }}"),
            "export function f() {}",
        );
    }
    test_smallest(
        "export function f() { throw 1; var x; var x }",
        "export function f() { throw 1 }",
    );
}

#[test]
fn redeclarations_with_synthetic_spans() {
    test_unspanned_bindings(
        "export function f(e) { try { x() } catch (e) { var e } return e }",
        "export function f(e) { try { x() } catch (e) { var e } return e }",
    );
    // The catch parameter and the `var` share a span, so the dropped `var` is not
    // pruned from the catch parameter's redeclarations; a second run removes it.
    test_unspanned_bindings(
        "export function f() { try { x() } catch (e) { var e } }",
        "export function f() { try { x() } catch (e) {} }",
    );
    test_unspanned_bindings(
        "export function f(e) { var e; return e }",
        "export function f(e) { var e; return e }",
    );
    test_unspanned_bindings("export function f(e) { var e }", "export function f(e) {}");
    test_unspanned_bindings("export function f(...e) { var e }", "export function f(...e) {}");
    test_unspanned_bindings(
        "export function f() { return; var x; var x }",
        "export function f() {}",
    );
    test_unspanned_bindings(
        "export function f() { try { x() } catch (e) { return; var e } return e }",
        "export function f() { try { x() } catch (e) { return; var e } return e }",
    );
    test_unspanned_bindings(
        "export function f() { try { x() } catch (e) { var e = 1; return e } }",
        "export function f() { try { x() } catch (e) { var e = 1; return e } }",
    );
    test_unspanned_bindings(
        "export function f() { try { x() } catch (e) { if (0) { try { y() } catch (e) { var e } } return e } }",
        "export function f() { try { x() } catch (e) { return e } }",
    );
    test_unspanned_bindings(
        "export function f() { try { x() } catch (e) { if (0) var e } return e }",
        "export function f() { try { x() } catch (e) { if (0) var e } return e }",
    );
    test_unspanned_bindings(
        "export function f() { var x; function x() {} }",
        "export function f() {}",
    );
}

#[test]
fn iteration_counts() {
    let options = CompressOptions::smallest();
    test_options_with_iterations("foo();", "foo();", 0, &options);
    test_options_with_iterations("let x = 1;", "", 1, &options);

    let options = CompressOptions { drop_debugger: true, ..CompressOptions::smallest() };
    test_options_with_iterations("debugger", "", 0, &options);
}

#[test]
fn dropped_reads_leave_reference_counts_in_same_pass() {
    // Folding the copy loop drops its read of `r` in `r[a - 1] = ...`, so the
    // same pass sees a single read left and inlines it.
    let options = CompressOptions::smallest();
    test_options_with_iterations(
        "export function f(g) {
            var r = [];
            for (var a = 1; a < arguments.length; a++) r[a - 1] = arguments[a];
            return g(r);
        }",
        "export function f(g) { return g([...arguments].slice(1)) }",
        2,
        &options,
    );
}

#[test]
fn removed_references_are_visible_within_pass() {
    // Removing `d` drops its read of `c`, which leaves `c` unused in the same
    // pass, and so on down the chain.
    let options = CompressOptions::smallest();
    test_options_with_iterations("var d = c; var c = b; var b = a; var a = 0;", "", 1, &options);
}

#[test]
fn dirty_declaration_worklist_converges_within_pass() {
    let options = CompressOptions::dce();
    test_options_with_iterations(
        "var a = 0; var b = [a, a]; var c = [b, b]; var d = [c, c];",
        "",
        1,
        &options,
    );
}

#[test]
fn dirty_declaration_worklist_handles_redeclarations() {
    let options = CompressOptions::dce();
    test_options_with_iterations(
        "var a = 0; var a = 1; var b = [a, a]; var c = [b, b];",
        "",
        1,
        &options,
    );
}

/// Every dirtied symbol maps back to the same statement, whose declarators all
/// survive because their initializers have side effects. The worklist must
/// revisit that statement once, not once per dirty symbol.
#[test]
fn dirty_declaration_worklist_shares_one_statement() {
    let options = CompressOptions::dce();
    test_options_with_iterations(
        "var a0 = (foo(), 0), a1 = (foo(), 0), a2 = (foo(), 0);
         var b0 = a0, b1 = a1, b2 = a2;",
        "foo(); foo(); foo();",
        // Pass 1 drops the `b` declaration and reduces the dirtied `a`
        // initializers; pass 2 lowers the leftover declarators to statements.
        2,
        &options,
    );
}

#[test]
fn normalize_flushes_before_initial_liveness() {
    let options = CompressOptions { drop_console: true, ..CompressOptions::smallest() };
    test_options("console.log(eval('x')); function f() { f() }", "", &options);

    let options = CompressOptions::smallest();
    test_options("function f() { f() } void f;", "", &options);
}

#[test]
fn dropped_direct_eval_converges_after_liveness_refresh() {
    let options = CompressOptions::smallest();
    test_options_with_iterations("if (false) eval('x'); function f() { f() }", "", 2, &options);
}

/// In-place rewrites must record a change, so the loop runs another pass
/// over the rewritten tree. Pass one makes exactly one rewrite and pass two
/// finds nothing, so each case reports one iteration.
#[test]
fn in_place_rewrites_request_another_pass() {
    let options = CompressOptions::smallest();
    for (source, expected) in [
        // Operand swap.
        ("x(1 == y)", "x(y == 1)"),
        // Strict to loose equality.
        ("x(+y === 1)", "x(+y == 1)"),
        ("x(+y !== 1)", "x(+y != 1)"),
        // Inverted conditional test.
        ("x(y != null ? y : z)", "x(y == null ? z : y)"),
        // Arrow body unwrap.
        ("x(() => { return y })", "x(() => y)"),
        // Unused catch binding.
        ("try { x() } catch (e) {}", "try { x() } catch {}"),
        // Empty `finally`.
        ("try { x() } catch { y() } finally {}", "try { x() } catch { y() }"),
        // Empty static block.
        ("export class C { static {} }", "export class C {}"),
        // `yield void 0`.
        ("export function* g() { yield void 0 }", "export function* g() { yield }"),
        // Empty `else`.
        ("f: { if (x()) { y(); break f } else; z() }", "f: { if (x()) { y(); break f } z() }"),
        ("f: { if (x()) { y(); break f } else {} z() }", "f: { if (x()) { y(); break f } z() }"),
        // Shorthand property.
        ("x({ a: a })", "x({ a })"),
        // Zero-length typed array.
        ("x(new Uint8Array(0))", "x(/* @__PURE__ */ new Uint8Array())"),
    ] {
        test_options_with_iterations(source, expected, 1, &options);
    }
    // Pass one inlines `ab`, pass two marks `new DataView(...)` pure, and pass
    // three finds nothing.
    test_options_with_iterations(
        "export function f() { var ab = new ArrayBuffer(1); var dv = new DataView(ab); x(dv) }",
        "export function f() { var dv = /* @__PURE__ */ new DataView(/* @__PURE__ */ new ArrayBuffer(1)); x(dv) }",
        2,
        &options,
    );
    // Pass one drops the only write to `f`, pass two marks the call pure, and
    // pass three finds nothing.
    test_options_with_iterations(
        "/* @__NO_SIDE_EFFECTS__ */ export function f() { g() } if (false) f = 1; x(f())",
        "/* @__NO_SIDE_EFFECTS__ */ export function f() { g() } x(/* @__PURE__ */ f())",
        2,
        &options,
    );
    // Inlining `a` stops at `b` without replacing it, which must leave `{ b }`
    // shorthand, or the shorthand rewrite and this undo each other every pass.
    test_options_with_iterations(
        "export function g() { let a = f(); return { b: b, a } }",
        "export function g() { let a = f(); return { b, a } }",
        1,
        &options,
    );
    // The same for `new` of a `@__NO_SIDE_EFFECTS__` function.
    test_options_with_iterations(
        "/* @__NO_SIDE_EFFECTS__ */ export function F() { g() } if (false) F = 1; x(new F())",
        "/* @__NO_SIDE_EFFECTS__ */ export function F() { g() } x(/* @__PURE__ */ new F())",
        2,
        &options,
    );
}
