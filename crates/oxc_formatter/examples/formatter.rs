#![expect(clippy::print_stdout)]
//! # Formatter Example
//!
//! This example demonstrates how to use the Oxc formatter to format JavaScript and TypeScript code.
//!
//! ## Usage
//!
//! Create a `test.js` file and run:
//! ```bash
//! cargo run -p oxc_formatter --example formatter [filename]
//! cargo run -p oxc_formatter --example formatter -- --no-semi [filename]
//! cargo run -p oxc_formatter --example formatter -- --jsdoc [filename]
//! cargo run -p oxc_formatter --example formatter -- --diff [filename]
//! ```

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_formatter::{
    BracketSameLine, FormatReturn, JsFormatOptions, JsdocOptions, Semicolons, Source,
};
use oxc_formatter_core::LineWidth;
use oxc_tasks_common::print_diff_in_terminal;
use pico_args::Arguments;

/// Format a JavaScript or TypeScript file
fn main() -> Result<(), String> {
    let mut args = Arguments::from_env();
    let no_semi = args.contains("--no-semi");
    let jsdoc = args.contains("--jsdoc");
    let show_ir = args.contains("--ir");
    // Show diff between original and formatted code
    let show_diff = args.contains("--diff");
    let print_width = args.opt_value_from_str::<&'static str, u16>("--print-width").unwrap_or(None);
    let name = args.free_from_str().unwrap_or_else(|_| "test.js".to_string());

    // Read source file directly into the arena.
    // `SourceType` is inferred from the file extension.
    let path = Path::new(&name);
    let allocator = Allocator::new();
    let source = Source::read_from_file(path, &allocator)
        .map_err(|err| format!("Failed to read '{name}': {err}"))?;

    // Format the parsed code
    let semicolons = if no_semi { Semicolons::AsNeeded } else { Semicolons::Always };
    let line_width = match print_width {
        Some(width) => LineWidth::try_from(width).unwrap(),
        None => LineWidth::try_from(80).unwrap(),
    };
    let jsdoc_options = if jsdoc { Some(JsdocOptions::default()) } else { None };
    let options = JsFormatOptions {
        bracket_same_line: BracketSameLine::from(true),
        semicolons,
        line_width,
        jsdoc: jsdoc_options,
        ..Default::default()
    };

    // Parse + format the source code.
    // Formatting consumes the `Source`, and returns the source text along with the result.
    let FormatReturn { source_text, result } = oxc_formatter::format(source, options);
    let formatted = match result {
        Ok(formatted) => formatted,
        Err(error) => {
            println!("{}", error.render_with_source_code(source_text));
            return Err("Parsed with Errors.".to_string());
        }
    };

    if show_ir {
        println!("--- IR ---");
        println!("{}", formatted.document().display(source_text));
        println!("--- End IR ---\n");
    }

    let formatted_code = formatted.print().unwrap().into_code();

    if show_diff {
        // First diff: compare formatted output to original input
        if source_text == formatted_code {
            print!("{formatted_code}");
        } else {
            print_diff_in_terminal(source_text, &formatted_code);
        }
    } else {
        print!("{formatted_code}");
    }

    Ok(())
}
