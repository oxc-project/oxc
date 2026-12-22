use std::fmt::Write;

use oxc_span::SourceType;

use crate::{
    default_options, test, test_options_source_type, test_same, test_same_options_source_type,
    test_smallest,
};

#[test]
fn flatten_lexical_blocks() {
    test_smallest(
        "export function compare(x, y) { var a = x[0], b = y[0]; return same(a, b) }
         function same(a, b) { return a === b || a.id === b.id }",
        "export function compare(x, y) { let a = x[0], b = y[0]; return a === b || a.id === b.id }",
    );
    test(
        "function f() { let a = get(); { const {b, c: [d]} = read(); use(a, b, d) } done() }",
        "function f() { let a = get(), {b, c: [d]} = read(); use(a, b, d), done() }",
    );
    test(
        "{ class C {} { let x = new C(); save(() => x) } }",
        "class C {} let x = new C(); save(() => x)",
    );
    test(
        "function f() { { let x = first(); use(x) } { let x = second(); use(x) } }",
        "function f() { let x = first(); use(x); { let x = second(); use(x) } }",
    );
    test(
        "function f() { if (stop) return; { let x = get(); use(x, x) } done() }",
        "function f() { if (!stop) { let x = get(); use(x, x), done() } }",
    );
    test(
        "function f() { if (stop) return; { let x = get() } }",
        "function f() { if (!stop) { let x = get() } }",
    );
}

#[test]
fn preserve_lexical_block_on_name_conflict() {
    test_same("function f(x) { { let {a, b: [x]} = read(); use(a, x) } }");
    test_same("function f() { { let x = get(); use(x) } var x = next() }");
    test_smallest(
        "export function f() { var x; { let x = get(); use(x, x) } }",
        "export function f() { let x = get(); use(x, x) }",
    );
    test_same("let x = get(); { class x {} use(x) }");
    test_same("use(x); { let x = get(); use(x) }");
    test_same("{ let x = get(); use(x) } save(() => x)");
    test_same("function f(x) { if (ok) { { let x = get(); use(x) } save(() => x) } }");
    test_same("try { run() } catch (e) { { let e = get(); use(e) } use(e) }");
    test_same("switch (k) { case 1: { let x = get(); use(x) } break; case 2: use(x) }");
    test(
        "function f() { use(0 / 0); { let NaN = get(); use(NaN) } }",
        "function f() { use(NaN); { let NaN = get(); use(NaN) } }",
    );
}

#[test]
fn preserve_lexical_block_scope() {
    test_same("function f() { eval(code); { let x = get(); use(x) } }");
    test_same("function f() { { using x = get(); use(x) } done() }");
    test_same("async function f() { { await using x = get(); use(x) } done() }");
    test_same("{ let x = get(); function g() { return x } use(g, g) }");
    for source_type in [SourceType::script(), SourceType::cjs()] {
        test_same_options_source_type(
            "{ let x = get(); use(x, x) }",
            source_type,
            &default_options(),
        );
    }
}

#[test]
fn preserve_comments_on_rewritten_statements() {
    test("// flags\nif (mask & 1) flags += 'a';", "// flags\nmask & 1 && (flags += 'a');");
    test(
        "let first = foo();\n// second\nlet second = bar();",
        "let first = foo(),\n// second\nsecond = bar();",
    );
}

#[test]
fn test_for_variable_declaration() {
    test(
        "function _() { var x; for (var i = 0; i < 10; i++) console.log(i) }",
        "function _() { for (var x, i = 0; i < 10; i++) console.log(i) }",
    );
    test(
        "function _() { var x = 1; for (var i = 0; i < 10; i++) console.log(i) }",
        "function _() { for (var x = 1, i = 0; i < 10; i++) console.log(i) }",
    );
    // this is fine because `let j` inside the block cannot be referenced from `var i = j`
    test(
        "function _() { var x = function () { return console.log(j), 1 }; for (var i = 0; i < 10; i++) { let j = k; console.log(i, j, j) } }",
        "function _() { for (var x = function () { return console.log(j), 1 }, i = 0; i < 10; i++) { let j = k; console.log(i, j, j) } }",
    );
    // this is fine because `let j` inside the block cannot be referenced from `var i = j`
    test(
        "function _() { var x = j; for (var i = 0; i < 10; i++) { let j = k; console.log(i, j, j) } }",
        "function _() { for (var x = j, i = 0; i < 10; i++) { let j = k; console.log(i, j, j) } }",
    );
}

