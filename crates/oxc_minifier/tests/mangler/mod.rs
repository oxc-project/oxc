use std::fmt::Write;

use oxc_allocator::Allocator;
use oxc_codegen::Codegen;
use oxc_mangler::{MangleOptions, MangleOptionsKeepNames, Mangler};
use oxc_parser::Source;
use oxc_semantic::{SemanticBuilder, SymbolId};
use oxc_span::SourceType;
use oxc_syntax::reference::ReferenceId;
use rustc_hash::FxHashMap;

mod property_mangler;

fn mangle_with_source_type(
    source_text: &str,
    options: &MangleOptions,
    source_type: SourceType,
) -> String {
    let allocator = Allocator::default();
    let ret = Source::from_str(source_text, source_type, &allocator).parse();
    assert!(ret.diagnostics.is_empty(), "Parser errors: {:?}", ret.diagnostics);
    let program = ret.program;
    let mangler_return = Mangler::new().with_options(options.clone()).build(&program);
    Codegen::new()
        .with_scoping(Some(mangler_return.scoping))
        .with_private_member_mappings(Some(mangler_return.class_private_mappings))
        .build(&program)
        .code
}

fn mangle(source_text: &str, options: &MangleOptions) -> String {
    mangle_with_source_type(source_text, options, SourceType::mjs().with_unambiguous(true))
}

fn mangle_script(source_text: &str, options: &MangleOptions) -> String {
    mangle_with_source_type(source_text, options, SourceType::script())
}

fn test(source_text: &str, expected: &str, options: &MangleOptions) {
    let mangled = mangle(source_text, options);
    let expected = {
        let allocator = Allocator::default();
        let source_type = SourceType::mjs().with_unambiguous(true);
        let ret = Source::from_str(expected, source_type, &allocator).parse();
        assert!(ret.diagnostics.is_empty(), "Parser errors: {:?}", ret.diagnostics);
        Codegen::new().build(&ret.program).code
    };
    assert_eq!(
        mangled, expected,
        "\nfor source\n{source_text}\nexpect\n{expected}\ngot\n{mangled}"
    );
}

#[test]
fn direct_eval() {
    let options = MangleOptions::default();

    // Symbols in scopes with direct eval should NOT be mangled
    let source_text = "function foo() { let NO_MANGLE; eval('') }";
    let mangled = mangle(source_text, &options);
    assert_eq!(mangled, "function foo() {\n\tlet NO_MANGLE;\n\teval(\"\");\n}\n");

    // Nested direct eval: parent scope also should not mangle
    let source_text = "function foo() { let NO_MANGLE; function bar() { eval('') } }";
    let mangled = mangle(source_text, &options);
    assert_eq!(
        mangled,
        "function foo() {\n\tlet NO_MANGLE;\n\tfunction bar() {\n\t\teval(\"\");\n\t}\n}\n"
    );

    // Sibling scope without direct eval should be mangled
    let source_text =
        "function foo() { let NO_MANGLE; eval('') } function bar() { let SHOULD_MANGLE; }";
    let mangled = mangle(source_text, &options);
    // SHOULD_MANGLE gets mangled (to some short name), NO_MANGLE stays as is
    assert!(mangled.contains("NO_MANGLE"));
    assert!(!mangled.contains("SHOULD_MANGLE"));

    // Child function scope without direct eval CAN be mangled (eval in parent cannot access child function locals)
    let source_text = "function foo() { eval(''); function bar() { let CAN_MANGLE; } }";
    let mangled = mangle(source_text, &options);
    assert!(!mangled.contains("CAN_MANGLE"));

    // Indirect eval should still allow mangling
    let source_text = "function foo() { let SHOULD_MANGLE; (0, eval)('') }";
    let mangled = mangle(source_text, &options);
    assert!(!mangled.contains("SHOULD_MANGLE"));

    test(
        r#"var e = () => {}; var foo = (bar) => e(bar); var pt = (() => { eval("") })();"#,
        r#"var e = () => {}; var foo = (t) => e(t); var pt = (() => { eval(""); })();"#,
        &MangleOptions::default(),
    );

    test(
        r#"var e = () => {}; var foo = (bar) => e(bar); var pt = (() => { eval("") })();"#,
        r#"var e = () => {}; var foo = (t) => e(t); var pt = (() => { eval(""); })();"#,
        &MangleOptions { top_level: Some(true), ..MangleOptions::default() },
    );

    test(
        r"function outer() { let e = 1; eval(''); function inner() { let longNameToMangle = 2; console.log(e); } }",
        r#"function outer() { let e = 1; eval(""); function inner() { let t = 2; console.log(e); } }"#,
        &MangleOptions::default(),
    );

    test(
        r"function evalScope() { let x = 1; eval(''); } function siblingScope() { let longName = 2; console.log(longName); }",
        r#"function evalScope() {let x = 1; eval(""); } function siblingScope() { let e = 2; console.log(e); }"#,
        &MangleOptions::default(),
    );
}

