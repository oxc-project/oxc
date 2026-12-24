//! High-level comment formatting interface for the on-demand comment system.
//!
//! This module provides the formatting implementations that work with the cursor-based
//! comment tracking system in [`crate::formatter::comments`]. It handles the actual
//! rendering of comments with proper spacing, line breaks, and indentation.
//!
//! ## Integration with Comment Architecture
//!
//! This module is the "formatting layer" of our on-demand comment system:
//!
//! 1. **AST formatting code calls** the format functions in this module
//! 2. **These functions query** the comment system for relevant comments
//! 3. **Comments are formatted** with appropriate spacing and breaks
//! 4. **The cursor is advanced** to mark comments as processed
//!
//! ## What is trailing, what is leading
//!
//! The newline is the semantic boundary, not the node's span:
//!
//! Trailing is the same-line run only.
//! A comment starting on the line of the content it follows annotates THAT line.
//!
//! A comment preceded by a newline is never trailing, even when it sits inside the node's span (before its `;`):
//! an own-line comment annotates what comes BELOW it, so it belongs to the next node's leading pass.
//! Concretely: an own-line suppression comment must target the NEXT element,
//! and the blank lines between the comment and that element can only be measured by the pass that prints the element.
//! Such comments stay unprinted (defer) and the next leading pass claims them;
//! the already-printed terminator left in the gap is transparent to their break measurement
//! (`lines_after_skipping_terminators`).
//! A downstream pass must exist to print a deferred comment:
//! the next sibling's leading pass or the container's dangling pass.
//!
//! The rule for a trailing run and its terminator lives in AGENTS.md, "Moving behind a terminator (class 1)".
//!
//! ## Comment Formatting Implementation
//!
//! ### Leading Comment Formatting ([`FormatLeadingComments`])
//! ```rust,ignore
//! // In AST node formatting:
//! write!(f, [format_leading_comments(node.span)]);
//! write!(f, [node]);
//! ```
//!
//! **Implementation**:
//! 1. Calls `comments_before(node.span.start)` to get unprinted leading comments
//! 2. Formats each comment with spacing based on line breaks in original source
//! 3. Advances cursor by calling `increment_printed_count(comment)` for each comment
//! 4. Handles special cases like JSDoc comment "nestling"
//!
//! ### Trailing Comment Formatting ([`FormatTrailingComments`])
//! ```rust,ignore
//! // In AST node formatting:
//! write!(f, [node]);
//! write!(f, [format_trailing_comments(enclosing, preceding, following)]);
//! ```
//!
//! **Implementation**:
//! 1. Calls `get_trailing_comments()` with node context to determine ownership
//! 2. Rides same-line trailing LINE comments on `line_suffix`
//!    (excluded from the printer's fits measurement, so they never count toward the print width);
//!    same-line trailing BLOCK comments print inline and DO count
//! 3. Handles complex spacing rules for different comment types
//! 4. Advances cursor after processing each comment
//!
//! ### Dangling Comment Formatting ([`FormatDanglingComments`])
//! ```rust,ignore
//! // In container node formatting:
//! write!(f, [
//!     "{",
//!     format_dangling_comments(container.span).with_soft_block_indent(),
//!     "}"
//! ]);
//! ```
//!
//! **Implementation**:
//! 1. Calls `comments_between()` to find internal comments not owned by children
//! 2. Applies indentation based on container type (block, soft, none)
//!    — see [`DanglingIndentMode`] for which variant an empty container takes
//! 3. Preserves comment relationships and spacing
//! 4. Advances cursor for processed comments
use oxc_ast::{Comment, CommentContent, CommentKind};
use oxc_formatter_core::{SourceText, normalize_newlines_in};
use oxc_span::Span;
use oxc_syntax::line_terminator::LineTerminatorSplitter;

use crate::{JsLabels, format_args, write};

use super::prelude::*;

