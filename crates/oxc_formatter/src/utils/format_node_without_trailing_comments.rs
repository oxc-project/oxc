use oxc_ast::ast::Expression;
use oxc_span::{GetSpan, Span};

use crate::{
    Format,
    ast_nodes::AstNodes,
    formatter::{
        JsFormatContext, JsFormatter, JsFormatterExt as _, trivia::format_leading_comments,
    },
    print::semicolon::right_edge_leaf_end,
    utils::{
        suppressed::FormatSuppressedNode,
        typecast::{cast_target_end, is_cast_target},
    },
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

/// Writes `content`, the `child` at its parent's right edge (a conditional's alternate, a binary's right operand,
/// an arrow's expression body), without the comments from its right edge leaf on ([`right_edge_leaf_end`]):
/// those in dropped parens there go to the outermost node's trailing pass, outside every group on the edge.
///
/// Writes `fallback` when there is nothing to hide (no comment from `child` to the end of `parent`),
/// for a JSX child, which prints them inside its re-added parens (`AnyJsxTagWithChildren`),
/// for a trailing suppression comment at the leaf, which stays visible to the node,
/// and in a cast or unary operand, which keeps the comment inside its parentheses.
/// Precedence parentheses alone do not stop the walk: a comment left just inside
/// them would move outside on the next pass (`(a + (b /* c */)).x`).
/// The walk per edge node is quadratic on a long chain holding a comment, none in practice.
pub fn write_right_edge<'a>(
    child: &Expression<'a>,
    parent: Span,
    grandparent: &AstNodes<'_, 'a>,
    content: &impl Format<'a, JsFormatContext<'a>>,
    fallback: &impl Format<'a, JsFormatContext<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    if !child.is_jsx()
        && f.comments().has_comment_in_range(child.span().start, parent.end)
        && !matches!(grandparent, AstNodes::UnaryExpression(_))
        && !is_cast_target(parent, f)
    {
        let end = right_edge_leaf_end(child, f);
        if !f.comments().has_trailing_suppression_comment(end) {
            format_content_without_comments_after(content, end, f);
            return;
        }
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
