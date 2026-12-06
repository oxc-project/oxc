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

mod cjs_named_exports {
    use super::*;

    #[test]
    fn direct_property_assignments() {
        // `exports.<non-ascii> = ...` and `module.exports.<non-ascii> = ...` become computed
        // plain-string keys so `cjs-module-lexer` still detects the named export.
        test("exports.café = 1;", "exports[\"caf\\u00E9\"] = 1;\n");
        test_minify("exports.café = 1;", "exports[\"caf\\u00E9\"]=1;");
        test("module.exports.café = 1;", "module.exports[\"caf\\u00E9\"] = 1;\n");
        test_minify("module.exports.café = 1;", "module.exports[\"caf\\u00E9\"]=1;");
        test("exports.𠮷 = 1;", "exports[\"\\u{20BB7}\"] = 1;\n");
        test_minify("exports.𠮷 = 1;", "exports[\"\\u{20BB7}\"]=1;");
        test(
            "exports.café = module.exports.naïve = 1;",
            "exports[\"caf\\u00E9\"] = module.exports[\"na\\u00EFve\"] = 1;\n",
        );
        test_minify(
            "exports.café = module.exports.naïve = 1;",
            "exports[\"caf\\u00E9\"]=module.exports[\"na\\u00EFve\"]=1;",
        );
        // `single_quote` is respected when not minifying.
        test_options(
            "exports.café = 1;",
            "exports['caf\\u00E9'] = 1;\n",
            CodegenOptions { single_quote: true, ..ascii() },
        );
        // Existing computed string keys remain plain strings (never backticks) under `minify`.
        test(
            "exports['café'] = 1; module.exports['naïve'] = 2;",
            "exports[\"caf\\u00E9\"] = 1;\nmodule.exports[\"na\\u00EFve\"] = 2;\n",
        );
        test_minify(
            "exports['café'] = 1; module.exports['naïve'] = 2;",
            "exports[\"caf\\u00E9\"]=1;module.exports[\"na\\u00EFve\"]=2;",
        );
        // Non-CJS objects, reads, and compound assignments stay dot accesses.
        test(
            "foo.café = 1; obj.exports.café = 1; console.log(exports.café); exports.café += 1;",
            "foo.caf\\u00E9 = 1;\nobj.exports.caf\\u00E9 = 1;\nconsole.log(exports.caf\\u00E9);\nexports.caf\\u00E9 += 1;\n",
        );
        test_minify(
            "foo.café = 1; obj.exports.café = 1; console.log(exports.café); exports.café += 1;",
            "foo.caf\\u00E9=1;obj.exports.caf\\u00E9=1;console.log(exports.caf\\u00E9);exports.caf\\u00E9+=1;",
        );
        // Without `ascii_only`, dot assignments are untouched.
        test_options("exports.café = 1;", "exports.café = 1;\n", default_options());
        test_options("exports.café = 1;", "exports.café=1;", CodegenOptions::minify());
    }

