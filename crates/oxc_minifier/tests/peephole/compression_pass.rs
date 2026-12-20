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

/// Each case discards a subtree that reads a local binding. The semantic
/// oracle's reference checks skip globals, so with global-only inputs a missing
/// `ctx.drop_*` call at these sites goes unseen. Each case names its drop site.
#[test]
fn discarded_subtrees_drop_references_to_local_bindings() {
    // `minimize_conditional_expression`
    test_smallest(
        "export function f(a, b, c, y) { return a ? b ? c : y : y; }",
        "export function f(a, b, c, y) { return a && b ? c : y; }",
    );
    // `minimize_conditional_expression`
    test_smallest(
        "export function f(a, b, c, y) { return a ? y : b ? y : c; }",
        "export function f(a, b, c, y) { return a || b ? y : c; }",
    );
    // `minimize_expression_in_boolean_context`
    test_smallest(
        "export function f(a, y) { if (a && (() => y)) g(); }",
        "export function f(a, y) { a && g(); }",
    );
    // `minimize_expression_in_boolean_context`
    test_smallest(
        "export function f(a, b, y) { if (a ? () => y : b) g(); }",
        "export function f(a, b, y) { (a || b) && g(); }",
    );
    // `minimize_expression_in_boolean_context`
    test_smallest(
        "export function f(a, b, y) { if (a ? b : () => y) g(); }",
        "export function f(a, b, y) { (!a || b) && g(); }",
    );
    // `try_fold_if`
    test_smallest(
        "export function f(y) { if ((g(), 1)) h(); else y(); }",
        "export function f(y) { g(), h(); }",
    );
    // `try_fold_for`
    test_smallest(
        "export function f(a, y) { for (y; a;) g(); }",
        "export function f(a, y) { for (; a;) g(); }",
    );
    // `try_fold_for`
    test_smallest(
        "export function f(a, y) { for (; a; y) g(); }",
        "export function f(a, y) { for (; a;) g(); }",
    );
    // `try_fold_for`
    test_smallest(
        "export function f(y) { for (; () => y;) g(); }",
        "export function f(y) { for (;;) g(); }",
    );
    // `remove_unused_private_members`
    test_smallest(
        "export function f(y) { return class { #p = y; #m() { y(); } }; }",
        "export function f(y) { return class {}; }",
    );
    // `try_fold_and_or`
    test_smallest(
        "export function f(a, b, y) { return a && (() => y) && b; }",
        "export function f(a, b, y) { return a && b; }",
    );
    // `unfold_left_from_logical_expression`
    test_smallest(
        "export function f(y) { return [] ?? y; }",
        "export function f(y) { return []; }",
    );
    // `merge_identical_switch_cases`
    test_smallest(
        "export function f(x, a) { switch (x) { case 1: return a; case 2: return a; default: b(); } }",
        "export function f(x, a) { switch (x) { case 1: case 2: return a; default: b(); } }",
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
fn settled_bodies_preserve_outer_uses() {
    test_options_with_iterations(
        "export function before() { return flag }
        var flag = 1; use(flag);
        export function init() { var ab = new ArrayBuffer(1); var dv = new DataView(ab); use(dv) }",
        "export function before() { return flag }
        var flag = 1; use(flag);
        export function init() { var dv = /* @__PURE__ */ new DataView(/* @__PURE__ */ new ArrayBuffer(1)); use(dv) }",
        2,
        &CompressOptions::smallest(),
    );
    test_options_with_iterations(
        "export class Counter {
            #value;
            #tag;
            read() { return this.#value }
            check(obj) { return #tag in obj }
        }
        export function init() { var ab = new ArrayBuffer(1); var dv = new DataView(ab); use(dv) }",
        "export class Counter {
            #value;
            #tag;
            read() { return this.#value }
            check(obj) { return #tag in obj }
        }
        export function init() { var dv = /* @__PURE__ */ new DataView(/* @__PURE__ */ new ArrayBuffer(1)); use(dv) }",
        2,
        &CompressOptions::smallest(),
    );
}

#[test]
fn changed_callee_revisits_unchanged_callers() {
    test_options_with_iterations(
        "function second() { return third() }
        export function first() { return second() }
        function third() {}
        use(second, third, second, third, true)",
        "function second() {}
        export function first() {}
        function third() {}
        use(second, third, second, third, !0)",
        4,
        &CompressOptions::smallest(),
    );
}

#[test]
fn inline_nested_call_in_forward_declaration_in_same_pass() {
    test_options_with_iterations(
        "export function create() {
            return run;
            function run(value) { return helper(value); }
            function helper(value) { return transform(value); }
        }",
        "export function create() {
            return function(value) { return transform(value); };
        }",
        2,
        &CompressOptions::smallest(),
    );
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
        // Zero-length typed array.
        ("x(new Uint8Array(0))", "x(/* @__PURE__ */ new Uint8Array())"),
    ] {
        test_options_with_iterations(source, expected, 1, &options);
    }
    // Nothing else depends on whether a property is a shorthand.
    test_options_with_iterations("x({ a: a })", "x({ a })", 0, &options);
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
        0,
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

/// Compress `source` with scoping built before `corrupt` edits the program,
/// and return the semantic oracle's panic message.
#[cfg(debug_assertions)]
fn oracle_failure(source: &str, corrupt: impl FnOnce(&mut oxc_ast::ast::Program<'_>)) -> String {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use oxc_allocator::Allocator;
    use oxc_parser::Source;
    use oxc_semantic::SemanticBuilder;
    use oxc_span::SourceType;

    use crate::Compressor;

    let allocator = Allocator::default();
    let mut program = Source::from_str(source, SourceType::mjs(), &allocator).parse().program;
    let scoping = SemanticBuilder::new().build(&program).semantic.into_scoping();
    corrupt(&mut program);
    let payload = catch_unwind(AssertUnwindSafe(|| {
        Compressor::new(&allocator).build_with_scoping(
            &mut program,
            scoping,
            CompressOptions::smallest(),
        );
    }))
    .expect_err("the semantic oracle should reject the corrupted scoping");
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(ToString::to_string))
        .unwrap()
}

/// Oracle failures name the pass, the span and the helper call responsible.
#[cfg(debug_assertions)]
#[test]
fn semantic_oracle_failures_name_pass_span_and_call_site() {
    use cow_utils::CowUtils;
    use oxc_ast::ast::{Expression, Statement};

    fn identifier<'s, 'a>(
        statement: &'s Statement<'a>,
    ) -> &'s oxc_ast::ast::IdentifierReference<'a> {
        let Statement::ExpressionStatement(statement) = statement else { unreachable!() };
        let Expression::Identifier(ident) = &statement.expression else { unreachable!() };
        ident
    }

    // The dropped `if (false) x` shares a reference id with the live `x`, so
    // the drop helper prunes a live reference.
    let message = oracle_failure("x; if (false) x;", |program| {
        let reference_id = identifier(&program.body[0]).reference_id.get();
        let Statement::IfStatement(if_statement) = &program.body[1] else { unreachable!() };
        identifier(&if_statement.consequent).reference_id.set(reference_id);
    });
    assert!(message.contains("over-prune"), "{message}");
    assert!(message.contains("peephole pass 1"), "{message}");
    assert!(message.contains("at 0..1"), "{message}");
    assert!(
        message
            .cow_replace('\\', "/")
            .contains("last dropped in peephole pass 1 at crates/oxc_minifier/src/peephole/"),
        "{message}"
    );

    // `f(a)` vanishes without a drop helper, so its reference to `a` is stale.
    // It is gone before the run starts, so there is no span to report; one
    // dropped by a pass is reported where the previous walk saw it.
    let message = oracle_failure("let a = 1; f(a); f(a);", |program| {
        program.body.pop();
    });
    assert!(message.contains("under-prune"), "{message}");
    assert!(message.contains("Normalize"), "{message}");
    assert!(message.contains(" to `a` "), "{message}");
}

#[test]
fn revisit_closures_that_read_an_inlined_property() {
    // `size` becomes a literal in a later pass than the one that counts its reads.
    test_smallest(
        "const config = {
            size: (() => {
                function a(n) { switch (n) { case 1: return n * 2; default: return 3 } }
                function b() { return a(2) + a(2) }
                const c = () => { let q; q = b(); let r = q; return r };
                return c() > b();
            })(),
            name: Math.max('ab', 0),
        };
        const show = () => { use(config.name), use(config.name, config.size) };
        show(), show();",
        "const config = { name: NaN }, show = () => { use(config.name), use(config.name, !1); }; show(), show();",
    );
}
