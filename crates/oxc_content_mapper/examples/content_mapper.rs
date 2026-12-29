#![expect(clippy::print_stdout)]
//! # Content Mapper Example
//!
//! Runs Oxc on the output of a content mapper for any language, and reports diagnostics in the
//! original file.
//!
//! ## Usage
//!
//! `result.json` is a `TransformResult` of the content mapper protocol with UTF-16 offsets.
//!
//! ```bash
//! cargo run -p oxc_content_mapper --example content_mapper --features serialize -- App.vue result.json
//! ```

use std::{env, error::Error, fs};

use oxc_allocator::Allocator;
use oxc_codegen::Codegen;
use oxc_content_mapper::{MappedFile, PositionEncoding, TransformResult};
use oxc_diagnostics::Diagnostics;
use oxc_isolated_declarations::{IsolatedDeclarations, IsolatedDeclarationsOptions};
use oxc_parser::Source;
use oxc_semantic::SemanticBuilder;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let (Some(original_path), Some(result_path)) = (args.next(), args.next()) else {
        return Err("Usage: content_mapper <original file> <result.json>".into());
    };
    let original_text = fs::read_to_string(&original_path)?;
    let result: TransformResult = serde_json::from_str(&fs::read_to_string(result_path)?)?;

    let file = MappedFile::new(result, &original_text, PositionEncoding::Utf16)?;
    println!("Mappings: {}", file.source.span_map.mappings().len());
    report("Mapper", file.diagnostics, &original_text);

    let source = &file.source;
    let allocator = Allocator::default();
    let parsed = Source::from_str(&source.text, source.source_type()?, &allocator).parse();
    report("Parser", source.map_diagnostics(parsed.diagnostics), &original_text);

    let semantic = SemanticBuilder::new().with_check_syntax_error(true).build(&parsed.program);
    report("Semantic", source.map_diagnostics(semantic.diagnostics), &original_text);

    let declarations =
        IsolatedDeclarations::new(&allocator, IsolatedDeclarationsOptions::default())
            .build(&parsed.program);
    report(
        "Isolated declarations",
        source.map_diagnostics(declarations.diagnostics),
        &original_text,
    );
    println!("\n{}", Codegen::new().build(&declarations.program).code);
    Ok(())
}

fn report(stage: &str, diagnostics: Diagnostics, original_text: &str) {
    let diagnostics = diagnostics.into_vec();
    println!("{stage} diagnostics: {}", diagnostics.len());
    for diagnostic in diagnostics {
        println!("{}", diagnostic.render_with_source_code(original_text.to_string()));
    }
}
