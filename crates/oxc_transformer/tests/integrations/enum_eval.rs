use std::path::Path;

use oxc_allocator::Allocator;
use oxc_parser::Source;
use oxc_semantic::SemanticBuilder;
use oxc_span::SourceType;
use oxc_transformer::{TransformOptions, Transformer};

fn run(enum_eval: bool) {
    let source_text = "enum E { A = 1 }";
    let source_type = SourceType::ts();
    let allocator = Allocator::default();
    let ret = Source::from_str(source_text, source_type, &allocator).parse();
    let mut program = ret.program;
    let scoping =
        SemanticBuilder::new().with_enum_eval(enum_eval).build(&program).semantic.into_scoping();
    let _ret = Transformer::new(&allocator, Path::new(""), &TransformOptions::default())
        .build_with_scoping(scoping, &mut program);
}

#[test]
fn transforms_enum_when_enum_eval_enabled() {
    run(true);
}

#[test]
#[should_panic(expected = "SemanticBuilder::with_enum_eval(true)")]
#[cfg(debug_assertions)]
fn panics_when_enum_eval_disabled() {
    run(false);
}

#[test]
fn omits_reverse_mapping_for_same_file_const_string_initializer() {
    let source_text = "const o = \"o\";\nenum E { A = o, B = 1 }";
    let source_type = SourceType::ts();
    let allocator = Allocator::default();
    let ret = Source::from_str(source_text, source_type, &allocator).parse();
    let mut program = ret.program;
    let scoping =
        SemanticBuilder::new().with_enum_eval(true).build(&program).semantic.into_scoping();
    let _ret = Transformer::new(&allocator, Path::new(""), &TransformOptions::default())
        .build_with_scoping(scoping, &mut program);
    let output = oxc_codegen::Codegen::new().build(&program).code;
    assert!(
        output.contains("E[\"A\"] = \"o\";"),
        "expected string member without reverse mapping, got:\n{output}"
    );
    assert!(
        !output.contains("E[E[\"A\"]"),
        "unexpected reverse mapping for string member, got:\n{output}"
    );
}
