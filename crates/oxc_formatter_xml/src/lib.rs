//! XML formatter built on top of `oxc_formatter_core`.
//!
//! Parses with `oxc-xml-parser` and prints what `@prettier/plugin-xml` prints.

mod context;
mod format;
mod options;
mod print;

pub use crate::{
    context::XmlFormatContext,
    format::{ParsedXml, format, format_to_ir, format_with_session, parse_for_format},
    options::{QuoteAttributes, WhitespaceSensitivity, XmlFormatOptions},
};