// https://github.com/oxc-project/oxc/issues/22222
#[test]
fn test_for_break_preserves_block_function_scope_in_module() {
    test(
        "let n = 0;
        for (; n < 2; n++) {
            if (typeof f === 'function') break;
            function f() {}
        }
        console.log(n);",
        "let n = 0; console.log(0);",
    );
    test(
        "for (;;) { if (x) break; var y = foo(); bar(y); bar(y); }",
        "for (; !x;) { var y = foo(); bar(y), bar(y); }",
    );
    test(
        "for (;;) { if (x) break; let y = foo(); bar(y); bar(y); }",
        "for (; !x;) { let y = foo(); bar(y), bar(y); }",
    );
}

#[test]
fn test_for_break_preserves_loop_body_bindings() {
    test_same("for (let i = 0; i < 2; i++) { if (saved.push(() => x) > 2) break; let x = i }");
    test_same("for (let i = 0; i < 2; i++) { if (save(class { field = x })) break; let x = i }");
    test_same("for (;;) { if (save(() => eval('x'))) run(); else break; let x = foo() }");
    test(
        "for (;;) { if (save(x => x)) break; let x = foo(); bar(x, x) }",
        "for (; !save(x => x);) { let x = foo(); bar(x, x) }",
    );
}

#[test]
fn test_for_break_preserves_annex_b_function_scope() {
    let options = default_options();
    test_options_source_type(
        "for (var i = 0; i++ < 1;) {
            if (x) break;
            else function f() {}
            f = 0;
        }
        console.log(typeof f, f);",
        "for (var i = 0; i++ < 1;) {
            if (x) break;
            else function f() {}
            f = 0;
        }
        console.log(typeof f, f);",
        SourceType::script(),
        &options,
    );
    test_options_source_type(
        "for (var i = 0; i++ < 1;) {
            if (x) function f() {}
            else break;
            f = 0;
        }
        console.log(typeof f, f);",
        "for (var i = 0; i++ < 1;) {
            if (x) function f() {}
            else break;
            f = 0;
        }
        console.log(typeof f, f);",
        SourceType::script(),
        &options,
    );

    test_options_source_type(
        "for (;;) {
            if (x) break;
            else { function f() {} }
        }",
        "for (; !x;) { function f() {} }",
        SourceType::mjs(),
        &options,
    );
    test_options_source_type(
        "for (;;) {
            if (x) { function f() {} }
            else break;
        }",
        "for (; x;) { function f() {} }",
        SourceType::mjs(),
        &options,
    );
}

#[test]
fn test_for_continue_in_for() {
    test("for( a of b ){ if(c) { continue; } d() }", "for ( a of b ) c || d();");
    test("for( a in b ){ if(c) { continue; } d() }", "for ( a in b ) c || d();");
    test("for( ; ; ){ if(c) { continue; } d() }", "for ( ; ; ) c || d();");

    test("for( a of b ){ c(); continue; }", "for ( a of b ) c();");
    test("for( a in b ){ c(); continue; }", "for ( a in b ) c();");
    test("for( ; ; ){ c(); continue; }", "for ( ; ; ) c();");
}

#[test]
fn test_for_in_block_scoped_no_inline() {
    // Should NOT inline when for-in uses `let` or `const` because it can cause variable shadowing
    // https://github.com/oxc-project/oxc/issues/18650
    // The inlined expression might reference a variable with the same name as the for-in variable,
    // causing it to incorrectly reference the shadowed for-in variable instead of the outer variable.
    test(
        "{ var name = 'name1'; const foo = { foo: 1 }; name = 'name2'; for (let name in foo) { console.log(name); } console.log(name); }",
        "var name = 'name1'; let foo = { foo: 1 }; name = 'name2'; for (let name in foo) console.log(name); console.log(name);",
    );
    test(
        "{ var name = 'name1'; const foo = { foo: 1 }; name = 'name2'; for (const name in foo) { console.log(name); } console.log(name); }",
        "var name = 'name1'; let foo = { foo: 1 }; name = 'name2'; for (let name in foo) console.log(name); console.log(name);",
    );
    test(
        "{ var name = 'name1'; const foo = { foo: 1 }; name = 'name2'; for (var name in foo) { console.log(name); } console.log(name); }",
        "var name = 'name1'; for (var name in name = 'name2', { foo: 1 }) console.log(name); console.log(name);",
    );
    test(
        "{ var name = 'name1'; const foo = { foo: 1 }; name = 'name2'; for (name in foo) { console.log(name); } console.log(name); }",
        "var name = 'name1'; for (name in name = 'name2', { foo: 1 }) console.log(name); console.log(name);",
    );
}

