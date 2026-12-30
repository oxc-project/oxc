/// Statement Fusion
///
/// Tries to fuse all the statements in a block into a one statement by using COMMAs or statements.
///
/// <https://github.com/google/closure-compiler/blob/v20240609/src/com/google/javascript/jscomp/StatementFusion.java>
use oxc_span::SourceType;

use crate::{
    default_options, test, test_options, test_options_source_type, test_options_with_iterations,
    test_same, test_same_options, test_same_options_source_type, test_same_smallest, test_smallest,
};

#[test]
fn fold_block_with_statements() {
    test("a;b;c", "a,b,c");
    test("a();b();c();", "a(),b(),c()");
    test("a(),b();c(),d()", "a(),b(),c(),d()");
    test("a();b(),c(),d()", "a(),b(),c(),d()");
    test("a(),b(),c();d()", "a(),b(),c(),d()");
}

#[test]
fn fuse_across_hoisted_functions() {
    test_options_source_type(
        "function install() { strats.data = data; function mergeHook() {} hooks.forEach(hook => { strats[hook] = mergeHook }) }",
        "function install() { function mergeHook() {} strats.data = data, hooks.forEach(hook => { strats[hook] = mergeHook }) }",
        SourceType::script(),
        &default_options(),
    );
    test(
        "a(); function f() {} function g() {} b(); function h() {} c()",
        "function f() {} function g() {} function h() {} a(), b(), c()",
    );
    test("{ a(); function f() {} b() }", "{ function f() {} a(), b() }");
}

#[test]
fn keep_single_use_call_for_block_inlining() {
    test_smallest(
        "function init(ctor) { if (!ctor) throw error(); register(ctor) }
         export function make() { init(Ctor); function Ctor() {} use(Ctor); return Ctor }",
        "export function make() { if (!Ctor) throw error(); register(Ctor);
         function Ctor() {} return use(Ctor), Ctor }",
    );
}

#[test]
fn preserve_statement_fusion_barriers() {
    test_same_options_source_type(
        "{ before(); function f() {} after() }",
        SourceType::script(),
        &default_options(),
    );
    test_same_options_source_type(
        "switch (x) { case 1: before(); function f() {} after(); case 2: other() }",
        SourceType::script(),
        &default_options(),
    );
    test_same("a(); class C extends base() {} function f() {} b()");
    test_same("a(); function f() {}");
    let mut options = default_options();
    options.sequences = false;
    test_same_options("a(); function f() {} b()", &options);
}

#[test]
fn fold_block_into_if() {
    test("a;b;c;if(x){}", "a,b,c,x");
    test("a;b;c;if(x,y){}else{}", "a, b, c, x, y");
    test("a;b;c;if(x,y){}", "a, b, c, x, y");
    test("a;b;c;if(x,y,z){}", "a, b, c, x, y, z");
    test("a();if(a()){}a()", "a(), a(), a()");
}

#[test]
fn fold_block_return() {
    test("a;b;c;return x", "return a,b,c,x");
    test("a;b;c;return x+y", "return a,b,c,x+y");
    test("a();b();c();return x();a();b();c()", "return a(),b(),c(),x()");
}

#[test]
fn fold_block_throw() {
    test("a;b;c;throw x", "throw a,b,c,x");
    test("a;b;c;throw x+y", "throw a,b,c,x+y");
    test("a();b();c();throw x();a();b();c", "throw a(),b(),c(),x()");
}

#[test]
fn fold_switch() {
    test("a;b;c;switch(x){}", "a,b,c,x");
    test("a;b;c;switch(x){case a:b();case b:c()}", "switch(a,b,c,x){case a:b();case b:c()}");
}

#[test]
fn fuse_into_for_in1() {
    test("a;b;c;for(x in y){}", "for(x in a,b,c,y);");
}

#[test]
fn fuse_into_for_in2() {
    // this should not be compressed into `for (var x = a() in b(), [0])`
    // as the side effect order of `a()` and `b()` changes
    test_same("a();for(var x = b() in y);");
    test("a = 1; for(var x = 2 in y);", "for(var x = 2 in a = 1, y);");
    // this can be compressed because b() runs after a()
    test("a(); for (var { x = b() } in y);", "for (var { x = b() } in a(), y);");
}

#[test]
fn fuse_into_vanilla_for1() {
    test("a;b;c;for(;g;){}", "for(a,b,c;g;);");
    test("a;b;c;for(d;g;){}", "for(a,b,c,d;g;);");
    test("a;b;c;for(d,e;g;){}", "for(a,b,c,d,e;g;);");
    test_same("a();for(var x;g;);");
}

#[test]
fn fuse_into_vanilla_for2() {
    test("a;b;c;for(var d;g;){}", "a,b,c;for(var d;g;);");
    test("a;b;c;for(let d;g;){}", "a,b,c;for(let d;g;);");
    test("a;b;c;for(const d = 5;g;){}", "a,b,c;for(let d = 5;g;);");
}

