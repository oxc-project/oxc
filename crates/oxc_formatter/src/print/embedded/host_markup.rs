//! [`crate::format_to_ir`]'s `preformatted`: the host's markup in the code (Astro's `{a && <b>…</b>}`),
//! which the code holds as an element of its own, found by its offset (Astro's `<x/>`, of the markup's line breaks;
//! parsed as TSX, where `.ts` reads a type assertion):
//! it lays out as the element it is (its parens, comments and parent's layout),
//! its content the IR the host formatted first, so every layout decision sees the real content
//! (a call's arguments and a member chain read whether it breaks, a template literal's `${}` removes its soft lines).
//! What JS prints as written prints as the host wrote it: a suppressed node from the host's source ([`verbatim`], `Preformatted::runs`),
//! a JSX text's words as the texts the host masks print ([`printed_pieces`], `Preformatted::masked`).
//!
//! Asked from one line where the JSX printer writes an element or an attribute, and where JS prints the code as written (find them by `host_markup::`).

use oxc_ast::ast::{JSXElement, JSXElementName};
use oxc_formatter_core::FormatElement;
use oxc_span::Span;

use crate::formatter::{JsFormatter, prelude::*};

/// `span` as it prints as written: as the host wrote it where the code holds its syntax ([`crate::formatter::HostText`]), the source's otherwise.
/// A printer writing the code as written goes through this: a slice of the source would print the host's masks.
pub fn verbatim<'a>(span: Span, f: &mut JsFormatter<'_, 'a>) -> &'a str {
    let source_text = f.source_text();
    f.context_mut()
        .host_text_mut()
        .and_then(|host| host.verbatim(span))
        .unwrap_or_else(|| source_text.text_for(&span))
}

/// `span` of a JSX text as it prints, in pieces, where the host masks a text in it; `None` otherwise, which prints as the code.
pub fn printed_pieces<'a>(span: Span, f: &JsFormatter<'_, 'a>) -> Option<Vec<&'a str>> {
    let host = f.context().host_text().filter(|host| !host.preformatted.masked.is_empty())?;
    let source_text = f.source_text();
    host.printed_pieces(span, |from, to| source_text.slice_range(from, to))
}

/// Writes the host's markup the JSX element or attribute starting at `start` stands for, if it is a hole; `false` for any other.
pub fn write_hole(start: u32, f: &mut JsFormatter<'_, '_>) -> bool {
    let Some(ir) = f.context_mut().host_text_mut().and_then(|host| host.take_markup(start)) else {
        return false;
    };
    // A line comment pending before the hole ends before the host's markup, not inside it
    f.write_element(FormatElement::LineSuffixBoundary);
    f.write_elements(ir.iter().cloned());
    true
}

/// `element` is the host's markup children ([`crate::JsxMarkup::children`]): it prints them, not its tags.
pub fn is_children(element: &JSXElement<'_>, f: &JsFormatter<'_, '_>) -> bool {
    f.context().markup_children().is_some_and(|name| {
        matches!(&element.opening_element.name, JSXElementName::Identifier(id) if id.name == name)
    })
}

/// `element` is a hole that hugs the code around it, in no parens, as the host prints its markup as HTML ([`crate::JsEmbeddedIn::markup_as_html`]);
/// not one a comment ending its line leads, which goes in parens as JSX's does, so the comment stays on a line of its own before it
/// (a `// prettier-ignore` keeps its next node).
pub fn hugs(element: &JSXElement<'_>, f: &JsFormatter<'_, '_>) -> bool {
    f.context().markup_as_html()
        && f.context().host_text().is_some_and(|host| host.part_index(element.span.start).is_some())
        && !f.context().comments().has_leading_own_line_comment(element.span.start)
}