    #[test]
    fn object_literal_exports() {
        // Non-ASCII property key with ASCII value: quoting the key suffices, no hint needed.
        test(
            "const a = 1, x = 2; module.exports = { café: a, b: x };",
            "const a = 1, x = 2;\nmodule.exports = {\n\t\"caf\\u00E9\": a,\n\tb: x\n};\n",
        );
        test_minify(
            "const a = 1, x = 2; module.exports = { café: a, b: x };",
            "const a=1,x=2;module.exports={\"caf\\u00E9\":a,b:x};",
        );
        // Single shorthand / single escaped value always emits a hint so C/WASM
        // `cjs-module-lexer` (<= 2.2.0) also preserves the export.
        test(
            "const café = 1; module.exports = { café };",
            "const caf\\u00E9 = 1;\n0 && (module.exports = { \"caf\\u00E9\": null }), module.exports = { \"caf\\u00E9\": caf\\u00E9 };\n",
        );
        test_minify(
            "const café = 1; module.exports = { café };",
            "const caf\\u00E9=1;0&&(module.exports={\"caf\\u00E9\":null}),module.exports={\"caf\\u00E9\":caf\\u00E9};",
        );
        test(
            "const café = 1; module.exports = { a: café };",
            "const caf\\u00E9 = 1;\n0 && (module.exports = { a: null }), module.exports = { a: caf\\u00E9 };\n",
        );
        test_minify(
            "const café = 1; module.exports = { a: café };",
            "const caf\\u00E9=1;0&&(module.exports={a:null}),module.exports={a:caf\\u00E9};",
        );
        // Value identifier starting with non-ASCII also emits a hint.
        test(
            "const é = 1; module.exports = { é };",
            "const \\u00E9 = 1;\n0 && (module.exports = { \"\\u00E9\": null }), module.exports = { \"\\u00E9\": \\u00E9 };\n",
        );
        test_minify(
            "const é = 1; module.exports = { é };",
            "const \\u00E9=1;0&&(module.exports={\"\\u00E9\":null}),module.exports={\"\\u00E9\":\\u00E9};",
        );
        test(
            "const é = 1; module.exports = { a: é };",
            "const \\u00E9 = 1;\n0 && (module.exports = { a: null }), module.exports = { a: \\u00E9 };\n",
        );
        // Escaped value identifier followed by another export (issue #26514).
        test(
            "const café = 1, x = 2; module.exports = { a: café, b: x };",
            "const caf\\u00E9 = 1, x = 2;\n0 && (module.exports = { a: null, b: null }), module.exports = {\n\ta: caf\\u00E9,\n\tb: x\n};\n",
        );
        test_minify(
            "const café = 1, x = 2; module.exports = { a: café, b: x };",
            "const caf\\u00E9=1,x=2;0&&(module.exports={a:null,b:null}),module.exports={a:caf\\u00E9,b:x};",
        );
        // Non-ASCII shorthand followed by another export.
        test(
            "const café = 1, x = 2; module.exports = { café, x };",
            "const caf\\u00E9 = 1, x = 2;\n0 && (module.exports = { \"caf\\u00E9\": null, x: null }), module.exports = {\n\t\"caf\\u00E9\": caf\\u00E9,\n\tx\n};\n",
        );
        test_minify(
            "const café = 1, x = 2; module.exports = { café, x };",
            "const caf\\u00E9=1,x=2;0&&(module.exports={\"caf\\u00E9\":null,x:null}),module.exports={\"caf\\u00E9\":caf\\u00E9,x};",
        );
        // Leading ASCII properties are already detected by the real literal; hint starts at the break.
        test_minify(
            "const p = 0, café = 1, x = 2; module.exports = { p, a: café, b: x };",
            "const p=0,caf\\u00E9=1,x=2;0&&(module.exports={a:null,b:null}),module.exports={p,a:caf\\u00E9,b:x};",
        );
        // Escaped spread followed by another export.
        test_minify(
            "const café = { z: 1 }, x = 2; module.exports = { ...café, b: x };",
            "const caf\\u00E9={z:1},x=2;0&&(module.exports={b:null}),module.exports={...caf\\u00E9,b:x};",
        );
        // Preceding `...require(...)` re-export stays intact on the real object literal.
        test_minify(
            "const café = 1, x = 2; module.exports = { ...require('./dep.cjs'), a: café, b: x };",
            "const caf\\u00E9=1,x=2;0&&(module.exports={a:null,b:null}),module.exports={...require(\"./dep.cjs\"),a:caf\\u00E9,b:x};",
        );
        // Post-break `...require(...)` re-export emits the hint via `|| 0 && (...)` after the
        // real assignment so `clearReexports()` on the real assignment does not wipe it out.
        test_minify(
            "const café = 1; module.exports = { a: café, ...require('./dep.cjs') };",
            "const caf\\u00E9=1;(module.exports={a:caf\\u00E9,...require(\"./dep.cjs\")})||0&&(module.exports={...require(\"./dep.cjs\"),a:null});",
        );
        test_minify(
            "const café = { z: 9 }; module.exports = { ...café, ...require('./dep.cjs') };",
            "const caf\\u00E9={z:9};(module.exports={...caf\\u00E9,...require(\"./dep.cjs\")})||0&&(module.exports={...require(\"./dep.cjs\")});",
        );
        test_minify(
            "const café = 1, x = 2; module.exports = { ...require('./dep.cjs'), a: café, ...require('./dep2.cjs'), b: x };",
            "const caf\\u00E9=1,x=2;(module.exports={...require(\"./dep.cjs\"),a:caf\\u00E9,...require(\"./dep2.cjs\"),b:x})||0&&(module.exports={...require(\"./dep.cjs\"),...require(\"./dep2.cjs\"),a:null,b:null});",
        );
        test_minify(
            "const café = 1; const r = null ?? (module.exports = { a: café, ...require('./dep.cjs') });",
            "const caf\\u00E9=1;const r=null??((module.exports={a:caf\\u00E9,...require(\"./dep.cjs\")})||0&&(module.exports={...require(\"./dep.cjs\"),a:null}));",
        );
        // Left operand of `??` must also wrap `||` to avoid `SyntaxError: Unexpected token '??'`.
        test_minify(
            "const café = 1, fallback = 2; const r = (module.exports = { a: café, ...require('./dep.cjs') }) ?? fallback;",
            "const caf\\u00E9=1,fallback=2;const r=((module.exports={a:caf\\u00E9,...require(\"./dep.cjs\")})||0&&(module.exports={...require(\"./dep.cjs\"),a:null}))??fallback;",
        );
        // Parenthesized `...(require(...))` spread is unwrapped by codegen and still tracked as a re-export.
        test_minify(
            "const café = 1; module.exports = { a: café, ...(require('./dep.cjs')) };",
            "const caf\\u00E9=1;(module.exports={a:caf\\u00E9,...require(\"./dep.cjs\")})||0&&(module.exports={...require(\"./dep.cjs\"),a:null});",
        );
        // Compound values whose leading token is an identifier export their key before stopping.
        test_minify(
            "const café = 1; module.exports = { a: café, b: function() {}, c: x };",
            "const caf\\u00E9=1;0&&(module.exports={a:null,b:null}),module.exports={a:caf\\u00E9,b:function(){},c:x};",
        );
        test_minify(
            "const café = 1; module.exports = { a: café, b: _dep.x, c: x };",
            "const caf\\u00E9=1;0&&(module.exports={a:null,b:null}),module.exports={a:caf\\u00E9,b:_dep.x,c:x};",
        );
        test_minify(
            "const café = 1; module.exports = { a: café, b: fn(), c: x };",
            "const caf\\u00E9=1;0&&(module.exports={a:null,b:null}),module.exports={a:caf\\u00E9,b:fn(),c:x};",
        );
        test_minify(
            "const é = { x: 1 }; module.exports = { a: é.x };",
            "const \\u00E9={x:1};0&&(module.exports={a:null}),module.exports={a:\\u00E9.x};",
        );
        test_minify(
            "const 依赖 = { x: 1 }; module.exports = { a: 依赖.x };",
            "const \\u4F9D\\u8D56={x:1};0&&(module.exports={a:null}),module.exports={a:\\u4F9D\\u8D56.x};",
        );
        test_minify(
            "const é = 1; module.exports = { a: é + 1 };",
            "const \\u00E9=1;0&&(module.exports={a:null}),module.exports={a:\\u00E9+1};",
        );
        // Compound values NOT starting with an identifier (`!é`, `(é = 1) + 2`, `(é + x) * 2`) do not emit a hint.
        test_minify(
            "const é = { x: 1 }; module.exports = { a: !é };",
            "const \\u00E9={x:1};module.exports={a:!\\u00E9};",
        );
        test_minify(
            "let é = 0; module.exports = { a: (é = 1) + 2 };",
            "let \\u00E9=0;module.exports={a:(\\u00E9=1)+2};",
        );
        test_minify(
            "const é = 1, x = 2; module.exports = { a: (é + x) * 2 };",
            "const \\u00E9=1,x=2;module.exports={a:(\\u00E9+x)*2};",
        );
        // Nested left-associative binary ops without wrapping still detect leading escaped ident.
        test_minify(
            "const é = 1, x = 2; module.exports = { a: é + x + 1 };",
            "const \\u00E9=1,x=2;0&&(module.exports={a:null}),module.exports={a:\\u00E9+x+1};",
        );
        // Redundant parens stripped by codegen (`(é).x` -> `é.x`) still get a hint.
        test(
            "const é = { x: 1 }; module.exports = { a: (é).x };",
            "const \\u00E9 = { x: 1 };\n0 && (module.exports = { a: null }), module.exports = { a: \\u00E9.x };\n",
        );
        // Non-ASCII key with ASCII-leading compound value: quoting the key suffices.
        test_minify(
            "module.exports = { café: function() {} };",
            "module.exports={\"caf\\u00E9\":function(){}};",
        );
        // Arrow functions: unparenthesized single param only under `minify: true`.
        test(
            "const café = 1; module.exports = { a: café, b: x => x };",
            "const caf\\u00E9 = 1;\n0 && (module.exports = { a: null }), module.exports = {\n\ta: caf\\u00E9,\n\tb: (x) => x\n};\n",
        );
        test_minify(
            "const café = 1; module.exports = { a: café, b: x => x };",
            "const caf\\u00E9=1;0&&(module.exports={a:null,b:null}),module.exports={a:caf\\u00E9,b:x=>x};",
        );
        test("module.exports = { a: é => é };", "module.exports = { a: (\\u00E9) => \\u00E9 };\n");
        test_minify(
            "module.exports = { a: é => é };",
            "0&&(module.exports={a:null}),module.exports={a:\\u00E9=>\\u00E9};",
        );
        // Non-ASCII method property: quote method key and emit hint.
        test_minify(
            "module.exports = { café() {} };",
            "0&&(module.exports={\"caf\\u00E9\":null}),module.exports={\"caf\\u00E9\"(){}};",
        );
        // Non-ASCII key with non-identifier value: quote key (avoids phantom truncated export), no hint.
        test("module.exports = { café: 1 };", "module.exports = { \"caf\\u00E9\": 1 };\n");
        test_minify("module.exports = { café: 1 };", "module.exports={\"caf\\u00E9\":1};");
        // Duplicate keys (including `__proto__`) are deduplicated in the hint.
        test_minify(
            "const café = 1, x = 2; module.exports = { a: café, __proto__: x, '__proto__': x, a: x, b: x };",
            "const caf\\u00E9=1,x=2;0&&(module.exports={a:null,__proto__:null,b:null}),module.exports={a:caf\\u00E9,__proto__:x,\"__proto__\":x,a:x,b:x};",
        );
        // Precedence and keyword-boundary positions.
        test_minify(
            "const café = 1, x = 2; const r = module.exports = { a: café, b: x };",
            "const caf\\u00E9=1,x=2;const r=(0&&(module.exports={a:null,b:null}),module.exports={a:caf\\u00E9,b:x});",
        );
        test_minify(
            "const café = 1, x = 2; const f = () => module.exports = { a: café, b: x };",
            "const caf\\u00E9=1,x=2;const f=()=>(0&&(module.exports={a:null,b:null}),module.exports={a:caf\\u00E9,b:x});",
        );
        test_minify(
            "function f() { return module.exports = { a: café, b: x }; }",
            "function f(){return 0&&(module.exports={a:null,b:null}),module.exports={a:caf\\u00E9,b:x}}",
        );
        test_minify(
            "if (cond) module.exports = { a: café, b: x };",
            "if(cond)0&&(module.exports={a:null,b:null}),module.exports={a:caf\\u00E9,b:x};",
        );
        // Non-CJS object literals and `exports = { ... }` (not detected by cjs-module-lexer) are untouched.
        test_minify(
            "const o = { a: café, b: x }; exports = { café, b: x };",
            "const o={a:caf\\u00E9,b:x};exports={caf\\u00E9,b:x};",
        );
    }