#[test]
#[ignore = "TODO: Label statement fusion optimization not yet implemented"]
fn fuse_into_label() {
    test("a;b;c;label:for(x in y){}", "label:for(x in a,b,c,y);");
    test("a;b;c;label:for(;g;){}", "label:for(a,b,c;g;);");
    test("a;b;c;l1:l2:l3:for(;g;){}", "l1:l2:l3:for(a,b,c;g;);");
    test("a;b;c;label:while(true){}", "label:for(a,b,c;;);");
}

#[test]
fn fuse_into_block() {
    test("a;b;c;{d;e;f}", "a,b,c,d,e,f");
    // test(
    // "a;b; label: { if(q) break label; bar(); }",
    // "label: { if(a,b,q) break label; bar(); }",
    // );
    test("a;b;c;{var x;d;e;}", "a,b,c;var x;d,e;");
    test("a;b;c;label:{break label;d;e;}", "a,b,c");
}

#[test]
fn fuse_into_switch_cases() {
    test("switch (_) { case _: a; return b }", "if (_ === _) return a, b;");
}

#[test]
fn no_fuse_into_while() {
    test("a;b;c;while(x){}", "for(a,b,c;x;);");
}

#[test]
fn no_fuse_into_do() {
    test("a;b;c;do;while(x)", "a,b,c;do;while(x)");
}

#[test]
fn no_fuse_into_block() {
    // Never fuse a statement into a block that contains let/const/class declarations, or you risk
    // colliding variable names. (unless the AST is normalized).
    test("a; {b;}", "a,b");
    test("a; {b; var a = 1;}", "b; var a = 1;");
    test_same("a; { b; let a = 1; }");
    test("a; { b; const a = 1; }", "a; { b; let a = 1; }");
    test_same("a; { b; class a {} }");
    test_same("a; { b; function a() {} }");
    test("a; { b; const otherVariable = 1; }", "a; { b; let otherVariable = 1; }");

    // test(
    // "function f(a) { if (COND) { a; { b; let otherVariable = 1; } } }",
    // "function f(a) { if (COND) {  { a,b; let otherVariable = 1; } } }",
    // );
}

#[test]
fn no_global_scope_changes() {
    test_same("a,b,c");
}

#[test]
fn no_function_block_changes() {
    test_same("function foo() { a,b,c }");
}

#[test]
fn collapse_assignment_into_following_read() {
    test("function f(a) { a = g(); return a }", "function f(a) { return a = g() }");
    test("function f(a) { a += g(); return a }", "function f(a) { return a += g() }");
    test("function f(a) { a ||= g(); throw a }", "function f(a) { throw a ||= g() }");
    test("function f(a) { h(); a = g(); return a }", "function f(a) { return h(), a = g() }");
    test(
        "function f(a, b) { b = a, a = g(); return a }",
        "function f(a, b) { return b = a, a = g() }",
    );
    test(
        "function f(a) { a = g(); if (a) return a; h() }",
        "function f(a) { if (a = g()) return a; h() }",
    );
    test(
        "function f(a) { a = g(); switch (a) { case 1: h(); case 2: i() } }",
        "function f(a) { switch (a = g()) { case 1: h(); case 2: i() } }",
    );
    test(
        "function f(a) { a = g(); for (var b in a) h(b) }",
        "function f(a) { for (var b in a = g()) h(b) }",
    );
    test(
        "var a = 1; a = g(); switch (a) { case 1: h(); case 2: i() }",
        "var a = 1; switch (a = g()) { case 1: h(); case 2: i() }",
    );
    test_smallest(
        "export function f(hint) { var msg = ''; msg = g(hint); return msg }",
        "export function f(hint) { return g(hint) }",
    );

    test("function f(a) { a = g(); return a < 16 }", "function f(a) { return (a = g()) < 16 }");
    test("function f(a) { a = g(); h(); return a }", "function f(a) { return a = g(), h(), a }");
    test("function f(a, b) { a = g(); return b }", "function f(a, b) { return a = g(), b }");
    test("function f(a) { a.b = g(); return a.b }", "function f(a) { return a.b = g(), a.b }");
    test("function f(a) { a.b = g(); return a }", "function f(a) { return a.b = g(), a }");
    test("function f() { x = g(); return x }", "function f() { return x = g(), x }");
    test("x = function a() { a = g(); return a }", "x = function a() { return a = g(), a }");
    test_options_source_type(
        "var a = 1; a = g(); switch (a) { case 1: h(); case 2: i() }",
        "var a = 1; switch (a = g(), a) { case 1: h(); case 2: i() }",
        SourceType::script(),
        &default_options(),
    );
}