/// Returns true if both comments are alignable and immediately adjacent, with no characters between them.
///
/// In this case, the comments are considered "nestled" - a pattern that JSDoc uses to represent
/// overloaded types, which get merged together to create the final type for the subject. The
/// comments must be kept immediately adjacent after formatting to preserve this behavior.
///
/// There isn't much documentation about this behavior, but it is mentioned on the JSDoc repo
/// for documentation: <https://github.com/jsdoc/jsdoc.github.io/issues/40>.
/// Like Prettier's `mergeNestledJsdocComments`, alignable is the condition, not JSDoc.
fn should_nestle_adjacent_comments(
    current: &Comment,
    next: &Comment,
    source_text: SourceText,
) -> bool {
    current.span.end == next.span.start
        && is_alignable_block_comment(current, source_text)
        && is_alignable_block_comment(next, source_text)
}

/// Formats the leading comments of `node`
#[inline]
pub const fn format_leading_comments<'a>(span: Span) -> FormatLeadingComments<'a> {
    FormatLeadingComments::Node(span)
}

/// Formats the leading comments of a node.
#[derive(Debug, Copy, Clone)]
pub enum FormatLeadingComments<'a> {
    Node(Span),
    /// For comment runs that are NOT a node's leading pass
    /// (no already-printed terminator can sit between them and what follows);
    /// a node's leading comments go through [`Self::Node`] / [`Self::CommentsOfNode`]
    Comments(&'a [Comment]),
    /// Like [`Self::Comments`], claimed by the node starting at the given position
    /// (see `lines_after_skipping_terminators`)
    CommentsOfNode(&'a [Comment], u32),
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatLeadingComments<'a> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        // NOTE: drops the break before an own-line comment, which FORMATTER_POLICY's line-break rule keeps (a low-priority bug, as Prettier):
        // the line break BEFORE the first comment is not reproduced for a line comment,
        // so an own-line one claimed mid-line inlines onto that line
        // ```js
        // const
        //   // c
        //   a = 1
        //
        // // ->
        //
        // const // c
        //   a = 1
        // ```
        // A `-next-line` directive keeps its target, the line after the comment is unchanged.
        // (A declaration's keyword keeps both breaks itself, DIVERGENCES.md#declaration-keyword-comment-breaks.)
        // Not applicable here uniformly: a break before the comment changes semantics
        // at a no-line-terminator-here position (`return (` + break + `/** @type {X} */ (x))` -> `return` + break, ASI).
        fn format_leading_comments_impl<'a>(
            comments: &'a [Comment],
            // The claiming node's start (see `lines_after_skipping_terminators`)
            terminator_limit: Option<u32>,
            f: &mut JsFormatter<'_, 'a>,
        ) {
            let mut leading_comments_iter = comments.iter().peekable();
            while let Some(comment) = leading_comments_iter.next() {
                f.context_mut().comments_mut().increment_printed_count(comment);
                let is_block = comment.is_block();
                // One alone on its line stays so (the printer drops the break on an empty line).
                // A line comment ends the line of what is before it instead, as in Prettier, unless its printer breaks there.
                if is_block && comment.preceded_by_newline() && comment.followed_by_newline() {
                    write!(f, hard_line_break());
                }
                write!(f, format_comment_text(comment));

                let lines_after = f
                    .source_text()
                    .lines_after_skipping_terminators(comment.span.end, terminator_limit);
                match lines_after {
                    0 if is_block => {
                        let should_nestle =
                            leading_comments_iter.peek().is_some_and(|next_comment| {
                                should_nestle_adjacent_comments(
                                    comment,
                                    next_comment,
                                    f.source_text(),
                                )
                            });

                        write!(f, [maybe_space(!should_nestle)]);
                    }
                    1 if is_block => {
                        if f.lines_before(comment.span) == 0 {
                            // Behind an operator, one binding to the operand joins it, as when the source has both on a line
                            if leading_comments_iter.peek().is_none()
                                && f.comments().is_binding_comment(comment)
                                && comments.first().is_some_and(|first| {
                                    matches!(
                                        f.source_text()
                                            .previous_non_whitespace_byte(first.span.start),
                                        Some(b'&' | b'|' | b'?' | b':')
                                    )
                                })
                            {
                                write!(f, space());
                            } else {
                                write!(f, soft_line_break_or_space());
                            }
                        } else {
                            write!(f, [hard_line_break()]);
                        }
                    }
                    0 | 1 => write!(f, [hard_line_break()]),
                    _ => write!(f, [empty_line()]),
                }
            }
        }

        let (comments, terminator_limit) = match self {
            Self::Node(span) => {
                (f.context().comments().comments_before(span.start), Some(span.start))
            }
            Self::Comments(comments) => (*comments, None),
            Self::CommentsOfNode(comments, node_start) => (*comments, Some(*node_start)),
        };
        if comments.is_empty() {
            return;
        }
        // Another pass may have left a line comment at the end of this line, nothing joins or passes it:
        // `import a // c` + break + `from /* d */ "b"` -> `import a from // c` + break + `/* d */ "b"`
        end_line_of_waiting_comment(f);
        format_leading_comments_impl(comments, terminator_limit, f);
    }
}