    #[test]
    fn define_property_getter_exports() {
        test(
            "Object.defineProperty(exports, 'café', { enumerable: true, get: function() { return _dep.café; } });",
            "Object.defineProperty(exports, \"caf\\u00E9\", {\n\tenumerable: true,\n\tget: function() {\n\t\treturn _dep[\"caf\\u00E9\"];\n\t}\n});\n",
        );
        test_minify(
            "Object.defineProperty(exports, 'café', { enumerable: true, get: function() { return _dep.café; } });",
            "Object.defineProperty(exports,\"caf\\u00E9\",{enumerable:true,get:function(){return _dep[\"caf\\u00E9\"]}});",
        );
        test_minify(
            "Object.defineProperty(module.exports, 'café', { enumerable: true, get() { return _dep.café; } });",
            "Object.defineProperty(module.exports,\"caf\\u00E9\",{enumerable:true,get(){return _dep[\"caf\\u00E9\"]}});",
        );
        test_minify(
            "Object.defineProperty(exports, 'café', { enumerable: true, get() { return _dep['café']; } });",
            "Object.defineProperty(exports,\"caf\\u00E9\",{enumerable:true,get(){return _dep[\"caf\\u00E9\"]}});",
        );
        // Non-exports targets are unaffected.
        test_minify(
            "Object.defineProperty(obj, 'café', { enumerable: true, get() { return _dep.café; } });",
            "Object.defineProperty(obj,\"caf\\u00E9\",{enumerable:true,get(){return _dep.caf\\u00E9}});",
        );
        // Non-minified mode preserves argument comments when rewriting the getter descriptor.
        test(
            "Object.defineProperty(/* a */ exports, /* b */ 'café', { enumerable: true, get() { return _dep.café; } } /* c */);",
            "Object.defineProperty(\n\t/* a */\n\texports,\n\t/* b */\n\t\"caf\\u00E9\",\n\t{\n\t\tenumerable: true,\n\t\tget() {\n\t\t\treturn _dep[\"caf\\u00E9\"];\n\t\t}\n\t}\n\t/* c */\n);\n",
        );
    }

