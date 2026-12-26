#![allow(clippy::literal_string_with_formatting_args)]

mod ecmascript;
mod mangler;
mod node_ids;
mod peephole;

use oxc_allocator::Allocator;
use oxc_ast::ast::BindingIdentifier;
use oxc_ast_visit::VisitMut;
use oxc_codegen::{Codegen, CodegenOptions};
use oxc_compat::EngineTargets;
use oxc_parser::{ParseOptions, Source};
use oxc_semantic::SemanticBuilder;
use oxc_span::{SPAN, SourceType};

pub(crate) use oxc_minifier::{
    CompressOptions, CompressOptionsKeepNames, CompressOptionsUnused, Compressor, TreeShakeOptions,
};

pub(crate) fn default_options() -> CompressOptions {
    CompressOptions {
        drop_debugger: false,
        unused: CompressOptionsUnused::Keep,
        ..CompressOptions::smallest()
    }
}

fn get_targets(target_list: &str) -> EngineTargets {
    EngineTargets::from_target(target_list).unwrap()
}

#[track_caller]
pub(crate) fn test(source_text: &str, expected: &str) {
    test_options(source_text, expected, &default_options());
}

#[track_caller]
pub(crate) fn test_same(source_text: &str) {
    test(source_text, source_text);
}

#[track_caller]
pub(crate) fn test_target(source_text: &str, expected: &str, target: &str) {
    let options = CompressOptions { target: get_targets(target), ..default_options() };
    test_options(source_text, expected, &options);
}

#[track_caller]
pub(crate) fn test_target_same(source_text: &str, target: &str) {
    test_target(source_text, source_text, target);
}

#[track_caller]
pub(crate) fn test_options(source_text: &str, expected: &str, options: &CompressOptions) {
    test_options_source_type(source_text, expected, SourceType::mjs(), options);
}

/// Assert output and iteration count, including the usual idempotency check.
#[track_caller]
pub(crate) fn test_options_with_iterations(
    source_text: &str,
    expected: &str,
    expected_iterations: u8,
    options: &CompressOptions,
) {
    let (first, iterations) =
        run_with_iterations(source_text, SourceType::mjs(), Some(options.clone()));
    let expected = run(expected, SourceType::mjs(), None);
    assert_eq!(first, expected, "\nfor source\n{source_text}\nexpect\n{expected}\ngot\n{first}");
    assert_eq!(
        iterations, expected_iterations,
        "\niteration count for source\n{source_text}\nexpect\n{expected_iterations}\ngot\n{iterations}"
    );

    let second = run(&first, SourceType::mjs(), Some(options.clone()));
    assert_eq!(
        first, second,
        "\nidempotency for source\n{source_text}\ngot\n{first}\nthen\n{second}"
    );
}

/// Assert one capped compression run and its iteration count without an
/// idempotency check. A deliberately low cap can conservatively retain code.
#[track_caller]
pub(crate) fn test_options_once_with_iterations(
    source_text: &str,
    expected: &str,
    expected_iterations: u8,
    options: &CompressOptions,
) {
    let (actual, iterations) =
        run_with_iterations(source_text, SourceType::mjs(), Some(options.clone()));
    let expected = run(expected, SourceType::mjs(), None);
    assert_eq!(actual, expected, "\nfor source\n{source_text}\nexpect\n{expected}\ngot\n{actual}");
    assert_eq!(
        iterations, expected_iterations,
        "\niteration count for source\n{source_text}\nexpect\n{expected_iterations}\ngot\n{iterations}"
    );
}

#[track_caller]
pub(crate) fn test_same_options(source_text: &str, options: &CompressOptions) {
    test_options(source_text, source_text, options);
}

/// Like [`test_options`], and again with `preserve_parens: false`, which Rolldown uses.
#[track_caller]
pub(crate) fn test_options_with_and_without_parens(
    source_text: &str,
    expected: &str,
    options: &CompressOptions,
) {
    test_options(source_text, expected, options);
    let source_type = SourceType::mjs();
    let first =
        run_with_parse_options(source_text, source_type, Some(options.clone()), false, false).0;
    let expected = run(expected, source_type, None);
    assert_eq!(
        first, expected,
        "\nwithout parens for source\n{source_text}\nexpect\n{expected}\ngot\n{first}"
    );
}

#[track_caller]
pub(crate) fn test_smallest(source_text: &str, expected: &str) {
    test_options(source_text, expected, &CompressOptions::smallest());
}

#[track_caller]
pub(crate) fn test_same_smallest(source_text: &str) {
    test_smallest(source_text, source_text);
}

#[track_caller]
pub(crate) fn test_options_source_type(
    source_text: &str,
    expected: &str,
    source_type: SourceType,
    options: &CompressOptions,
) {
    let first = run(source_text, source_type, Some(options.clone()));
    let expected = run(expected, source_type, None);
    assert_eq!(first, expected, "\nfor source\n{source_text}\nexpect\n{expected}\ngot\n{first}");

    // Check idempotency
    let second = run(&first, source_type, Some(options.clone()));
    assert_eq!(
        first, second,
        "\nidempotency for source\n{source_text}\ngot\n{first}\nthen\n{second}"
    );
}

