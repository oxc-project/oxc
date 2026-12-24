mod inject_global_variables;
mod replace_global_defines;

use oxc_allocator::{Allocator, CloneIn};
use oxc_ast::ast::Program;
use oxc_codegen::{Codegen, CodegenOptions};
use oxc_parser::Source;
use oxc_semantic::{Scoping, SemanticBuilder};
use oxc_span::SourceType;
use oxc_tasks_transform_checker::check_semantic_after_transform;

/// # Panics
/// Panics if there are parse errors.
pub fn codegen(source_text: &str, source_type: SourceType) -> String {
    let allocator = Allocator::default();
    let ret = Source::from_str(source_text, source_type, &allocator).parse();
    assert!(ret.diagnostics.is_empty());
    Codegen::new()
        .with_options(CodegenOptions { single_quote: true, ..CodegenOptions::default() })
        .build(&ret.program)
        .code
}

/// Assert that `scoping` matches a fresh semantic build of `program`.
///
/// The checker reports some mismatches even for a freshly built scoping (e.g. TypeScript ambient
/// declarations), so errors which it also reports for a fresh scoping are ignored.
///
/// # Panics
/// Panics if they differ.
#[track_caller]
pub fn assert_scoping_in_sync(scoping: &Scoping, program: &Program<'_>, source_text: &str) {
    fn error_headers(scoping: &Scoping, program: &Program<'_>) -> Vec<String> {
        check_semantic_after_transform(scoping, program)
            .unwrap_or_default()
            .into_iter()
            .map(|error| error.message.lines().next().unwrap_or_default().to_string())
            .collect()
    }
    // `CloneIn` clears semantic IDs, and building semantic on `program` itself would overwrite them.
    let allocator = Allocator::default();
    let fresh_program = program.clone_in(&allocator);
    let fresh_scoping = SemanticBuilder::new().build(&fresh_program).semantic.into_scoping();
    let artifacts = error_headers(&fresh_scoping, &fresh_program);
    let errors = check_semantic_after_transform(scoping, program)
        .unwrap_or_default()
        .into_iter()
        .map(|error| error.message.to_string())
        .filter(|message| {
            !artifacts.iter().any(|header| message.lines().next() == Some(header.as_str()))
        })
        .collect::<Vec<_>>();
    assert!(
        errors.is_empty(),
        "scoping out of sync for source {source_text}\n{}",
        errors.join("\n")
    );
}