/// Leading comments of the node at `span`, hoisted above a leading operator
/// (binary-like chains and intersection types under `operatorPosition: start`).
/// Union `|` chains apply the same rule with trailing-style rendering instead:
/// Prettier preserves a blank line before the hoisted comment there,
/// while collapsing it in the chains served here (see the note in `union_type.rs`).
///
/// Writes only when an own-line comment is pending,
/// keeping it own-line instead of trailing the operator (`&& `);
/// otherwise same-line comments stay with the operand, after the operator.
#[inline]
pub const fn format_hoisted_leading_comments(span: Span) -> FormatHoistedLeadingComments {
    FormatHoistedLeadingComments(span)
}

/// See [`format_hoisted_leading_comments`].
#[derive(Debug, Copy, Clone)]
pub struct FormatHoistedLeadingComments(Span);

impl<'a> Format<'a, JsFormatContext<'a>> for FormatHoistedLeadingComments {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let hoist = {
            let comments = f.comments();
            comments.has_leading_own_line_comment(self.0.start)
                && !comments
                    .comments_before_iter(self.0.start)
                    // Type-cast comments are never hoisted, even when it ends its source line
                    // ```js
                    // b || /** @type {string} */
                    // (c)
                    // ```
                    .any(|comment| comments.is_type_cast_comment(comment))
        };
        if hoist {
            FormatLeadingComments::Node(self.0).fmt(f);
        }
    }
}

/// Formats the trailing comments of `node`.
#[inline]
pub const fn format_trailing_comments<'a>(
    enclosing_span: Span,
    preceding_span: Span,
    following_span_start: u32,
) -> FormatTrailingComments<'a> {
    FormatTrailingComments::Node((enclosing_span, preceding_span, following_span_start))
}