#[test]
fn collapse_assignment_during_fusion() {
    test_options_with_iterations(
        "function f(a) { g(); a = h(); return a < 16 }",
        "function f(a) { return g(), (a = h()) < 16 }",
        1,
        &default_options(),
    );
    test_options_with_iterations(
        "function f(a, b) { return b ?? (a = g(), b = a ? h() : i()) }",
        "function f(a, b) { return b ??= (a = g()) ? h() : i() }",
        1,
        &default_options(),
    );
    test_options_with_iterations(
        "function f(a) { g(); switch (a = h(), a < 16) { case !0: return 1; case !1: return 2 } }",
        "function f(a) { switch (g(), (a = h()) < 16) { case !0: return 1; case !1: return 2 } }",
        1,
        &default_options(),
    );
    test_options_with_iterations(
        "function f(a) { g(); throw a = h(), a < 16 }",
        "function f(a) { throw g(), (a = h()) < 16 }",
        1,
        &default_options(),
    );
    test_options_with_iterations(
        "function f(a) { var b; return b = g(), i(), a = h(), a < b }",
        "function f(a) { var b = g(); return i(), (a = h()) < b }",
        1,
        &default_options(),
    );
    test(
        "function f(a) { var b; return b = g(), a = h(), a < b }",
        "function f(a) { var b = g(); return (a = h()) < b }",
    );
    test(
        "function f(a) { var b = g(), c = (a = h(), a < b); use(b, c) }",
        "function f(a) { var b = g(), c = (a = h()) < b; use(b, c) }",
    );
}

#[test]
fn merge_adjacent_string_add_assignments() {
    test(
        "function f(path) { path += '-a'; path += '-b'; return path }",
        "function f(path) { return path += '-a-b' }",
    );
    test("function f(x) { return x += 'a', x += 'b' }", "function f(x) { return x += 'ab' }");
    test(
        "function f(path) { path += '-a'; path += '-b'; path += '-c'; return path }",
        "function f(path) { return path += '-a-b-c' }",
    );
    test(
        "function f(path) { path += `-a`; path += '-b'; return path }",
        "function f(path) { return path += '-a-b' }",
    );

    test_same("function f(x) { return x += 1, x += 2 }");
    test_same("function f(x) { return x += 1n, x += 2n }");
    test_same("function f(x) { return x += 1, x += 'b' }");
    test_same("function f(x, y) { return x += 'a', x += y }");
    test_same("function f(o) { return o.x += 'a', o.x += 'b' }");
    test_same("function f(x) { return x += 'a', x += 'b', eval('') }");
    test_same("const x = 'c'; export function f() { return x += 'a', x += 'b' }");
    test_same_options_source_type(
        "function f(x) { with (obj) return x += 'a', x += 'b' }",
        SourceType::script(),
        &default_options(),
    );
    test_options_source_type(
        "x += 'a'; x += 'b'",
        "x += 'a', x += 'b'",
        SourceType::script(),
        &default_options(),
    );
    let mut options = default_options();
    options.sequences = false;
    test_same_options("function f(x) { x += 'a'; x += 'b'; return x }", &options);
}

#[test]
fn minimize_issue_27205_sample() {
    test(
        "function f(is_mjs) { var path = 'file'; path += '-min'; path += '.'; if (is_mjs) { path += 'mjs'; } else { path += 'js'; } return console.log(path) }",
        "function f(is_mjs) { return console.log('file-min.' + (is_mjs ? 'mjs' : 'js')) }",
    );
}

#[test]
fn collapse_assignment_in_sequence() {
    test("function f(a) { return a = g(), a }", "function f(a) { return a = g() }");
    test("function f(a) { return (g(), a += h()), a }", "function f(a) { return g(), a += h() }");
    test(
        "function f(a) { return (g(), (h(), a = i())), a > 0 }",
        "function f(a) { return g(), h(), (a = i()) > 0 }",
    );
    test_smallest(
        "export function f(a, flag) { g(); append(); return a; function append() { if (flag) a += 1; a += h() } }",
        "export function f(a, flag) { return g(), flag && (a += 1), a += h() }",
    );
    test("function f(a) { return a = g(), !a }", "function f(a) { return !(a = g()) }");
    test("function f(a) { return a = g(), a && h() }", "function f(a) { return (a = g()) && h() }");
    test(
        "function f(a) { return a = g(), a ? h() : i() }",
        "function f(a) { return (a = g()) ? h() : i() }",
    );
    test("function f(a) { return a += g(), a > 0 }", "function f(a) { return (a += g()) > 0 }");
    test(
        "function f(a, b) { return a ||= g(), a === b }",
        "function f(a, b) { return (a ||= g()) === b }",
    );
    test(
        "function f(a) { a = a || 0; if (a === 0) return g(); h(); i(); return g() }",
        "function f(a) { return (a ||= 0) === 0 || (h(), i()), g() }",
    );
    test(
        "async function f(a) { return a = g(), await a }",
        "async function f(a) { return await (a = g()) }",
    );
    test("function* f(a) { return a = g(), yield a }", "function* f(a) { return yield (a = g()) }");
    test(
        "function f(a) { return a = g(), a && h(), a = i(), j(a), a++, !a }",
        "function f(a) { return (a = g()) && h(), a = i(), j(a), !++a }",
    );
    test_smallest(
        "export function f(a) { a = g(); return a < 16 }",
        "export function f(a) { return g() < 16 }",
    );
    test(
        "let a = 0; export function f() { return a = g(), a < 16 }",
        "let a = 0; export function f() { return (a = g()) < 16 }",
    );

    test_same("function f(a) { return a = g(), h() + a }");
    test_same("function f(a, b) { return a = g(), b && a }");
    test_same("function f(a, b) { return a = g(), b ? a : c }");
    test_same("function f(a) { return a = g(), delete a }");
    test_same("function f(a) { return a = g(), h(a) }");
    test_same("function f() { return x = g(), x < 16 }");
    test_same("x = function a() { return a = g(), a < 16 }");
    test_same("function f(a) { return a = eval(s), a < 16 }");
    test_same_options_source_type(
        "var a = 0; foo((a = g(), a < 16))",
        SourceType::script(),
        &default_options(),
    );
    test_same_options_source_type(
        "function f(a) { with (obj) return a = g(), a < 16 }",
        SourceType::script(),
        &default_options(),
    );

    let mut options = default_options();
    options.sequences = false;
    test_same_options("function f(a) { a = g(); return a < 16 }", &options);
    test_options(
        "function f(a) { return a = g(), a < 16 }",
        "function f(a) { return (a = g()) < 16 }",
        &options,
    );
}

