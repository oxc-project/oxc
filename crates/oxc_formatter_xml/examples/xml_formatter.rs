#![expect(clippy::print_stdout)]
//! Format a file and print the result.
//!
//! ```bash
//! cargo run -p oxc_formatter_xml --example xml_formatter [filename]
//! cargo run -p oxc_formatter_xml --example xml_formatter -- --print-width 100 [filename]
//! cargo run -p oxc_formatter_xml --example xml_formatter -- --use-tabs --bracket-same-line \
//!   --single-attribute-per-line --xml-whitespace-sensitivity ignore [filename]
//! DUMP_IR=1 cargo run -p oxc_formatter_xml --example xml_formatter [filename]
//! ```
//!
//! `--batch` reads `[{"source": "...", "options": {...}}, ...]` from stdin (options by their Prettier names,
//! `printWidth` 80 unless given) and writes `["output or null", ...]`: the differential harness's entry.

use std::{
    fs,
    io::{Read, Write},
};

use pico_args::Arguments;

use std::sync::Arc;

use oxc_allocator::Allocator;
use oxc_formatter_core::{
    DispatchRequest, DispatchResponse, FormatDispatcher, FormatSession, IndentStyle, IndentWidth,
    InputKind, LineWidth, SessionServices,
};
use oxc_formatter_xml::{QuoteAttributes, WhitespaceSensitivity, XmlFormatOptions};

fn main() -> Result<(), String> {
    let mut args = Arguments::from_env();
    if args.contains("--batch") {
        return batch();
    }
    let print_width = args.opt_value_from_str::<&'static str, u16>("--print-width").unwrap_or(None);
    let use_tabs = args.contains("--use-tabs");
    let whitespace_sensitivity = match args
        .opt_value_from_str::<&'static str, String>("--xml-whitespace-sensitivity")
        .unwrap_or(None)
        .as_deref()
    {
        Some("preserve") => WhitespaceSensitivity::Preserve,
        Some("ignore") => WhitespaceSensitivity::Ignore,
        _ => WhitespaceSensitivity::Strict,
    };
    let quote_attributes = match args
        .opt_value_from_str::<&'static str, String>("--xml-quote-attributes")
        .unwrap_or(None)
        .as_deref()
    {
        Some("single") => QuoteAttributes::Single,
        Some("double") => QuoteAttributes::Double,
        _ => QuoteAttributes::Preserve,
    };
    let options = XmlFormatOptions {
        line_width: LineWidth::try_from(print_width.unwrap_or(80)).unwrap(),
        indent_style: if use_tabs { IndentStyle::Tab } else { IndentStyle::Space },
        whitespace_sensitivity,
        quote_attributes,
        bracket_same_line: args.contains("--bracket-same-line"),
        single_attribute_per_line: args.contains("--single-attribute-per-line"),
        sort_attributes_by_key: args.contains("--xml-sort-attributes-by-key"),
        self_closing_space: !args.contains("--no-xml-self-closing-space"),
        ..Default::default()
    };
    let name = args.free_from_str().unwrap_or_else(|_| "test.xml".to_string());
    let source_text = fs::read_to_string(&name).map_err(|_| format!("Missing '{name}'"))?;

    let allocator = Allocator::new();
    let session =
        FormatSession::with_services(&allocator, InputKind::PhysicalFile, dispatcher(&options));
    let formatted = oxc_formatter_xml::format_with_session(&session, &source_text, options)
        .map_err(|error| error.to_string())?;
    if std::env::var("DUMP_IR").is_ok() {
        println!("{:#?}", formatted.document());
    }
    print!("{}", formatted.print().map_err(|error| error.to_string())?.into_code());
    Ok(())
}

/// A dispatcher for what the plugin embeds and the sibling crates format: CSS, JSON and YAML.
/// The host (oxfmt) assembles the real one; this serves the examples and the differential run.
fn dispatcher(options: &XmlFormatOptions) -> SessionServices {
    let layout = (options.indent_style, options.indent_width, options.line_width);
    SessionServices {
        dispatcher: Some(dispatcher_of(move |session, request| dispatch(session, request, layout))),
        ..SessionServices::default()
    }
}