#[test]
fn mangler() {
    let cases = [
        "function foo(a) {a}",
        "function foo(a) { let _ = { x } }",
        "function foo(a) { let { x } = y }",
        "var x; function foo(a) { ({ x } = y) }",
        "import { x } from 's'; export { x }",
        "Object.defineProperty(exports, '__esModule', { value: true })",
        "var exports = {}; Object.defineProperty(exports, '__esModule', { value: true })",
        "function _(exports) { Object.defineProperty(exports, '__esModule', { value: true }) }",
        "function _() { console.log(arguments) }",
        "function foo(foo_a, foo_b, foo_c) {}; function bar(bar_a, bar_b, bar_c) {}", // foo_a and bar_a can be reused
        "function _() { function foo() { var x; foo; } }", // x should not use the same name with foo
        "function _() { var x; function foo() { var y; function bar() { x } } }", // y should not shadow x
        "function _() { function x(a) {} }",                                      // a can shadow x
        "function _() { function x(a) { x } }", // a should not shadow x
        "function _() { var x; { var y }}",     // y should not shadow x
        "function _() { var x; { let y }}",     // y can shadow x
        "function _() { let x; { let y }}",     // y can shadow x
        "function _() { var x; { const y = 1 }}", // y can shadow x
        "function _() { let x; { const y = 1 }}", // y can shadow x
        "function _() { var x; { class Y{} }}", // Y can shadow x
        "function _() { let x; { class Y{} }}", // Y can shadow x
        "function _() { var x; try { throw 0 } catch (e) { e } }", // e can shadow x
        "function _() { var x; try { throw 0 } catch (e) { var e } }", // e can shadow x (not implemented)
        "function _() { var x; try { throw 0 } catch { var e } }",     // e should not shadow x
        "function _() { var y; try { throw 0 } catch (y) { var y = 2; () => { let w; y } } }", // w should not shadow the catch y
        "function _() { var x; var y; }", // x and y should have different names
        "function _() { var x; let y; }", // x and y should have different names
        "function _() { { var x; var y; } }", // x and y should have different names
        "function _() { { var x; let y; } }", // x and y should have different names
        "function _() { let a; { let b; { let c; { let d; var x; } } } }",
        "function _() { let a; { let b; { let c; { console.log(a); let d; var x; } } } }",
        "function _() {
          if (bar) var a = 0;
          else {
            let b = 0;
            var a = 1;
          }
        }", // a and b should have different names
    ];
    let top_level_cases = [
        "function foo(a) {a}",
        "export function foo() {}; foo()",
        "export default function foo() {}; foo()",
        "export const foo = 1; foo",
        "const foo = 1; foo; export { foo }",
    ];
    let keep_name_cases = [
        "function _() { function foo() { var x } }",
        "function _() { var foo = function() { var x } }",
        "function _() { var foo = () => { var x } }",
        "function _() { class Foo { foo() { var x } } }",
        "function _() { var Foo = class { foo() { var x } } }",
        "function _() { var foo; try {} catch (foo) { var foo = function() {} } }",
        // A redeclaration, not the first declaration, sets the name.
        "function _() { var foo; var foo = function() { var x } }",
        "function _() { var foo = 1; var foo = () => { var x } }",
        "function _() { var Foo; var Foo = class { foo() { var x } } }",
        "function _(foo) { var foo = function() { var x } }",
        "function _() { var foo; function foo() { var x } }",
        "function _(foo) { function foo() { var x } }",
    ];

    let mut snapshot = String::new();
    cases.into_iter().fold(&mut snapshot, |w, case| {
        let options = MangleOptions::default();
        write!(w, "{case}\n{}\n", mangle(case, &options)).unwrap();
        w
    });
    top_level_cases.into_iter().fold(&mut snapshot, |w, case| {
        let options = MangleOptions { top_level: Some(true), ..MangleOptions::default() };
        write!(w, "{case}\n{}\n", mangle(case, &options)).unwrap();
        w
    });
    keep_name_cases.into_iter().fold(&mut snapshot, |w, case| {
        let options = MangleOptions {
            keep_names: MangleOptionsKeepNames::all_true(),
            ..MangleOptions::default()
        };
        write!(w, "{case}\n{}\n", mangle(case, &options)).unwrap();
        w
    });

    insta::with_settings!({ prepend_module_to_snapshot => false, omit_expression => true }, {
        insta::assert_snapshot!("mangler", snapshot);
    });
}

