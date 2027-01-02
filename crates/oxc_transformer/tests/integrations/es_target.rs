use std::{path::Path, str::FromStr};

use oxc_allocator::Allocator;
use oxc_parser::{ParseOptions, Source};
use oxc_semantic::SemanticBuilder;
use oxc_span::SourceType;
use oxc_transformer::{BabelOptions, DecoratorOptions, ESTarget, TransformOptions, Transformer};

use crate::{codegen, test, test_with_source_type};

#[test]
fn es_target() {
    use std::fmt::Write;

    let cases = [
        ("es6", "a ** b"),
        ("es2015", "a ** b"),
        ("es2016", "async function foo() {}"),
        ("es2017", "({ ...x })"),
        ("es2018", "try {} catch {}"),
        ("es2019", "a?.b"),
        ("es2019", "a ?? b"),
        ("es2020", "a ||= b"),
        ("es2019", "1n ** 2n"), // test target error
        ("es2021", "class foo { static {} }"),
        ("es2021", "class Foo { #a; }"),
        ("es2019", r#"export { foo as "string-name" };"#), // test arbitrary module namespace names warning
        ("es2021", "await fetch('/')"),                    // test top-level await target error
        ("es2022", "await fetch('/')"),                    // no error for es2022
        ("es2021", "async function f() { await fetch('/'); }"), // no error inside async function
        ("es2021", "{ await fetch('/'); }"), // test top-level await in block, should also error
        ("edge120", "using x = g();"),
        ("edge134", "using x = g();"),
        ("es2026", "using x = g(); await using y = h();"),
        ("es2027", "using x = g(); await using y = h();"),
    ];

    // Test no transformation for esnext.
    let options = TransformOptions::from(ESTarget::from_str("esnext").unwrap());
    for (_, case) in cases {
        assert_eq!(test(case, &options), Ok(codegen(case, SourceType::mjs())));
    }

    #[cfg_attr(miri, expect(unused_variables))]
    let snapshot =
        cases.into_iter().enumerate().fold(String::new(), |mut w, (i, (target, case))| {
            let options = TransformOptions::from_target(target).unwrap();
            let result = match test(case, &options) {
                Ok(code) => code,
                Err(errors) => errors
                    .into_iter()
                    .map(|error| error.render_with_source_code(case))
                    .collect::<Vec<_>>()
                    .join("\n"),
            };
            write!(w, "########## {i} {target}\n{case}\n----------\n{result}\n").unwrap();
            w
        });

    #[cfg(not(miri))]
    {
        insta::with_settings!({ prepend_module_to_snapshot => false, snapshot_suffix => "", omit_expression => true }, {
            insta::assert_snapshot!("es_target", snapshot);
        });
    }
}

#[test]
fn standard_decorators_opt_out() {
    let cases = [
        (
            "@decorate class Example<T> { @decorate value: number = 1; @decorate accessor count: number = 2; @decorate method(value: T): T { return value; } }",
            "@decorate class Example { @decorate value = 1; @decorate accessor count = 2; @decorate method(value) { return value; } }",
        ),
        ("class Plain { accessor value: number = 1; }", "class Plain { accessor value = 1; }"),
        (
            "class Example { @decorate static value: number = 1; @decorate item: number = 2; }",
            "class Example { @decorate static value = 1; @decorate item = 2; }",
        ),
        (
            "@decorate class Example { #value: number = 1; read(obj: Example) { obj.#value = 4; return obj.#value; } }",
            "@decorate class Example { #value = 1; read(obj) { obj.#value = 4; return obj.#value; } }",
        ),
    ];
    for decorator in [
        DecoratorOptions { lower: Some(false), ..DecoratorOptions::default() },
        serde_json::from_str::<DecoratorOptions>(r#"{"lower":false}"#).unwrap(),
    ] {
        for target in [ESTarget::ES2015, ESTarget::ES2020, ESTarget::ES2022, ESTarget::ESNext] {
            for set_public_class_fields in [false, true] {
                let mut options = TransformOptions { decorator, ..TransformOptions::from(target) };
                options.assumptions.set_public_class_fields = set_public_class_fields;
                for (source, expected) in cases {
                    assert_eq!(
                        test_with_source_type(source, SourceType::ts(), &options),
                        Ok(codegen(expected, SourceType::mjs())),
                        "{target}, set_public_class_fields={set_public_class_fields}",
                    );
                }
            }
        }
    }
}

#[test]
fn standard_decorators_follow_target() {
    let source = "@decorate class Example { @decorate method() {} accessor value = 1; } class Plain { accessor value = 2; }";
    let plain = "class Plain { value = 1; #private = 2; read() { return this.#private; } static { effect(); } }";

    // An unspecified target and `esnext` preserve proposal syntax; concrete targets lower it.
    for (options, lowers) in [
        (TransformOptions::default(), false),
        (TransformOptions::from_target("esnext").unwrap(), false),
        (TransformOptions::from_target("es2015").unwrap(), true),
        (TransformOptions::from_target("safari16").unwrap(), true),
        (TransformOptions::from_target("chrome999").unwrap(), true),
    ] {
        assert_eq!(options.env.standard_decorators, lowers);
        let output = test(source, &options).unwrap();
        assert_eq!(output.contains("@decorate"), !lowers);
        assert_eq!(output.contains("accessor value"), !lowers);
        assert_eq!(output.contains("decorateElement"), lowers);
        // `lower: false` preserves the syntax and leaves other classes as the target lowers them.
        let mut preserve = options.clone();
        preserve.decorator.lower = Some(false);
        let preserved = test(source, &preserve).unwrap();
        assert!(preserved.contains("@decorate"));
        assert!(!preserved.contains("decorateElement"));
        assert_eq!(test(plain, &options), test(plain, &preserve));
    }

    let source = "@decorate class Example { @decorate method() {} }";
    let explicit = TransformOptions {
        decorator: serde_json::from_str::<DecoratorOptions>(r#"{"lower":true}"#).unwrap(),
        ..TransformOptions::from(ESTarget::ESNext)
    };
    let lowered = test(source, &explicit).unwrap();
    assert!(!lowered.contains("@decorate"));
    assert!(lowered.contains("decorateElement"));

    // Legacy decorators lower regardless of the standard option.
    let mut legacy_options = TransformOptions::from(ESTarget::ESNext);
    legacy_options.decorator.legacy = true;
    let legacy_output = test(source, &legacy_options).unwrap();
    assert!(!legacy_output.contains("@decorate"));
    assert!(legacy_output.contains("_decorate("));
    assert!(!legacy_output.contains("decorateElement"));
    legacy_options.decorator.lower = Some(false);
    let legacy_with_lower =
        test(source, &legacy_options).expect_err("the option combination should emit a warning");
    assert_eq!(legacy_with_lower.len(), 1);
    assert_eq!(legacy_with_lower[0].severity, oxc_diagnostics::Severity::Warning);
    assert_eq!(
        legacy_with_lower[0].to_string(),
        "When `decorator.legacy` is enabled, `decorator.lower` is ignored."
    );
}

#[test]
fn standard_decorators_skip_sources_without_decorator_syntax() {
    // Without decorators or `accessor` properties, decorator lowering is skipped: output matches
    // an explicit opt-out, also when `@` and `accessor` appear in comments, strings, templates
    // or identifiers.
    let plain = "for (let i = 0; i < 2; i++) list.push(class { static x = i; #y = 1; static { effect(this); } get y() { return this.#y; } });\nclass Plain { value = 1; static #count = 0; static next() { return ++Plain.#count; } }\n";
    let lookalikes = "/** @internal */ import x from '@scope/pkg'; const css = `@media print {}`; const email = 'a@b.c'; let accessor = 1; const getAccessor = () => accessor;\n";
    for target in ["es2015", "es2022", "chrome94", "safari15"] {
        let options = TransformOptions::from_target(target).unwrap();
        let mut preserve = options.clone();
        preserve.decorator.lower = Some(false);
        for source in [plain.to_string(), format!("{lookalikes}{plain}")] {
            assert_eq!(test(&source, &options), test(&source, &preserve), "{target}: {source}");
        }
    }

    // Decorators anywhere are still lowered.
    let options = TransformOptions::from_target("es2022").unwrap();
    for source in [
        "import x from '@scope/pkg'; /** @internal */ export default@dec class {}",
        "function f() { return@dec class {}; } // @",
        "let s = `@`; [@dec class {}];",
    ] {
        let output = test(source, &options).unwrap();
        assert!(output.contains("decorateElement"), "{source}");
        assert!(!output.contains("@dec"), "{source}");
    }

    // `accessor` alone still lowers.
    let output =
        test("class A { accessor x = 1; }", &TransformOptions::from_target("es2022").unwrap())
            .unwrap();
    assert!(!output.contains("accessor x"));
}

#[test]
fn standard_decorators_opt_out_keeps_other_transforms() {
    let source = "function run() { using resource = acquire(); @decorate class Example { @decorate method() {} } return Example; }";
    let mut options = TransformOptions::from(ESTarget::ES2022);
    options.decorator.lower = Some(false);
    let output = test(source, &options).unwrap();
    assert!(output.contains("@decorate"));
    assert!(!output.contains("using resource"));
    assert!(!output.contains("decorateElement"));
}

#[test]
fn standard_decorators_opt_out_keeps_plain_class_field_lowering() {
    let mut options = TransformOptions::from(ESTarget::ES2015);
    options.decorator.lower = Some(false);
    let output =
        test("class Plain { value = 1; } class Example { @decorate value = 1; }", &options)
            .unwrap();
    assert!(output.contains("constructor()"));
    assert!(output.contains("@decorate value = 1;"));
    let output = test_with_source_type(
        "class Outer { #value = 1; make() { return class Inner { accessor x = 2; #value = 3; read(obj: Inner) { obj.#value = 4; return obj.#value; } }; } }",
        SourceType::ts(),
        &options,
    ).unwrap();
    assert!(output.contains("accessor x = 2;"));
    assert!(output.contains("#value = 3;"));
    assert!(output.contains("obj.#value = 4;"));
    assert!(output.contains("return obj.#value;"));
}

/// Parse and transform `source`, returning the parser's and the transformer's error messages.
fn decorator_errors(
    source: &str,
    source_type: SourceType,
    preserve_parens: bool,
    options: &TransformOptions,
) -> (Vec<String>, Vec<String>) {
    let allocator = Allocator::default();
    let ret = Source::from_str(source, source_type, &allocator)
        .parse_with_options(ParseOptions { preserve_parens, ..ParseOptions::default() });
    let parser_errors = ret.diagnostics.iter().map(ToString::to_string).collect();
    let mut program = ret.program;
    let scoping = SemanticBuilder::new().build(&program).semantic.into_scoping();
    let ret = Transformer::new(&allocator, Path::new(""), options)
        .build_with_scoping(scoping, &mut program);
    (parser_errors, ret.diagnostics.iter().map(ToString::to_string).collect())
}

/// Without `experimentalDecorators`, only `DecoratorMemberExpression`, `DecoratorCallExpression`
/// and `DecoratorParenthesizedExpression` may follow `@` (TS1497). The parser enforces this for
/// JavaScript, but not for TypeScript, where any expression is valid in legacy mode, so the
/// transformer reports it for TypeScript in every non-legacy mode.
#[test]
fn standard_decorator_expression_grammar() {
    const NOT_PARENTHESIZED: &str =
        "Expression must be enclosed in parentheses to be used as a decorator.";
    const ARGUMENTS_OUTSIDE: &str = "Decorator arguments must be moved inside parentheses: use '@(decorator(args))' instead of '@(decorator)(args)'";
    let invalid = [
        ("@a.b().c class A {}", NOT_PARENTHESIZED),
        ("@a.b()() class A {}", NOT_PARENTHESIZED),
        ("@(a).b class A {}", NOT_PARENTHESIZED),
        ("@ /* ( */ a.b().c class A {}", NOT_PARENTHESIZED),
        ("@(a)(b) class A {}", ARGUMENTS_OUTSIDE),
        ("class A { @a.b().c m() {} }", NOT_PARENTHESIZED),
    ];
    let valid = [
        "@a class A {}",
        "@a.b.c() class A {}",
        "@(a.b().c) class A {}",
        "@ ( /* x */ a.b().c ) class A {}",
        "class A { static #b; @A.#b m() {} }",
    ];
    let valid_ts = ["@a!.b<T>() class A {}", "@a.b()! class A {}"];

    for target in [ESTarget::ES2022, ESTarget::ESNext] {
        let standard = TransformOptions::from(target);
        let legacy = TransformOptions {
            decorator: DecoratorOptions { legacy: true, ..DecoratorOptions::default() },
            ..TransformOptions::from(target)
        };
        for preserve_parens in [true, false] {
            for (source, message) in invalid {
                let (parser, transformer) =
                    decorator_errors(source, SourceType::ts(), preserve_parens, &standard);
                assert_eq!((parser, transformer), (vec![], vec![message.to_string()]), "{source}");
                let errors = decorator_errors(source, SourceType::ts(), preserve_parens, &legacy);
                assert_eq!(errors, (vec![], vec![]), "legacy: {source}");
                // JavaScript is reported once, by the parser.
                let errors =
                    decorator_errors(source, SourceType::mjs(), preserve_parens, &standard);
                assert_eq!(errors, (vec![message.to_string()], vec![]), "js: {source}");
            }
            for source in valid.iter().copied().chain(valid_ts) {
                let errors = decorator_errors(source, SourceType::ts(), preserve_parens, &standard);
                assert_eq!(errors, (vec![], vec![]), "{source}");
            }
        }
    }
}

#[test]
fn babel_options_standard_decorators() {
    let source = "@decorate class Example { @decorate method() {} }";
    let from = |json: &str| {
        TransformOptions::try_from(&serde_json::from_str::<BabelOptions>(json).unwrap())
    };

    // `preset-env` does not include the decorators proposal, so its targets alone preserve it.
    let options = from(r#"{ "presets": [["env", { "targets": { "chrome": "80" } }]] }"#).unwrap();
    assert!(options.env.standard_decorators);
    let output = test(source, &options).unwrap();
    assert!(output.contains("@decorate"));
    assert!(!output.contains("decorateElement"));

    // Listing the plugin lowers them.
    for version in ["", r#", { "version": "2023-11" }"#] {
        let options =
            from(&format!(r#"{{ "plugins": [["proposal-decorators"{version}]] }}"#)).unwrap();
        let output = test(source, &options).unwrap();
        assert!(!output.contains("@decorate"));
        assert!(output.contains("decorateElement"));
    }

    // Other proposal versions have different semantics and are rejected.
    let errors =
        from(r#"{ "plugins": [["proposal-decorators", { "version": "2022-03" }]] }"#).unwrap_err();
    assert_eq!(
        errors,
        vec![r#"proposal-decorators: version "2022-03" is not supported, only "2023-11" is"#]
    );
}

#[test]
fn target_list_pass() {
    // https://vite.dev/config/build-options.html#build-target
    let target = "es2020,edge88,firefox78,chrome87,safari14";
    let result = TransformOptions::from_target(target).unwrap();
    assert!(!result.env.es2019.optional_catch_binding);
    assert!(!result.env.es2020.nullish_coalescing_operator);
    assert!(result.env.es2021.logical_assignment_operators);
    assert!(result.env.es2022.class_static_block);
}

#[test]
fn target_list_fail() {
    let targets = [
        ("asdf", "Invalid target 'asdf'."),
        ("es2020,es2020", "'es2020' is already specified."),
        ("chrome1,chrome1", "'chrome1' is already specified."),
        (
            "chromeXXX",
            "All version numbers must be in the format \"X\", \"X.Y\", or \"X.Y.Z\" where X, Y, and Z are non-negative integers.",
        ),
    ];

    for (target, expected) in targets {
        let result = TransformOptions::from_target(target);
        assert_eq!(result.unwrap_err(), expected);
    }
}

/// A decorated class whose computed key may collide with a member name gives its public methods
/// temporary keys. Each keeps the source position of the key it replaces, so a source map lookup
/// at a member name finds that name, not the start of the member (`@dec` for a decorated one).
#[test]
fn standard_decorator_temporary_method_keys_keep_source_positions() {
    use std::path::Path;

    use oxc_allocator::Allocator;
    use oxc_codegen::{Codegen, CodegenOptions};
    use oxc_parser::Source;
    use oxc_semantic::SemanticBuilder;
    use oxc_transformer::Transformer;

    let source = "const k = 'z';\nclass C {\n  @dec m() {}\n  plain() {}\n  [k]() {}\n}\n";
    let allocator = Allocator::default();
    let mut program = Source::from_str(source, SourceType::mjs(), &allocator).parse().program;
    let scoping = SemanticBuilder::new().build(&program).semantic.into_scoping();
    let options = TransformOptions {
        decorator: DecoratorOptions { lower: Some(true), ..DecoratorOptions::default() },
        ..TransformOptions::from(ESTarget::ES2022)
    };
    let ret = Transformer::new(&allocator, Path::new(""), &options)
        .build_with_scoping(scoping, &mut program);
    assert!(ret.diagnostics.is_empty());
    let ret = Codegen::new()
        .with_options(CodegenOptions {
            source_map_path: Some("test.js".into()),
            ..CodegenOptions::default()
        })
        .build(&program);
    let map = ret.map.unwrap();

    // 0-based `(line, column)` of `offset` in `text`.
    let position = |text: &str, offset: usize| {
        let line_start = text[..offset].rfind('\n').map_or(0, |i| i + 1);
        let line = text[..offset].matches('\n').count();
        (u32::try_from(line).unwrap(), u32::try_from(offset - line_start).unwrap())
    };
    // Like a source map consumer: the last mapping at or before `(line, column)` on that line.
    let original = |(line, column): (u32, u32)| {
        map.get_tokens()
            .filter(|t| t.get_dst_line() == line && t.get_dst_col() <= column)
            .map(|t| (t.get_dst_col(), (t.get_src_line(), t.get_src_col())))
            .max_by_key(|&(dst_col, _)| dst_col)
            .map(|(_, src)| src)
    };
    let mut temporary_keys = ret.code.match_indices("[_key").map(|(i, _)| i + 1);
    for member in ["m() {}", "plain() {}", "[k]() {}"] {
        let key = temporary_keys.next().expect("each public method has a temporary key");
        assert_eq!(
            original(position(&ret.code, key)),
            Some(position(source, source.find(member).unwrap())),
            "{member}\n{}",
            ret.code
        );
    }
}

/// Standard decorators cannot decorate parameters (TS1206). TypeScript files report this in every
/// non-legacy mode, including when decorators are preserved. JavaScript files, and parameters of
/// functions other than class methods and constructors, leave it to the parser, so the
/// transformer does not report it a second time.
#[test]
fn standard_parameter_decorators_are_reported() {
    let sources = [
        "class A { m(@dec x: number) {} }",
        "class A { m(@dec ...x: number[]) {} }",
        "class A { constructor(@dec x: number) {} }",
    ];
    let parser_reported = ["function f(@dec x: number) {}", "const o = { m(@dec x: number) {} };"];
    for decorator in [
        DecoratorOptions::default(),
        DecoratorOptions { lower: Some(false), ..DecoratorOptions::default() },
        DecoratorOptions { lower: Some(true), ..DecoratorOptions::default() },
    ] {
        for target in [ESTarget::ES2022, ESTarget::ESNext] {
            let options = TransformOptions { decorator, ..TransformOptions::from(target) };
            for source in sources {
                let errors = test_with_source_type(source, SourceType::ts(), &options)
                    .expect_err("parameter decorator should be reported");
                assert_eq!(errors.len(), 1, "{target}, {decorator:?}: {errors:?}");
                assert_eq!(errors[0].to_string(), "Decorators are not valid here.");
            }
            let js = test_with_source_type("class A { m(@dec x) {} }", SourceType::mjs(), &options);
            assert!(js.is_ok(), "{target}, {decorator:?}: {js:?}");
            for source in parser_reported {
                let ts = test_with_source_type(source, SourceType::ts(), &options);
                assert!(ts.is_ok(), "{target}, {decorator:?}, {source}: {ts:?}");
            }
        }
    }

    let legacy = DecoratorOptions { legacy: true, ..DecoratorOptions::default() };
    let options =
        TransformOptions { decorator: legacy, ..TransformOptions::from(ESTarget::ES2022) };
    for source in sources {
        assert!(test_with_source_type(source, SourceType::ts(), &options).is_ok());
    }
}

#[test]
fn legacy_and_lower_options_emit_a_warning() {
    for lower in [Some(false), Some(true)] {
        let decorator = DecoratorOptions { legacy: true, lower, ..DecoratorOptions::default() };
        let options = TransformOptions { decorator, ..TransformOptions::from(ESTarget::ES2022) };
        let source = "@dec class A {}";
        let errors = test_with_source_type(source, SourceType::ts(), &options)
            .expect_err("the option combination should emit a warning");
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].severity, oxc_diagnostics::Severity::Warning);
        assert_eq!(
            errors[0].to_string(),
            "When `decorator.legacy` is enabled, `decorator.lower` is ignored."
        );
    }
}
