use oxc_allocator::Allocator;
use oxc_ast::ast::Comment;
use oxc_codegen::{Codegen, CodegenOptions};
use oxc_parser::{ParseOptions, Source};
use oxc_span::SourceType;

pub fn default_options() -> CodegenOptions {
    // Ensure sourcemap do not crash.
    CodegenOptions { source_map_path: Some("test.js".into()), ..CodegenOptions::default() }
}

#[track_caller]
fn parse_and_print(
    source_text: &str,
    source_type: SourceType,
    parse_options: ParseOptions,
    options: CodegenOptions,
) -> CodegenTestReturn {
    let allocator = Allocator::default();
    let parsed =
        Source::from_str(source_text, source_type, &allocator).parse_with_options(parse_options);
    assert!(
        parsed.diagnostics.is_empty(),
        "Parse errors for {source_text:?}: {:?}",
        parsed.diagnostics
    );
    let ret = Codegen::new().with_options(options).build(&parsed.program);
    CodegenTestReturn { code: ret.code, legal_comments: ret.legal_comments }
}

#[track_caller]
pub fn test_with_parse_options(source_text: &str, expected: &str, parse_options: ParseOptions) {
    let result = parse_and_print(source_text, SourceType::tsx(), parse_options, default_options());
    assert_eq!(result.code, expected, "\nfor source: {source_text}");
}

#[track_caller]
pub fn test(source_text: &str, expected: &str) {
    test_options(source_text, expected, default_options());
}

#[track_caller]
pub fn test_ascii(source_text: &str, expected: &str) {
    test_options(source_text, expected, CodegenOptions { ascii_only: true, ..default_options() });
}

#[track_caller]
pub fn test_minify_ascii(source_text: &str, expected: &str) {
    test_options(
        source_text,
        expected,
        CodegenOptions { ascii_only: true, minify: true, ..CodegenOptions::default() },
    );
}

#[track_caller]
pub fn test_same(source_text: &str) {
    test(source_text, source_text);
}

#[track_caller]
pub fn test_options(source_text: &str, expected: &str, options: CodegenOptions) {
    test_options_with_source_type(source_text, expected, SourceType::tsx(), options);
}

#[track_caller]
pub fn test_tsx(source_text: &str, expected: &str) {
    test_options_with_source_type(source_text, expected, SourceType::tsx(), default_options());
}

#[track_caller]
pub fn test_ts(source_text: &str, expected: &str) {
    test_options_with_source_type(source_text, expected, SourceType::ts(), default_options());
}

#[track_caller]
pub fn test_options_with_source_type(
    source_text: &str,
    expected: &str,
    source_type: SourceType,
    options: CodegenOptions,
) {
    let result = parse_and_print(source_text, source_type, ParseOptions::default(), options);
    assert_eq!(result.code, expected, "\nfor source: {source_text:?}");
}

/// Test with unambiguous source type (like .js files)
#[track_caller]
pub fn test_unambiguous(source_text: &str, expected: &str) {
    test_options_with_source_type(
        source_text,
        expected,
        SourceType::unambiguous(),
        default_options(),
    );
}

#[track_caller]
pub fn test_same_ignore_parse_errors(source_text: &str) {
    let allocator = Allocator::default();
    let ret = Source::from_str(source_text, SourceType::tsx(), &allocator).parse();
    let result = Codegen::new().with_options(default_options()).build(&ret.program).code;
    assert_eq!(result, source_text, "\nfor source: {source_text:?}");
}

#[track_caller]
pub fn test_minify(source_text: &str, expected: &str) {
    let options = CodegenOptions { minify: true, ..CodegenOptions::default() };
    let result = parse_and_print(source_text, SourceType::jsx(), ParseOptions::default(), options);
    assert_eq!(result.code, expected, "\nfor minify source: {source_text}");
}

#[track_caller]
pub fn test_minify_same(source_text: &str) {
    test_minify(source_text, source_text);
}

#[track_caller]
pub fn codegen(source_text: &str) -> String {
    codegen_options(source_text, &default_options()).code
}

#[track_caller]
pub fn codegen_options(source_text: &str, options: &CodegenOptions) -> CodegenTestReturn {
    let options = CodegenOptions { single_quote: true, ..options.clone() };
    parse_and_print(source_text, SourceType::ts(), ParseOptions::default(), options)
}

pub struct CodegenTestReturn {
    pub code: String,
    pub legal_comments: Vec<Comment>,
}

#[track_caller]
pub fn test_idempotency(source_text: &str) {
    test_idempotency_options(source_text, &default_options());
}

#[track_caller]
pub fn test_idempotency_options(source_text: &str, options: &CodegenOptions) {
    let source_type = SourceType::tsx();
    let parse_options = ParseOptions::default();
    let first = parse_and_print(source_text, source_type, parse_options, options.clone()).code;
    let second = parse_and_print(&first, source_type, parse_options, options.clone()).code;

    assert_eq!(
        first, second,
        "\nIdempotency failed for source: {source_text}\nFirst pass:\n{first}\nSecond pass:\n{second}"
    );
}

#[track_caller]
pub fn snapshot(name: &str, cases: &[&str]) {
    snapshot_options(name, cases, &default_options());
}

#[track_caller]
pub fn snapshot_options(name: &str, cases: &[&str], options: &CodegenOptions) {
    use std::fmt::Write;

    let snapshot = cases.iter().enumerate().fold(String::new(), |mut w, (i, case)| {
        let result = codegen_options(case, options).code;
        write!(w, "########## {i}\n{case}\n----------\n{result}\n").unwrap();
        w
    });

    insta::with_settings!({ prepend_module_to_snapshot => false, snapshot_suffix => "", omit_expression => true }, {
        insta::assert_snapshot!(name, snapshot);
    });
}