#[test]
fn private_member_mangling() {
    let cases = [
        "class Foo { #privateField = 1; method() { return this.#privateField; } }",
        "class Foo { #a = 1; #b = 2; method() { return this.#a + this.#b; } }",
        "class Foo { #method() { return 1; } publicMethod() { return this.#method(); } }",
        "class Foo { #field; #method() { return this.#field; } get() { return this.#method(); } }",
        "class Foo { #x; check() { return #x in this; } }",
        "class Outer { get #x() {} set #x(value) {} #longName; nested() { return class { #nestedName; }; } }",
        "class Outer { get #x() {} #longName; nested() { return class { #nestedName; }; } }",
        "class Outer { set #x(value) {} #longName; nested() { return class { #nestedName; }; } }",
        // Nested classes
        "class Outer { #outerField = 1; inner() { return class Inner { #innerField = 2; get() { return this.#innerField; } }; } }",
        "class Outer { #shared = 1; getInner() { let self = this; return class { method() { return self.#shared; } }; } }",
        "class Outer { #shared = 1; getInner() { return class { #shared = 2; method() { return this.#shared; } }; } }",
        // Private names in a class heritage expression resolve in the enclosing class scope.
        "class HasOuterBrand {} class MissingOuterBrand {} class Outer { #x; create(o) { return class Inner extends (#x in o ? HasOuterBrand : MissingOuterBrand) { #x; }; } }",
        // Classes in a heritage expression receive their private-member mappings before the
        // outer class, matching semantic traversal order.
        "class Outer extends (class Inner { #a; #e; }) { #a; }",
        // Mixed public and private
        "class Foo { publicField = 1; #privateField = 2; getSum() { return this.publicField + this.#privateField; } }",
        // Test same names across different classes should reuse mangled names
        "class A { #field = 1; #method() { return this.#field; } } class B { #field = 2; #method() { return this.#field; } }",
        "class A { #field = 1; #method() { return this.#field; } } class B { #field2 = 2; #method2() { return this.#field2; } }",
        "class Outer { #shared = 1; #getInner() { return class { #method() { return this.#shared; } }; } }",
    ];

    let mut snapshot = String::new();
    cases.into_iter().fold(&mut snapshot, |w, case| {
        let options = MangleOptions::default();
        write!(w, "{case}\n{}\n", mangle(case, &options)).unwrap();
        w
    });

    insta::with_settings!({ prepend_module_to_snapshot => false, omit_expression => true }, {
        insta::assert_snapshot!("private_member_mangling", snapshot);
    });
}

#[test]
fn private_member_mangling_debug() {
    test(
        "class C { #field = 1; get() { return this.#field; } }",
        "class C { #slot_0 = 1; get() { return this.#slot_0; } }",
        &MangleOptions { debug: true, ..MangleOptions::default() },
    );
}

/// A named function expression whose name is shadowed by a same-named declaration in its
/// body must receive the same mangled name as the shadowing symbol; otherwise the emitted
/// fn-expr name collides with whichever unrelated outer-scope variable happens to own slot 0.
#[test]
fn function_expression_name_shadowed() {
    let options = MangleOptions::default();

    // `var` shadow.
    test(
        "function _() { var x; var f = function foo() { var foo = x; } }",
        "function _() { var e; var t = function t() { var t = e; } }",
        &options,
    );

    // Parameter shadow.
    test(
        "function _() { var x; (function foo(foo) { foo + x })() }",
        "function _() { var e; (function t(t) { t + e; })(); }",
        &options,
    );

    // `var` inside an `else` block — still hoists through the block scope to the fn-expr scope.
    test(
        "function _() { var x; var f = function foo() { if (x) {} else { var foo = x; } } }",
        "function _() { var e; var t = function t() { if (e) {} else { var t = e; } } }",
        &options,
    );
}

/// Re-mangling a mangled output must be a fixed point.
#[test]
fn shadowed_fn_expr_mangle_is_idempotent() {
    let options = MangleOptions::default();

    let cases = [
        // Basic `var` shadow (sanity).
        "function _() { var x; var f = function foo() { var foo = x; } }",
        // Two shadowed fn-exprs in the same scope — unique coverage beyond `_shadowed` test.
        "
        (function() {
            var a = 1;
            var b = function foo() { var foo = a; };
            var c = function bar() { var bar = a; };
        })();
        ",
    ];

    for case in cases {
        let pass1 = mangle(case, &options);
        let pass2 = mangle(&pass1, &options);
        assert_eq!(
            pass1, pass2,
            "\nIdempotency failure for:\n{case}\nPass 1:\n{pass1}\nPass 2:\n{pass2}"
        );
    }
}

