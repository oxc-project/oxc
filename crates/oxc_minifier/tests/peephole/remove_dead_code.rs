use cow_utils::CowUtils;
use oxc_span::SourceType;

use crate::{
    CompressOptions, CompressOptionsKeepNames, CompressOptionsUnused, default_options, test,
    test_options, test_options_source_type, test_same, test_same_options,
    test_same_options_source_type,
};

#[track_caller]
fn test_unused(source_text: &str, expected: &str) {
    let options = CompressOptions { unused: CompressOptionsUnused::Remove, ..default_options() };
    test_options(source_text, expected, &options);
}

#[test]
fn test_fold_block() {
    test("{{foo()}}", "foo()");
    test("{foo();{}}", "foo()");
    test("{{foo()}{}}", "foo()");
    test("{{foo()}{bar()}}", "foo(), bar()");
    test("{if(false)foo(); {bar()}}", "bar()");
    test("{if(false)if(false)if(false)foo(); {bar()}}", "bar()");

    test("{'hi'}", "");
    test("{x==3}", "x");
    test("{`hello ${foo}`}", "`${foo}`");
    test("{ (function(){x++}) }", "");
    test("{ (function foo(){x++; foo()}) }", "");
    test("function f(){return;}", "function f(){}");
    test("function f(){return 3;}", "function f(){return 3}");
    test("function f(){if(x)return; x=3; return; }", "function f(){ x ||= 3; }");
    test("{x=3;;;y=2;;;}", "x=3, y=2");

    // Cases to test for empty block.
    // test("while(x()){x}", "while(x());");
    test("while(x()){x()}", "for(;x();)x()");
    // test("for(x=0;x<100;x++){x}", "for(x=0;x<100;x++);");
    // test("for(x in y){x}", "for(x in y);");
    // test("for (x of y) {x}", "for(x of y);");
    test("for (let x = 1; x <10; x++ ) {}", "for (let x = 1; x <10; x++ );");
    test("for (var x = 1; x <10; x++ ) {}", "for (var x = 1; x <10; x++ );");
    test("do { } while (true)", "do;while(1)");
    test(
        "function z(a) {
          {
            for (var i = 0; i < a; i++) {}
            foo()
          }
          bar()
        }",
        "function z(a) {
          for (var i = 0; i < a; i++);
          foo(), bar()
        }",
    );
}

#[test]
fn test_remove_no_op_labelled_statement() {
    test("a: break a;", "");
    test("a: { break a; }", "");

    test("a: { break a; console.log('unreachable'); }", "");
    test("a: { break a; var x = 1; } x = 2;", "var x = 2;");

    test("b: { var x = 1; } x = 2;", "var x = 1; x = 2;");
    test("a: b: { var x = 1; } x = 2;", "var x = 1; x = 2;");
    test("foo:;", "");
}

#[test]
fn test_remove_unused_labels() {
    test("a: foo()", "foo()");
    test("a: { foo(); bar() }", "foo(), bar()");
    test("a: for (;;) foo()", "for (;;) foo()");
    test("a: { if (false) break a; foo() }", "foo()");
    test("a: { let x = foo(); bar(x, x) }", "{ let x = foo(); bar(x, x); }");

    test("foo: while (true) { break foo; }", "for (;;) break;");
    test("foo: for (x of y) { if (z) continue foo; bar() }", "for (x of y) z || bar();");
    test("a: do { if (x) continue a; y(); } while (z)", "do x || y(); while (z);");
    test("a: do { if (x) break a; y(); } while (z)", "do { if (x) break; y(); } while (z);");
    test("foo: switch (x) { case 1: a(); break foo; }", "x === 1 && a();");
    test("a: b: while (x) { if (y) break a; foo() }", "for (; x && !y;) foo();");
    test("a: b: while (x) { if (y) continue b; foo() }", "for (; x;) y || foo();");
    test(
        "foo: while (x) { try { if (a) break foo; } finally { b() } bar: { if (c) continue foo; d() } switch (y) { case 1: continue foo; } }",
        "for (; x;) { try { if (a) break; } finally { b(); } c || (d(), y); }",
    );

    test("foo: while (x) while (y) break foo;", "foo: for (; x;) for (; y;) break foo;");
    test(
        "foo: while (x) switch (y) { case 1: break foo; }",
        "foo: for (; x;) switch (y) { case 1: break foo; }",
    );
    test(
        "foo: while (x) { if (a) break foo; while (y) if (b) break foo; }",
        "foo: for (; x && !a;) for (; y;) if (b) break foo;",
    );
    test("foo: { while (x) break foo; }", "foo: { for (; x;) break foo; }");

    test("a: x = function () { a: for (;;) if (y) break a; }", "x = function() { for (; !y;); };");
    test(
        "a: x = function () { a: for (;;) for (;;) if (y) break a; }",
        "x = function() { a: for (;;) for (;;) if (y) break a; };",
    );
    test(
        "a: for (;;) { function g() { a: for (;;) for (;;) if (y) break a; } if (x) break a; h(g) }",
        "for (; !x;) h(function() { a: for (;;) for (;;) if (y) break a; });",
    );
    test(
        "a: for (;;) { h(function () { a: for (;;) for (;;) if (y) break a; }); if (x) break a; }",
        "for (; h(function() { a: for (;;) for (;;) if (y) break a; }), !x;);",
    );
    test(
        "a: for (;;) { h(class { static { a: for (;;) for (;;) if (y) break a; } }); if (x) break a; }",
        "for (; h(class { static { a: for (;;) for (;;) if (y) break a; } }), !x;);",
    );

    let script = SourceType::cjs().with_script(true);
    test_same_options_source_type("a: function f() {}", script, &default_options());
    test_same_options_source_type(
        "{ let y = g(); a: function f() { h(y) } } f();",
        script,
        &default_options(),
    );
    test_options_source_type(
        "a: b: function f() {}",
        "b: function f() {}",
        script,
        &default_options(),
    );
}