#[test]
fn collapse_assignment_into_member_base() {
    test("function f(a) { return a = g(), a.x }", "function f(a) { return (a = g()).x }");
    test("function f(a) { return a = g(), a[key()] }", "function f(a) { return (a = g())[key()] }");
    test("function f(a) { return a = g(), a.x.y }", "function f(a) { return (a = g()).x.y }");
    test("function f(a) { return a = g(), a?.x }", "function f(a) { return (a = g())?.x }");
    test("function f(a) { return a = g(), a.x() }", "function f(a) { return (a = g()).x() }");
    test("function f(a) { return a = g(), a?.x() }", "function f(a) { return (a = g())?.x() }");
    test("function f(a) { return a = g(), a.x?.() }", "function f(a) { return (a = g()).x?.() }");
    test("function f(a) { return a = g(), (a?.x)() }", "function f(a) { return ((a = g())?.x)() }");
    test(
        "function f(a) { return a = g(), !a?.[key()].x(a) }",
        "function f(a) { return !(a = g())?.[key()].x(a) }",
    );
    test(
        "class C { #x; f(a) { return a = g(), a.#x } }",
        "class C { #x; f(a) { return (a = g()).#x } }",
    );
    test_options_with_iterations(
        "function f(a) { h(); a = g(); return a.x(a) }",
        "function f(a) { return h(), (a = g()).x(a) }",
        1,
        &default_options(),
    );
    test(
        "function f(a, b) { return a += g(), a.x(), b = h(), obj[b], a ||= i(), a?.y }",
        "function f(a, b) { return (a += g()).x(), b = h(), obj[b], (a ||= i())?.y }",
    );
    test(
        "function f() { var a; return a = g(), a.x(a) }",
        "function f() { var a = g(); return a.x(a) }",
    );
    test("let a = 0; use((a = g(), a.x))", "let a = 0; use((a = g()).x)");
    test_smallest(
        "export function f() { let a; a = g(); return a.x }",
        "export function f() { return g().x }",
    );
    test_smallest(
        "export function f(a) { a = g(); return a?.x(a) }",
        "export function f(a) { return (a = g())?.x(a) }",
    );
}

#[test]
fn collapse_assignment_into_computed_write_key() {
    test_smallest(
        "export function setProp(res, name, val) { name = camelize(val), res[name] = { type: null }; return name }",
        "export function setProp(res, name, val) { return res[name = camelize(val)] = { type: null }, name }",
    );
    test(
        "function f(key) { const obj = get(); key = g(); return obj[key] = h(key) }",
        "function f(key) { let obj = get(); return obj[key = g()] = h(key) }",
    );
    test(
        "function f(obj, key) { return key ??= g(), obj[key] += h() }",
        "function f(obj, key) { return obj[key ??= g()] += h() }",
    );
}

#[test]
fn keep_assignment_before_computed_write() {
    test_same("function f(obj) { return obj = g(), obj[obj] = h() }");
    test_same("function f(key) { return key ||= g(), obj[key] = h() }");
    test_same("function f(key) { return key = g(), get()[key] = h() }");
    test_same("function f(obj, key) { return key = g(), obj.data[key] = h() }");
    test_same("function f(obj, key) { return key = g(obj = other), obj[key] = h() }");
    test_same("function f(obj, key) { return key = g(() => obj = other), obj[key] = h() }");
    test_same("function f(obj, key) { return key = g(), obj[h(key)] = i() }");
    test_same("import { obj } from 'm'; function f(key) { return key = g(), obj[key] = h() }");
    test_same("async function f(key) { return key = await g(), obj[key] = h() } var obj = get()");
    test_same_options_source_type(
        "function f(obj, key) { return key = g(arguments), obj[key] = h() }",
        SourceType::script(),
        &default_options(),
    );
}