    #[test]
    fn respects_symbol_renames() {
        // When mangling renames local `café` to ASCII `a`, no hint is needed.
        let source = "function f() { const café = 1, x = 2; module.exports = { a: café, b: x }; }";
        let allocator = Allocator::default();
        let parsed = Source::from_str(source, SourceType::cjs(), &allocator).parse();
        assert!(parsed.diagnostics.is_empty());
        let semantic = SemanticBuilder::new().build(&parsed.program);
        assert!(semantic.diagnostics.is_empty());
        let mut scoping = semantic.semantic.into_scoping();
        let symbol_id = scoping.symbol_ids().find(|&id| scoping.symbol_name(id) == "café").unwrap();
        scoping.set_symbol_name(symbol_id, "v".into());
        let code = Codegen::new()
            .with_options(ascii_min())
            .with_scoping(Some(scoping))
            .build(&parsed.program)
            .code;
        assert_eq!(code, "function f(){const v=1,x=2;module.exports={a:v,b:x}}");

        // When a shadowed `exports` parameter is renamed to `e`, dot access is kept.
        let source = "function f(exports) { exports.café = 1; }";
        let allocator = Allocator::default();
        let parsed = Source::from_str(source, SourceType::cjs(), &allocator).parse();
        assert!(parsed.diagnostics.is_empty());
        let semantic = SemanticBuilder::new().build(&parsed.program);
        assert!(semantic.diagnostics.is_empty());
        let mut scoping = semantic.semantic.into_scoping();
        let symbol_id =
            scoping.symbol_ids().find(|&id| scoping.symbol_name(id) == "exports").unwrap();
        scoping.set_symbol_name(symbol_id, "e".into());
        let code = Codegen::new()
            .with_options(ascii_min())
            .with_scoping(Some(scoping))
            .build(&parsed.program)
            .code;
        assert_eq!(code, "function f(e){e.caf\\u00E9=1}");
    }