#[test]
fn test_fold_do_while() {
    test("do {} while (false)", "");
    test("do { a(); b(); } while (void 0)", "a(), b();");
    test(
        "do { let x = f(); use(x, x); } while (0); use(x);",
        "{ let x = f(); use(x, x); } use(x);",
    );
    test_same("do y(); while (check(), 0);");

    // Only jumps targeting the do-while prevent unwrapping.
    test("do { for (x of xs) if (x) break; } while (0);", "for (x of xs) if (x) break;");
    test(
        "do { switch (x) { case 1: f(); break; case 2: g(); } } while (0);",
        "switch (x) { case 1: f(); break; case 2: g(); }",
    );
    test_same("do { try { if (x) break; } finally { cleanup(); } work(); } while (0);");
    test_same("do { switch (x) { case 1: continue; case 2: f(); } g(); } while (0);");
    test_same("outer: do { for (x of xs) if (x) continue outer; g(); } while (0);");
}

#[test]
fn test_fold_useless_for() {
    test("for(;false;) { foo() }", "");
    test("for(;void 0;) { foo() }", "");
    test("for(;undefined;) { foo() }", "");
    test("for(;true;) foo() ", "for(;;) foo() ");
    test_same("for(;;) foo()");
    test("for(;false;) { var a = 0; }", "var a");
    test("for(;false;) { const a = 0; }", "");
    test("for(;false;) { let a = 0; }", "");

    // Make sure it plays nice with minimizing
    test("for(;false;) { foo(); continue }", "");

    test("for (var { c, x: [d] } = {}; 0;);", "var { c, x: [d] } = {};");
    test("for (var se = [1, 2]; false;);", "var se = [1, 2];");
    test("for (var se = [1, 2]; false;) { var a = 0; }", "var se = [1, 2], a;");

    test("for (foo = bar; false;) {}", "for (foo = bar; 0;);");
    // test("l1:for(;false;) {  }", "");
}

#[test]
fn test_fold_dead_for_lexical_initializer() {
    for kind in ["let", "const"] {
        test_unused(
            &format!("function f(){{for({kind} x=console.log('effect');false;){{}}}} f();"),
            "console.log('effect');",
        );
        test(
            &format!("for ({kind} x = foo(); false; update()) {{ body(); }}"),
            "{ let x = foo(); }",
        );
        test(
            &format!("for ({kind} x = foo(), y = bar(x); false;) {{}}"),
            "{ let x = foo(), y = bar(x); }",
        );
        test(
            &format!("let x = 1; for ({kind} x = foo(); false;) {{}} use(x);"),
            "let x = 1; { let x = foo(); } use(1);",
        );
        test(
            &format!("for ({kind} x = eval('x'); false;) {{}}"),
            &format!("{{ {kind} x = eval('x'); }}"),
        );
        test(&format!("for ({kind} x = x; false;) {{}}"), "{ let x = x; }");
        test(&format!("if (a) for ({kind} x = foo(); false;) {{}}"), "if (a) { let x = foo(); }");
        test(
            &format!("for ({kind} x = foo(); false;) {{ var y = bar(); }} use(y);"),
            "{ let x = foo(); var y; } use(y);",
        );
        // Destructuring can invoke getters, iterators, and default initializers.
        for pattern in ["{x}", "[x]", "{x = foo()}", "[x = foo()]"] {
            test_unused(
                &format!("for ({kind} {pattern} = source; false;) {{}}"),
                &format!("{{ let {pattern} = source; }}"),
            );
        }
    }
}

#[test]
fn test_minimize_loop_with_constant_condition_vanilla_for() {
    test("for(;true;) foo()", "for(;;) foo()");
    test("for(;0;) foo()", "");
    test("for(;0.0;) foo()", "");
    test("for(;NaN;) foo()", "");
    test("for(;null;) foo()", "");
    test("for(;undefined;) foo()", "");
    test("for(;'';) foo()", "");
}