#[test]
fn keep_indirect_member_access() {
    test_same("function f(a) { return (a = g(), a.x)() }");
    test_same("function f(a) { return (a = g(), a?.x)() }");
    test_same("function f(a) { return (a = g(), a[key])?.() }");
    test_same("function f(a) { return (a = g(), a.x)`template` }");
    test_same("function f(a) { return (a = g(), a?.x)`template` }");
    test(
        "function f(a) { return delete (a = g(), a.x) }",
        "function f(a) { return (a = g()).x, !0 }",
    );
    test(
        "function f(a, b) { return (a = g(), b = a, b.x)() }",
        "function f(a, b) { return (b = a = g(), b.x)() }",
    );
    test(
        "function f(a) { return (h(), a = g(), a.x)() }",
        "function f(a) { return (h(), (a = g()).x)() }",
    );
}

#[test]
fn keep_unsupported_member_reads() {
    test_same("function f(a) { return a = g(), obj[a] }");
    test_same("function f(a) { return a = g(), a() }");
    test_same("function f(a) { return a = g(), a?.() }");
    test_same("function f(a) { return a = g(), a().x }");
    test_same("function f(a) { return a = g(), /* @__PURE__ */ a.x() }");
    test_smallest(
        "export function f(a) { return void (a = g(), /*#__PURE__*/ a.x()) }",
        "export function f(a) { g() }",
    );
    test_same("function f(a) { return a = g(), a.x = h() }");
    test_same("function f(a) { return a = g(), h() && a.x }");
    test_same("function f(a) { return a = g(), delete a.x }");
    test_same("function f(a) { return a++, a.x }");
    test_same("function f(a) { return a--, a?.x() }");
    test_same("function f(a) { return a = eval(s), a.x }");
    test_same_smallest("export function f() { let a = init(); return a = () => 1, a.name }");
    test_same_smallest(
        "export function f(b) { switch (b) { case 1: let a = init(); break; case 2: return a = g(), a.x } }",
    );
    test_same_options_source_type(
        "var a = 0; use((a = g(), a.x))",
        SourceType::script(),
        &default_options(),
    );
    let mut options = default_options();
    options.sequences = false;
    test_same_options("function f(a) { a = g(); return a.x }", &options);
    test_options(
        "function f(a) { return a = g(), a.x }",
        "function f(a) { return (a = g()).x }",
        &options,
    );
}

#[test]
fn collapse_assignment_into_local_copy() {
    test("function f(a, b) { return a = g(), b = a }", "function f(a, b) { return b = a = g() }");
    test(
        "function f(a, b) { return a = () => 1, b = a }",
        "function f(a, b) { return b = a = () => 1 }",
    );
    test_options_with_iterations(
        "function f(a, b, c) { a = g(); b = a; return c = b }",
        "function f(a, b, c) { return c = b = a = g() }",
        1,
        &default_options(),
    );
    test(
        "function f(a, b) { return a += g(), b = a, h(), a ||= i(), b = a, b < 16 }",
        "function f(a, b) { return b = a += g(), h(), (b = a ||= i()) < 16 }",
    );
    test(
        "function f(a, b) { return a = g(), b = a, a = h(), obj.x = a, a = i(), b = a }",
        "function f(a, b) { return b = a = g(), a = h(), obj.x = a, b = a = i() }",
    );
    test(
        "function f(b) { var a; return a = g(), b = a, [a,b] }",
        "function f(b) { var a = g(); return b = a, [a,b] }",
    );
    test("let a = 0, b = 0; use((a = g(), b = a))", "let a = 0, b = 0; use(b = a = g())");
    test_smallest(
        "export function f(a, b) { a = g(); b = a; return [a, b] }",
        "export function f(a, b) { return b = a = g(), [a, b] }",
    );
    test_smallest(
        "export function f(b) { var a = 0; return a = g(), b = a }",
        "export function f(b) { return g() }",
    );
}

#[test]
fn preserve_observable_copy_source_writes() {
    test_smallest(
        "export function f(b) { let a = init(); return a = () => 1, b = a, b.name }",
        "export function f(b) { let a = init(); return a = () => 1, a.name }",
    );
    test_smallest(
        "export function f(b) { var a = init(); return a = class { static x = this.name }, b = a, b.x }",
        "export function f(b) { var a = init(); return a = class { static x = this.name }, a.x }",
    );
    test_same_smallest(
        "export function f(b) { try { run() } catch (err) { return [b, err.name] } let a = init(); function run() { a = g(), b = a } return b }",
    );
    test_same_smallest(
        "export function f(b) { switch (b) { case 1: let a = init(); break; case 2: a = g(), b = a } return b }",
    );
    test_smallest(
        "export function f(a) { try { a = g(); b = a; let b } catch (err) { return [a, err.name] } }",
        "export function f(a) { try { b = a = g(); let b } catch (err) { return [a, err.name] } }",
    );
}