/// Formats the trailing comments of `node`
#[derive(Debug, Clone, Copy)]
pub enum FormatTrailingComments<'a> {
    // (enclosing_span, preceding_span, following_span_start)
    Node((Span, Span, u32)),
    Comments(&'a [Comment]),
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatTrailingComments<'a> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        fn format_trailing_comments_impl<'a>(comments: &'a [Comment], f: &mut JsFormatter<'_, 'a>) {
            // One another pass wrote may wait for the end of this line, nothing joins or passes it:
            // `x = (b // c` + break + `); // d` -> `x = b; // c` + break + `// d`
            let may_wait = f.comments().comment_may_wait();
            let mut previous_comment: Option<&Comment> = None;
            // Once one is deferred, so are the ones after it
            let mut deferred = false;
            for comment in comments {
                f.context_mut().comments_mut().increment_printed_count(comment);

                let lines_before = f.lines_before(comment.span);
                deferred |= lines_before > 0;

                let should_nestle = previous_comment.is_some_and(|previous_comment| {
                    should_nestle_adjacent_comments(previous_comment, comment, f.source_text())
                });

                // An own-line comment at the end of a nested structure:
                // {
                //   x: 1,
                //   y: 2
                //   // comment
                // }
                // has no next sibling inside the block to defer to,
                // so the last node's trailing pass RENDERS it (own-line style, detected by its lines-before)
                // instead of letting it escape the block.
                if deferred || previous_comment.is_some_and(Comment::is_line) {
                    write!(
                        f,
                        [line_suffix(&format_with(|f| {
                            match lines_before {
                                _ if should_nestle => {}
                                0 => {
                                    // If the comment is immediately following a block-like comment,
                                    // then it can stay on the same line with just a space between.
                                    // Otherwise, it gets a hard break.
                                    //
                                    //   [>* hello <] // hi
                                    //   [>*
                                    //    * docs
                                    //   */ [> still on the same line <]
                                    if previous_comment.is_some_and(Comment::is_line) {
                                        write!(f, [hard_line_break()]);
                                    } else {
                                        write!(f, [space()]);
                                    }
                                }
                                1 => write!(f, [hard_line_break()]),
                                _ => write!(f, [empty_line()]),
                            }

                            write!(f, [format_comment_text(comment)]);
                        }))]
                    );
                } else {
                    let content = format_with(|f| {
                        write!(f, [maybe_space(!should_nestle), format_comment_text(comment)]);
                    });

                    let is_first = previous_comment.is_none();
                    if comment.is_line() {
                        write_line_comment_suffix(&content, is_first, f);
                        write!(f, expand_parent());
                    } else if is_first {
                        write_behind_waiting_comment(&content, f);
                    } else if may_wait {
                        write!(f, line_suffix(&content).in_place());
                    } else {
                        write!(f, [content]);
                    }
                }

                if comment.is_line() || deferred {
                    f.context_mut().comments_mut().set_comment_may_wait(true);
                }
                previous_comment = Some(comment);
            }
        }

        let comments = match self {
            Self::Node((enclosing_span, preceding_span, following_span_start)) => f
                .context()
                .comments()
                .get_trailing_comments(*enclosing_span, *preceding_span, *following_span_start),
            Self::Comments(comments) => comments,
        };
        if !comments.is_empty() {
            format_trailing_comments_impl(comments, f);
        }
    }
}

/// Formats the dangling comments of `node`.
#[inline]
pub const fn format_dangling_comments<'a>(span: Span) -> FormatDanglingComments<'a> {
    FormatDanglingComments::Node { span, indent: DanglingIndentMode::None }
}

/// Formats the dangling trivia of `token`.
pub enum FormatDanglingComments<'a> {
    Node { span: Span, indent: DanglingIndentMode },
    Comments { comments: &'a [Comment], indent: DanglingIndentMode },
}

/// How an empty container indents its dangling comments.
///
/// Prettier >= 3.9: expression-level containers that may stay flat
/// (`[]`, `{}`, `()`, tuple types, enum bodies) take [`Soft`](Self::Soft),
/// so a single one-line block comment stays inline;
/// statement bodies that always expand (function/class/interface/namespace bodies)
/// take [`Block`](Self::Block).
#[derive(Copy, Clone, Debug)]
pub enum DanglingIndentMode {
    /// Writes every comment on its own line and indents them with a block indent.
    ///
    /// # Examples
    /// ```ignore
    /// [
    ///     /* comment */
    /// ]
    ///
    /// [
    ///     /* comment */
    ///     /* multiple */
    /// ]
    /// ```
    Block,

    /// Writes every comment on its own line and indents them with a soft line indent.
    /// Guarantees to write a line break if the last formatted comment is a [line](CommentKind::Line) comment.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// [/* comment */]
    ///
    /// [
    ///     /* comment */
    ///     /* other */
    /// ]
    ///
    /// [
    ///     // line
    /// ]
    /// ```
    Soft,

    /// Writes every comment on its own line.
    None,
}

