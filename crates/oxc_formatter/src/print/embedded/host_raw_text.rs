//! A host that reads some elements' direct text as written ([`crate::JsxMarkup::reads_raw_text`], Astro's components):
//! the whitespace at an edge of their children is theirs, not a child's, so it prints as written (a line break or none).
//!
//! Asked from one line where the JSX printer lays out an element and splits its children (find them by `host_raw_text::`).

use oxc_allocator::ArenaVec;
use oxc_ast::ast::{JSXChild, JSXElement, JSXElementName};

use crate::{
    ast_nodes::{AstNode, AstNodes},
    format_args,
    formatter::{JsFormatContext, JsFormatter, prelude::*},
    print::jsx::child_list::{FormatJsxChildList, JsxChildListLayout},
    utils::jsx::{JsxChild, is_whitespace_jsx_expression},
    write,
};

/// An edge of a component's children.
#[derive(Clone, Copy)]
enum RawEdge {
    /// A text with no whitespace between it and the tag: no line break goes in.
    Glued,
    /// A text with whitespace of a line break there: a line break stays, rendering the space.
    Broken,
    /// A text with a same-line space there: a space where the children fit on one line, a line break where they do not.
    Spaced,
    /// No text: the whitespace there is the compiler's to drop, a line break where it does not fit.
    Free,
}

impl RawEdge {
    fn line(self) -> Option<Line> {
        match self {
            Self::Glued => None,
            Self::Broken => Some(hard_line_break()),
            Self::Spaced => Some(soft_line_break_or_space()),
            Self::Free => Some(soft_line_break()),
        }
    }
}

/// The host reads element `name`'s direct text as written: its children are whitespace sensitive.
pub fn reads_raw_text(name: &JSXElementName<'_>, f: &JsFormatter<'_, '_>) -> bool {
    f.context().reads_raw_text(name)
}

/// The edges of `element`'s children, where a text is at one.
fn text_edges<'a>(element: &JSXElement<'a>) -> Option<(RawEdge, RawEdge)> {
    // `whitespace`: the text's whitespace at that edge
    let edge = |child: Option<&JSXChild<'a>>, whitespace: fn(&str) -> &str| match child {
        Some(JSXChild::Text(text)) if !text.value.trim().is_empty() => {
            match whitespace(&text.value) {
                "" => RawEdge::Glued,
                spaces if spaces.contains(['\n', '\r']) => RawEdge::Broken,
                _ => RawEdge::Spaced,
            }
        }
        _ => RawEdge::Free,
    };
    let start =
        edge(element.children.first(), |text| &text[..text.len() - text.trim_ascii_start().len()]);
    let end = edge(element.children.last(), |text| &text[text.trim_ascii_end().len()..]);
    (!matches!((start, end), (RawEdge::Free, RawEdge::Free))).then_some((start, end))
}

/// A `{" "}` is at an edge of `element`'s children (whitespace holding a line break aside):
/// printed flat, it would be a space of a text at that edge, which reads otherwise ([`text_edges`]).
fn has_space_expression_edge(element: &JSXElement<'_>, f: &JsFormatter<'_, '_>) -> bool {
    let breaks = |child: &&JSXChild<'_>| matches!(child, JSXChild::Text(text) if text.value.trim().is_empty() && text.value.contains(['\n', '\r']));
    let is_space = |child: Option<&JSXChild<'_>>| {
        matches!(child, Some(JSXChild::ExpressionContainer(container))
            if is_whitespace_jsx_expression(container, f.context().comments()))
    };
    is_space(element.children.iter().find(|child| !breaks(child)))
        || is_space(element.children.iter().rev().find(|child| !breaks(child)))
}

/// Writes `element`, where a text is at an edge of its children: its edges as written,
/// a text glued to a tag unbroken, one after a line break broken, one after a space spaced where the children fit (a line break renders the space too);
/// `false` for any other element.
pub fn write<'a, 'b>(
    element: &JSXElement<'a>,
    children: &'b AstNode<'b, 'a, ArenaVec<'a, JSXChild<'a>>>,
    opening: &impl Format<'a, JsFormatContext<'a>>,
    closing: &impl Format<'a, JsFormatContext<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) -> bool {
    if !reads_raw_text(&element.opening_element.name, f) {
        return false;
    }
    let Some((start, end)) = text_edges(element) else { return false };
    let children = FormatJsxChildList::default()
        .with_options(JsxChildListLayout::Multiline)
        .fmt_children(children, f);
    let format_children = format_with(|f| children.fmt_unindented(f));
    write!(
        f,
        [group(&format_args!(
            opening,
            indent(&format_args!(start.line(), format_children)),
            end.line(),
            closing
        ))]
    );
    true
}

/// `children`, split, of an element `parent` is: the whitespace of a text at an edge trimmed, which the element prints ([`write()`]),
/// not a `{" "}` there, which stays one; `true` where one is at an edge, so the children print on their lines.
pub fn trim_edges(
    parent: &AstNodes<'_, '_>,
    children: &mut Vec<JsxChild<'_, '_>>,
    f: &JsFormatter<'_, '_>,
) -> bool {
    let AstNodes::JSXElement(element) = parent else { return false };
    if !reads_raw_text(&element.opening_element.name, f) {
        return false;
    }
    if let Some((start, end)) = text_edges(element) {
        if matches!(end, RawEdge::Broken | RawEdge::Spaced)
            && matches!(children.last(), Some(JsxChild::Whitespace))
        {
            children.pop();
        }
        if matches!(start, RawEdge::Broken | RawEdge::Spaced)
            && matches!(children.first(), Some(JsxChild::Whitespace))
        {
            children.remove(0);
        }
    }
    has_space_expression_edge(element, f)
}