#[test]
fn test_fold_try_statement() {
    test("try { throw 0 } catch (e) { foo() }", "try { throw 0 } catch { foo() }");
    test("try {} catch (e) { var foo }", "try {} catch { var foo }");
    test("try {} catch (e) { var foo; bar() } finally {}", "try {} catch { var foo }");
    test(
        "try {} catch (e) { var foo; bar() } finally { baz() }",
        "try {} catch { var foo } finally { baz() }",
    );
    test("try {} catch (e) { foo() }", "");
    test("try {} catch (e) { foo() } finally {}", "");
    test("try {} finally { foo() }", "foo()");
    test("try {} catch (e) { foo() } finally { bar() }", "bar()");
    test("try {} finally { var x = foo() }", "var x = foo()");
    test("try {} catch (e) { foo() } finally { var x = bar() }", "var x = bar()");
    test("try {} finally { let x = foo() }", "{ let x = foo() }");
    test("try {} catch (e) { foo() } finally { let x = bar() }", "{ let x = bar();}");
    test("try {} catch (e) { } finally {}", "");
    test("try { foo() } finally {}", "foo()");
    test("try { let x = foo() } finally {}", "{ let x = foo() }");
    test("try { throw err } finally { 0 }", "throw err");
    test("try { foo() } catch (e) { bar() } finally {}", "try { foo() } catch { bar() }");
    test_same("try { foo() } catch { bar() } finally { baz() }");

    // Leak regression: when the empty `try` drops, the catch arm's write-ref
    // to `x` must be walked into `PassChanges`, else the stale write blocks
    // constant inlining of `x`.
    let options = CompressOptions::smallest();
    test_options(
        "let x = 'initial'; try {} catch (e) { x = 'unexpected'; } console.log(x);",
        "console.log('initial');",
        &options,
    );
}

#[test]
fn test_fold_if_statement() {
    test("if (foo) {}", "foo");
    test("if (foo) {} else {}", "foo");
    test("if (false) {}", "");
    test("if (true) {}", "");
    test(
        "function f(n, e, r, t) { if (n.kind, !0) return e.visitEachChild(n, r, t); }",
        "function f(n, e, r, t) { return n.kind, e.visitEachChild(n, r, t); }",
    );
    test("if (check(), false) miss(); else throw error();", "throw check(), error();");
    test("if (outer) if (check(), true) return value();", "if (outer) return check(), value();");
    test_same_options_source_type(
        "if (check(f), 1) function f() {}",
        SourceType::script(),
        &default_options(),
    );
    // `{ var f; function f() {} }` would be a SyntaxError.
    test_same_options_source_type(
        "if (1) function f() {} else var f; use(f);",
        SourceType::script(),
        &default_options(),
    );
    test("if (false) { var a; console.log(a) }", "var a");
    test("if (false) var a; else b()", "var a; b()");
    test("if (true) b(); else var a", "var a; b()");
    test("if (x) if (0) var a; else b(); else c()", "if (x) { var a; b() } else c()");
    test("for (;;) if (0) var a;", "for (;;) var a;");
    test_unused("if (false) { var a; console.log(a) }", "");
}

#[test]
fn test_fold_conditional() {
    test("true ? foo() : bar()", "foo()");
    test("false ? foo() : bar()", "bar()");
    test_same("foo() ? bar() : baz()");
    test("foo && false ? foo() : bar()", "(foo, bar());");

    test("var a; (true ? a : 0)()", "var a; a()");
    test("var a; (true ? a.b : 0)()", "var a; (0, a.b)()");
    test("var a; (false ? 0 : a)()", "var a; a()");
    test("var a; (false ? 0 : a.b)()", "var a; (0, a.b)()");
}

#[test]
fn test_remove_empty_static_block() {
    test("class Foo { static {}; foo }", "class Foo { foo }");
    test_same("class Foo { static { foo() } }");
}

#[test]
fn test_remove_empty_base_constructor() {
    test("class A { constructor() {} }", "class A {}");
    test("use(class { x = f(); constructor() {} })", "use(class { x = f() })");
    test_same("class A extends B { constructor() {} }");
    test_same("class A extends null { constructor() {} }");
    test_same("class A { constructor(x) {} }");
    test_same("class A { constructor(x = f()) {} }");
    test_same("class A { constructor(...[x]) {} }");
    test_same("class A { constructor() { f() } }");
}

#[test]
fn keep_module_syntax() {
    test_same("throw foo; export let bar");
    test_same("throw foo; export default bar");

    // Without the declarations, `export { ... }` is a syntax error.
    test_same("throw foo; let a = b(), { c } = d; export { a, c };");
    test_same("throw foo; class A {} export { A as B };");
    test_unused(
        "throw foo; const a = b(), c = d(); class A {} var e = f(); export { c, e };",
        "throw foo; const c = d(); export { c, e }; var e;",
    );
    // A `using` that no export names is still dead.
    test("throw foo; using a = b(); export {};", "throw foo; export {};");
    test_same("throw foo; using a = b(); export { a };");
    test_same("throw foo; await using a = b(); export { a };");
}

#[test]
fn keep_var_scopes_in_dead_code() {
    // The `var` belongs to the callback. Declared outside, it would redeclare the `let`.
    test(
        "let a = b(); if (false) while (c(function () { var a = d(); return a + a; })) e(); f(a);",
        "let a = b(); f(a);",
    );
    test(
        "let a = b(); if (false) for (var i = () => { var a = d(); return a + a; };;) e(i); f(a, i);",
        "let a = b(); var i; f(a, i);",
    );
}

