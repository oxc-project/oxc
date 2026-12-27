//! ASCII escaping and exceptions for `CodegenOptions::ascii_only`.

use oxc_allocator::Allocator;
use oxc_codegen::{Codegen, CodegenOptions};
use oxc_parser::Source;
use oxc_semantic::SemanticBuilder;
use oxc_span::SourceType;

use crate::tester::{default_options, test_options};

fn ascii() -> CodegenOptions {
    CodegenOptions { ascii_only: true, ..default_options() }
}

fn ascii_min() -> CodegenOptions {
    CodegenOptions { ascii_only: true, minify: true, ..CodegenOptions::default() }
}

#[track_caller]
fn test(source: &str, expected: &str) {
    assert!(expected.is_ascii(), "expected output must itself be ASCII: {expected:?}");
    test_options(source, expected, ascii());
}

#[track_caller]
fn test_minify(source: &str, expected: &str) {
    assert!(expected.is_ascii(), "expected output must itself be ASCII: {expected:?}");
    test_options(source, expected, ascii_min());
}

#[test]
fn off_by_default() {
    test_options("let café = 'naïve';", "let café = \"naïve\";\n", default_options());
}

#[test]
fn string_literals() {
    test("let x = 'café';", "let x = \"caf\\u00E9\";\n");
    test("let x = '日本語';", "let x = \"\\u65E5\\u672C\\u8A9E\";\n");
    // Above the BMP: ES2015 code point escape.
    test("let x = '😀';", "let x = \"\\u{1F600}\";\n");
    // Existing escapes and line separators retain their values.
    test("let x = '\\u00E9';", "let x = \"\\u00E9\";\n");
    test("let x = '\u{2028}';", "let x = \"\\u2028\";\n");
    // `</script` handling is preserved inside the same literal.
    test("let x = 'a</script>é';", "let x = \"a<\\/script>\\u00E9\";\n");
    // Directives keep their raw text, with non-ASCII characters escaped in place.
    test_minify(
        "'use strict'; 'caf\\é'; let x = 'é';",
        "\"use strict\";\"caf\\u00E9\";let x=`\\u00E9`;",
    );
    // A directive containing a LineContinuation is not a Use Strict Directive and must not become one.
    test("'use\\\u{2028} strict';", "\"use\\\n strict\";\n");
}

#[test]
fn lone_surrogates_and_replacement_characters() {
    for (value, escaped) in [
        (r"\uD800\uDBFF \uDC00\uDFFF", r"\ud800\udbff \udc00\udfff"),
        ("��", r"\uFFFD\uFFFD"),
        (r"�\uD800é�\uDC00�", r"\uFFFD\ud800\u00E9\uFFFD\udc00\uFFFD"),
        // A three-byte character sharing U+FFFD's lead byte is not a surrogate marker.
        (r"\uD800\uFEFF\uFFFF😀", r"\ud800\uFEFF\uFFFF\u{1F600}"),
    ] {
        test(&format!("let x = '{value}';"), &format!("let x = \"{escaped}\";\n"));
        test_minify(&format!("let x = '{value}';"), &format!("let x=`{escaped}`;"));
    }
}

#[test]
fn identifiers() {
    test("let café = 1; café++;", "let caf\\u00E9 = 1;\ncaf\\u00E9++;\n");
    // Exercise the head, overlap and tail of short names and the longer fallback.
    for len in 2..=17 {
        for offset in [0, (len - 2) / 2, len - 2] {
            let before = "a".repeat(offset);
            let after = "b".repeat(len - 2 - offset);
            test(&format!("{before}é{after};"), &format!("{before}\\u00E9{after};\n"));
        }
    }
    // Above the BMP an identifier escape must be a code point escape, not a surrogate pair.
    test("let 𠮷 = 1;", "let \\u{20BB7} = 1;\n");
    test(
        "x.café; x = { café: 1, 'naïve': 2 };",
        "x.caf\\u00E9;\nx = {\n\tcaf\\u00E9: 1,\n\t\"na\\u00EFve\": 2\n};\n",
    );
    test(
        "class A { #ñ = 1; m() { return this.#ñ; } }",
        "class A {\n\t#\\u00F1 = 1;\n\tm() {\n\t\treturn this.#\\u00F1;\n\t}\n}\n",
    );
    test("ñ: for (;;) break ñ;", "\\u00F1: for (;;) break \\u00F1;\n");
    test(
        "export { café as naïve } from 'x';",
        "export { caf\\u00E9 as na\\u00EFve } from \"x\";\n",
    );
    // Unrenamed destructuring keeps its shorthand property.
    test("({ ñame } = opts);", "({\\u00F1ame} = opts);\n");
    test(
        "import x from 'm' with { тип: 'json' };",
        "import x from \"m\" with { \\u0442\\u0438\\u043F: \"json\" };\n",
    );
}

