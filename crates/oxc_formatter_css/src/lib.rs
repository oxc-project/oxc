//! CSS/SCSS/Less formatter built on top of `oxc_formatter_core`.
//!
//! Parses with [oxc-css-parser](https://docs.rs/oxc-css-parser) (raffia fork) and prints Prettier-compatible output.
//!
//! ```ignore
//! use oxc_allocator::Allocator;
//! use oxc_formatter_css::{CssFormatOptions, format};
//!
//! let allocator = Allocator::new();
//! let formatted =
//!     format(&allocator, "a { color: red }", CssFormatOptions::default(), None).unwrap();
//! let out = formatted.print().unwrap().into_code();
//! assert_eq!(out, "a {\n  color: red;\n}\n");
//! ```

mod comments;
mod context;
mod format;
mod options;
mod print;

pub use crate::{
    comments::CssComment,
    context::CssFormatContext,
    format::{
        CssEmbeddedIn, CssRoot, ParsedCss, format, format_to_ir, format_with_session,
        parse_for_format,
    },
    options::{CssFormatOptions, CssVariant, SingleQuote, TrailingCommas},
};