#[test]
fn remove_unreachable() {
    test("while(true) { break a; unreachable;}", "for(;;) break a");
    test("while(true) { continue a; unreachable;}", "for(;;) continue a");
    test("while(true) { throw a; unreachable;}", "for(;;) throw a");
    test("while(true) { return a; unreachable;}", "for(;;) return a");

    // A kept function declaration (not a dead IIFE) so `var a` is preserved under `unused: Keep`,
    // while the redundant trailing `return;` is dropped.
    test("function f() { return; var a }", "function f() { var a }");
    test_unused("(function () { return; var a })()", "");

    // https://github.com/rolldown/rolldown/issues/10184
    // A statement that never completes normally also terminates the list:
    // a block pinned by its lexical declaration, or a try/catch where both
    // blocks jump.
    test(
        "function f() { { const a = g(); a.x = a; return a; } h(); }",
        "function f() { { let a = g(); return a.x = a, a; } }",
    );
    test(
        "function f() { try { return g(); } catch { return h(); } i(); }",
        "function f() { try { return g(); } catch { return h(); } }",
    );
    // Negative: the block can complete normally, so the tail stays.
    test_same("function f(c) { { let a = g(); if (c) return a; } return foo(); }");
    // Hoisting survivors trailing the jump inside the block — a kept
    // `function` declaration or a `var` stub re-emitted by `KeepVar` — don't
    // hide that the block terminates.
    test(
        "function f() { { const a = g(); a.x = a; return a; function g() { return {} } } h(); }",
        "function f() { { let a = {}; return a.x = a, a; } }",
    );
    test(
        "function f() { { const a = g(); return a.x = g(), a; function g() { return {} } } h(); }",
        "function f() { { let a = g(); return a.x = g(), a; function g() { return {}; } } }",
    );
    test(
        "function f() { use(() => x); { let a = g(); use(a); return a; var x = h(); } tail(); }",
        "function f() { use(() => x); { let a = g(); return use(a), a; var x; } }",
    );
}

#[test]
fn remove_unused_expressions_in_sequence() {
    test("true, foo();", "foo();");
    test("(0, foo)();", "foo();");
    test("(0, foo)``;", "foo``;");
    test("(0, foo)?.();", "foo?.();");
    test_same("(0, eval)();"); // this can be compressed to `eval?.()`
    test_same("(0, eval)``;"); // this can be compressed to `eval?.()`
    test_same("(0, eval)?.();"); // this can be compressed to `eval?.()`
    test("var eval; (0, eval)();", "var eval; eval();");
    test_same("(0, foo.bar)();");
    test_same("(0, foo.bar)``;");
    test_same("(0, foo.bar)?.();");
    test("(true, foo.bar)();", "(0, foo.bar)();");
    test("(true, true, foo.bar)();", "(0, foo.bar)();");
    test("var foo; (true, foo.bar)();", "var foo; (0, foo.bar)();");
    test("var foo; (true, true, foo.bar)();", "var foo; (0, foo.bar)();");

    // Regression: a >=3 element sequence in indirect-access position whose
    // second-to-last element is already `0` must converge. Re-wrapping the
    // already-`0` element re-records a mutation every iteration, spinning
    // the fixed-point loop into the 10-iteration debug_assert.
    test_same("(sideEffect(), 0, foo.bar)();");
    test("delete (sideEffect(), 0, foo.bar);", "sideEffect(), foo.bar;");

    test("typeof (0, foo);", "foo");
    test_same("v = typeof (0, foo);");
    test("var foo; typeof (0, foo);", "var foo;");
    test("v = function(foo) { return typeof (0, foo) }", "v = function(foo) { return typeof foo }");
    test("typeof 0", "");

    test("delete (0, foo);", "foo");
    test("delete (0, foo.#bar);", "foo.#bar");
    test("delete (0, foo.bar);", "foo.bar");
    test("delete (0, foo[bar]);", "foo[bar]");
    test("delete (0, foo?.bar);", "foo?.bar");
}

#[test]
fn keep_indirect_access_in_decorator() {
    test("@((0, a.b)) class C {}", "@(0, a.b) class C {}");
    test("@((0, a[b])) class C {}", "@(0, a[b]) class C {}");
    test("@((true, a.b)) class C {}", "@(0, a.b) class C {}");
    test("@((true, true, a.b)) class C {}", "@(0, a.b) class C {}");
    test_same("@(x(), a.b) class C {}");
    test("@(true ? a.b : c) class D {}", "@(0, a.b) class D {}");
    test("var x; @(x ? a.b : a.b) class D {}", "var x; @(0, a.b) class D {}");
    test("@(true && a.b) class C {}", "@(0, a.b) class C {}");
    test("@(null ?? a.b) class C {}", "@(0, a.b) class C {}");
    test("class E { @((0, a.b)) m() {} }", "class E { @(0, a.b) m() {} }");
    test("class E { @((0, a.b)) p = 1 }", "class E { @(0, a.b) p = 1 }");
    test("@((0, foo)) class C {}", "@foo class C {}");
    test("@((0, a?.b)) class C {}", "@(0, a?.b) class C {}");
    test("@((0, a?.b.c)) class C {}", "@(0, a?.b.c) class C {}");
    test("@(true && a?.b) class C {}", "@(0, a?.b) class C {}");
    test("@((0, a?.b())) class C {}", "@(a?.b()) class C {}");
}

