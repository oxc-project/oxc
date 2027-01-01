/// <https://github.com/google/closure-compiler/blob/v20240609/test/com/google/javascript/jscomp/CollapseVariableDeclarationsTest.java>
mod join_vars {
    use oxc_span::SourceType;

    use crate::{default_options, test, test_same, test_same_options_source_type, test_smallest};

    #[test]
    fn join_across_hoisted_functions() {
        test(
            "function outer() { let a = first(); function f() { return a } let b = second(); return [f, f, b, b] }",
            "function outer() { let a = first(), b = second(); function f() { return a } return [f, f, b, b] }",
        );
        test(
            "const a = first(); function f() {} function g() {} const b = second();",
            "const a = first(), b = second(); function f() {} function g() {}",
        );
        test_same("let a = first(); function f() {} const b = second();");
        test_same_options_source_type(
            "{ let a = first(); function f() {} let b = second(); use(a, a, b, b, f, f); }",
            SourceType::script(),
            &default_options(),
        );
    }

    #[test]
    fn remove_unused_writes_after_joining_across_functions() {
        test_smallest(
            "export function make(fn) {
                let result;
                function run() { result = fn(); return result; }
                const call = () => { result = run(); return result; };
                return [run, call, call];
            }",
            "export function make(fn) {
                let call = () => run();
                function run() { return fn(); }
                return [run, call, call];
            }",
        );
    }

    #[test]
    fn test_collapsing() {
        // Basic collapsing
        test("var a;var b;", "var a,b;");

        // With initial values
        test("var a = 1;var b = 1;", "var a=1,b=1;");

        // Already collapsed
        test_same("var a, b;");

        // Already collapsed with values
        test_same("var a = 1, b = 1;");

        // Some already collapsed
        test("var a;var b, c;var d;", "var a,b,c,d;");

        // Some already collapsed with values
        test("var a = 1;var b = 2, c = 3;var d = 4;", "var a=1,b=2,c=3,d=4;");

        test(
            "var x = 2; foo(x); x = 3; x = 1; var y = 2; var z = 4; x = 5",
            "var x = 2; foo(x), x = 3, x = 1; var y = 2, z = 4; x = 5",
        );

        test("/* comment */const a = 1; const b = 2", "/* comment */const a = 1, b = 2");
    }

    #[test]
    fn test_collapsing_exports() {
        test("export const a = 1; export const b = 2;", "export const a = 1, b = 2;");
        test("export var a; export var b = 2, c;", "export var a, b = 2, c;");
        test(
            "export let a = 1; export let b = 2; export const c = 3; export const d = 4;",
            "export let a = 1, b = 2; export const c = 3, d = 4;",
        );
        test(
            "/** a */ export const a = 1; /** b */ export const b = 2;",
            "/** a */ export const a = 1, /** b */ b = 2;",
        );
        // Kinds, plain declarations and other exports stay apart.
        test_same("export let a = 1; export const b = 2;");
        test_same("export const a = 1; const b = 2;");
        test_same("const a = 1; export const b = 2;");
        test_same("export const a = 1; export function f() {} export const b = 2;");
    }

    #[test]
    fn test_issue820() {
        // Don't redeclare function parameters, this is incompatible with
        // strict mode.
        test_same("function f(a){ var b=1; a=2; var c; }");
    }

    #[test]
    fn test_if_else_var_declarations() {
        test_same("if (x) var a = 1; else var b = 2;");
    }

    #[test]
    fn test_aggressive_redeclaration_in_for() {
        test_same("for(var x = 1; x = 2; x = 3) x = 4");
        test("for(var x = 1; y = 2; z = 3) {var a = 4}", "for(var x = 1; y = 2; z = 3) var a = 4");
        test("var x; for(x = 1; x = 2; z = 3) x = 4", "for(var x = 1; x = 2; z = 3) x = 4");
    }

    #[test]
    fn test_issue397() {
        test("var x; x = 5; var z = 7;", "var x = 5, z = 7");
        test("var x; var y = 3; x = 5;", "var x, y = 3; x = 5;");
        test("var a = 1; var x; var y = 3; x = 5;", "var a = 1, x, y = 3; x = 5;");
        test("var x; var y = 3; x = 5; var z = 7;", "var x, y = 3; x = 5; var z = 7;");
    }

    #[test]
    fn test_arguments_assignment() {
        test_same("function f() {arguments = 1;}");
    }

    // ES6 Tests
    #[test]
    fn test_collapsing_let_const() {
        // Basic collapsing
        test("let a;let b;", "let a,b;");

        // With initial values
        test("const a = 1;const b = 1;", "const a=1,b=1;");

        // Already collapsed
        test_same("let a, b;");

        // Already collapsed with values
        test_same("let a = 1, b = 1;");

        // Some already collapsed
        test("let a;let b, c;let d;", "let a,b,c,d;");

        // Some already collapsed with values
        test("let a = 1;let b = 2, c = 3;let d = 4;", "let a=1,b=2,c=3,d=4;");

        // Different variable types
        test_same("let a = 1; const b = 2;");
    }

    #[test]
    fn test_if_else_var_declarations_let() {
        test_same("if (x) { let a = 1; } else { let b = 2; }");
    }

    #[test]
    fn test_aggressive_redeclaration_of_let_in_for() {
        test_same("for(let x = 1; x = 2; x = 3) x = 4");
        test_same("for(let x = 1; y = 2; z = 3) {let a = 4}");
        test("let x; for(x = 1; x = 2; z = 3) x = 4", "let x = 1; for(; x = 2; z = 3) x = 4");
    }

    #[test]
    fn test_redeclaration_let_in_function() {
        test(
            "function f() { let x = 1; let y = 2; let z = 3; x + y + z; }",
            "function f() { let x = 1, y = 2, z = 3; } ",
        );

        // recognize local scope version of x
        test(
            "var x = 1; function f() { let x = 1; let y = 2; x + y; }",
            "var x = 1; function f() { let x = 1, y = 2; } ",
        );

        // do not redeclare function parameters
        // incompatible with strict mode
        test(
            "function f(x) { let y = 3; x = 4, x + y; }",
            "function f(x) { let y = 3; (x = 4) + 3 }",
        );
    }

    #[test]
    fn test_arrow_function() {
        // Assigned to a binding so the side-effect-free arrow isn't dropped as
        // dead code; the join still applies to the arrow body.
        test(
            "var f = () => { let x = 1; let y = 2; x + y; }",
            "var f = () => { let x = 1, y = 2; }",
        );

        // do not redeclare function parameters
        // incompatible with strict mode
        test(
            "var f = x => { x = 4; let y = 2; x + y; }",
            "var f = x => { x = 4; let y = 2; x + 2; }",
        );
    }

    #[test]
    fn test_uncollapsable_declarations() {
        test_same("let x = 1; var y = 2; const z = 3");
        test_same("let x = 1; var y = 2; let z = 3;");
    }

    #[test]
    fn test_mixed_declaration_types() {
        // lets, vars, const declarations consecutive
        test("let x = 1; let z = 3; var y = 2;", "let x = 1, z = 3; var y = 2;");
        test("let x = 1; let y = 2; var z = 3; var a = 4;", "let x = 1, y = 2; var z = 3, a = 4");
    }

    #[test]
    fn join_bare_lets_across_statements() {
        // React Compiler memo slots (#31309). Joining them exposes the return sequence.
        crate::test_options_with_iterations(
            "function f() { let x; if (a) x = 1; let y; if (b) y = 2; let z; if (c) z = 3; return [x, y, z]; }",
            "function f() { let x, y, z; return a && (x = 1), b && (y = 2), c && (z = 3), [x, y, z]; }",
            1,
            &crate::default_options(),
        );
        test("let a; var b = f(); let x, y; use(x, y);", "let a, x, y; var b = f(); use(x, y);");
        test(
            "let a; { let x = f(); use(x, x); } let x; use(x);",
            "let a, x; { let x = f(); use(x, x); } use(x);",
        );
        test(
            "let a; for (;;) { let x; f(); let y; use(x, y); }",
            "let a; for (;;) { let x, y; f(), use(x, y); }",
        );
        let options = crate::CompressOptions { join_vars: false, ..crate::default_options() };
        crate::test_same_options("let a; f(); let b; use(a, b);", &options);
    }

    #[test]
    fn join_bare_lets_before_simplifying_early_returns() {
        // Reduced from react-docgen. The removed slot unblocks guard inversion,
        // which in turn exposes a logical assignment. Both fit in the first pass.
        crate::test_options_with_iterations(
            "export function f() { let x = get(); if (!x) return; x = resolve(x); if (!x) return; let y; if (a) y = b(); use(x, y); }",
            "export function f() { let x = get(), y; (x &&= resolve(x)) && (a && (y = b()), use(x, y)); }",
            1,
            &crate::CompressOptions::smallest(),
        );
        // The traversal removes explicit undefined before the list is joined.
        crate::test_options_with_iterations(
            "export function f(a, b) { let x; if (a) x = 1; let y = undefined; if (b) y = 2; return [x, y]; }",
            "export function f(a, b) { let x, y; return a && (x = 1), b && (y = 2), [x, y]; }",
            1,
            &crate::CompressOptions::smallest(),
        );
    }

    #[test]
    fn keep_bare_lets_with_earlier_or_captured_references() {
        test_same("let a; use(x); let x; x = f();");
        test_same("let a; use(y); let x, y; use(x, y);");
        test_same("let a; eval('x'); let x; x = f();");
        test_same("let a; f(); let x, y = g(); use(x, y);");
        // Both closures can run in the gap even though their bodies are outside it.
        test_same("save(() => x); let a; run(); let x; x = f();");
        test(
            "let a; run(read); let x; x = f(); function read() { return x; } use(read);",
            "let a; run(read); let x; function read() { return x; } x = f(), use(read);",
        );
    }

    #[test]
    fn fold_adjacent_assignment_before_joining_bare_lets() {
        crate::test_smallest(
            "export function f(a, b) { let t; if (a) t = b(); let x; x = 1; return x === 1 ? [t, x] : b(t); }",
            "export function f(a, b) { let t; return a && (t = b()), [t, 1]; }",
        );
        // Inlining enabled() exposes the assignment on the next pass.
        crate::test_smallest(
            "function enabled() { return true; } export function f(a, b) { let t; if (a) t = b(); let x; if (enabled()) x = 1; return x === 1 ? [t, x] : b(t); }",
            "export function f(a, b) { let t; return a && (t = b()), [t, 1]; }",
        );
        // Appending y to x instead of t would also block the initializer.
        crate::test_smallest(
            "function enabled() { return true; } export function f(a, b) { let t; if (a) t = b(); let x; if (enabled()) x = 1; let y; if (b) y = b(); return x === 1 ? [t, x, y] : b(t); }",
            "export function f(a, b) { let t, y; return a && (t = b()), b && (y = b()), [t, 1, y]; }",
        );
    }
}