#[test]
fn keep_non_local_or_non_copy_assignments() {
    test_same("function f(a) { return a = g(), a = a }");
    test_same("function f(a, b) { return a = g(), b = a + 1 }");
    test_same("function f(a, b) { return a = g(), b += a }");
    test_same("function f(a, b) { return a = g(), b ||= a }");
    test_same("function f(a, b) { return a = g(), [b] = a }");
    test_same("function f(a, b) { return a++, b = a }");
    test_same("function f(a, b) { return a = g(), b = h(a) }");
    test_same("function f(a, b) { return a = g(), h(), b = a }");
    test_same("function f(a) { return a = g(), obj.x = a }");
    test_same("function f(a) { return a = g(), obj[h()] = a }");
    test_same("function f(a) { return a = g(), x = a }");
    test_same("function f(b) { return x = g(), b = x }");
    test_same("function f(a) { const b = h(); return a = g(), b = a }");
    test_same("function f(b) { const a = h(); return a = g(), b = a }");
    test_same("import { b } from 'm'; function f(a) { return a = g(), b = a }");
    test_same("import { a } from 'm'; function f(b) { return a = g(), b = a }");
    test_same("x = function b(a) { return a = g(), b = a }");
    test_same("function f(a, b) { return a = eval(s), b = a }");
    test_same_options_source_type(
        "var b = 0; function f(a) { return a = g(), b = a }",
        SourceType::script(),
        &default_options(),
    );
    test_same_options_source_type(
        "function f(b) { with (obj) { let a = 0; return a = g(), b = a } }",
        SourceType::script(),
        &default_options(),
    );

    let mut options = default_options();
    options.sequences = false;
    test_same_options("function f(a, b) { a = g(); return b = a }", &options);
    test_options(
        "function f(a, b) { return a = g(), b = a }",
        "function f(a, b) { return b = a = g() }",
        &options,
    );
}

#[test]
fn limit_local_copy_chain_depth() {
    let mut names = (0..65).map(|index| format!("a{index}")).collect::<Vec<_>>();
    let function = format!("function f({})", names.join(","));
    let copies = (1..65).map(|index| format!("a{index}=a{}", index - 1)).collect::<Vec<_>>();
    names[..32].reverse();
    names[32..64].reverse();
    let first = names[..32].join("=");
    let second = names[32..64].join("=");
    let expected = format!("{function} {{ return {first}=g(),{second}=a31,a64=a63 }}");
    test(&format!("{function} {{ return a0=g(),{} }}", copies.join(",")), &expected);
    test(&format!("{function} {{ a0=g();{};return a64=a63 }}", copies[..63].join(";")), &expected);
}

#[test]
fn chain_equal_primitives() {
    for value in ["0", "-0", "-42", "0.5", "null", "!0", "!1", "'hello'", "12n", "-12n", "void 0"] {
        test(
            &format!("function f(a,b,c) {{ return a={value},b={value},c={value},[a,b,c] }}"),
            &format!("function f(a,b,c) {{ return c=b=a={value},[a,b,c] }}"),
        );
    }
    test_options_with_iterations(
        "function f(a,b,c) { a = false; b = false; return c = false }",
        "function f(a,b,c) { return c = b = a = !1 }",
        1,
        &default_options(),
    );
    test(
        r"function f(a,b) { return a = '\x61', b = 'a', g(), a = '\uD800', b = '\uD800' }",
        r"function f(a,b) { return b = a = 'a', g(), b = a = '\uD800' }",
    );
    test(
        "function f(a,b,c,d) { return b = a = 3, c = 3, d = c, g(), a = 4, b = 4 }",
        "function f(a,b,c,d) { return d = c = b = a = 3, g(), b = a = 4 }",
    );
    test(
        "function f(b) { var a; return a = 0, b = 0 }",
        "function f(b) { var a = 0; return b = 0 }",
    );
    test_smallest(
        "export function f(a,b) { a = true; b = true; return [a,b] }",
        "export function f(a,b) { return b = a = !0, [a,b] }",
    );
    test_smallest(
        "export function f(a) { try { a = 0; b = 0; let b } catch (err) { return [a, err.name] } }",
        "export function f(a) { try { b = a = 0; let b } catch (err) { return [a, err.name] } }",
    );
    test("let a, b; use((a = 0, b = 0))", "let a, b; use(b = a = 0)");
    let mut options = default_options();
    options.sequences = false;
    test_same_options("function f(a,b) { a = 0; return b = 0 }", &options);
    test_options(
        "function f(a,b) { return a = 0, b = 0 }",
        "function f(a,b) { return b = a = 0 }",
        &options,
    );
}