impl FormatDanglingComments<'_> {
    /// Indents the comments with a [block](DanglingIndentMode::Block) indent.
    #[must_use]
    pub fn with_block_indent(self) -> Self {
        self.with_indent_mode(DanglingIndentMode::Block)
    }

    /// Indents the comments with a [soft block](DanglingIndentMode::Soft) indent.
    #[must_use]
    pub fn with_soft_block_indent(self) -> Self {
        self.with_indent_mode(DanglingIndentMode::Soft)
    }

    fn with_indent_mode(mut self, mode: DanglingIndentMode) -> Self {
        match &mut self {
            FormatDanglingComments::Node { indent, .. }
            | FormatDanglingComments::Comments { indent, .. } => *indent = mode,
        }
        self
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatDanglingComments<'a> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        fn format_dangling_comments_impl<'a>(
            comments: &'a [Comment],
            indent: DanglingIndentMode,
            f: &mut JsFormatter<'_, 'a>,
        ) {
            // Write all comments up to the first skipped token trivia or the token
            let format_dangling_comments = format_once(|f| {
                let mut previous_comment: Option<&Comment> = None;

                for comment in comments {
                    f.context_mut().comments_mut().increment_printed_count(comment);

                    let should_nestle = previous_comment.is_some_and(|previous_comment| {
                        should_nestle_adjacent_comments(previous_comment, comment, f.source_text())
                    });

                    // A blank line between them is kept, as between statements
                    let separator = (previous_comment.is_some() && !should_nestle).then(|| {
                        if f.lines_before(comment.span) > 1 {
                            empty_line()
                        } else {
                            hard_line_break()
                        }
                    });
                    write!(f, [separator, format_comment_text(comment)]);

                    previous_comment = Some(comment);
                }

                if matches!(indent, DanglingIndentMode::Soft)
                    && previous_comment.is_some_and(Comment::is_line)
                {
                    write!(f, [hard_line_break()]);
                }
            });

            match indent {
                DanglingIndentMode::Block => {
                    write!(f, [block_indent(&format_dangling_comments)]);
                }
                DanglingIndentMode::Soft => {
                    write!(f, [group(&soft_block_indent(&format_dangling_comments))]);
                }
                DanglingIndentMode::None => {
                    write!(f, [format_dangling_comments]);
                }
            }
        }

        match self {
            FormatDanglingComments::Node { span, indent } => {
                let dangling_comments = f.context().comments().comments_before(span.end);
                if dangling_comments.is_empty() {
                    return;
                }
                format_dangling_comments_impl(dangling_comments, *indent, f);
            }
            FormatDanglingComments::Comments { comments, indent } => {
                if comments.is_empty() {
                    return;
                }
                format_dangling_comments_impl(comments, *indent, f);
            }
        }
    }
}

pub struct FormatCommentText<'a>(&'a Comment);

