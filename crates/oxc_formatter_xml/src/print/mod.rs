//! The printer, a port of `@prettier/plugin-xml`'s `printer.js` onto the core IR:
//! the document and its prolog / doctype (`document`), elements (`element`), their content (`content`),
//! text (`text`) and attributes (`attribute`).

use oxc_formatter_core::{
    Formatter,
    builders::{FormatOnce, FormatWith},
};

use crate::context::XmlFormatContext;

mod attribute;
mod content;
mod document;
mod element;
mod embed;
mod text;

pub use document::write_document;

pub type XmlFormatter<'buf, 'a> = Formatter<'buf, 'a, XmlFormatContext<'a>>;

/// Wraps a re-entrant closure in a [`FormatWith`], its context pinned to [`XmlFormatContext`].
#[inline]
pub const fn format_with<'a, T>(formatter: T) -> FormatWith<T>
where
    T: Fn(&mut XmlFormatter<'_, 'a>),
{
    FormatWith::new(formatter)
}

/// Wraps a closure run once in a [`FormatOnce`], its context pinned to [`XmlFormatContext`].
#[inline]
pub const fn format_once<'a, T>(formatter: T) -> FormatOnce<T>
where
    T: FnOnce(&mut XmlFormatter<'_, 'a>),
{
    FormatOnce::new(formatter)
}