/// Destructured bindings in `export const/let/var` define the module's export names —
/// they must never be renamed (`export const { find } = x` exports `find`; renaming the
/// binding renames the export). Surfaced by monitor-oxc: mangled `css-tree` lost its
/// `find` export and broke `import { find } from "css-tree"` at runtime.
#[test]
fn destructured_exports_keep_names() {
    let options = MangleOptions::default();

    test(
        "import syntax from 's';
         export const { tokenize, parse, find } = syntax;",
        "import e from 's';
         export const { tokenize, parse, find } = e;",
        &options,
    );

    test(
        "import syntax from 's';
         export const [first, second, ...rest] = syntax;",
        "import e from 's';
         export const [first, second, ...rest] = e;",
        &options,
    );

    // Renamed destructuring and nested patterns: only the bound names are exported.
    test(
        "import syntax from 's';
         export const { a: renamed, b: { nested = 1 } } = syntax;",
        "import e from 's';
         export const { a: renamed, b: { nested = 1 } } = e;",
        &options,
    );
}

#[test]
fn two_character_names_skip_reserved_and_global_bindings() {
    // Skip the single letters and the first group of 12 pairs. The first
    // candidate with the next suffix, `et`, is already used by a global.
    let options = MangleOptions {
        reserved: (0..66).map(|n| oxc_mangler::base54(n).as_str().into()).collect(),
        ..MangleOptions::default()
    };
    test("function f(value) { return et(value); }", "function f(tt) { return et(tt); }", &options);
}

/// With `reserved: ["exports", "module"]`, those bindings keep their names. Node's
/// cjs-module-lexer detects a CommonJS module's named exports by lexically scanning
/// for `exports.<name> =` / `module.exports` token patterns — it does no scope
/// analysis. UMD bundles bind `exports` / `module` as wrapper-function parameters
/// (e.g. `async`'s `factory(exports)`); renaming the parameter erases every named
/// export, breaking `import { queue } from "async"` at runtime in Node. `reserved` is
/// empty by default, matching esbuild / terser / swc, which also rename these.
#[test]
fn reserved_names() {
    let options = MangleOptions {
        reserved: ["exports", "module"].into_iter().map(Into::into).collect(),
        ..MangleOptions::default()
    };

    // UMD factory parameter named `exports`.
    test(
        "(function (global, factory) {
             typeof exports === 'object' && typeof module !== 'undefined'
                 ? factory(exports)
                 : factory((global.lib = {}));
         })(this, function (exports) {
             function queue(worker) { return worker; }
             exports.queue = queue;
         });",
        "(function (e, t) {
             typeof exports === 'object' && typeof module !== 'undefined'
                 ? t(exports)
                 : t((e.lib = {}));
         })(this, function (exports) {
             function e(e) { return e; }
             exports.queue = e;
         });",
        &options,
    );

    // CommonJS wrapper parameters named `module` and `exports`.
    test(
        "(function (module, exports) {
             function helper(value) { return value; }
             module.exports.helper = helper;
             exports.other = helper;
         })(m, m.exports);",
        "(function (module, exports) {
             function e(e) { return e; }
             module.exports.helper = e;
             exports.other = e;
         })(m, m.exports);",
        &options,
    );

    // Off by default: `exports` is renamed like any other binding (matching
    // esbuild / terser / swc), trading Node named-import detection for size.
    test(
        "(function (factory) { factory(exports); })(function (exports) {
             function queue(worker) { return worker; }
             exports.queue = queue;
         });",
        "(function (e) { e(exports); })(function (e) {
             function t(e) { return e; }
             e.queue = t;
         });",
        &MangleOptions::default(),
    );
}

