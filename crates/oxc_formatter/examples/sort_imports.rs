#![expect(clippy::print_stdout)]

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_formatter::{
    FormatReturn, JsFormatOptions, SortImportsOptions, SortOrder, Source, default_groups,
    default_internal_patterns,
};
use pico_args::Arguments;

/// Format a JavaScript or TypeScript file
fn main() -> Result<(), String> {
    let mut args = Arguments::from_env();
    let show_ir = args.contains("--ir");
    let name = args.free_from_str().unwrap_or_else(|_| "test.js".to_string());

    let partition_by_newline = args.contains("--partition_by_newline");
    let partition_by_comment = args.contains("--partition_by_comment");
    let partition_by_side_effect = args.contains("--partition_by_side_effect");
    let sort_side_effects = args.contains("--sort_side_effects");
    let order = match args.opt_value_from_str::<_, String>("--order").ok().flatten().as_deref() {
        Some("desc") => SortOrder::Desc,
        _ => SortOrder::Asc,
    };
    let ignore_case = !args.contains("--no_ignore_case");
    let newlines_between = !args.contains("--no_newlines_between");

    let sort_imports_options = SortImportsOptions {
        order,
        partition_by_newline,
        partition_by_comment,
        partition_by_side_effect,
        sort_side_effects,
        ignore_case,
        newlines_between,
        internal_pattern: default_internal_patterns(),
        groups: default_groups(),
        custom_groups: vec![],
        newline_boundary_overrides: vec![],
    };

    // Read source file directly into the arena.
    // `SourceType` is inferred from the file extension.
    let path = Path::new(&name);
    let allocator = Allocator::new();
    let source = Source::read_from_file(path, &allocator)
        .map_err(|err| format!("Failed to read '{name}': {err}"))?;

    // Format the parsed code
    let options =
        JsFormatOptions { sort_imports: Some(sort_imports_options.clone()), ..Default::default() };

    // Formatting consumes the `Source`, and returns the source text along with the result
    let FormatReturn { source_text, result } = oxc_formatter::format(source, options);
    let formatted = match result {
        Ok(formatted) => formatted,
        Err(error) => {
            println!("{}", error.render_with_source_code(source_text));
            return Err("Parsed with Errors.".to_string());
        }
    };
    if show_ir {
        // Do not rely on `Display` of `Document` here, as it shows Prettier IR
        println!("[");
        for el in formatted.document().iter() {
            println!("  {el:?},");
        }
        println!("]");
    } else {
        let code = formatted.print().map_err(|e| e.to_string())?.into_code();
        println!("{code}");
    }

    println!("=======================");
    println!("Formatted with {sort_imports_options:#?}");

    Ok(())
}