#[track_caller]
pub(crate) fn test_same_options_source_type(
    source_text: &str,
    source_type: SourceType,
    options: &CompressOptions,
) {
    test_options_source_type(source_text, source_text, source_type, options);
}

#[track_caller]
pub(crate) fn run(
    source_text: &str,
    source_type: SourceType,
    options: Option<CompressOptions>,
) -> String {
    run_with_iterations(source_text, source_type, options).0
}

#[track_caller]
fn run_with_iterations(
    source_text: &str,
    source_type: SourceType,
    options: Option<CompressOptions>,
) -> (String, u8) {
    run_with_parse_options(source_text, source_type, options, false, true)
}

/// Like [`test_smallest`], with every binding given the synthesized `SPAN`, so
/// redeclarations cannot be told apart by span. No idempotency check: such
/// redeclarations are never pruned, so the output may shrink on a second run.
#[track_caller]
pub(crate) fn test_unspanned_bindings(source_text: &str, expected: &str) {
    let options = CompressOptions::smallest();
    let output =
        run_with_parse_options(source_text, SourceType::mjs(), Some(options), true, true).0;
    assert_eq!(output, run(expected, SourceType::mjs(), None), "for source\n{source_text}");
}

fn run_with_parse_options(
    source_text: &str,
    source_type: SourceType,
    options: Option<CompressOptions>,
    unspanned: bool,
    preserve_parens: bool,
) -> (String, u8) {
    let allocator = Allocator::default();
    let source = Source::from_str(source_text, source_type, &allocator);
    let ret = source.parse_with_options(ParseOptions {
        allow_return_outside_function: true,
        preserve_parens,
        ..Default::default()
    });
    assert!(!ret.fatal_error, "{source_text}");
    assert!(ret.diagnostics.is_empty(), "{source_text}");
    let mut program = ret.program;
    if unspanned {
        struct UnspanBindings;
        impl<'a> VisitMut<'a> for UnspanBindings {
            fn visit_binding_identifier(&mut self, ident: &mut BindingIdentifier<'a>) {
                ident.span = SPAN;
            }
        }
        UnspanBindings.visit_program(&mut program);
    }
    let iterations = options.map_or(0, |options| {
        let scoping = SemanticBuilder::new().build(&program).semantic.into_scoping();
        Compressor::new(&allocator).build_with_scoping(&mut program, scoping, options)
    });
    let code = Codegen::new()
        .with_options(CodegenOptions { single_quote: true, ..Default::default() })
        .build(&program)
        .code;
    (code, iterations)
}

#[test]
fn minified_template_string_invisible_characters() {
    let output = run(
        r#"result = new RegExp(`[${"\v\xAD\u200B\u2028\u2029\uFEFF\uFE00-\uFE0F"}]`).source;"#,
        SourceType::mjs(),
        Some(CompressOptions::default()),
    );
    assert_eq!(
        output,
        "result = (/* @__PURE__ */ RegExp('[\\v\\xAD\\u200B\\u2028\\u2029\\uFEFF\\uFE00-\\uFE0F]')).source;\n"
    );
}

#[test]
fn dce_template_control_characters() {
    let dce = |source: &str| {
        let allocator = Allocator::default();
        let parsed = Source::from_str(source, SourceType::mjs(), &allocator).parse();
        assert!(parsed.diagnostics.is_empty());
        let mut program = parsed.program;
        let result = oxc_minifier::Minifier::new(oxc_minifier::MinifierOptions {
            mangle: None,
            compress: Some(CompressOptions::dce()),
            ..Default::default()
        })
        .dce(&allocator, &mut program);
        Codegen::new()
            .with_options(CodegenOptions::minify())
            .with_scoping(result.scoping)
            .build(&program)
            .code
    };

    let mixed = r"globalThis.result = (x) => `A${'\0'}8${x}${'\x07\b\f\x1B'}`;";
    let output = dce(mixed);
    assert!(output.contains(r"`A\x008${x}\x07\b\f\x1B`"), "{output:?}");
}

#[test]
fn minified_template_dollar_escapes() {
    fn minify(source: &str) -> String {
        let allocator = Allocator::default();
        let ret = Source::from_str(source, SourceType::mjs(), &allocator).parse();
        assert!(ret.diagnostics.is_empty());
        let mut program = ret.program;
        let ret = oxc_minifier::Minifier::new(oxc_minifier::MinifierOptions::default())
            .minify(&allocator, &mut program);
        Codegen::new()
            .with_options(CodegenOptions::minify())
            .with_scoping(ret.scoping)
            .build(&program)
            .code
    }

    for (source, expected) in [
        (r"use(`^${pattern}\$`)", r"use(`^${pattern}$`);"),
        (r"use(`\$${pattern}\$`)", r"use(`$${pattern}$`);"),
        (r"use(`\${pattern}${suffix}`)", r"use(`\${pattern}${suffix}`);"),
        (r"use(String.raw`\$${pattern}\$`)", r"use(String.raw`\$${pattern}\$`);"),
        (r"use(`\\\$${pattern}\$`)", r"use(`\\$${pattern}$`);"),
    ] {
        let output = minify(source);
        assert_eq!(output, expected);
        assert_eq!(minify(&output), output);
    }
}