/// A top-level `var exports` / `var require` in a CommonJS file redeclares the
/// module wrapper's parameter, so renaming it breaks the module.
#[test]
fn commonjs_wrapper_names() {
    let mangle_cjs = |source_text: &str| {
        mangle_with_source_type(source_text, &MangleOptions::default(), SourceType::cjs())
    };

    let code =
        mangle_cjs("var exports = exports || {}; exports.a = 1; console.log(module.exports);");
    assert!(code.contains("var exports = exports || {}"), "{code}");
    assert!(code.contains("exports.a = 1"), "{code}");

    let code = mangle_cjs("var require; console.log(typeof require);");
    assert!(code.contains("var require;"), "{code}");

    let code = mangle_cjs(
        "var module, __filename, __dirname, other; use(module, __filename, __dirname, other);",
    );
    assert!(code.contains("var module, __filename, __dirname, e;"), "{code}");

    // Nested bindings with these names are not the wrapper's and are still mangled.
    let code = mangle_cjs("function f() { var exports = 1; return exports; } use(f);");
    assert!(!code.contains("exports"), "{code}");

    // ES modules are unaffected.
    test(
        "var exports = 1; use(exports); export {};",
        "var e = 1; use(e); export {};",
        &MangleOptions::default(),
    );
}

#[test]
fn prefer_short_import_names_without_reusing_them() {
    let options = MangleOptions::default();
    test(
        "import { t as first, n as second, e as third } from 'mod'; use(first, second, third)",
        "import { t, n, e } from 'mod'; use(t, n, e)",
        &options,
    );
    test(
        "import { t as first } from 'one'; import { t as second } from 'two'; use(first, second)",
        "import { t } from 'one'; import { t as e } from 'two'; use(t, e)",
        &options,
    );
    test(
        "import { t as first } from 'mod'; let second = first; use(t, second)",
        "import { t as e } from 'mod'; let n = e; use(t, n)",
        &options,
    );
    test(
        "import { t as first } from 'mod'; function second(param) { return param } use(first, second)",
        "import { t } from 'mod'; function e(t) { return t } use(t, e)",
        &options,
    );
    test(
        "function first(param) { return first(param) } import { e as second } from 'mod'; use(first, second)",
        "function t(e) { return t(e) } import { e } from 'mod'; use(t, e)",
        &options,
    );
    test(
        "import { t as first } from 'mod'; function second(param) { return first + param } use(second)",
        "import { t } from 'mod'; function e(e) { return t + e } use(e)",
        &options,
    );
    test(
        "import { te as first } from 'mod'; let second = first; use(first, second)",
        "import { te } from 'mod'; let ee = te; use(te, ee)",
        &MangleOptions {
            reserved: (0..54).map(|index| oxc_mangler::base54(index).as_str().into()).collect(),
            ..MangleOptions::default()
        },
    );
    test(
        "import { t as first, e as second } from 'mod'; use(first, second)",
        "import { t as slot_0, e as slot_1 } from 'mod'; use(slot_0, slot_1)",
        &MangleOptions { debug: true, ..MangleOptions::default() },
    );
}

#[test]
fn preserve_hot_shared_slots_when_matching_imports() {
    let options = MangleOptions::default();
    for (count, import, first, second) in [(21, "t", "t", "e"), (22, "t as e", "e", "t")] {
        let uses = vec!["param"; count].join(",");
        let source = format!(
            "import {{ t as first }} from 'mod'; function second(param) {{ use({uses}) }} use(first, second)"
        );
        let uses = vec![first; count].join(",");
        test(
            &source,
            &format!(
                "import {{ {import} }} from 'mod'; function {second}({first}) {{ use({uses}) }} use({first}, {second})"
            ),
            &options,
        );
    }
}

#[test]
fn wide_scope_leaves_the_first_slot_free_for_sibling_parameters() {
    let locals = (0..54).map(|index| format!("local{index}")).collect::<Vec<_>>().join(",");
    let source = format!(
        "function outer(captured) {{ var {locals}; return [left => left + captured, right => right]; }}"
    );
    let options = MangleOptions::default();
    let mangled = mangle_script(&source, &options);
    assert!(mangled.contains("[(e) => e + i, (e) => e]"), "{mangled}");
    assert_eq!(mangle_script(&mangled, &options), mangled);
}

#[test]
fn reused_slot_becomes_live_in_a_nested_scope() {
    // A sibling can reuse the local's slot. Its captured parameter then needs
    // that slot in the arrow, but the next sibling is free to reuse it again.
    test(
        "function a(local) { return local }
         function b(captured) { return inner => captured + inner }
         function c(other) { return other }",
        "function a(slot_0) { return slot_0 }
         function b(slot_0) { return slot_1 => slot_0 + slot_1 }
         function c(slot_0) { return slot_0 }",
        &MangleOptions { debug: true, ..MangleOptions::default() },
    );
}

#[test]
fn non_mangleable_symbols_do_not_consume_slots() {
    let options = MangleOptions { debug: true, ..MangleOptions::default() };

    test(
        "var A, B; { use(A); let x; } { use(B); let y; }",
        "var A, B; { use(A); let slot_0; } { use(B); let slot_0; }",
        &options,
    );
}