#[test]
fn keep_distinct_or_observable_primitives() {
    for value in ["{}", "[]", "/foo/", "() => 1", "g()", "obj.x", "void g()", "!g()", "+obj"] {
        test_same(&format!("function f(a,b) {{ return a={value},b={value},[a,b] }}"));
    }
    test_same("function f(a,b) { return a = 0, b = -0, a = 1, b = 1n, a = !0, b = 1 }");
    test_same(r"function f(a,b) { return a = '\uD800', b = '\uFFFD' }");
    test_same("function f(a,b) { return a += 2, b = 2, a ||= 2, b = 2, a += 2 }");
    test_same("function f(a,b) { return a = 0, g(), b = 0, obj.x = 0, a = 0 }");
    test_same("function f(a,b) { return a = obj.x = 0, b = 0 }");
    test_same("function f(a,b) { return b = a = 0, a = 0 }");
    test_same("function f(a,b) { return a = 0, a = 0, b = 1, x = 1 }");
    test_same("function f(a) { const b = g(); return a = 0, b = 0 }");
    test_same("function f(a,b) { return eval(s), a = 0, b = 0 }");
    test_same_options_source_type(
        "var a, b; use((a = 0, b = 0))",
        SourceType::script(),
        &default_options(),
    );
    test_same_options_source_type(
        "function f(a,b) { with (obj) return a = 0, b = 0 }",
        SourceType::script(),
        &default_options(),
    );
}

#[test]
fn limit_equal_primitive_chain_depth() {
    check_equal_chain_depth("0");
}

#[test]
fn limit_equal_local_chain_depth() {
    check_equal_chain_depth("value");
}

fn check_equal_chain_depth(value: &str) {
    let names = (0..65).map(|index| format!("a{index}")).collect::<Vec<_>>();
    let function = format!("function f(value,{})", names.join(","));
    let writes = names.iter().map(|name| format!("{name}={value}")).collect::<Vec<_>>();
    let chains = names
        .chunks(32)
        .map(|chunk| {
            let targets = chunk.iter().rev().cloned().collect::<Vec<_>>().join("=");
            format!("{targets}={value}")
        })
        .collect::<Vec<_>>();
    let expected = format!("{function} {{ return {} }}", chains.join(","));
    test(&format!("{function} {{ return {} }}", writes.join(",")), &expected);
    test(&format!("{function} {{ {}; return a64={value} }}", writes[..64].join(";")), &expected);
}

#[test]
fn chain_equal_local_reads() {
    test_smallest(
        "export let x, y; export function setVars(value) { x = value; y = value; }",
        "export let x, y; export function setVars(value) { y = x = value; }",
    );
    test_same_smallest("export let x, y; export function copy(value) { x = value, y = x }");
    test_same_smallest("export let x, y; export function setVars(a, b) { x = a, y = b }");
    test_options_with_iterations(
        "function f(a,b,c,x) { a = x; b = x; return c = x }",
        "function f(a,b,c,x) { return c = b = a = x }",
        1,
        &default_options(),
    );
    test(
        "function f(a,b,c,x) { return a = x, b = a, c = x, g(), a = x, b = x }",
        "function f(a,b,c,x) { return c = b = a = x, g(), b = a = x }",
    );
    test(
        "function f(a,b) { let x = init(); return a = x, b = x, x++, a = x, b = x }",
        "function f(a,b) { let x = init(); return b = a = x, x++, b = a = x }",
    );
    test(
        "function f(b,x) { var a; return a = x, b = x }",
        "function f(b,x) { var a = x; return b = x }",
    );
    test(
        "let x = init(); function f(a,b) { return a = x, b = x }",
        "let x = init(); function f(a,b) { return b = a = x }",
    );
    test_smallest(
        "export function f(a,b,x) { a = x; b = x; return [a,b] }",
        "export function f(a,b,x) { return b = a = x, [a,b] }",
    );
    test_smallest(
        "export function f(a,b) { const x = load(); return a = x, b = x, [a,b] }",
        "export function f(a,b) { return b = a = load(), [a,b] }",
    );
    test_smallest(
        "export function f(a,b) { const value = () => 7; return a = value, b = value, [a.name,b.name] }",
        "export function f(a,b) { let value = () => 7; return b = a = value, [a.name,b.name] }",
    );
    test_smallest(
        "export function f(a,b) { const value = class { static val = this.name }; return a = value, b = value, [a.val,b.val] }",
        "export function f(a,b) { let value = class { static val = this.name }; return b = a = value, [a.val,b.val] }",
    );
    test_smallest(
        "export function f(a,x) { try { a = x; b = x; let b } catch (err) { return [a, err.name] } }",
        "export function f(a,x) { try { b = a = x; let b } catch (err) { return [a, err.name] } }",
    );
    let mut options = default_options();
    options.sequences = false;
    test_same_options("function f(a,b,x) { a = x; return b = x }", &options);
    test_options(
        "function f(a,b,x) { return a = x, b = x }",
        "function f(a,b,x) { return b = a = x }",
        &options,
    );
}

