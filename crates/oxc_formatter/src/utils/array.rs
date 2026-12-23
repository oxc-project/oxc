use oxc_span::{GetSpan, SPAN, Span};

use crate::{
    ast_nodes::AstNode,
    formatter::{
        prelude::*,
        trivia::{format_trailing_comments, write_comments_behind_comma},
    },
    options::FormatTrailingCommas,
    utils::statement_body::write_trailing_comments,
    write,
};

/// Utility function to print array-like nodes (array expressions, array bindings and assignment patterns)
///
/// `rest_start` is the start of the rest element (`[a, ...rest]`) printed by the caller after this.
///
/// A hole's `,` is content (it keeps the hole count), so comments around it stay on their source side:
/// the hole prints its leading comments, its `,`, then its same-line trailing comments.
/// Comments after the last entry print before the `]` ([`write_unclaimed_comments`]), or lead the rest element.
pub fn write_array_node<'b, 'a, T>(
    array_span: Span,
    rest_start: Option<u32>,
    array: impl IntoIterator<Item = AstNode<'b, 'a, T>>,
    is_elision: fn(&T) -> bool,
    f: &mut JsFormatter<'_, 'a>,
) where
    'a: 'b,
    T: 'a,
    AstNode<'b, 'a, T>: Format<'a, JsFormatContext<'a>> + GetSpan,
{
    // The elements: from the `[` up to the `]` (exclusive) or the rest element
    let range = Span::new(array_span.start, rest_start.unwrap_or(array_span.end - 1));
    let has_rest = rest_start.is_some();

    // Specifically do not use `format_separated` as arrays need separators inserted after holes
    // regardless of the formatting since this makes a semantic difference.

    let mut join = f.join_nodes_with_soft_line();
    let mut has_seen_elision = false;
    let mut array_iter = array.into_iter().peekable();

    while let Some(element) = array_iter.next() {
        // A hole's span is its `,`
        let span = element.span();
        let next_start = array_iter.peek().map(|next| next.span().start);
        // The next hole prints the comments before its `,`
        let is_last = next_start.is_none() && !has_rest;
        let is_before_hole = array_iter.peek().is_some_and(|next| is_elision(next));

        // Use fake span to avoid add any empty line between elision and expression element
        let entry_span = if has_seen_elision { SPAN } else { span };

        let is_hole = is_elision(&element);
        join.entry(
            entry_span,
            &format_once(|f| {
                if is_hole {
                    write_unclaimed_comments(span.start, f);
                    write!(f, ",");
                    if !is_before_hole {
                        write_comments_behind_comma(span.start, is_last, f);
                    }
                    // After the last hole: see the unclaimed comments below
                    if let Some(next_start) = next_start {
                        write!(f, format_trailing_comments(range, span, next_start));
                    }
                } else {
                    write!(f, group(&element));
                    if is_last {
                        write!(f, FormatTrailingCommas::ES5);
                    } else {
                        ",".fmt(f);
                    }
                    if !is_before_hole {
                        write_comments_behind_comma(span.end, is_last, f);
                    }
                }
            }),
        );
        has_seen_elision |= is_hole;
    }

    if !has_rest {
        write_unclaimed_comments(range.end, join.fmt_mut());
    }
}

/// Prints the comments no element consumed before `end`, in place:
/// a hole's slot before its `,` (`[a, /* comment */, b]`),
/// or the comments before the `]` that would otherwise escape the brackets (`[, , /* comment */]`).
pub fn write_unclaimed_comments(end: u32, f: &mut JsFormatter<'_, '_>) {
    let comments = f.context().comments().comments_before(end);
    // Discarded flush obligation:
    // a riding line comment's `expand_parent` breaks the array group,
    // so a real break already follows the `,` or comes before the `]`
    let _line_comment_riding = write_trailing_comments(comments, f);
}