pub const fn format_comment_text(comment: &Comment) -> FormatCommentText<'_> {
    FormatCommentText(comment)
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatCommentText<'_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let comment = self.0;
        // Wrap every emitted comment with `JsLabels::Comment` when `sort_imports` is enabled.
        // So the IR transform can identify comments structurally (without textual prefix checks)
        // and suppress any internal line breaks (e.g. multi-line block / JSDoc).
        let wrap = f.options().sort_imports.is_some();
        if wrap {
            f.write_element(FormatElement::Tag(Tag::StartLabelled(LabelId::of(JsLabels::Comment))));
        }

        // JSDoc formatting: if enabled, try to format JSDoc comments
        let formatted_jsdoc = if is_jsdoc_comment(comment)
            && let Some(jsdoc_options) = &f.options().jsdoc
        {
            let source: &str = &f.source_text();
            let line_width = f.options().line_width.value() as usize;
            // Calculate indent by counting whitespace immediately before the comment,
            // walking backward and stopping at the first non-whitespace character.
            // This matches upstream prettier-plugin-jsdoc's `getIndentationWidth()`:
            //   for (let i = comment.loc.start.column - 1; i >= 0; i--) {
            //     if (c === " ") spaces++; else if (c === "\t") tabs++; else break;
            //   }
            // For standalone comments (start of line), this equals the full indent.
            // For inline comments (mid-expression, e.g. `? /** @type */`), this only
            // counts the adjacent whitespace, giving more room for the comment content
            // and preventing unnecessary type wrapping.
            let indent_chars = {
                let start = comment.span.start as usize;
                let before = &source[..start];
                let tab_width = f.options().indent_width.value() as usize;
                before
                    .bytes()
                    .rev()
                    .take_while(|&b| b == b' ' || b == b'\t')
                    .map(|b| if b == b'\t' { tab_width } else { 1 })
                    .sum::<usize>()
            };
            let available_width = line_width.saturating_sub(indent_chars);
            super::jsdoc::format_jsdoc_comment(comment, jsdoc_options, source, available_width, f)
        } else {
            None
        };

        if let Some(formatted) = formatted_jsdoc {
            write!(f, [formatted]);
        } else {
            let content = f.source_text().text_for(&comment.span);
            // `-->` is a comment only at the start of a line, but it may be printed after code (`const --> c`).
            // Whether it starts a line is unknown here, so always break before it.
            // This also splits an already valid `/* c */ --> c`, see DIVERGENCES.md#html-close-comment-newline
            if comment.kind == CommentKind::HtmlClose {
                write!(f, hard_line_break());
            }
            if comment.is_multiline_block() {
                if is_alignable_comment(content) {
                    let mut lines = LineTerminatorSplitter::new(content);
                    // `unwrap` is safe because `content` contains at least one line.
                    let first_line = lines.next().unwrap();
                    write!(f, [text(first_line.trim_end())]);

                    let is_jsdoc = is_jsdoc_comment(comment);

                    // Indent the remaining lines by one space so that all `*` are aligned.
                    for line in lines {
                        let trimmed = line.trim();
                        write!(f, [hard_line_break(), " ", text(trimmed)]);
                        // Keep a Markdown hard line break in JSDoc, as 2 trailing spaces
                        if is_jsdoc && trimmed != "*" && line.ends_with("  ") {
                            write!(f, ["  "]);
                        }
                    }
                } else {
                    let normalized = normalize_newlines_in(content, f.allocator());
                    write!(f, [text(normalized)]);
                }
            } else {
                write!(f, [text(content.trim_end())]);
            }
        }

        if wrap {
            f.write_element(FormatElement::Tag(Tag::EndLabelled));
        }
    }
}

/// A manually claimed comment written in place: marks it printed, and a line comment ends its line.
#[must_use = "formatted comments must be written to the formatter"]
#[derive(Clone, Copy, Debug)]
pub struct FormatCommentBeforeContent<'a>(&'a Comment);

impl<'a> FormatCommentBeforeContent<'a> {
    pub const fn new(comment: &'a Comment) -> Self {
        Self(comment)
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatCommentBeforeContent<'_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        f.context_mut().comments_mut().increment_printed_count(self.0);
        write!(f, format_comment_text(self.0));
        if self.0.is_line() {
            write!(f, hard_line_break());
        }
    }
}

/// Writes comments ending with a block one, on a line of their own if a line comment another pass wrote waits.
pub fn write_behind_waiting_comment<'a>(
    comments: &impl Format<'a, JsFormatContext<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    if f.comments().comment_may_wait() {
        write!(f, line_suffix(comments).apart().in_place());
    } else {
        write!(f, comments);
    }
}

/// Ends the line where a line comment another pass wrote waits for its end; nothing where none does.
pub fn end_line_of_waiting_comment(f: &mut JsFormatter<'_, '_>) {
    if f.comments().comment_may_wait() {
        write!(f, line_suffix_boundary().ends_line());
        f.context_mut().comments_mut().set_comment_may_wait(false);
    }
}

/// Writes a line comment for the end of the line. `is_first`: of its run, not joining one another pass wrote.
pub fn write_line_comment_suffix<'a>(
    comment: &impl Format<'a, JsFormatContext<'a>>,
    is_first: bool,
    f: &mut JsFormatter<'_, 'a>,
) {
    let suffix = line_suffix(comment);
    write!(f, if is_first { suffix.apart() } else { suffix });
    f.context_mut().comments_mut().set_comment_may_wait(true);
}