/// Annex B.3.2.1: In sloppy mode, function declarations inside blocks have var-like hoisting.
/// The mangler must not assign the same name to such a function and an outer `var` binding.
#[test]
fn annex_b_block_scoped_function() {
    let cases = [
        // Core bug: var + block function in if statement (vitejs/vite#22009)
        "function _() { var x = 1; if (true) { function y() {} } use(x); }",
        // var + block function in try block (oxc-project/oxc#14316)
        "function _() { var x = 1; try { function y() {} } finally {} use(x); }",
        // var + block function in plain block
        "function _() { var x = 1; { function y() {} } use(x); }",
        // Parameter + block function
        "function _(x) { if (true) { function y() {} } use(x); }",
        // Deeply nested blocks
        "function _() { var x = 1; { { if (true) { function y() {} } } } use(x); }",
        // Multiple block functions in same scope
        "function _() { var x = 1; if (true) { function y() {} function z() {} } use(x); }",
        // Block function referencing outer var
        "function _() { var x = 1; if (true) { function y() { return x; } } use(x); }",
        // Annex B function reuses name from sibling function scope (hoisting enables this)
        "function _() { function foo() { var x; use(x); } function bar() { if (true) { function baz() {} use(baz); } } }",
        // typeof must not be replaced with a constant (reviewer request)
        "console.log(typeof foo); if (true) { function foo() { return 1; } }",
        // Block function in a catch whose parameter a `var` redeclares: it assigns the
        // enclosing binding, so it must keep the same name
        "function _() { try { throw 1 } catch (e) { var e = 2; { function e() {} } use(e); } use(e); }",
    ];

    let mut snapshot = String::new();
    cases.into_iter().fold(&mut snapshot, |w, case| {
        let options = MangleOptions::default();
        write!(w, "{case}\n{}\n", mangle_script(case, &options)).unwrap();
        w
    });

    insta::with_settings!({ prepend_module_to_snapshot => false, omit_expression => true }, {
        insta::assert_snapshot!("annex_b_block_scoped_function", snapshot);
    });
}

/// The bindings of a script that renaming must preserve: the symbol each reference resolves to,
/// the bindings of the root scope, and the binding that keeps each Annex B block function in its
/// block. Symbol ids are in declaration order, so they match between a script and its mangled
/// output.
#[derive(Debug, PartialEq, Eq)]
struct BindingStructure {
    references: Vec<Option<SymbolId>>,
    root_bindings: Vec<SymbolId>,
    annex_b_block_functions: FxHashMap<SymbolId, SymbolId>,
}

fn binding_structure(source_text: &str) -> BindingStructure {
    let allocator = Allocator::default();
    let ret = Source::from_str(source_text, SourceType::script(), &allocator).parse();
    assert!(ret.diagnostics.is_empty(), "Parser errors: {:?}", ret.diagnostics);
    let semantic = SemanticBuilder::new().build(&ret.program).semantic;
    let scoping = semantic.scoping();
    let references = (0..scoping.references_len())
        .map(|id| scoping.get_reference(ReferenceId::from_usize(id)).symbol_id())
        .collect();
    let mut root_bindings =
        scoping.get_bindings(scoping.root_scope_id()).values().copied().collect::<Vec<_>>();
    root_bindings.sort_unstable();
    let annex_b_block_functions =
        scoping.annex_b_block_functions().iter().map(|(&key, &value)| (key, value)).collect();
    BindingStructure { references, root_bindings, annex_b_block_functions }
}