#[test]
fn keep_unstable_or_non_local_reads() {
    test_same("function f(a,b) { return a = globalValue, b = globalValue }");
    test_same("import { x } from 'm'; function f(a,b) { return a = x, b = x }");
    test_same("f = function x(a,b) { return a = x, b = x }");
    test_same("function f(a,b,x,y) { return a = x, b = y }");
    test_same("function f(a,b,x) { return a = x, g(), b = x }");
    test_same("function f(a,b,x) { return a = x, x++, b = x }");
    test(
        "function f(a,b,x) { return a = x, x = load(), b = x }",
        "function f(a,b,x) { return a = x, b = x = load() }",
    );
    test_same("function f(a,b,x) { return obj.a = x, b = x, a = obj.x, b = obj.x }");
    test_same("function f(a,b,x) { return a = obj.x = x, b = x }");
    test_same("function f(a,b,x) { return a = x = x, b = x }");
    test_same("function f(a,b,x) { return a = x, x = x }");
    test_same("function f(a,b,x) { return a += x, b = x, a ||= x }");
    test_same("function f(a,b,x) { return eval(s), a = x, b = x }");
    test_same_options_source_type(
        "var x = init(); function f(a,b) { return a = x, b = x }",
        SourceType::script(),
        &default_options(),
    );
    test_same_options_source_type(
        "function f(x) { with (obj) { let a = 0, b = 0; return a = x, b = x } }",
        SourceType::script(),
        &default_options(),
    );
}

#[test]
fn collapse_update_into_following_read() {
    test_smallest("export function f(a) { return a++, a }", "export function f(a) { return ++a }");
    test_same("function f(a) { return a.x++, a.x }");
    test_same("function f() { return x++, x }");
    test("function f(a) { return a--, a }", "function f(a) { return --a }");
    test("function f(a) { return ++a, a }", "function f(a) { return ++a }");
    test("function f(a) { return a++, a, a }", "function f(a) { return ++a }");
    test("function f(a) { return a++, a++, a }", "function f(a) { return a++, ++a }");
    test("function f(a, b) { return a++, b++, a, b }", "function f(a, b) { return a++, ++b }");
    test("function f(a) { return a++, !a }", "function f(a) { return !++a }");
    test("function f(a) { return a--, -a }", "function f(a) { return - --a }");
    test("function f(a) { return a++, +a }", "function f(a) { return + ++a }");
    test("function f(a) { return a--, typeof a }", "function f(a) { return typeof --a }");
    test("function f(a) { return a--, a ** 2 }", "function f(a) { return --a ** 2 }");
    test("function f(a) { return a--, a === 0 }", "function f(a) { return --a === 0 }");
    test("function f(a) { return a--, 0 === a }", "function f(a) { return --a === 0 }");
    test("function f(a) { return a--, a ? g() : h() }", "function f(a) { return --a ? g() : h() }");
    test("function f(a) { return a--, a && g() }", "function f(a) { return --a && g() }");
    test("function f(a) { a--; if (a === 0) g() }", "function f(a) { --a === 0 && g() }");
    test(
        "function f(n) { n++; if (n > 1) { a(); return n; } b(); return n; }",
        "function f(n) { return ++n > 1 ? a() : b(), n }",
    );
    test(
        "function f(a) { return g(), a--, a === 0 && h(), k() }",
        "function f(a) { return g(), --a === 0 && h(), k() }",
    );
    test(
        "function f(a) { return a++, a && g(), a++, a && h(), k() }",
        "function f(a) { return ++a && g(), ++a && h(), k() }",
    );
    test("async function f(a) { return a--, await a }", "async function f(a) { return await --a }");
    test("function* f(a) { return a--, yield a }", "function* f(a) { return yield --a }");
    test("function f(a) { return (a--, a)() }", "function f(a) { return (--a)() }");
    test("function f(a) { return new (a--, a)() }", "function f(a) { return new (--a)() }");
    test(
        "let a = 0; export function f() { return a--, a === 0 }",
        "let a = 0; export function f() { return --a === 0 }",
    );

    test_same("function f(a) { return a--, g() === a }");
    test_same("function f(a, b) { return a--, b + a }");
    test_same("function f(a) { return a--, a.b }");
    test_same("function f(a) { return a--, a-- }");
    test_same("function f(a) { return a--, delete a }");
    test_same("x = function a() { return a--, a === 0 }");
    test_options_source_type(
        "var a = 0; foo((a--, a === 0))",
        "var a = 0; foo((a--, a === 0))",
        SourceType::script(),
        &default_options(),
    );
}

/// <https://github.com/oxc-project/oxc/issues/27463>: JavaScriptCore rejects an `in` inside
/// an arrow's block body in a `for` init, so codegen wraps arrows there.
#[test]
fn fold_arrow_into_for_init() {
    let output = crate::run(
        "globalThis.f = () => { if ('a' in globalThis) return 1; }; for (;;) break;",
        SourceType::mjs(),
        Some(default_options()),
    );
    assert_eq!(
        output,
        "for (globalThis.f = (() => {\n\tif ('a' in globalThis) return 1;\n});;) break;\n"
    );
}
