//! Converters from typed [`super::oxfmtrc::FormatConfig`] to each downstream consumer's options shape.
//!
//! - [`to_oxc_formatter()`]: `oxc_formatter::JsFormatOptions` for JS/TS formatting
//! - [`to_oxc_formatter_json()`]: `oxc_formatter_json::JsonFormatOptions` for JSON formatting
//!   - [`to_sort_package_json()`]: its companion `sort_package_json::SortOptions`
//!     for `package.json`'s sorting pre-process
//! - [`to_oxc_formatter_css()`]: `oxc_formatter_css::CssFormatOptions` for CSS/SCSS/Less formatting
//! - [`to_oxc_formatter_graphql()`]: `oxc_formatter_graphql::GraphqlFormatOptions` for GraphQL formatting
//! - [`to_oxc_formatter_yaml()`]: `oxc_formatter_yaml::YamlFormatOptions` for YAML formatting
//! - [`to_oxc_formatter_markdown()`]: `oxc_formatter_markdown::MarkdownFormatOptions` for Markdown formatting
//! - [`to_oxc_formatter_htmlish()`]: `oxc_formatter_htmlish::HtmlishFormatOptions` for HTML formatting
//! - [`to_oxc_formatter_toml()`]: `TomlFormatOptions` for `oxc_formatter_toml`
//! - [`to_oxc_formatter_xml()`]: `XmlFormatOptions` for `oxc_formatter_xml`
//! - `to_prettier`(NAPI-only): Prettier-compatible JSON, plus `inject_*` helpers for
//!   layering in `parser` / `filepath` / plugin payloads at the format step
//! - [`validate()`]: the validation gate runs every fallible conversion once
//!   and returns the derived artifacts ([`ValidatedOptions`]) the mappers above consume,
//!   which is what keeps them infallible

mod to_core_options;
mod to_oxc_formatter;
mod to_oxc_formatter_css;
mod to_oxc_formatter_graphql;
mod to_oxc_formatter_htmlish;
mod to_oxc_formatter_json;
mod to_oxc_formatter_markdown;
mod to_oxc_formatter_toml;
mod to_oxc_formatter_xml;
mod to_oxc_formatter_yaml;
#[cfg(feature = "napi")]
mod to_prettier;
mod validate;

pub use to_oxc_formatter::to_oxc_formatter;
pub use to_oxc_formatter_css::to_oxc_formatter_css;
pub use to_oxc_formatter_graphql::to_oxc_formatter_graphql;
pub use to_oxc_formatter_htmlish::to_oxc_formatter_htmlish;
pub use to_oxc_formatter_json::{to_oxc_formatter_json, to_sort_package_json};
pub use to_oxc_formatter_markdown::to_oxc_formatter_markdown;
pub use to_oxc_formatter_toml::to_oxc_formatter_toml;
pub use to_oxc_formatter_xml::to_oxc_formatter_xml;
pub use to_oxc_formatter_yaml::to_oxc_formatter_yaml;
#[cfg(feature = "napi")]
pub use to_prettier::{
    build_prettier_options, inject_filepath, inject_opt_in_plugin_payloads,
    inject_oxfmt_plugin_payload, inject_parser, inject_tailwind_plugin_payload, to_prettier,
};
pub use validate::{ValidatedOptions, validate};