#[test]
fn test_max_conditional_depth_caps_return_ternary_chain() {
    let n = 600;
    let mut input = "function _() {".to_string();
    for i in 0..n {
        write!(input, "if (a{i}) return {i} + 1;").unwrap();
    }
    input.push_str("return 600; }");

    let mut output = "function _() {".to_string();
    for i in 0..99 {
        write!(output, "if (a{i}) return {};", i + 1).unwrap();
    }
    output.push_str("return a99");
    for i in 100..599 {
        write!(output, " ? {i} : a{i}").unwrap();
    }
    output.push_str(" ? 599 : (a599, 600); }");

    test(&input, &output);
}

// https://github.com/oxc-project/monitor-oxc/actions/runs/25841541741/job/75927903765
// `{ body }` and `{ body: body }` are observationally equivalent, so adjacent
// jump statements returning either form should collapse into a single `if`.
// The bug was that ObjectProperty's structural equality compares the `shorthand`
// flag, leaving the trailing `{ body: body }` outside the merged chain on the
// first pass.
#[test]
fn test_merge_adjacent_ifs_with_shorthand_object_property() {
    test(
        "function _(body) {
            if (a) return { body };
            if (b) return { body };
            if (c) return { body };
            if (d) return { body: body };
        }",
        "function _(body) { if (a || b || c || d) return { body }; }",
    );
    // String-literal key normalises to identifier first, then to shorthand —
    // both transforms must land in a single Compressor::build call.
    test(
        "function _(body) {
            if (a) return { body };
            if (b) return { 'body': body };
        }",
        "function _(body) { if (a || b) return { body }; }",
    );
    test_same(
        "function _(body, other) {
            if (a) return { body };
            if (b) return { other };
        }",
    );
}

#[test]
fn test_merge_adjacent_ifs_with_same_content() {
    test("if (a) { b; return d } if (c) { b; return d }", "if (a || c) return b, d;");
    test(
        "if (a) if (x) return b; else throw c; if (d) if (x) return b; else throw c;",
        "if (a || d) { if (x) return b; throw c; }",
    );
    test(
        "if (a) { if (x) return b; else return c; } if (d) { if (x) return b; else return c; }",
        "if (a || d) return x ? b : c;",
    );
    test(
        "if (a) { return c; var z; } if (d) { return c; var z; }",
        "if (a || d) { return c; var z; }",
    );
    test("if (a) { f; return b } if (c) { f; b }", "if (a) return f, b; c && (f, b);");
    test_same("if (a) { for(;;)f; return b } if (c) { for(;;)f; throw b }");
    test(
        "if (a) { b; return d } if (c) { b; return d } if (e) { b; return d }",
        "if (a || c || e) return b, d;",
    );
}

// `{ __proto__: __proto__ }` sets `[[Prototype]]` via the Annex B.3.1 proto
// setter, while `{ __proto__ }` is a plain shorthand that creates a regular
// own data property. Normalising the former into the latter would change
// observable behaviour, so it must be left alone.
#[test]
fn test_object_property_shorthand_normalisation_skips_proto_setter() {
    test_same("function _(__proto__) { return { __proto__: __proto__ }; }");
}

