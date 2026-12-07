//! [`crate::format_to_ir`]'s `preformatted`: the host's markup in the code (Astro's `{a && <b>…</b>}`),
//! which the code holds as an element of its own, named by the host's marker ([`crate::JsEmbeddedIn::markup`], Astro's `<oxfmt_js_{i}_ />`;
//! parsed as TSX, where `.ts` reads a type assertion):
//! it lays out as the element it is (its parens, comments and parent's layout),
//! its content the IR the host formatted first, so every layout decision sees the real content
//! (a call's arguments and a member chain read whether it breaks, a template literal's `${}` removes its soft lines).
//!
//! Asked from one line where the JSX printer writes an element's tags (find it by `host_markup::`).

use oxc_ast::ast::{JSXAttribute, JSXAttributeName, JSXElement, JSXElementName};
use oxc_formatter_core::{Placeholder, PlaceholderPiece};

use crate::formatter::JsFormatter;

/// Writes the host's markup `element` stands for, if it is a hole; `false` for any other element.
///
/// A hole naming no IR prints as the marker it is, and fails the part ([`crate::format_to_ir`]): the markup would be lost.
pub fn write_hole(element: &JSXElement<'_>, f: &mut JsFormatter<'_, '_>) -> bool {
    let Some((hole, markup)) = f.context().markup() else { return false };
    let Some(index) = hole_index(element, hole) else { return false };
    let Some(&ir) = markup.get(index) else {
        f.context_mut().set_missing_markup();
        return false;
    };
    f.write_elements(ir.iter().cloned());
    true
}

/// `element` is the host's markup children ([`crate::JsEmbeddedIn::markup_children`]): it prints them, not its tags.
pub fn is_children(element: &JSXElement<'_>, f: &JsFormatter<'_, '_>) -> bool {
    f.context().markup_children().is_some_and(|name| {
        matches!(&element.opening_element.name, JSXElementName::Identifier(id) if id.name == name)
    })
}

/// `element` is a hole that hugs the code around it, in no parens ([`crate::JsEmbeddedIn::markup_hugs`]).
pub fn hugs(element: &JSXElement<'_>, f: &JsFormatter<'_, '_>) -> bool {
    f.context().markup_hugs()
        && f.context().markup().is_some_and(|(hole, _)| hole_index(element, hole).is_some())
}

/// The index `element` names, if it is a hole: an element of no attributes and no children whose whole name is the marker,
/// self-closing or not (`<h></h>`: JSX lays out a word next to it as next to an element with an end tag).
fn hole_index(element: &JSXElement<'_>, hole: Placeholder<'_>) -> Option<usize> {
    if !element.children.is_empty()
        || !element.opening_element.attributes.is_empty()
        || element.opening_element.type_arguments.is_some()
    {
        return None;
    }
    let JSXElementName::Identifier(name) = &element.opening_element.name else {
        return None;
    };
    name_index(name.name.as_str(), hole)
}

/// The index `name` names, if the whole of it is the marker.
fn name_index(name: &str, hole: Placeholder<'_>) -> Option<usize> {
    let mut pieces = hole.pieces(name);
    match (pieces.next(), pieces.next()) {
        (Some(PlaceholderPiece::Index(index)), None) => Some(index),
        _ => None,
    }
}

/// Writes the host's attribute `attribute` stands for, if it is a hole: a valueless attribute named by the marker
/// (Astro's `@click="a"`, `{a}`, which JSX cannot read); `false` for any other.
pub fn write_attribute_hole(attribute: &JSXAttribute<'_>, f: &mut JsFormatter<'_, '_>) -> bool {
    let Some((hole, markup)) = f.context().markup() else { return false };
    let (None, JSXAttributeName::Identifier(name)) = (&attribute.value, &attribute.name) else {
        return false;
    };
    let Some(index) = name_index(name.name.as_str(), hole) else { return false };
    let Some(&ir) = markup.get(index) else {
        f.context_mut().set_missing_markup();
        return false;
    };
    f.write_elements(ir.iter().cloned());
    true
}