/// A sloppy-mode block function that Annex B.3.2 does not bind in its var scope must keep the
/// name of the binding that keeps it in its block. Otherwise the renamed function may write an
/// unrelated `var`, or get a var binding and create a global.
#[test]
fn annex_b_block_function_without_var_binding() {
    let cases = [
        // `return x` must not return the function.
        "function _() { var x = 1; let g; { function g() {} } return x; }",
        "function _() { var x = 1; { use(x); let g; { function g() {} } } return x; }",
        "function _() { var x = 1; { use(x); { function g() {} } let g; } return x; }",
        "function _() { var x = 1; { function g() {} } let g = 2; return [x, g]; }",
        // The function writes `var g`, so both must keep the same name.
        "function _() { var g; { function g() {} } return g; }",
        "function _() { var g; try {} catch (g) { { function g() {} } } return g; }",
        "function _() { { function g() {} } var g; return g; }",
        "function _() { var g; { if (false) function g() {} { function g() {} } } return g; }",
        // A destructured catch parameter prevents the write.
        "function _() { var g; try {} catch ([g]) { { function g() {} } } return g; }",
        // The function is kept in its block by `let g`, so it must not write `var g`.
        "function _() { var g = 0; { let g; { function g() {} } } return g; }",
        // A function kept in its block by a block function that has a var binding.
        "function _() { var x = 1; { { function g() {} } function g() {} } return x; }",
        // A function kept in its block by a block function that is kept by `let g`.
        "function _() { var x = 1; let g; { { function g() {} } function g() {} } return x; }",
        // The root scope is not mangled. Renaming the function or `let e` creates a global.
        "{ let e; { function e() {} let x = 1; use(x); } }",
        "{ function a() {} } { function b() {} } { function c() {} let x = 1; use(x); } let a, b, c;",
        "function _() { { let g; { function g() {} } } }",
        // Several functions kept in their blocks by bindings declared after them.
        "function _() { let x; { function g() { return x; } function h() {} } let g, h; return [x, g, h]; }",
        // The parameter that shadows the function expression's name keeps the function in its block.
        "(function g(g) { { function g() {} } return g; })",
        // A later `var` keeps the branch function in its implicit scope.
        "function _(p) { if (p) function g() {} var g; return g; }",
        // Reads in the enclosing block must keep resolving to the simple catch parameter.
        "function _() { var g = 'var'; try { throw 1; } catch (g) { { if (false) function g() {} use(g); } } return g; }",
        // Bindings visible to direct `eval` keep their names, without affecting other functions.
        "function _() { eval(''); { let e; { function e() {} let x = 1; use(x); } } } function f() { var g; { function g() {} } return g; }",
        "function _() { { function g() {} eval(''); let x = 1; } let g; var y = 1; return y; }",
    ];
    let keep_class_names = MangleOptions {
        keep_names: MangleOptionsKeepNames { function: false, class: true },
        ..MangleOptions::default()
    };
    let keep_function_names = MangleOptions {
        keep_names: MangleOptionsKeepNames { function: true, class: false },
        ..MangleOptions::default()
    };
    let top_level = MangleOptions { top_level: Some(true), ..MangleOptions::default() };
    let cases = cases.into_iter().map(|case| (case, MangleOptions::default())).chain([
        // The class keeps its name, so the function it keeps in its block keeps its name too.
        (
            "function _() { class e {} { function e() {} let x = 1; use(x); } return e; }",
            keep_class_names.clone(),
        ),
        // The kept class name propagates through both functions in this three-binding chain.
        (
            "function _() { var g = class {}; { let g; { { function g() { g = class {} } } function g() {} } } return g; }",
            keep_class_names,
        ),
        // The function keeps its name, so the `var` it writes keeps its name too.
        (
            "function _() { var g; { function g() {} } let x = 1; return [g, x]; }",
            keep_function_names.clone(),
        ),
        ("function _() { { let g; { function g() {} } let x = 1; use(x); } }", keep_function_names),
        ("{ let e; { function e() {} let x = 1; use(x); } }", top_level),
    ]);

    let mut snapshot = String::new();
    let mut changed = Vec::new();
    for (case, options) in cases {
        let mangled = mangle_script(case, &options);
        if binding_structure(case) != binding_structure(&mangled) {
            changed.push(format!("{case}\n{mangled}"));
        }
        write!(snapshot, "{case}\n{mangled}\n").unwrap();
    }
    assert!(changed.is_empty(), "mangling changed the bindings of:\n\n{}", changed.join("\n"));

    insta::with_settings!({ prepend_module_to_snapshot => false, omit_expression => true }, {
        insta::assert_snapshot!("annex_b_block_function_without_var_binding", snapshot);
    });
}