#[test]
fn keep_names_indirect_anonymous_function_definition() {
    let keep_names =
        CompressOptions { keep_names: CompressOptionsKeepNames::all_true(), ..default_options() };
    let class_only =
        CompressOptions { keep_names: CompressOptionsKeepNames::class_only(), ..default_options() };
    let function_only = CompressOptions {
        keep_names: CompressOptionsKeepNames::function_only(),
        ..default_options()
    };

    // `(0, value)` stops NamedEvaluation, so removing `0,` would give the value a name.
    let named = [
        "x = (0, VALUE)",
        "x ||= (0, VALUE)",
        "var x = (0, VALUE)",
        "function f(a = (0, VALUE)) { return a }",
        "var { a = (0, VALUE) } = o",
        "[a = (0, VALUE)] = o",
        "({ a = (0, VALUE) } = o)",
        "x = { a: (0, VALUE) }",
        "x = { [a]: (0, VALUE) }",
        "x = class { a = (0, VALUE) }",
        "x = class { accessor a = (0, VALUE) }",
    ];
    // These positions never name the value, so `0,` can always be removed.
    let unnamed = [
        ("f((0, VALUE))", "f(VALUE)"),
        ("x.y = (0, VALUE)", "x.y = VALUE"),
        ("x[y] = (0, VALUE)", "x[y] = VALUE"),
        ("[x.y = (0, VALUE)] = o", "[x.y = VALUE] = o"),
        ("x = [(0, VALUE)]", "x = [VALUE]"),
    ];
    let values = ["class {}", "class extends v {}", "function () {}", "() => {}"];

    for value in values {
        let is_class = value.starts_with("class");
        for source in named {
            let source = source.cow_replace("VALUE", value);
            let folded = source.cow_replace(&format!("(0, {value})"), value);
            test_same_options(&source, &keep_names);
            if is_class {
                test_same_options(&source, &class_only);
                test_options(&source, &folded, &function_only);
            } else {
                test_same_options(&source, &function_only);
                test_options(&source, &folded, &class_only);
            }
            // Names are not guaranteed without `keepNames`, so the smaller output is kept.
            test(&source, &folded);
        }
        for (source, expected) in unnamed {
            let source = source.cow_replace("VALUE", value);
            let expected = expected.cow_replace("VALUE", value);
            test_options(&source, &expected, &keep_names);
            test(&source, &expected);
        }
    }

    // `export default (class {})` is also named `default`.
    test_same_options("export default (0, class {})", &keep_names);
    test_same_options("export default (0, function () {})", &keep_names);
    test_same_options("export default (0, () => {})", &keep_names);
    test("export default (0, class {})", "export default (class {})");
    test("export default (0, function () {})", "export default (function () {})");

    // Other side-effect-free leading elements are reduced to the `0,` placeholder.
    test_options("x = (1, class {})", "x = (0, class {})", &keep_names);
    test_options("x = (a(), 1, 2, class {})", "x = (a(), 0, class {})", &keep_names);
    test_options("x = (true && class {})", "x = (0, class {})", &keep_names);
    test_options("x = (true ? class {} : 0)", "x = (0, class {})", &keep_names);
    test("x = (true ? class {} : 0)", "x = class {}");
    // Named values and non-assigning operators are not affected.
    test_options("x = (0, class C {})", "x = class C {}", &keep_names);
    test_options("x = (0, function f() {})", "x = function f() {}", &keep_names);
    test_options("x += (0, class {})", "x += class {}", &keep_names);

    // Output of the class-properties transform for a lowered anonymous class (#29931).
    test_same_options(
        "var _Class; function make(v) { return _Class = (0, class extends v {}), _Class.r = 1, _Class }",
        &keep_names,
    );
    test(
        "var _Class; function make(v) { return _Class = (0, class extends v {}), _Class.r = 1, _Class }",
        "var _Class; function make(v) { return _Class = class extends v {}, _Class.r = 1, _Class }",
    );
}

#[test]
fn remove_unused_expressions_in_for() {
    test("var i; for (i = 0, 0; i < 10; i++) foo(i);", "for (var i = 0; i < 10; i++) foo(i);");
    test("var i; for (i = 0; i < 10; 0, i++, 0) foo(i);", "for (var i = 0; i < 10; i++) foo(i);");
}

#[test]
fn remove_constant_value() {
    test("const foo = false; if (foo) { console.log('foo') }", "const foo = !1;");
}