#[test]
fn test_handle_switch_statement() {
    test("switch (a()) {}", "a()");
    test("switch (a) { default: }", "a;");
    test("switch (a) { default: break;}", " a;");
    test("switch (a) { default: var b; break;}", "a; var b;");
    test("switch (a) { default: b()}", "a, b();");
    test("switch (a) { default: b(); return;}", "a, b(); return;");

    test("switch (a) { case 1: break;}", "a;");
    test("switch (a) { case 1: b();}", "a === 1 && b();");
    test("switch (a) { case 1: b();break; }", "a === 1 && b();");
    test("switch (a) { case 1: b();return; }", "if (a === 1) { b(); return; }");
    test("switch (x()) { case y(): a(); break; }", "x() === y() && a();");
    test_same("switch (x) { case y: let y = a(); }");
    test_same("switch (x) { case y: function y() {} a(y); }");
    test_same("switch (x) { case y: if (z) break; a(); }");

    test("switch (a) { default: case 1: }", "a;");
    test("switch (a) { case 1: default: }", "a;");
    test_same("switch (a) { case 1: default: break; case 2: b()}");
    test_same("switch (a) { case 1: b(); default: c()}"); // a === 1 && b(); c();
    test_same("switch (a) { case 1: default: b(); case 2: c();}");
    test_same("switch (a) { case 1: b(); default: break; case 2: c()}");
    test_same("switch (a) { case 1: b(); case 2: break; case 3: c()}");
    test(
        "switch (a) { case 1: b(); break; case 2: c();break;}",
        "switch (a) { case 1: b(); break; case 2: c();}",
    );
    test_same("switch (x) { default: foo(); case 1: }");
    test_same("switch (a) { case 1: b(); case 2: b();}");
    test_same("switch (a) { case 1: case 2: b(); }");
    test("switch (a) { case 1: var c=2; break;}", "if (a === 1) var c=2;");
    test("switch (a) { case 1: case 2: default: b(); break;}", "a, b();");

    test("switch (a) { default: break; case 1: break;}", "a;");
    test("switch (a) { default: b();break;case 1: c();break;}", "a === 1 ? c() : b();");
    test("switch (a) { default: {b();break;} case 1: {c();break;}}", "a === 1 ? c() : b();");

    test("switch (a) { case b(): default:}", "a, b();");
    test("switch (a) { case 2: case 1: break; default: break;}", "a;");
    test("switch (a) { case 3: b(); break; case 2: break;}", "a === 3 && b();");
    test("switch (a) { case 3: b(); case 2: break;}", "a === 3 && b();");
    test(
        "switch (a) { case 3: b(); case 2: c(); break;}",
        "switch (a) { case 3: b(); case 2: c();}",
    );
    test("switch (a) { case 3: b(); case 2: case 1: break;}", "a === 3 && b();");
    test("switch (a) { case 3: b(); case 2: case 1: }", "a === 3 && b();");
    test_same("switch (x) { default: case 1: foo(); case 2: }"); // x !== 2 && foo();
    test("switch (a) { case 3: if (b) break }", "a === 3 && b;");
    test_same("switch (a) { case 1: if (b) break; c(); }");
    test("switch (a) { case 3: { if(b) {c()} else {break;} }}", "a === 3 && b && c();");
    test(
        "switch (a) { case 3: { if(b) {c(); break;} else { d(); break;} }}",
        "a === 3 && (b ? c() : d());",
    );
    test("switch (a) { case 3: { for (;;) break } }", "if (a === 3) for (;;) break;");
    test("switch (a) { case 3: { for (b of c) break; } }", "if (a === 3) for (b of c) break;");
    test_same("switch (a) { case 3: with(b) break}");
    test("switch (a) { case 3: while(!0) break}", "if (a === 3) for (;;) break;");

    test(
        "switch (a) { case 1: c(); case 2: default: b();break;}",
        "switch (a) { case 1: c(); default: b(); }",
    ); // a === 1 && c(); b();
    test("function f() { switch (a) { case 1: return;} }", "function f() { a; }");
    test("switch (a()) { default: {let y;} }", "a(); let y;");
    test(
        "function f(){switch ('x') { case 'x': var x = 1;break; case 'y': break; }}",
        "function f(){ var x = 1; }",
    );
    test("switch (a) { default: if(a) {break;}c();}", "switch (a) { default: if(a) break;c();}"); // a, !a && c();
    test("switch (a) { case 1: if(a) {b();}c();}", "a === 1 && (a && b(), c());");
    test("switch ('\\v') { case '\\u000B': foo();}", "foo();");

    test("x: switch (a) { case 1: break x;}", "a;");
    test("x: switch (a) { case 2: break x; case 1: break x;}", "a;");
    test_same("x: switch (a) { case 1: for (;;) break x; }"); // if (a === 1) x: for (;;) break x;
    test("x: switch (2) { case 2: f(); break outer; }", "f(); break outer;");
    test(
        "x: switch (x) { case 2: f(); for (;;){break outer;}}",
        "if (x === 2) for (f();;) break outer;",
    );
    test("x: switch (a) { case 2: if(b) { break outer; } }", "if (a === 2 && b) break outer;");

    test("switch ('r') { case 'r': a();break; case 'r': var x=0;break;}", "a(); var x;");
    test("switch (2) { default: a; case 1: b()}", "a, b();");
    test("switch (1) { case 1: a();break; default: b();}", "a();");
    test("switch ('e') { case 'e': case 'f': a();}", "a();");
    test("switch ('a') { case 'a': a();break; case 'b': b();break;}", "a();");
    test("switch ('c') { case 'a': a();break; case 'b': b();break;}", "");
    test("switch (1) { case 1: a();break; case 2: bar();break;}", "a();");
    test("switch ('f') { case 'f': a(); case 'b': b();}", "a(),b();");
    test(
        "switch ('f') { case 'b': bar();break; case x: x();break; case 'f': f();break; }",
        "switch ('f') { case 'b': bar();break; case x: x();break; case 'f': f();}",
    );
    test("switch (1) { case 1: foo(); case x: bar(); case 2: baz(); }", "foo(), bar(), baz();");
    test("switch (1) { case 1: foo(); break; case x: bar(); case 2: baz(); }", "foo();");
    test("switch ('c') { case 'a': a();break; case 'b': b(); }", "");
    test("switch (1) { case 1: foo(); case 2: bar(); break; case 3: baz(); }", "foo(), bar();");
    test(
        "switch ('f') { case 'b': bar();break; case x: x();break; case 'f': f();break; case 'g': g();break; }",
        "switch ('f') { case 'b': bar();break; case x: x();break; case 'f': f();break; case 'g': g(); }",
    );
    test("switch (NaN) { case NaN: a(); case 'b': b();}", "");
    test(
        "switch ('f') { case 'f': if (a() > 0) {b();break;} c(); case 'd': f();}",
        "switch ('f') { case 'f': if (a() > 0) {b();break;} c(), f();}",
    );
    test("switch (1) { case 1: case 2: var a }", "var a;");
    test(
        "switch ('f') { case 'b': bar();break; case x: x();break; case 'f': f();break;}",
        "switch ('f') { case 'b': bar();break; case x: x();break; case 'f': f(); }",
    );
    test("switch (1) { case 1: case 2: {break;} case 3: case 4: default: b(); break;}", "");
    test("switch ('d') { case 'foo': foo();break; default: bar();break;}", "bar();");
    test("switch (NaN) { case NaN: a(); break; default: b(); break; }", "b();");
    test(
        "switch (0) { case NaN: foobar();break;case -0: foo();break; case 2: bar();break;}",
        "foo();",
    );
    test("let x = 1; switch ('x') { case 'x': let x = 2; break;}", "let x = 1; { let x = 2; }");
    test("switch (1) { case 2: var x=0;}", "var x;");
    test(
        "switch (b) { case 2: switch (a) { case 2: a();break;case 3: foo();break;}}",
        "if (b === 2) switch (a) { case 2: a();break;case 3: foo();}",
    );
    test("switch (b) { case 2: switch (a) { case 2: foo()}}", "b === 2 && a === 2 && foo();");

    test(
        "if (a) { b(); if (c) switch (d) { case 1: case 2: break; } c(); }",
        "a && (b(), c && d, c());",
    );
    test(
        "if (a) { if (c) switch (b) { case 2: switch (a) { case 2: foo()}}; b() }",
        "if (a) { if (c) switch (b) { case 2: a===2 && foo() } b() }",
    );
    // The unused read of `x` is dropped under the no-TDZ-violation assumption.
    test("function f(){ switch (0) { case x: break; } let x = 1; }", "function f(){ let x = 1; }");
    test_same("function f(){ switch (0) { case x: case y: } let x = 1; }"); // TDZ; function f() { x, y; let x = 1; }
}