#[test]
fn renamed_destructuring_assignment() {
    let source = "let ñame; ({ ñame } = opts); ({ ñame = fallback } = opts);";
    for (name, escaped) in [("a", "a"), ("é", r"\u00E9")] {
        for minify in [false, true] {
            let allocator = Allocator::default();
            let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
            assert!(parsed.diagnostics.is_empty());
            let semantic = SemanticBuilder::new().build(&parsed.program);
            assert!(semantic.diagnostics.is_empty());
            let mut scoping = semantic.semantic.into_scoping();
            let symbol_id = scoping.get_binding(scoping.root_scope_id(), "ñame".into()).unwrap();
            scoping.set_symbol_name(symbol_id, name.into());
            let code = Codegen::new()
                .with_options(CodegenOptions { minify, ..ascii() })
                .with_scoping(Some(scoping))
                .build(&parsed.program)
                .code;
            let expected = if minify {
                format!(
                    "let {escaped};({{\\u00F1ame:{escaped}}}=opts);({{\\u00F1ame:{escaped}=fallback}}=opts);"
                )
            } else {
                format!(
                    "let {escaped};\n({{\\u00F1ame: {escaped}}} = opts);\n({{\\u00F1ame: {escaped} = fallback}} = opts);\n"
                )
            };
            assert_eq!(code, expected);
        }
    }
}