#[test]
fn remove_empty_function() {
    let options = CompressOptions::smallest();
    test_options("function foo() {} foo()", "", &options);
    test_options("function foo() {} foo(); foo()", "", &options);
    test_options("var foo = () => {}; foo()", "", &options);
    test_options("var foo = () => {}; foo(a)", "a", &options);
    test_options("var foo = () => {}; foo(a, b)", "a, b", &options);
    test_options("var foo = () => {}; foo(...a, b)", "[...a], b", &options);
    test_options("var foo = () => {}; foo(...a, ...b)", "[...a], [...b]", &options);
    test_options("var foo = () => {}; x = foo()", "x = void 0", &options);
    test_options("var foo = () => {}; x = foo(a(), b())", "x = (a(), b(), void 0)", &options);
    test_options("var foo = function () {}; foo()", "", &options);

    test_options("var foo = (a = 0) => {}; foo()", "", &options);
    test_options(
        "var foo = (a = side_effect()) => {}; foo()",
        "((a = side_effect()) => {})()",
        &options,
    );
    test_options(
        "function foo(a = side_effect()) {} foo()",
        "(function(a = side_effect()) {})()",
        &options,
    );

    test_options("function foo({}) {} foo()", "(function({}) {})()", &options);
    test_options("var foo = ({}) => {}; foo()", "(({}) => {})()", &options);
    test_options("var foo = function ({}) {}; foo()", "(function ({}) {})()", &options);

    test_options("async function foo({}) {} foo()", "(async function({}) {})()", &options);
    test_options("var foo = async ({}) => {}; foo()", "(async ({}) => {})()", &options);
    test_options("var foo = async function ({}) {}; foo()", "(async function ({}) {})()", &options);

    test_options("function* foo({}) {} foo()", "(function*({}) {})()", &options);
    test_options("var foo = function*({}) {}; foo()", "(function*({}) {})()", &options);
}

#[test]
fn pure_function_preserves_rest_destructuring() {
    test_same("function foo(...[v = side_effect()]) {} foo(), foo();");
    test_same("function foo(...[v = side_effect()]) {} use(foo(), foo());");
    test_same("var foo = function (...[v = side_effect()]) {}; foo(), foo();");
    test_same("var foo = function (...[v = side_effect()]) {}; use(foo(), foo());");
    test_same("var foo = (...[v = side_effect()]) => {}; foo(), foo();");
    test_same("var foo = (...[v = side_effect()]) => {}; use(foo(), foo());");
    test_same("function foo(...{0: v = side_effect()}) {} foo(), foo();");
    test_same("function foo(...{0: v = side_effect()}) {} use(foo(), foo());");
    test_same("function foo(...[[v]]) {} foo(), foo();");
    test_same("function foo(...[[v]]) {} use(foo(), foo());");
    test("function foo(...args) {} foo();", "function foo(...args) {}");
}

#[test]
fn redeclared_pure_function_is_not_folded_var() {
    test_same("var foo = (u) => {}; if (g) var foo = (a) => { console.log(a); }; foo('x');");
}

#[test]
fn redeclared_pure_function_is_not_folded_function_declaration() {
    test_same_options_source_type(
        "function foo(u) {} function foo(a) { console.log(a); } foo('x');",
        SourceType::cjs().with_script(true),
        &default_options(),
    );
}

#[test]
fn direct_eval_rebound_function_is_not_folded() {
    test(
        "function foo() {} eval(\"foo = () => side_effect()\"); foo();",
        "function foo() {} eval(\"foo = () => side_effect()\"), foo();",
    );
}

#[test]
fn nested_direct_eval_rebound_function_is_not_folded() {
    test(
        "function foo() {} function g() { eval(\"foo = () => side_effect()\") } g(); foo();",
        "function foo() {} function g() { eval(\"foo = () => side_effect()\") } g(), foo();",
    );
}