#[expect(clippy::needless_pass_by_value, clippy::unnecessary_wraps)]
fn dispatch<'a>(
    session: &FormatSession<'a>,
    request: DispatchRequest<'a, '_>,
    (indent_style, indent_width, line_width): (IndentStyle, IndentWidth, LineWidth),
) -> Result<DispatchResponse<'a>, String> {
    use oxc_formatter_css::{CssFormatOptions, CssVariant};
    use oxc_formatter_json::{JsonFormatOptions, JsonVariant};
    use oxc_formatter_yaml::YamlFormatOptions;
    let ir = match request.language {
        language @ ("css" | "scss" | "less") => {
            let variant = match language {
                "scss" => CssVariant::Scss,
                "less" => CssVariant::Less,
                _ => CssVariant::Css,
            };
            oxc_formatter_css::format_to_ir(
                session,
                request.text,
                CssFormatOptions {
                    indent_style,
                    indent_width,
                    line_width,
                    variant,
                    ..Default::default()
                },
                None,
            )
        }
        language @ ("json" | "jsonc" | "json5") => {
            let variant = match language {
                "jsonc" => JsonVariant::Jsonc,
                "json5" => JsonVariant::Json5,
                _ => JsonVariant::Json,
            };
            oxc_formatter_json::format_to_ir(
                session,
                request.text,
                JsonFormatOptions {
                    indent_style,
                    indent_width,
                    line_width,
                    variant,
                    ..Default::default()
                },
            )
        }
        "yaml" => oxc_formatter_yaml::format_to_ir(
            session,
            request.text,
            YamlFormatOptions { indent_style, indent_width, line_width, ..Default::default() },
        ),
        _ => return Ok(DispatchResponse::PreserveOriginal),
    };
    Ok(ir.map_or(DispatchResponse::PreserveOriginal, DispatchResponse::Formatted))
}

/// Fixes the closure's higher-ranked signature, which `Arc::new` alone would not infer.
fn dispatcher_of<F>(dispatch: F) -> FormatDispatcher
where
    F: for<'a, 'r> Fn(
            &FormatSession<'a>,
            DispatchRequest<'a, 'r>,
        ) -> Result<DispatchResponse<'a>, String>
        + Send
        + Sync
        + 'static,
{
    Arc::new(dispatch)
}

fn batch() -> Result<(), String> {
    use serde_json::Value;
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).map_err(|e| e.to_string())?;
    let cases: Vec<Value> = serde_json::from_str(&input).map_err(|e| e.to_string())?;
    let mut outputs = Vec::with_capacity(cases.len());
    for case in &cases {
        let source = case["source"].as_str().unwrap_or_default();
        let given = &case["options"];
        let text = |key: &str| given[key].as_str();
        let flag = |key: &str, default: bool| given[key].as_bool().unwrap_or(default);
        let options = XmlFormatOptions {
            line_width: LineWidth::try_from(
                u16::try_from(given["printWidth"].as_u64().unwrap_or(80)).unwrap(),
            )
            .unwrap(),
            indent_width: IndentWidth::try_from(
                u8::try_from(given["tabWidth"].as_u64().unwrap_or(2)).unwrap(),
            )
            .unwrap(),
            indent_style: if flag("useTabs", false) {
                IndentStyle::Tab
            } else {
                IndentStyle::Space
            },
            whitespace_sensitivity: match text("xmlWhitespaceSensitivity") {
                Some("preserve") => WhitespaceSensitivity::Preserve,
                Some("ignore") => WhitespaceSensitivity::Ignore,
                _ => WhitespaceSensitivity::Strict,
            },
            quote_attributes: match text("xmlQuoteAttributes") {
                Some("single") => QuoteAttributes::Single,
                Some("double") => QuoteAttributes::Double,
                _ => QuoteAttributes::Preserve,
            },
            bracket_same_line: flag("bracketSameLine", false),
            single_attribute_per_line: flag("singleAttributePerLine", false),
            sort_attributes_by_key: flag("xmlSortAttributesByKey", false),
            self_closing_space: flag("xmlSelfClosingSpace", true),
            ..Default::default()
        };
        let allocator = Allocator::new();
        let session =
            FormatSession::with_services(&allocator, InputKind::PhysicalFile, dispatcher(&options));
        let output = oxc_formatter_xml::format_with_session(&session, source, options)
            .ok()
            .and_then(|formatted| formatted.print().ok())
            .map(oxc_formatter_core::Printed::into_code);
        outputs.push(output.map_or(Value::Null, Value::String));
    }
    std::io::stdout()
        .write_all(serde_json::to_string(&outputs).map_err(|e| e.to_string())?.as_bytes())
        .map_err(|e| e.to_string())
}