/// Catch parameters are bound in the catch clause scope.
/// <https://github.com/oxc-project/oxc/issues/29143>, <https://github.com/oxc-project/oxc/issues/24331>
#[test]
fn catch_parameter_scope() {
    let options = MangleOptions::default();
    // A catch binding must not take the name of an outer binding that its own default value or
    // computed key reads.
    test(
        "function f(text) { const defaultCode = () => 'E_PARSE'; try { return JSON.parse(text) } catch ({ name, code = defaultCode() }) { return name + ':' + code } }",
        "function f(e) { const t = () => 'E_PARSE'; try { return JSON.parse(e) } catch ({ name: e, code: n = t() }) { return e + ':' + n } }",
        &options,
    );
    test(
        "function _(a) { try { throw [] } catch ([x = a]) { return x } }",
        "function _(e) { try { throw [] } catch ([t = e]) { return t } }",
        &options,
    );
    test(
        "function _() { var a = 1; try { throw ['FAIL', 'PASS'] } catch ({ [a]: b }) { let a = 0; return b } }",
        "function _() { var e = 1; try { throw ['FAIL', 'PASS'] } catch ({ [e]: t }) { let e = 0; return t } }",
        &options,
    );
    // A declaration directly in the catch body must not take an unused parameter's name
    // (`catch (e) { let e }` is a SyntaxError), but a nested block may shadow it.
    test(
        "function _() { try { throw 0 } catch (e) { let x = 1; return x } }",
        "function _() { try { throw 0 } catch (e) { let t = 1; return t } }",
        &options,
    );
    test(
        "function _() { try { throw 0 } catch (e) { { let x = 1; use(x) } } }",
        "function _() { try { throw 0 } catch (e) { { let e = 1; use(e) } } }",
        &options,
    );
}

fn assert_valid_labels(source_text: &str, source_type: SourceType) {
    let allocator = Allocator::default();
    let ret = Source::from_str(source_text, source_type, &allocator).parse();
    assert!(ret.diagnostics.is_empty(), "Parser errors: {:?}", ret.diagnostics);
    let ret = SemanticBuilder::new().with_check_syntax_error(true).build(&ret.program);
    assert!(ret.diagnostics.is_empty(), "Semantic errors: {:?}\n{source_text}", ret.diagnostics);
}

#[test]
fn labels() {
    let options = MangleOptions::default();

    test(
        "outer: for (;;) { inner: for (;;) { if (a) break outer; continue inner; } }",
        "e: for (;;) { t: for (;;) { if (a) break e; continue t; } }",
        &options,
    );
    test("a: { break a; } b: { break b; }", "e: { break e; } e: { break e; }", &options);
    test(
        "outer: { (() => { inner: for (;;) break inner; })(); break outer; }",
        "e: { (() => { t: for (;;) break t; })(); break e; }",
        &options,
    );
    test(
        "function _(x) { foo: for (;;) { x(); break foo; } }",
        "function _(e) { e: for (;;) { e(); break e; } }",
        &options,
    );
    test(
        "function _() { foo: { eval(''); break foo; } }",
        "function _() { e: { eval(''); break e; } }",
        &options,
    );
    assert_eq!(mangle_script("foo: function f() {}", &options), "e: function f() {}\n");
    test(
        "x: { if (a) break e; if (b) break x; foo(); }",
        "x: { if (a) break e; if (b) break x; foo(); }",
        &options,
    );

    let reserved_options =
        MangleOptions { reserved: std::iter::once("e".into()).collect(), ..options };
    test("foo: { break foo; }", "e: { break e; }", &reserved_options);

    let debug_options = MangleOptions { debug: true, ..options.clone() };
    test("a: { b: { break a; } }", "slot_0: { slot_1: { break slot_0; } }", &debug_options);

    let depth = 100;
    let mut source_text = String::new();
    for i in 0..depth {
        write!(source_text, "label{i}: {{").unwrap();
    }
    source_text.push_str("break label0;");
    source_text.push_str(&"}".repeat(depth));
    let mangled = mangle(&source_text, &options);
    assert!(!mangled.contains("label"), "{mangled}");
    assert_valid_labels(&mangled, SourceType::mjs());

    let cases = [
        "outer: for (;;) { inner: for (;;) { if (a) break outer; continue inner; } }",
        "function _() { var e; a: { b: { break a; } } }",
    ];
    for case in cases {
        let pass1 = mangle(case, &options);
        let pass2 = mangle(&pass1, &options);
        assert_eq!(pass1, pass2);
    }
}

/// With `keep_names`, a binding whose value is an anonymous function or class gets its `name`
/// from the binding (NamedEvaluation), also when it is a parameter or a catch clause binding
/// with a default value: `((foo = () => {}) => foo.name)()` is `"foo"`.
#[test]
fn keep_names_in_parameters_and_catch_clauses() {
    let options = MangleOptions {
        keep_names: MangleOptionsKeepNames::all_true(),
        ..MangleOptions::default()
    };

    test(
        "function _(foo = function() {}, bar) { foo(bar) }",
        "function _(foo = function() {}, e) { foo(e) }",
        &options,
    );
    test(
        "function _() { try {} catch ({ foo = () => {}, bar }) { foo(bar) } }",
        "function _() { try {} catch ({ foo = () => {}, bar: e }) { foo(e) } }",
        &options,
    );
}