#[test]
fn removed_direct_eval_reenables_pure_function_folding() {
    test_options_source_type(
        "function foo() {} if (0) eval(\"foo = () => side_effect()\"); foo();",
        "",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
}

#[test]
fn script_root_rebound_function_is_not_folded() {
    test_options_source_type(
        "function foo() {} globalThis.foo = () => side_effect(); foo();",
        "function foo() {} globalThis.foo = () => side_effect(), foo();",
        SourceType::cjs().with_script(true),
        &default_options(),
    );
}

#[test]
fn non_redeclared_pure_function_still_folds() {
    test("const foo = (u) => {}; foo(1)", "const foo = (u) => {};");
    test_options_source_type(
        "function foo() {} foo()",
        "function foo() {}",
        SourceType::cjs(),
        &default_options(),
    );
}

#[test]
fn fold_single_iteration_loop() {
    test("for(;;){work();break}", "work()");
    test_same("for(;ready();){work();break}");
}

#[test]
fn test_keep_var_annex_b_function_declarations() {
    let script = SourceType::cjs().with_script(true);
    let options = CompressOptions::smallest();

    // Direct function declaration in dead `if` branch
    test_options_source_type(
        "function t() { if (true) function f() {} else function g() {} return g; } console.log(t());",
        "function t() {} console.log(t());",
        script,
        &options,
    );

    // Braced function declaration in dead `if` branch
    test_options_source_type(
        "function t() { if (false) { function g() {} } return g; } console.log(t());",
        "function t() {} console.log(t());",
        script,
        &options,
    );

    // A conditional write keeps the local binding observable even after undefined propagation.
    test_options_source_type(
        "function t(x) { if (false) { function g() {} } if (x) g = 1; return g; } console.log(t());",
        "function t(x) { var g; return x && (g = 1), g; } console.log(t());",
        script,
        &options,
    );

    // Unused Annex B function in dead branch is dropped when unused removal is enabled
    test_options_source_type(
        "function t() { if (false) { function g() {} } } console.log(t());",
        "function t() {} console.log(t());",
        script,
        &options,
    );

    // Dead `for` loop body
    test_options_source_type(
        "function t() { for (; false;) { function g() {} } return g; } console.log(t());",
        "function t() {} console.log(t());",
        script,
        &options,
    );

    // Dead `try {} catch` body
    test_options_source_type(
        "function t() { try {} catch { function g() {} } return g; } console.log(t());",
        "function t() {} console.log(t());",
        script,
        &options,
    );

    // Dead statement after `return`
    test_options_source_type(
        "function t() { return g; { function g() {} } } console.log(t());",
        "function t() {} console.log(t());",
        script,
        &options,
    );

    // Dead `switch` case
    test_options_source_type(
        "function t() { switch (1) { case 1: break; case 2: { function g() {} } } return g; } console.log(t());",
        "function t() {} console.log(t());",
        script,
        &options,
    );

    // A function inside a function in the dead condition is not hoisted out of it
    test_options_source_type(
        "function t() { if (false) while (foo(function () { { function g() {} } return g; })) bar(); return typeof g; } console.log(t());",
        "function t() { return typeof g; } console.log(t());",
        script,
        &options,
    );

    // The hoisted `var` must not land next to a `let` of the live branch
    test_options_source_type(
        "function t() { if (true) { let g = foo(); bar(g, g); } else { function g() {} } return g; } console.log(t());",
        "function t() { { let g = foo(); bar(g, g); } } console.log(t());",
        script,
        &options,
    );

    // Strict mode: no Annex B hoisting
    test_options_source_type(
        "\"use strict\"; function t() { if (false) { function g() {} } return g; } console.log(t());",
        "\"use strict\"; function t() { return g; } console.log(t());",
        script,
        &options,
    );

    // ES module (implicitly strict): no Annex B hoisting
    test_options_source_type(
        "export function t() { if (false) { function g() {} } return g; }",
        "export function t() { return g; }",
        SourceType::mjs(),
        &options,
    );

    // Async and generator functions do not get Annex B `var` hoisting
    test_options_source_type(
        "function t() { if (false) { async function g() {} } return g; } console.log(t());",
        "function t() { return g; } console.log(t());",
        script,
        &options,
    );
    test_options_source_type(
        "function t() { if (false) { function* g() {} } return g; } console.log(t());",
        "function t() { return g; } console.log(t());",
        script,
        &options,
    );

    // Blocked by lexical declaration in enclosing block (must not emit `var g` which would be a SyntaxError)
    test_options_source_type(
        "function t() { { let g = foo(); if (false) { function g() {} } console.log(g); } return typeof g; } console.log(t());",
        "function t() { { let g = foo(); console.log(g); } return typeof g; } console.log(t());",
        script,
        &options,
    );

    // Blocked by lexical declaration inside the dead branch itself
    test_options_source_type(
        "function t() { if (false) { let g = 1; { function g() {} } } return typeof g; } console.log(t());",
        "function t() { return typeof g; } console.log(t());",
        script,
        &options,
    );

    // Blocked by lexical declaration in the enclosing function scope
    test_options_source_type(
        "function t() { let g = foo(); if (false) { function g() {} } return g; } console.log(t());",
        "function t() { return foo(); } console.log(t());",
        script,
        &options,
    );

    // Simple `catch (e)` does not block Annex B hoisting, whereas destructured `catch ({ e })` does
    test_options_source_type(
        "function t() { try { foo(); } catch (e) { if (false) { function e() {} } } return e; } console.log(t());",
        "function t() { try { foo(); } catch {} } console.log(t());",
        script,
        &options,
    );
    test_options_source_type(
        "function t() { try { foo(); } catch (e) { console.log(e); if (false) { function e() {} } } return e; } console.log(t());",
        "function t() { try { foo(); } catch (e) { console.log(e); } } console.log(t());",
        script,
        &options,
    );
    test_options_source_type(
        "function t() { try { foo(); } catch ({ e }) { if (false) { function e() {} } } return typeof e; } console.log(t());",
        "function t() { try { foo(); } catch ({ e }) {} return typeof e; } console.log(t());",
        script,
        &options,
    );
}

#[test]
fn test_keep_var_annex_b_function_conflicts() {
    let script = SourceType::cjs().with_script(true);
    let options = CompressOptions::smallest();

    // A `var` next to the live function, `async function` or `let` is a syntax error. Nested
    // dead functions declare the name once.
    test_options_source_type(
        "function t() { { function g() { return 1; } if (false) { function g() {} } console.log(g()); } return g; } console.log(t());",
        "function t() { { function g() { return 1; } console.log(g()); } return g; } console.log(t());",
        script,
        &options,
    );
    test_options_source_type(
        "function t() { { function g() { return 1; } if (false) function g() {} console.log(g()); } return g; } console.log(t());",
        "function t() { { function g() { return 1; } console.log(g()); } return g; } console.log(t());",
        script,
        &options,
    );
    test_options_source_type(
        "function t() { var g; { function g() { return 1; } if (false) { function g() {} } console.log(g()); } return g; } console.log(t());",
        "function t() { var g; { function g() { return 1; } console.log(g()); } return g; } console.log(t());",
        script,
        &options,
    );
    test_options_source_type(
        "function t() { { async function g() {} if (false) { function g() {} } console.log(g, g); } return typeof g; } console.log(t());",
        "function t() { { async function g() {} console.log(g, g); } return typeof g; } console.log(t());",
        script,
        &options,
    );
    test_options_source_type(
        "function t() { for (let g = foo(), h = bar(g, g); false;) if (bar()) function g() {} return typeof g; } console.log(t());",
        "function t() { { let g = foo(); bar(g, g); } return typeof g; } console.log(t());",
        script,
        &options,
    );
    test_options_source_type(
        "function t() { if (false) { function g() {} { function g() {} } } return g; } console.log(t());",
        "function t() {} console.log(t());",
        script,
        &options,
    );
    test_options_source_type(
        "function t() { var g; { function g() { return 1; } if (false) function g() {} console.log(g()); } return g; } console.log(t());",
        "function t() { var g; { function g() { return 1; } console.log(g()); } return g; } console.log(t());",
        script,
        &options,
    );

    // Another function of the name can block the hoist, or hoists the name itself. A `var` could
    // then change which function wins, or be invalid next to a labeled function.
    test_options_source_type(
        "function t() { if (true) { l: function g() { return 5; } } else { function g() { return 6; } } return g; } console.log(t());",
        "function t() { l: function g() { return 5; } return g; } console.log(t());",
        script,
        &options,
    );
    test_options_source_type(
        "function t() { { if (false) { function g() { return 5; } } { l: function g() { return 6; } } console.log(g); } } t();",
        "function t() { { l: function g() { return 6; } console.log(g); } } t();",
        script,
        &options,
    );
    test_options_source_type(
        "function t() { if (true) function g() { return 6; } else function h() {} if (true) function g() { return 8; } return g() + typeof h; } console.log(t());",
        "function t() { function g() { return 6; } function g() { return 8; } return g() + typeof h; } console.log(t());",
        script,
        &options,
    );
    test_options_source_type(
        "function t() { if (false) { async function g() {} if (foo()) function g() {} } return typeof g; } console.log(t());",
        "function t() { return typeof g; } console.log(t());",
        script,
        &options,
    );
    test_options_source_type(
        "function t() { if (false) { if (foo()) function g() {} function* g() {} } return typeof g; } console.log(t());",
        "function t() { return typeof g; } console.log(t());",
        script,
        &options,
    );
    test_options_source_type(
        "function t() { if (false) { function g() {} } g = 3; if (foo()) { function g() { return 7; } } return g; } console.log(t());",
        "function t() { if (g = 3, foo()) { function g() { return 7; } } return g; } console.log(t());",
        script,
        &options,
    );

    // `if (x) function g() {}` shares its symbol with the live function of the block around it.
    test_options_source_type(
        "function t() { if (foo()) { function g() { return 1; } return g; if (foo()) function g() { return 2; } else { function g() { return 3; } } } return g; } console.log(t());",
        "function t() { if (foo()) { function g() { return 1; } return g; } return g; } console.log(t());",
        script,
        &options,
    );
    test_options_source_type(
        "function t() { if (foo()) { async function g() {} return [g, g]; if (foo()) function g() {} { function g() {} } } return g; } console.log(t());",
        "function t() { if (foo()) { async function g() {} return [g, g]; } return g; } console.log(t());",
        script,
        &options,
    );
    test_options_source_type(
        "function t() { if (false) { async function g() {} if (foo()) function g() {} { function g() {} } } return typeof g; } console.log(t());",
        "function t() { return typeof g; } console.log(t());",
        script,
        &options,
    );

    // Assignments to a `catch` parameter must not be merged into the `var`.
    test_options_source_type(
        "function t() { try { foo(); } catch (e) { if (false) { function e() {} } e = 5; e = foo(); console.log(e, e); } return typeof e; } console.log(t());",
        "function t() { try { foo(); } catch (e) { e = 5, e = foo(), console.log(e, e); } return typeof e; } console.log(t());",
        script,
        &options,
    );
    test_options_source_type(
        "function t() { try { foo(); } catch (e) { if (false) { function e() {} } for (e of [1, 2]) foo(); } return typeof e; } console.log(t());",
        "function t() { try { foo(); } catch (e) { for (e of [1, 2]) foo(); } return typeof e; } console.log(t());",
        script,
        &options,
    );

    // Direct `eval` could declare the name itself.
    test_options_source_type(
        "function t() { if (true) { let x = foo(); eval('x'); } else { function g() {} } return typeof g; } console.log(t());",
        "function t() { { let x = foo(); eval('x'); } return typeof g; } console.log(t());",
        script,
        &options,
    );

    // Parameters and `arguments` already declare the name. With parameter expressions, a `var`
    // would be a separate binding that `h` does not see.
    test_options_source_type(
        "function t(g = 1, h = () => g) { if (false) { function g() {} } g = 2; return h(); } console.log(t());",
        "function t(g = 1, h = () => g) { return g = 2, h(); } console.log(t());",
        script,
        &options,
    );
    test_options_source_type(
        "function t({ g } = { g: 1 }, h = () => g) { if (false) function g() {} g = 2; return h(); } console.log(t());",
        "function t({ g } = { g: 1 }, h = () => g) { return g = 2, h(); } console.log(t());",
        script,
        &options,
    );
    test_options_source_type(
        "function t() { if (false) { function arguments() {} } return arguments.length; } console.log(t(4));",
        "function t() { return arguments.length; } console.log(t(4));",
        script,
        &options,
    );
}
