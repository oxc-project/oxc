use oxc_ast::Comment;
use oxc_formatter_core::normalize_newlines_in;
use oxc_span::Span;

use crate::{
    Format,
    formatter::{
        prelude::*,
        trivia::{FormatLeadingComments, FormatTrailingComments},
    },
    print::write_comments_before_closing_paren,
    utils::typecast::{
        BindingComment, format_leading_comments_and_open_paren, write_suppressed_cast_target,
    },
    write,
};

/// Prints a suppressed expression (`oxfmt-ignore` / `prettier-ignore`):
/// the single owner of the whole suppressed sequence for expression-shaped nodes
/// (leading comments, formatter-added parens, the verbatim range),
/// called by the generated `fmt` before anything of the node is printed,
/// so the cast decision is made once, with every comment still unprinted.
///
/// A cast target keeps its source cast parentheses (see `write_suppressed_cast_target`).
///
/// `needs_parentheses` promises a PARENTHESIZED output, not a formatter pair:
/// on the cast path the kept source parens satisfy it (a formatter pair on top would print `((x))`),
/// so callers must not add parens of their own around this call.
pub fn write_suppressed_expression(
    span: Span,
    needs_parentheses: bool,
    binding_comment: BindingComment,
    f: &mut JsFormatter<'_, '_>,
) {
    if write_suppressed_cast_target(span, f) {
        return;
    }

    // A line-ending one opens a block in the added parens:
    // ```js
    // (
    //   // prettier-ignore
    //   a  ||  b
    // ).c;
    // ```
    // An own-line one behind the node does too.
    // With one inside its source pair, a node on several lines keeps the block it is written in.
    if needs_parentheses && binding_comment == BindingComment::Inside {
        let pending = f.context().comments();
        let (rest, comments) = pending
            .split_comments_at_own_paren(span)
            .or_else(|| pending.split_binding_comment_before(span.start))
            .unwrap_or_else(|| (pending.comments_before(span.start), &[]));
        let start = comments.first().map_or(span.start, |comment| comment.span.start);
        let source_text = f.source_text();
        // Otherwise the next `)` is of another pair
        let is_own_pair = source_text.previous_non_whitespace_byte(start) == Some(b'(');
        let trailing = is_own_pair
            .then(|| pending.comments_before_closing_paren(span.end))
            .flatten()
            .unwrap_or_default();
        let breaks = comments.iter().any(|c| c.followed_by_newline() || c.is_multiline_block())
            || trailing.iter().any(Comment::preceded_by_newline)
            || (!(comments.is_empty() && trailing.is_empty())
                && source_text.contains_newline(span)
                && is_own_pair
                && source_text.has_line_terminator_before(start));
        write!(f, [FormatLeadingComments::CommentsOfNode(rest, start), "("]);
        if breaks {
            let content = format_with(|f| {
                write!(f, [FormatLeadingComments::Comments(comments), FormatSuppressedNode(span)]);
                write!(f, FormatTrailingComments::Comments(trailing));
            });
            write!(f, [block_indent(&content), ")"]);
            return;
        }
        write!(f, FormatLeadingComments::Comments(comments));
    } else {
        format_leading_comments_and_open_paren(span, needs_parentheses, f);
    }
    FormatSuppressedNode(span).fmt(f);
    if needs_parentheses {
        // The trailing run before a surviving source `)` prints inside the pair (the verbatim node is one line, no group breaks for it);
        // a line comment there forces the `)` onto the next line, as it forces a body's `{`.
        // ```ts
        // type T = (A | B // prettier-ignore
        // ) & C;
        // ```
        let run = write_comments_before_closing_paren(f, span.end);
        if run.and_then(<[_]>::last).is_some_and(Comment::is_line) {
            write!(f, [hard_line_break()]);
        }
        write!(f, ")");
    }
}

/// Prints a suppressed node whose terminator the formatter owns: the source text up to `content_end`,
/// the caller's `terminator` (per `semi`), then the same-line comments right after the content
/// (they stay on the content's line, behind the terminator as when not suppressed: `c; /* c */`);
/// the ones after a source `;` are the caller's trailing pass.
/// Without a content end (no terminator of its own) the whole span prints and nothing follows.
pub fn write_suppressed_content<'a>(
    span: Span,
    content_end: Option<u32>,
    terminator: impl Format<'a, JsFormatContext<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    let Some(content_end) = content_end else {
        FormatSuppressedNode(span).fmt(f);
        return;
    };
    FormatSuppressedNode(Span::new(span.start, content_end)).fmt(f);
    terminator.fmt(f);
    let comments = f.context().comments().end_of_line_comments_after(content_end);
    FormatTrailingComments::Comments(comments).fmt(f);
}

pub struct FormatSuppressedNode(pub Span);

impl<'a> Format<'a, JsFormatContext<'a>> for FormatSuppressedNode {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        // The IR only supports `\n` as a line break. Normalize CRLF / CR to LF;
        // the printer will re-emit the configured `LineEnding` at the final stage.
        // LS / PS stay as written, as Prettier keeps them: a line break would end a string they're in.
        // As the host wrote it where it masks its syntax (`host_markup::verbatim`)
        let raw = crate::print::host_markup::verbatim(self.0, f);
        let normalized = normalize_newlines_in(raw, f.allocator());
        write!(f, [text(normalized)]);

        // The suppressed node contains comments that should be marked as printed.
        f.context_mut().comments_mut().skip_comments_before(self.0.end);
    }
}