#[test]
fn minified_identifier_boundaries() {
    for (source, expected) in [
        ("for (𐀀 of xs) {}", r"for(\u{10000} of xs){}"),
        ("𐀀 in obj; 𐀀 instanceof C;", r"\u{10000} in obj;\u{10000} instanceof C;"),
        ("𐀀 as T; 𐀀 satisfies T;", r"\u{10000} as T;\u{10000} satisfies T;"),
        ("import { 𐀀 as x } from 'm';", r#"import{\u{10000} as x}from"m";"#),
        ("export { x as 𐀀 } from 'm';", r#"export{x as \u{10000}}from"m";"#),
        // Punctuation must end the escaped-identifier boundary state.
        ("𐀀; f(𐀀); class A {}", r"\u{10000};f(\u{10000});class A{}"),
    ] {
        test_minify(source, expected);
    }
}

#[test]
fn typescript() {
    test("let x: import('m').Тип;", "let x: import(\"m\").\\u0422\\u0438\\u043F;\n");
    test("let x: A.Б;", "let x: A.\\u0411;\n");
    test("let x: import('m').А.Б;", "let x: import(\"m\").\\u0410.\\u0411;\n");
    test(
        "interface I { [ключ: string]: number }",
        "interface I {\n\t[\\u043A\\u043B\\u044E\\u0447: string]: number;\n}\n",
    );
    test("type T = `préfixe-${string}`;", "type T = `pr\\u00E9fixe-${string}`;\n");
    test("enum E { [`clé`] = 1 }", "enum E {\n\t[`cl\\u00E9`] = 1\n}\n");
}

#[test]
fn regular_expressions() {
    test("let r = /café/g;", "let r = /caf\\u00E9/g;\n");
    // Regex patterns use surrogate pair escapes, which also work without the `u`/`v` flags.
    test("let r = /😀+/u;", "let r = /\\uD83D\\uDE00+/u;\n");
    test("let r = /😀/;", "let r = /\\uD83D\\uDE00/;\n");
    // An identity-escaped non-ASCII char keeps its meaning: the backslash is consumed
    // (`/\é/` and `/\u00E9/` match the same thing; `/\\u00E9/` would not).
    test("let r = /[\\–\\—]/;", "let r = /[\\u2013\\u2014]/;\n");
    test("let r = /a\\\\é/;", "let r = /a\\\\\\u00E9/;\n");
}

#[test]
fn template_literals() {
    test("let x = `café ${y} naïve`;", "let x = `caf\\u00E9 ${y} na\\u00EFve`;\n");
    // NonEscapeCharacter: `\é` cooks to `é`; the backslash is consumed so the cooked value is kept.
    test("let x = `caf\\é`;", "let x = `caf\\u00E9`;\n");
    // LineContinuation with LS: still a LineContinuation (cooks to nothing), spelled with LF so
    // the characters around it keep lexing the same way (`$\\<LS>{` must not become `${`).
    test("let x = `a\\\u{2028}b`;", "let x = `a\\\nb`;\n");
    test("let x = `$\\\u{2028}{`;", "let x = `$\\\n{`;\n");
    test("let x = `\\0\\\u{2029}1`;", "let x = `\\0\\\n1`;\n");
    test("let x = `a\\\\é`;", "let x = `a\\\\\\u00E9`;\n");
    // Exercise both the ASCII chunk before a Unicode escape and the final suffix.
    test("let x = `</script>é</script>`;", "let x = `<\\/script>\\u00E9<\\/script>`;\n");
    test_minify("let x = `</script>é</script>`;", "let x=`<\\/script>\\u00E9<\\/script>`;");
}

#[test]
fn tagged_template_is_not_escaped() {
    // Asserted separately because the expected output is intentionally not ASCII.
    test_options("let x = tag`café ${`naïve`}`;", "let x = tag`café ${`na\\u00EFve`}`;\n", ascii());
    let source = "tag`é${tag`ü${`ñ`}ö`}ø${`á`}å`; `é`;";
    test_options(source, "tag`é${tag`ü${`\\u00F1`}ö`}ø${`\\u00E1`}å`;\n`\\u00E9`;\n", ascii());
    test_options(source, "tag`é${tag`ü${`\\u00F1`}ö`}ø${`\\u00E1`}å`;`\\u00E9`;", ascii_min());
}

#[test]
fn jsx_is_not_escaped() {
    // JSX names, attribute strings and text are preserved; only embedded JS expressions
    // receive Unicode escapes.
    test_options(
        "<Кнопка label='é' title={'ü'}>ø</Кнопка>;",
        "<Кнопка label=\"é\" title={\"\\u00FC\"}>ø</Кнопка>;\n",
        ascii(),
    );
}

mod sourcemap {
    use super::*;

    type Position = (u32, u32);

    #[track_caller]
    fn test(source: &str, minify: bool, mappings: &[(Position, Position)]) {
        let allocator = Allocator::default();
        let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
        assert!(parsed.diagnostics.is_empty());
        let map = Codegen::new()
            .with_options(CodegenOptions { minify, ..ascii() })
            .build(&parsed.program)
            .map
            .expect("sourcemap should be generated");
        for &(src, dst) in mappings {
            assert!(
                map.get_tokens().any(|token| {
                    (token.get_src_line(), token.get_src_col()) == src
                        && (token.get_dst_line(), token.get_dst_col()) == dst
                }),
                "missing mapping {src:?} -> {dst:?} (minify={minify}) for {source:?}",
            );
        }
    }

    #[test]
    fn escapes_shift_generated_columns() {
        let source = "const café = '😀'; café(next);";
        // Source columns count the astral character as two UTF-16 code units.
        test(source, false, &[((0, 19), (1, 0)), ((0, 24), (1, 10))]);
        test(source, true, &[((0, 19), (0, 28)), ((0, 24), (0, 38))]);
    }

    #[test]
    fn template_separators_collapse_generated_lines() {
        for separator in ['\u{2028}', '\u{2029}'] {
            let source = format!("const s = `é{separator}${{next}}`; after();");
            test(&source, false, &[((1, 2), (0, 25)), ((1, 10), (1, 0))]);
            test(&source, true, &[((1, 2), (0, 23)), ((1, 10), (0, 30))]);
        }
    }
}

mod cjs_direct_exports {
    use super::*;

    #[test]
    fn direct_property_assignments() {
        // `exports.<non-ascii> = ...` and `module.exports.<non-ascii> = ...` become computed
        // plain-string keys so `cjs-module-lexer` still detects the named export.
        test("exports.café = 1;", "exports[\"caf\\u00E9\"] = 1;\n");
        test_minify("exports.café = 1;", "exports[\"caf\\u00E9\"]=1;");
        test("module.exports.café = 1;", "module.exports[\"caf\\u00E9\"] = 1;\n");
        test_minify("module.exports.café = 1;", "module.exports[\"caf\\u00E9\"]=1;");

        // Above-BMP identifiers (UTF-16 surrogate pairs) use ES2015 code point escapes.
        test("exports.𠮷 = 1;", "exports[\"\\u{20BB7}\"] = 1;\n");
        test_minify("exports.𠮷 = 1;", "exports[\"\\u{20BB7}\"]=1;");
        test("module.exports.𠮷 = 1;", "module.exports[\"\\u{20BB7}\"] = 1;\n");
        test_minify("module.exports.𠮷 = 1;", "module.exports[\"\\u{20BB7}\"]=1;");

        // Unicode escapes in source identifiers: non-ASCII becomes a computed string key,
        // while ASCII stays a plain dot access.
        test("exports.caf\\u00e9 = 1;", "exports[\"caf\\u00E9\"] = 1;\n");
        test_minify("exports.caf\\u00e9 = 1;", "exports[\"caf\\u00E9\"]=1;");
        test("exports.\\u0061 = 1;", "exports.a = 1;\n");
        test_minify("exports.\\u0061 = 1;", "exports.a=1;");

        // Chained, parenthesized, and `void 0` assignments.
        test(
            "exports.café = module.exports.naïve = 1;",
            "exports[\"caf\\u00E9\"] = module.exports[\"na\\u00EFve\"] = 1;\n",
        );
        test_minify(
            "exports.café = module.exports.naïve = 1;",
            "exports[\"caf\\u00E9\"]=module.exports[\"na\\u00EFve\"]=1;",
        );
        test("a = exports.café = 1;", "a = exports[\"caf\\u00E9\"] = 1;\n");
        test_minify("a = exports.café = 1;", "a=exports[\"caf\\u00E9\"]=1;");
        test("const f = () => exports.café = 1;", "const f = () => exports[\"caf\\u00E9\"] = 1;\n");
        test_minify("const f = () => exports.café = 1;", "const f=()=>exports[\"caf\\u00E9\"]=1;");
        test("exports.café = void 0;", "exports[\"caf\\u00E9\"] = void 0;\n");
        test_minify("exports.café = void 0;", "exports[\"caf\\u00E9\"]=void 0;");
        // Redundant parentheses around the receiver are stripped on print, so they must match too.
        test("(exports).café = 1;", "exports[\"caf\\u00E9\"] = 1;\n");
        test_minify("(exports).café = 1;", "exports[\"caf\\u00E9\"]=1;");
        test("((exports)).café = 1;", "exports[\"caf\\u00E9\"] = 1;\n");
        test_minify("((exports)).café = 1;", "exports[\"caf\\u00E9\"]=1;");
        test("(module.exports).café = 1;", "module.exports[\"caf\\u00E9\"] = 1;\n");
        test_minify("(module.exports).café = 1;", "module.exports[\"caf\\u00E9\"]=1;");
        test("(module).exports.café = 1;", "module.exports[\"caf\\u00E9\"] = 1;\n");
        test_minify("(module).exports.café = 1;", "module.exports[\"caf\\u00E9\"]=1;");
        test("(exports.café) = 1;", "exports[\"caf\\u00E9\"] = 1;\n");
        test_minify("(exports.café) = 1;", "exports[\"caf\\u00E9\"]=1;");
        // TypeScript assertions stay untouched (only redundant parentheses are unwrapped).
        test("(exports as any).café = 1;", "(exports as any).caf\\u00E9 = 1;\n");
        test_minify("(exports as any).café = 1;", "(exports as any).caf\\u00E9=1;");

        // `single_quote` is respected when not minifying.
        test_options(
            "exports.café = 1;",
            "exports['caf\\u00E9'] = 1;\n",
            CodegenOptions { single_quote: true, ..ascii() },
        );
        test_options(
            "exports.café = 1;",
            "exports[\"caf\\u00E9\"]=1;",
            CodegenOptions { single_quote: true, ..ascii_min() },
        );

        // Existing computed string keys (including quotes, backslashes, and surrogates) remain
        // plain strings (never backticks) under `minify`.
        test(
            "exports['café'] = 1; module.exports['naïve'] = 2; exports['a\"b\\'c\\\\é'] = 3; exports['\\uD842\\uDFB7'] = 4; exports['\\uD800'] = 5;",
            "exports[\"caf\\u00E9\"] = 1;\nmodule.exports[\"na\\u00EFve\"] = 2;\nexports[\"a\\\"b'c\\\\\\u00E9\"] = 3;\nexports[\"\\u{20BB7}\"] = 4;\nexports[\"\\ud800\"] = 5;\n",
        );
        test_minify(
            "exports['café'] = 1; module.exports['naïve'] = 2; exports['a\"b\\'c\\\\é'] = 3; exports['\\uD842\\uDFB7'] = 4; exports['\\uD800'] = 5;",
            "exports[\"caf\\u00E9\"]=1;module.exports[\"na\\u00EFve\"]=2;exports[\"a\\\"b'c\\\\\\u00E9\"]=3;exports[\"\\u{20BB7}\"]=4;exports[\"\\ud800\"]=5;",
        );

        // ASCII identifiers stay dot accesses.
        test(
            "exports.foo = 1; module.exports.bar = 2; exports.default = 3;",
            "exports.foo = 1;\nmodule.exports.bar = 2;\nexports.default = 3;\n",
        );
        test_minify(
            "exports.foo = 1; module.exports.bar = 2; exports.default = 3;",
            "exports.foo=1;module.exports.bar=2;exports.default=3;",
        );

        // Non-CJS objects, nested targets, reads, compound/update/for-of/destructuring
        // assignments stay dot accesses.
        test(
            "foo.café = 1; obj.exports.café = 1; this.exports.café = 1; a.module.exports.café = 1; exports.café.bar = 1; exports.nested.café = 1; module.exports.nested.café = 1; module['exports'].café = 1; console.log(exports.café); exports.café++; exports.café += 1; exports.café ||= 1; exports.café ??= 1; for (exports.café of xs) {} ({ a: exports.café } = obj); [exports.café] = arr;",
            "foo.caf\\u00E9 = 1;\nobj.exports.caf\\u00E9 = 1;\nthis.exports.caf\\u00E9 = 1;\na.module.exports.caf\\u00E9 = 1;\nexports.caf\\u00E9.bar = 1;\nexports.nested.caf\\u00E9 = 1;\nmodule.exports.nested.caf\\u00E9 = 1;\nmodule[\"exports\"].caf\\u00E9 = 1;\nconsole.log(exports.caf\\u00E9);\nexports.caf\\u00E9++;\nexports.caf\\u00E9 += 1;\nexports.caf\\u00E9 ||= 1;\nexports.caf\\u00E9 ??= 1;\nfor (exports.caf\\u00E9 of xs) {}\n({a: exports.caf\\u00E9} = obj);\n[exports.caf\\u00E9] = arr;\n",
        );
        test_minify(
            "foo.café = 1; obj.exports.café = 1; this.exports.café = 1; a.module.exports.café = 1; exports.café.bar = 1; exports.nested.café = 1; module.exports.nested.café = 1; module['exports'].café = 1; console.log(exports.café); exports.café++; exports.café += 1; exports.café ||= 1; exports.café ??= 1; for (exports.café of xs) {} ({ a: exports.café } = obj); [exports.café] = arr;",
            "foo.caf\\u00E9=1;obj.exports.caf\\u00E9=1;this.exports.caf\\u00E9=1;a.module.exports.caf\\u00E9=1;exports.caf\\u00E9.bar=1;exports.nested.caf\\u00E9=1;module.exports.nested.caf\\u00E9=1;module[`exports`].caf\\u00E9=1;console.log(exports.caf\\u00E9);exports.caf\\u00E9++;exports.caf\\u00E9+=1;exports.caf\\u00E9||=1;exports.caf\\u00E9??=1;for(exports.caf\\u00E9 of xs){}({a:exports.caf\\u00E9}=obj);[exports.caf\\u00E9]=arr;",
        );

        // Object-literal `module.exports = { ... }` (including nested re-exports) is untouched.
        test(
            "const café = 1, x = 2; module.exports = { ...require('./dep'), a: café, b: x };",
            "const caf\\u00E9 = 1, x = 2;\nmodule.exports = {\n\t...require(\"./dep\"),\n\ta: caf\\u00E9,\n\tb: x\n};\n",
        );
        test_minify(
            "const café = 1, x = 2; module.exports = { ...require('./dep'), a: café, b: x };",
            "const caf\\u00E9=1,x=2;module.exports={...require(\"./dep\"),a:caf\\u00E9,b:x};",
        );

        // Without `ascii_only`, dot assignments are untouched.
        test_options(
            "exports.café = 1; module.exports.naïve = 2;",
            "exports.café = 1;\nmodule.exports.naïve = 2;\n",
            default_options(),
        );
        test_options(
            "exports.café = 1; module.exports.naïve = 2;",
            "exports.café=1;module.exports.naïve=2;",
            CodegenOptions::minify(),
        );
    }

    #[test]
    fn respects_scoping_renames() {
        let source = "function f(exports, module) { exports.café = 1; module.exports.naïve = 2; } exports.café = 3; module.exports.naïve = 4;";
        for minify in [false, true] {
            let allocator = Allocator::default();
            let parsed = Source::from_str(source, SourceType::cjs(), &allocator).parse();
            assert!(parsed.diagnostics.is_empty());
            let semantic = SemanticBuilder::new().build(&parsed.program);
            assert!(semantic.diagnostics.is_empty());
            let mut scoping = semantic.semantic.into_scoping();
            let symbol_ids: Vec<_> = scoping.symbol_ids().collect();
            for symbol_id in symbol_ids {
                match scoping.symbol_name(symbol_id) {
                    "exports" => scoping.set_symbol_name(symbol_id, "e".into()),
                    "module" => scoping.set_symbol_name(symbol_id, "m".into()),
                    _ => {}
                }
            }
            let code = Codegen::new()
                .with_options(CodegenOptions { minify, ..ascii() })
                .with_scoping(Some(scoping))
                .build(&parsed.program)
                .code;
            let expected = if minify {
                "function f(e,m){e.caf\\u00E9=1;m.exports.na\\u00EFve=2}exports[\"caf\\u00E9\"]=3;module.exports[\"na\\u00EFve\"]=4;"
            } else {
                "function f(e, m) {\n\te.caf\\u00E9 = 1;\n\tm.exports.na\\u00EFve = 2;\n}\nexports[\"caf\\u00E9\"] = 3;\nmodule.exports[\"na\\u00EFve\"] = 4;\n"
            };
            assert_eq!(code, expected);
        }
    }

    #[test]
    fn reprint_is_idempotent() {
        let cases = [
            "exports.café = 1;",
            "module.exports.café = 1;",
            "(exports).café = 1;",
            "((exports)).café = 1;",
            "(module.exports).café = 1;",
            "(module).exports.café = 1;",
            "(exports.café) = 1;",
            "exports.𠮷 = 1;",
            "exports.caf\\u00e9 = module.exports.naïve = 1;",
            "exports['café'] = 1; exports['a\"b\\'c\\\\é'] = 2; exports['a\\nb\\0😀\\uD800é'] = 3;",
            "const café = 1, x = 2; module.exports = { ...require('./dep'), a: café, b: x };",
        ];
        let option_sets = [
            ascii(),
            ascii_min(),
            CodegenOptions { single_quote: true, ..ascii() },
            CodegenOptions { single_quote: true, ..ascii_min() },
        ];
        for source in cases {
            for opts in &option_sets {
                let first = {
                    let allocator = Allocator::default();
                    let parsed = Source::from_str(source, SourceType::cjs(), &allocator).parse();
                    assert!(parsed.diagnostics.is_empty(), "{source}: {:?}", parsed.diagnostics);
                    Codegen::new().with_options(opts.clone()).build(&parsed.program).code
                };
                assert!(first.is_ascii(), "first print must be ASCII: {first:?}");
                let second = {
                    let allocator = Allocator::default();
                    let parsed = Source::from_str(&first, SourceType::cjs(), &allocator).parse();
                    assert!(parsed.diagnostics.is_empty(), "{first}: {:?}", parsed.diagnostics);
                    Codegen::new().with_options(opts.clone()).build(&parsed.program).code
                };
                assert_eq!(first, second, "second print drifted for {source:?} ({opts:?})");
            }
        }
    }

    #[test]
    #[cfg(all(not(target_endian = "big"), target_pointer_width = "64"))] // we run big endian tests on docker that does not have node installed; skip 32-bit as well
    fn node_named_import_interop() {
        struct TempDir(std::path::PathBuf);
        impl Drop for TempDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }

        let unique =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let dir = TempDir(
            std::env::temp_dir()
                .join(format!("oxc-codegen-cjs-direct-exports-{}-{unique}", std::process::id())),
        );
        std::fs::create_dir_all(&dir.0).unwrap();

        // Helper module for verifying that `module.exports = { ...require(...) }` is unaffected.
        std::fs::write(dir.0.join("nested.cjs"), "exports.fromNested = 42;\n").unwrap();

        let cases: &[(&str, &str, &[&str])] = &[
            ("exports_bmp", "exports.café = 1;", &["café"]),
            ("module_exports_bmp", "module.exports.café = 2;", &["café"]),
            ("astral_and_bmp", "exports.𠮷 = 3; module.exports.naïve = 4;", &["𠮷", "naïve"]),
            ("chained", "exports.café = module.exports.naïve = 5;", &["café", "naïve"]),
            ("void0_then_assign", "exports.café = void 0; exports.café = 6;", &["café"]),
            (
                "computed_quotes_and_escapes",
                "exports['café'] = 7; module.exports['a\"b\\'c\\\\é'] = 8;",
                &["café", "a\"b'c\\é"],
            ),
            (
                "nested_reexport_untouched",
                "const x = 9; module.exports = { ...require('./nested.cjs'), a: x };",
                &["a", "fromNested"],
            ),
        ];

        let mut manifest = Vec::new();
        for &(name, source, expected) in cases {
            for (label, opts) in [
                ("utf8", default_options()),
                ("utf8_min", CodegenOptions::minify()),
                ("ascii", ascii()),
                ("ascii_min", ascii_min()),
            ] {
                let allocator = Allocator::default();
                let parsed = Source::from_str(source, SourceType::cjs(), &allocator).parse();
                assert!(parsed.diagnostics.is_empty(), "{name}: {:?}", parsed.diagnostics);
                let code = Codegen::new().with_options(opts).build(&parsed.program).code;
                if label.starts_with("ascii") {
                    assert!(code.is_ascii(), "{name} ({label}) must be ASCII: {code:?}");
                }
                let filename = format!("{name}_{label}.cjs");
                std::fs::write(dir.0.join(&filename), &code).unwrap();
                manifest.push((name, label, filename, expected));
            }
        }

        // Also exercise real static ESM `import { café } from "./...cjs"` in both whitespace modes.
        std::fs::write(
            dir.0.join("static_import_check.mjs"),
            "import { café as a } from './exports_bmp_ascii.cjs';\n\
             import { café as b } from './exports_bmp_ascii_min.cjs';\n\
             import { café as c } from './module_exports_bmp_ascii.cjs';\n\
             import { café as d } from './module_exports_bmp_ascii_min.cjs';\n\
             import { 𠮷 as e, naïve as f } from './astral_and_bmp_ascii_min.cjs';\n\
             if (a !== 1 || b !== 1 || c !== 2 || d !== 2 || e !== 3 || f !== 4) {\n\
               throw new Error(`unexpected static import values: ${[a, b, c, d, e, f]}`);\n\
             }\n",
        )
        .unwrap();

        let check_script = r#"
import { pathToFileURL } from "node:url";
import path from "node:path";

const dir = process.argv[1];
const manifest = JSON.parse(process.argv[2]);
const baselines = new Map();
for (const [name, label, file, expected] of manifest) {
  const mod = await import(pathToFileURL(path.join(dir, file)).href);
  const actual = Object.keys(mod).filter((k) => k !== "default" && k !== "module.exports").sort();
  const want = [...expected].sort();
  if (JSON.stringify(actual) !== JSON.stringify(want)) {
    throw new Error(`${file}: expected ${JSON.stringify(want)}, got ${JSON.stringify(actual)}`);
  }
  const modeKey = `${name}:${label.endsWith("_min") ? "min" : "pretty"}`;
  if (label.startsWith("utf8")) {
    baselines.set(modeKey, mod);
  } else {
    const base = baselines.get(modeKey);
    for (const k of actual) {
      if (!Object.is(mod[k], base[k])) {
        throw new Error(`${file}[${k}]: value ${String(mod[k])} !== ${String(base[k])}`);
      }
    }
  }
}
await import(pathToFileURL(path.join(dir, "static_import_check.mjs")).href);
"#;

        let manifest_json = format!(
            "[{}]",
            manifest
                .iter()
                .map(|(name, label, file, expected)| {
                    let exp =
                        expected.iter().map(|s| format!("{s:?}")).collect::<Vec<_>>().join(",");
                    format!("[{name:?},{label:?},{file:?},[{exp}]]")
                })
                .collect::<Vec<_>>()
                .join(",")
        );

        let output = std::process::Command::new("node")
            .args(["--input-type=module", "--eval", check_script])
            .arg(&dir.0)
            .arg(&manifest_json)
            .output()
            .expect("node should be available");
        assert!(
            output.status.success(),
            "Node CJS named-export check failed:\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
    }
}
