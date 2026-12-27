use oxc_ast::{Comment, ast::Expression};
use oxc_span::{GetSpan, Span};

use crate::{
    Format,
    ast_nodes::AstNode,
    formatter::{
        JsFormatContext, JsFormatter, JsFormatterExt as _, trivia::format_leading_comments,
    },
    parentheses::NeedsParentheses,
    print::semicolon::{kept_parens_content_end, right_edge_leaf_end},
    utils::{
        suppressed::FormatSuppressedNode,
        typecast::{cast_target_end, is_cast_target},
    },
    write,
};

/// Generic wrapper for formatting a node without its trailing comments.
///
/// This wrapper temporarily hides comments that appear after the node's span end position,
/// effectively preventing trailing comments from being formatted while preserving all other
/// comment formatting behavior (leading comments, internal comments).
pub struct FormatNodeWithoutTrailingComments<'b, T>(pub &'b T);

impl<'a, T> Format<'a, JsFormatContext<'a>> for FormatNodeWithoutTrailingComments<'_, T>
where
    T: Format<'a, JsFormatContext<'a>> + GetSpan,
{
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        // A JSDoc cast target's hidden range starts past its cast parens (see `cast_target_end`);
        // a suppression comment there keeps the plain span for the suppressed path below.
        let node_end = cast_target_end(self.0.span(), f)
            .filter(|end| !f.comments().has_trailing_suppression_comment(*end))
            .unwrap_or(self.0.span().end);

        if f.comments().has_trailing_suppression_comment(node_end) {
            format_leading_comments(self.0.span()).fmt(f);
            FormatSuppressedNode(self.0.span()).fmt(f);
            return;
        }

        format_content_without_comments_after(self.0, node_end, f);
    }
}

/// [`FormatNodeWithoutTrailingComments`] for an expression:
/// the block comments in a source pair it re-prints are not trailing, it prints them inside ([`kept_parens_content_end`]).
pub struct FormatExpressionWithoutTrailingComments<'a, 'b>(pub &'b AstNode<'b, 'a, Expression<'a>>);

impl<'a> Format<'a, JsFormatContext<'a>> for FormatExpressionWithoutTrailingComments<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        // The common case, no comment in the whole parent
        if !f.comments().has_comment_before(self.0.parent().span().end) {
            return write!(f, self.0);
        }
        let end = kept_parens_content_end(self.0, f);
        if f.comments().has_trailing_suppression_comment(end) && self.0.needs_parentheses(f) {
            // The node prints it inside the parens it needs
            write!(f, self.0);
        } else if end == self.0.span().end {
            // No kept pair to print comments in: as everywhere else (a cast target, a suppression comment)
            write!(f, FormatNodeWithoutTrailingComments(self.0));
        } else {
            format_content_without_comments_after(self.0, end, f);
        }
    }
}

/// Writes `content`, the `child` at its parent's right edge (a conditional's alternate, a binary's right operand,
/// an arrow's expression body), without the comments from its right edge leaf on ([`right_edge_leaf_end`]):
/// those in dropped parens there go to the outermost node's trailing pass, outside every group on the edge.
///
/// Writes `fallback` when there is nothing to hide (no comment from `child` to the end of `parent`),
/// for a JSX child, which prints them inside its re-added parens (`AnyJsxTagWithChildren`),
/// for a trailing suppression comment at the leaf, which stays visible to the node,
/// for a JSDoc cast parent, and when the parent prints parens of its own (`parent_needs_parentheses`)
/// with only block comments there: they stay inside those parens (`return !!(a & (b /* c */))`).
/// A line comment in parens dropped there rides past the parent's `)` instead, so the outermost node ending at that run of `)` prints it
/// and the same group breaks on every pass (`(a & (b // c` + break + `)) !== 1`).
/// The walk per edge node is quadratic on a long chain holding a comment, none in practice.
pub fn write_right_edge<'a>(
    child: &AstNode<'_, 'a, Expression<'a>>,
    parent: Span,
    parent_needs_parentheses: impl FnOnce(&JsFormatter<'_, 'a>) -> bool,
    content: &impl Format<'a, JsFormatContext<'a>>,
    fallback: &impl Format<'a, JsFormatContext<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    if child.is_jsx()
        || !f.comments().has_comment_in_range(child.span().start, parent.end)
        || is_cast_target(parent, f)
    {
        return fallback.fmt(f);
    }
    let has_line_comment = |start: u32, f: &JsFormatter<'_, 'a>| {
        f.comments().comments_in_range(start, parent.end).iter().any(Comment::is_line)
    };
    // Parens of the parent's own keep a block comment inside them: only a line comment rides past
    let parens = parent_needs_parentheses(f);
    if parens && !has_line_comment(child.span().start, f) {
        return fallback.fmt(f);
    }
    let end = right_edge_leaf_end(child, f);
    if (!parens || has_line_comment(end, f)) && !f.comments().has_trailing_suppression_comment(end)
    {
        format_content_without_comments_after(content, end, f);
        return;
    }
    fallback.fmt(f);
}

/// Formats `content` while hiding comments that start at or after `end`,
/// for content that has no usable span (e.g. `format_with` closures) or
/// when the limit position differs from the content's span end.
///
/// Prefer [`FormatNodeWithoutTrailingComments`] when the content implements [`GetSpan`];
/// it also handles trailing suppression comments.
pub fn format_content_without_comments_after<'a, T>(
    content: &T,
    end: u32,
    f: &mut JsFormatter<'_, 'a>,
) where
    T: Format<'a, JsFormatContext<'a>>,
{
    // Hiding a trailing suppression comment would silently reformat the suppressed content;
    // every caller must check (or route through `FormatNodeWithoutTrailingComments`, which does) before hiding.
    debug_assert!(!f.comments().has_trailing_suppression_comment(end));
    format_content_hiding_comments_after(content, end, f);
}

/// [`format_content_without_comments_after`] where a suppression comment may be behind `end`:
/// it is for another node (the one behind an operator, a function's body),
/// or the caller handed it to the content (`Comments::carry_suppression`).
pub fn format_content_hiding_comments_after<'a, T>(
    content: &T,
    end: u32,
    f: &mut JsFormatter<'_, 'a>,
) where
    T: Format<'a, JsFormatContext<'a>>,
{
    // Save the current comment view limit and temporarily restrict it
    // to hide comments that start at or after the end position.
    let previous_limit = f.context_mut().comments_mut().limit_comments_up_to(end);

    // Format the content with the restricted comment view.
    // This allows all comments within the content's span to be formatted normally,
    // but hides any trailing comments that come after it.
    content.fmt(f);

    // Restore the previous comment view limit
    f.context_mut().comments_mut().restore_view_limit(previous_limit);
}