/// <https://github.com/google/closure-compiler/blob/v20240609/test/com/google/javascript/jscomp/DenormalizeTest.java>
#[cfg(test)]
mod collapse_for {
    use crate::{test, test_same};

    #[test]
    fn test_for() {
        // Verify assignments are moved into the FOR init node.
        test("a = 0; for(; a < 2 ; a++) foo()", "for(a = 0; a < 2 ; a++) foo();");
        // Verify vars are are moved into the FOR init node.
        test("var a = 0; for(; c < b ; c++) foo()", "for(var a = 0; c < b ; c++) foo()");
        test(
            "var a = 0; var b = 0; for(; c < b ; c++) foo()",
            "for(var a = 0, b = 0; c < b ; c++) foo()",
        );

        test("var a = 0; a:for(; c < b ; c++) foo()", "for (var a = 0; c < b; c++) foo()");
        test("var a = 0; a:b:for(; c < b ; c++) foo()", "for (var a = 0; c < b; c++) foo()");
        // We don't handle labels yet.
        test_same("var a = 0; a:for(; c < b ; c++) for (;;) if (d) continue a");

        // Do not inline let or const
        test_same("let a = 0; for(; c < b ; c++) foo()");
        test_same("const a = 0; for(; c < b ; c++) foo()");

        // Verify FOR inside IFs.
        test("if(x){var a = 0; for(; c < b; c++) foo()}", "if(x)for(var a = 0; c < b; c++) foo()");

        // Any other expression.
        test("init(); for(; a < 2 ; a++) foo()", "for(init(); a < 2 ; a++) foo();");

        // Other statements are left as is.
        test(
            "function f(){ var a; for(; a < 2 ; a++) foo() }",
            "function f(){ for(var a; a < 2 ; a++) foo() }",
        );
        test_same("function f(){ for(; a < 2 ; a++) foo() }");

        // Verify destructuring assignments are moved.
        test(
            "[a, b] = [1, 2]; for (; a < 2; a = b++) foo();",
            "for ([a, b] = [1, 2]; a < 2; a = b++) foo();",
        );

        test(
            "var [a, b] = [1, 2]; for (; a < 2; a = b++) foo();",
            "for (var [a, b] = [1, 2]; a < 2; a = b++) foo();",
        );
    }

