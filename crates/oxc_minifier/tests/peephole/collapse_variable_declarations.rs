/// <https://github.com/google/closure-compiler/blob/v20240609/test/com/google/javascript/jscomp/CollapseVariableDeclarationsTest.java>
mod join_vars {
    use crate::{test, test_same};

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
        test("((x) => { x = 4; let y = 2; x + y; })()", "((x) => { x = 4; let y = 2; x + 2; })()");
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
    fn test_merge_bare_let_across_statements() {
        // #31309: React Compiler declares each memo slot right before the
        // statement that fills it, so the slots are separated from the earlier
        // declarations. A bare, entirely-uninitialized `let` still merges into
        // the nearest earlier `let` declaration of the same block.
        test(
            "let t0; if (a) { t0 = 1; } let t1; if (b) { t1 = 2; } use(t0, t1);",
            "let t0, t1; a && (t0 = 1), b && (t1 = 2), use(t0, t1);",
        );
        // Declarations of other kinds in between are skipped, not joined.
        test("let a; var b = c(); let x; x = 1;", "let a, x; var b = c(); x = 1;");
        // Every declarator of the moved statement is entirely uninitialized.
        test("let a; b(); let x, y; x = 1; y = 2;", "let a, x, y; b(), x = 1, y = 2;");
        // A same-named binding of an inner block is a different symbol; the
        // outer slot still merges.
        test(
            "let a; { let x = c(); use(x, x); } let x; x = 2;",
            "let a, x; { let x = c(); use(x, x); } x = 2;",
        );
        // The nearest earlier `let` declaration is the merge target.
        test("let p; let q; r(); let x; x = 1;", "let p, q, x; r(), x = 1;");
    }

    #[test]
    fn test_dont_merge_bare_let_across_references() {
        // A reference before the original declaration keeps throwing (TDZ), so
        // the declaration must not move up past it.
        test("let a; b(x); let x; x = 1;", "let a; b(x); let x = 1;");
        // Same for a reference inside a closure that the skipped statements
        // create before the declaration.
        test(
            "let a; const f = () => x; use(f, f); let x; x = 1;",
            "let a; const f = () => x; use(f, f); let x = 1;",
        );
        // A closure created in the target declaration's initializer could run
        // before the original declaration, so the merge is refused.
        test("let g = () => x; use(g, g); let x; x = 1;", "let g = () => x; use(g, g); let x = 1;");
        // Direct eval can observe the moved TDZ dynamically.
        test("let a; eval(''); let x; x = 1;", "let a; eval(''); let x = 1;");
        // An initialized declarator cannot move without changing evaluation
        // order.
        test("let a; b(); let x = c(); use(x);", "let a; b(); let x = c(); use(x);");
        // No earlier `let` declaration to merge into.
        test("a(); let x; x = 1;", "a(); let x = 1;");
    }

    #[test]
    fn test_merge_bare_let_block_boundaries() {
        // The merge never crosses a block boundary: a loop body's slot merges
        // only into the loop body's own declarations, so each iteration keeps a
        // fresh binding.
        test(
            "for (;;) { let s; t(); let u; u = s; s = 1; }",
            "for (;;) { let s, u; t(), u = s, s = 1; }",
        );
        // A `let` inside a nested block is not a merge target for the outer
        // statement list.
        test("if (a) { let b; } c(); let x; x = 1;", "if (a) { let b; } c(); let x = 1;");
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