/// Writes the comments that stay behind the `,` just written, the one of a list's element ending at `element_end`
/// ([`Comments::comments_behind_comma`]), `is_last` or not, whether the list breaks or not:
/// ```js
/// x = {
///   a: 1, /* about a */
///   b: 2,
/// };
/// ```
#[inline]
pub fn write_comments_behind_comma(element_end: u32, is_last: bool, f: &mut JsFormatter<'_, '_>) {
    // Runs for every element: search only if the next comment can be one
    if let Some(first) = f.comments().unprinted_comments().first()
        && first.is_block()
        && !first.preceded_by_newline()
    {
        let comments = f.context().comments().comments_behind_comma(element_end, is_last);
        if comments.first().is_some_and(|comment| comment.span == first.span) {
            write!(f, FormatTrailingComments::Comments(comments));
        }
    }
}

/// Writes the `.right` of a dotted name (a type's, a namespace's, `import.meta`) behind its left side, which ends at `left_end`.
/// A comment ending its line around the `.` keeps its line before it, as in a member expression:
/// ```ts
/// type T = A
///   // c
///   .B;
/// ```
pub fn write_dotted_right<'a>(
    left_end: u32,
    right_start: u32,
    right: &impl Format<'a, JsFormatContext<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    let comments = f.context().comments().comments_before(right_start);
    if comments.iter().any(Comment::followed_by_newline) {
        let same_line = comments.iter().take_while(|c| !c.preceded_by_newline()).count();
        let (same_line, own_line) = comments.split_at(same_line);
        // Indented for a second one, which gets a line of its own
        if !same_line.is_empty() {
            write!(f, indent(&FormatTrailingComments::Comments(same_line)));
        }
        let own_line = FormatLeadingComments::Comments(own_line);
        write!(f, indent(&format_args!(hard_line_break(), own_line, ".", right)));
    } else {
        let comments = f.context().comments().comments_before_character(left_end, b'.');
        write!(f, [FormatTrailingComments::Comments(comments), ".", right]);
    }
}

/// Writes the `...` before the operand at `start`: a comment ending its line behind it goes before it, as in a JSX spread,
/// except one binding to the operand.
pub fn write_spread_token(start: u32, f: &mut JsFormatter<'_, '_>) {
    let comments = f.context().comments().comments_before(start);
    let len = comments
        .iter()
        .take_while(|comment| !f.comments().is_binding_comment(comment))
        .enumerate()
        .filter(|(_, comment)| comment.followed_by_newline())
        .last()
        .map_or(0, |(index, _)| index + 1);
    write!(f, [FormatLeadingComments::Comments(&comments[..len]), "..."]);
}

/// Returns `true` if `comment` is a multi line block comment where each line
/// starts with a star (`*`). These comments can be formatted to always have
/// the leading stars line up in a column.
///
/// # Examples
///
/// ```rs,ignore
/// assert!(is_alignable_comment(&parse_comment(r#"
///     /**
///      * Multiline doc comment
///      */
/// "#)));
///
/// assert!(is_alignable_comment(&parse_comment(r#"
///     /*
///      * Single star
///      */
/// "#)));
///
///
/// // Non indentable-comments
/// assert!(!is_alignable_comment(&parse_comment(r#"/** has no line break */"#)));
///
/// assert!(!is_alignable_comment(&parse_comment(r#"
/// /*
///  *
///  this line doesn't start with a star
///  */
/// "#)));
/// ```
fn is_alignable_comment(lines: &str) -> bool {
    LineTerminatorSplitter::new(lines).skip(1).all(|line| line.trim_start().starts_with('*'))
}

/// A multi-line block comment that [`is_alignable_comment`].
pub fn is_alignable_block_comment(comment: &Comment, source_text: SourceText) -> bool {
    comment.is_multiline_block() && is_alignable_comment(source_text.text_for(&comment.span))
}

/// A block comment starting with `/**`, including `/***`, at any position.
///
/// Not `Comment::is_jsdoc()`, which is leading only.
/// For `/***`, see `DIVERGENCES.md#triple-star-jsdoc-hard-break`.
pub fn is_jsdoc_comment(comment: &Comment) -> bool {
    matches!(comment.content, CommentContent::Jsdoc | CommentContent::JsdocLegal)
}