    #[test]
    fn test_for_in() {
        test("var a; for(a in b) foo()", "for (var a in b) foo()");
        test("a = 0; for(a in b) foo()", "for (a in a = 0, b) foo();");
        test_same("var a = 0; for(a in b) foo()");

        test("var a; a:for(a in b) foo()", "for (var a in b) foo()");
        test("var a; a:b:for(a in b) foo()", "for (var a in b) foo()");
        // We don't handle labels yet.
        test_same("var a; a:for(a in b) for (;;) if (d) continue a");

        // Verify FOR inside IFs.
        test("if(x){var a; for(a in b) foo()}", "if(x) for(var a in b) foo()");

        // Any other expression.
        test("init(); for(a in b) foo()", "for (a in init(), b) foo();");

        // Other statements are left as is.
        test_same("function f(){ for(a in b) foo() }");

        // We don't handle destructuring patterns yet.
        test("var a; var b; for ([a, b] in c) foo();", "var a, b; for ([a, b] in c) foo();");
    }

    #[test]
    fn test_for_of() {
        test("var a; for (a of b) foo()", "for (var a of b) foo()");
        test_same("a = 0; for (a of b) foo()");
        test_same("var a = 0; for (a of b) foo()");

        test("var a; a: for (a of b) foo()", "for (var a of b) foo()");
        test("var a; a: b: for (a of b) foo()", "for (var a of b) foo()");
        // We don't handle labels yet.
        test_same("var a; a: for (a of b) for (;;) if (d) continue a");

        // Verify FOR inside IFs.
        test("if (x) { var a; for (a of b) foo() }", "if (x) for (var a of b) foo()");

        // Any other expression.
        test_same("init(); for (a of b) foo()");

        // Other statements are left as is.
        test_same("function f() { for (a of b) foo() }");

        // We don't handle destructuring patterns yet.
        test("var a; var b; for ([a, b] of c) foo();", "var a, b; for ([a, b] of c) foo();");
    }
}
