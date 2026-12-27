//! A host that reads some elements' attribute strings as JS strings, their escapes but no character reference
//! ([`crate::JsxMarkup::js_string_attributes`], Astro's components, whose props its compiler puts in an object):
//! such a value prints as written, only its quote JSX's.
//!
//! Asked from one line where a JSX attribute's string prints and its Tailwind classes sort (find them by `host_js_string::`).

use oxc_ast::ast::{JSXAttribute, JSXAttributeValue, JSXElementName};

use crate::{QuoteStyle, formatter::JsFormatter};

/// The quote of a value the host reads as a JS string, `raw` as written: the preferred one where it holds none of it, else the other;
/// `None` where it holds both, which keeps its quote.
pub fn quote(raw: &str, preferred: QuoteStyle) -> Option<QuoteStyle> {
    let holds = |quote: QuoteStyle| raw.as_bytes().contains(&quote.as_byte());
    [preferred, preferred.other()].into_iter().find(|&quote| !holds(quote))
}

/// The Tailwind classes of `attribute` of element `element` do not sort: a string the host reads as JS's, holding an escape the sort could move
/// (the host's own printer keeps the same rule for the values it prints, Astro's `prop_sorts_classes`).
pub fn keeps_classes(
    attribute: &JSXAttribute<'_>,
    element: &JSXElementName<'_>,
    f: &JsFormatter<'_, '_>,
) -> bool {
    matches!(&attribute.value, Some(JSXAttributeValue::StringLiteral(string)) if string.value.contains('\\'))
        && f.context().reads_js_string_attributes(element)
}