    #[test]
    fn node_named_import_interop() {
        struct TempDir(std::path::PathBuf);
        impl Drop for TempDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }

        let unique = format!(
            "oxc-codegen-ascii-cjs-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos(),
        );
        let dir = TempDir(std::env::temp_dir().join(unique));
        std::fs::create_dir_all(&dir.0).unwrap();
        std::fs::write(dir.0.join("dep.cjs"), "exports.fromDep = 42;\n").unwrap();
        std::fs::write(dir.0.join("dep2.cjs"), "exports.fromDep2 = 99;\n").unwrap();

        let cases: &[(&str, &str, &[&str])] = &[
            ("dot_exports", "exports.café = 1;", &["café"]),
            ("dot_module_exports", "module.exports.café = 1;", &["café"]),
            ("dot_astral", "exports.𠮷 = 1;", &["𠮷"]),
            ("dot_chained", "exports.café = module.exports.naïve = 1;", &["café", "naïve"]),
            (
                "obj_non_ascii_key",
                "const a = 1, x = 2; module.exports = { café: a, b: x };",
                &["b", "café"],
            ),
            (
                "obj_escaped_value_then_key",
                "const café = 1, x = 2; module.exports = { a: café, b: x };",
                &["a", "b"],
            ),
            (
                "obj_shorthand_single_ascii_start",
                "const café = 1; module.exports = { café };",
                &["café"],
            ),
            (
                "obj_shorthand_single_non_ascii_start",
                "const é = 1; module.exports = { é };",
                &["é"],
            ),
            (
                "obj_shorthand_then_key",
                "const café = 1, x = 2; module.exports = { café, x };",
                &["café", "x"],
            ),
            ("obj_value_non_ascii_start_only", "const é = 1; module.exports = { a: é };", &["a"]),
            (
                "obj_spread_non_ascii_then_key",
                "const café = { z: 9 }, x = 2; module.exports = { ...café, b: x };",
                &["b"],
            ),
            (
                "obj_reexport_then_escaped_val",
                "const café = 1, x = 2; module.exports = { ...require('./dep.cjs'), a: café, b: x };",
                &["a", "b", "fromDep"],
            ),
            (
                "obj_escaped_val_then_reexport",
                "const café = 1; module.exports = { a: café, ...require('./dep.cjs') };",
                &["a", "fromDep"],
            ),
            (
                "obj_escaped_spread_then_reexport",
                "const café = { z: 9 }; module.exports = { ...café, ...require('./dep.cjs') };",
                &["fromDep"],
            ),
            (
                "obj_escaped_val_then_reexport_then_key",
                "const café = 1, x = 2; module.exports = { a: café, ...require('./dep.cjs'), b: x };",
                &["a", "b", "fromDep"],
            ),
            (
                "obj_pre_and_post_reexports",
                "const café = 1, x = 2; module.exports = { ...require('./dep.cjs'), a: café, ...require('./dep2.cjs'), b: x };",
                &["a", "b", "fromDep", "fromDep2"],
            ),
            (
                "obj_post_reexport_expr_return_value",
                "const café = 1, x = 2; const r = module.exports = { a: café, ...require('./dep.cjs'), b: x }; if (r !== module.exports || r.a !== 1 || r.b !== 2 || r.fromDep !== 42) throw new Error('mismatch');",
                &["a", "b", "fromDep"],
            ),
            (
                "obj_post_reexport_nullish_coalesce",
                "const café = 1; const r = null ?? (module.exports = { a: café, ...require('./dep.cjs') }); if (r !== module.exports || r.a !== 1 || r.fromDep !== 42) throw new Error('mismatch');",
                &["a", "fromDep"],
            ),
            (
                "obj_post_reexport_left_of_nullish_coalesce",
                "const café = 1, fallback = 2; const r = (module.exports = { a: café, ...require('./dep.cjs') }) ?? fallback; if (r !== module.exports || r.a !== 1 || r.fromDep !== 42) throw new Error('mismatch');",
                &["a", "fromDep"],
            ),
            (
                "obj_post_reexport_paren_spread_require",
                "const café = 1; module.exports = { a: café, ...(require('./dep.cjs')) };",
                &["a", "fromDep"],
            ),
            (
                "obj_post_reexport_ternary_and_logical",
                "const café = 1, fallback = 2; const r = ((module.exports = { a: café, ...require('./dep.cjs') }) ? 1 : 0) && ((module.exports = { a: café, ...require('./dep.cjs') }) || fallback); if (r !== module.exports || r.a !== 1 || r.fromDep !== 42) throw new Error('mismatch');",
                &["a", "fromDep"],
            ),
            (
                "obj_post_reexport_if_stmt",
                "const café = 1; if (true) module.exports = { a: café, ...require('./dep.cjs') };",
                &["a", "fromDep"],
            ),
            (
                "obj_compound_stripped_parens_member",
                "const é = { x: 1 }; module.exports = { a: (é).x };",
                &["a"],
            ),
            (
                "obj_compound_wrapped_binary_not_exported",
                "const é = 1, x = 2; module.exports = { a: (é + x) * 2 };",
                &[],
            ),
            (
                "obj_compound_left_assoc_binary",
                "const é = 1, x = 2; module.exports = { a: é + x + 1 };",
                &["a"],
            ),
            (
                "obj_after_escaped_function_val",
                "const café = 1, y = 3; module.exports = { a: café, b: function() { return 2; }, c: y };",
                &["a", "b"],
            ),
            (
                "obj_after_escaped_member_val",
                "const café = 1, _dep = { x: 2 }, y = 3; module.exports = { a: café, b: _dep.x, c: y };",
                &["a", "b"],
            ),
            (
                "obj_after_escaped_call_val",
                "const café = 1, fn = () => 2, y = 3; module.exports = { a: café, b: fn(), c: y };",
                &["a", "b"],
            ),
            (
                "obj_after_escaped_class_and_async_arrow",
                "const café = 1; module.exports = { a: café, b: async () => 2 };",
                &["a", "b"],
            ),
            (
                "obj_after_escaped_non_ident_val",
                "const café = 1, x = 2; module.exports = { a: café, b: !x };",
                &["a"],
            ),
            (
                "obj_compound_leading_escaped_member",
                "const é = { x: 1 }; module.exports = { a: é.x };",
                &["a"],
            ),
            (
                "obj_compound_leading_escaped_cjk_member",
                "const 依赖 = { x: 1 }; module.exports = { a: 依赖.x };",
                &["a"],
            ),
            (
                "obj_compound_leading_escaped_call",
                "const é = () => 1; module.exports = { a: é() };",
                &["a"],
            ),
            (
                "obj_compound_leading_escaped_binary",
                "const é = 1; module.exports = { a: é + 1 };",
                &["a"],
            ),
            (
                "obj_compound_leading_escaped_chain",
                "const é = { x: 1 }; module.exports = { a: é?.x };",
                &["a"],
            ),
            (
                "obj_compound_non_ident_not_exported",
                "const é = { x: 1 }; module.exports = { a: !é };",
                &[],
            ),
            (
                "obj_non_ascii_key_function_val",
                "module.exports = { café: function() { return 1; } };",
                &["café"],
            ),
            ("obj_non_ascii_method", "module.exports = { café() { return 1; } };", &["café"]),
            ("obj_non_ident_no_phantom", "module.exports = { café: 1 };", &[]),
            (
                "obj_expr_return_value",
                "const café = 1, x = 2; const r = module.exports = { a: café, b: x }; if (r !== module.exports || r.a !== 1 || r.b !== 2) throw new Error('mismatch');",
                &["a", "b"],
            ),
            (
                "obj_escaped_value_then_non_ascii_key",
                "const café = 1, x = 2; module.exports = { a: café, naïve: x };",
                &["a", "naïve"],
            ),
            (
                "obj_string_key_escaped_value_then_string_key",
                "const café = 1, x = 2; module.exports = { 'has-dash': café, 'café': x };",
                &["café", "has-dash"],
            ),
            (
                "obj_escaped_value_then_keyword_literals",
                "const café = 1; module.exports = { a: café, b: true, c: false, d: null };",
                &["a", "b", "c", "d"],
            ),
            (
                "obj_non_ascii_key_spread_non_ascii_then_key",
                "const a = 1, naïve = { z: 9 }, x = 2; module.exports = { café: a, ...naïve, b: x };",
                &["b", "café"],
            ),
            (
                "define_property_getter_dot",
                "const _dep = { café: 7 }; Object.defineProperty(exports, 'café', { enumerable: true, get: function() { return _dep.café; } });",
                &["café"],
            ),
            (
                "define_property_getter_method",
                "const _dep = { café: 7 }; Object.defineProperty(module.exports, 'café', { enumerable: true, get() { return _dep.café; } });",
                &["café"],
            ),
            (
                "define_property_value",
                "const café = 7; Object.defineProperty(exports, 'café', { enumerable: true, value: café });",
                &["café"],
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

        // Cases whose detected exports differ between `minify: false` and `minify: true`
        // (unparenthesized single-param arrows): verify `ascii_only` matches `utf8` in each mode.
        let mode_specific: &[(&str, &str, &[&str], &[&str])] = &[
            (
                "obj_after_escaped_arrow_single_param",
                "const café = 1; module.exports = { a: café, b: x => x };",
                &["a"],
                &["a", "b"],
            ),
            ("obj_arrow_escaped_single_param", "module.exports = { a: é => é };", &[], &["a"]),
        ];
        for &(name, source, expected_pretty, expected_min) in mode_specific {
            for (label, opts, expected) in [
                ("utf8", default_options(), expected_pretty),
                ("utf8_min", CodegenOptions::minify(), expected_min),
                ("ascii", ascii(), expected_pretty),
                ("ascii_min", ascii_min(), expected_min),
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
      if (typeof mod[k] !== typeof base[k]) {
        throw new Error(`${file}[${k}]: type ${typeof mod[k]} !== ${typeof base[k]}`);
      }
      if (typeof mod[k] !== "function" && !Object.is(mod[k], base[k])) {
        throw new Error(`${file}[${k}]: value ${String(mod[k])} !== ${String(base[k])}`);
      }
    }
  }
}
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
