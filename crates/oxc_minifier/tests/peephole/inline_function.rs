use oxc_span::SourceType;

use crate::{
    CompressOptions, CompressOptionsUnused, test, test_options_source_type, test_same,
    test_same_options_source_type, test_smallest,
};

#[test]
fn test_inline_single_use_function_declaration() {
    test(
        "function o() { function filter() {} r.filter = (filter); }",
        "function o() { r.filter = function() {}; }",
    );
    test(
        "function c() { function b() { return 1; } function e() { return b(); } r.e = e; }",
        "function c() { function b() { return 1; } r.e = function() { return b(); }; }",
    );
    test(
        "function c() { function f() {} r.a = f; r.b = f; }",
        "function c() { function f() {} r.a = f, r.b = f; }",
    );
    test(
        "function c() { function a() { g() } function b() { h() } r.a = a; r.b = b; }",
        "function c() { r.a = function() { g(); }, r.b = function() { h(); }; }",
    );
    test(
        "function c() { function a() { g() } function b() { h() } r.b = b; r.a = a; }",
        "function c() { r.b = function() { h(); }, r.a = function() { g(); }; }",
    );
    test(
        "function c() { function f() { g() } k(); r.f = f; }",
        "function c() { k(), r.f = function() { g(); }; }",
    );
    test(
        "function c() { function f() {} r.a = r.b = f; }",
        "function c() { r.a = r.b = function() {}; }",
    );
    test(
        "function c() { function a() { g() } function b() { a() } r.b = b; }",
        "function c() { function a() { g(); } r.b = function() { a(); }; }",
    );
    test(
        "function c() { function f() { g() } for (const x of k()) h(x); r.f = f; }",
        "function c() { for (let x of k()) h(x); r.f = function() { g(); }; }",
    );
    test_same("function c() { r.f = f; function f() {} }");
    test_same("function c() { function f() {} r.f += f; }");
    test_same("function c(o) { function f() {} with (o) r.f = f; }");
    test_same("function c() { function f() {} function n() { eval('f'); } r.f = f; }");
    test("function c() { { function f() {} r.f = f; } }", "function c() { r.f = function() {}; }");
    test("function f() {} r.f = f;", "r.f = function() {};");
    test_smallest(
        "(function(a) { var b = function() { return 1; }; function moved() { return b(); } a.moved = moved; })(a);",
        "(function(a) { var b = function() { return 1; }; a.moved = function() { return b(); }; })(a);",
    );
    // regression test for symbol liveliness
    test_options_source_type(
        "(function (f) { function a(p) { return {}; } function b(p) { return c(p); } f['a'] = b; })(); (function() { function r() { return r(); } })()",
        "(function(f) { f.a = function(p) { return c(p); }; })();",
        SourceType::cjs(),
        &CompressOptions::smallest(),
    );
    // regression test script mode
    test_same_options_source_type(
        "function f() {} r.f = f;",
        SourceType::script(),
        &CompressOptions::default(),
    );
    test_options_source_type(
        "function c() { { function f() {} r.f = f; } }",
        "function c() { r.f = function() {}; }",
        SourceType::script(),
        &CompressOptions::default(),
    );
    // Sloppy block functions with another name, or inside a nested function body,
    // do not write this var binding.
    test_options_source_type(
        "function main(x) { function f() { return 1; } if (x) { function g() { return 2; } } r.f = f; }",
        "function main(x) { r.f = function() { return 1; }; }",
        SourceType::script(),
        &CompressOptions::default(),
    );
    test_options_source_type(
        "function main() { function f() { return 1; } function h() { { function f() { return 2; } } } r.h = h; r.f = f; }",
        "function main() { r.h = function() {}, r.f = function() { return 1; }; }",
        SourceType::script(),
        &CompressOptions::default(),
    );
}

#[test]
fn test_inline_function_declaration_preserves_annex_b_aliases() {
    let cases = [
        "function main() { var f; { function f() { return 1; } r.f = f; } return f(); } main();",
        "function main() { { function f() { return 1; } r.a = f; } { function f() { return 2; } r.b = f; } return f(); } main();",
        // The block declaration overwrites the outer `f` before the assignment reads it.
        "function main() { function f() { return 1; } { function f() { return 2; } } r.f = f; } main();",
        "function main(x) { function f() { return 1; } if (x) { function f() { return 2; } } r.f = f; } main(1);",
        "function main(x) { function f() { return 1; } for (;;) { if (x === 1) { function f() { return 2; } } break; } r.f = f; } main(1);",
        "function main(x) { function f() { return 1; } l: for (; x;) { try { function f() { return 2; } } catch {} for (; x;) break l; } r.f = f; } main(1);",
        // A direct eval outside the block can read the hoisted var binding.
        "function main() { { function f() { return 1; } r.f = f; } return eval('typeof f'); } main();",
    ];
    for unused in [
        CompressOptionsUnused::Keep,
        CompressOptionsUnused::KeepAssign,
        CompressOptionsUnused::Remove,
    ] {
        let options = CompressOptions { unused, ..CompressOptions::smallest() };
        for source_type in [SourceType::script(), SourceType::cjs()] {
            for source in cases {
                test_same_options_source_type(source, source_type, &options);
            }
        }
    }
}
