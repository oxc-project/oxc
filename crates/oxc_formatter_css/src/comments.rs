use oxc_formatter_core::{
    Format, SourceText, SpanCursor,
    builders::{
        empty_line, expand_parent, hard_line_break, line_suffix, maybe_space,
        soft_line_break_or_space, space, text,
    },
    spec::is_suppression_marker,
    write,
};
use oxc_span::{GetSpan, Span};

use crate::{
    context::CssFormatContext,
    print::{CssFormatter, format_with},
};

/// A source comment.
///
/// oxc-css-parser keeps comments out of the AST; `format()` collects them through
/// `ParserBuilder::comments()` and stores their spans here.
#[derive(Clone, Copy, Debug)]
pub struct CssComment {
    pub span: Span,
    /// `// ...` line comment (SCSS/Less only). Block comments are `/* ... */`.
    pub inline: bool,
}

impl GetSpan for CssComment {
    fn span(&self) -> Span {
        self.span
    }
}

/// Cursor over the sorted comment list.
pub type Comments<'a> = SpanCursor<'a, CssComment>;

pub use oxc_formatter_core::spec::{Gap, classify_gap};

/// Emit raw comment text, trimming trailing whitespace from `//`.
/// Private because it does not emit the line boundary `//` requires.
fn write_comment_text(comment: CssComment, f: &mut CssFormatter<'_, '_>) {
    let content = f.context().source_text().text_for(&comment.span);
    if comment.inline {
        write!(f, text(content.trim_end()));
    } else {
        write!(f, text(content));
    }
}

/// Spacing after a block comment. A `//` comment always hard-breaks instead.
#[derive(Clone, Copy, Debug)]
pub enum BlockCommentAfter {
    None,
    /// Content follows: a space, or the source line breaks the policy keeps
    /// (FORMATTER_POLICY "Comment placement": after one ending its line, before one alone on its line too)
    Space,
    HardLine,
}

/// A comment written in place: a `//` ends its line, a block comment is followed by `block_after`.
#[must_use = "formatted comments must be written to the formatter"]
#[derive(Clone, Copy, Debug)]
pub struct FormatCommentBeforeContent {
    comment: CssComment,
    block_after: BlockCommentAfter,
}

impl FormatCommentBeforeContent {
    pub const fn new(comment: CssComment, block_after: BlockCommentAfter) -> Self {
        Self { comment, block_after }
    }
}

impl<'a> Format<'a, CssFormatContext<'a>> for FormatCommentBeforeContent {
    fn fmt(&self, f: &mut CssFormatter<'_, 'a>) {
        let source = f.context().source_text();
        let space_or_breaks =
            matches!(self.block_after, BlockCommentAfter::Space) && !self.comment.inline;
        let ends_line = space_or_breaks && ends_source_line(self.comment, source);
        if ends_line && comment_is_own_line(self.comment, source) {
            write!(f, hard_line_break());
        }
        write_comment_text(self.comment, f);
        if self.comment.inline {
            write!(f, hard_line_break());
            return;
        }
        match self.block_after {
            BlockCommentAfter::None => {}
            BlockCommentAfter::Space if !ends_line => write!(f, space()),
            BlockCommentAfter::Space | BlockCommentAfter::HardLine => write!(f, hard_line_break()),
        }
    }
}

/// `true` when only whitespace including a newline precedes the comment (own-line).
pub fn comment_is_own_line(comment: CssComment, source: SourceText<'_>) -> bool {
    source
        .bytes_to(comment.span.start)
        .find(|b| !matches!(b, b' ' | b'\t'))
        .is_none_or(|b| matches!(b, b'\n' | b'\r'))
}

/// `true` when a comment keeps the break after it as written (FORMATTER_POLICY "Comment placement"):
/// a `//` always, a block comment ending its line unless a closer, terminator or separator follows (E1).
pub fn breaks_after(comment: CssComment, source: SourceText<'_>) -> bool {
    comment.inline
        || (ends_source_line(comment, source)
            && !matches!(
                source.next_non_whitespace_byte(comment.span.end),
                Some(b';' | b',' | b')' | b']' | b'}') | None
            ))
}

/// `true` when only spaces or tabs, then a line break, follow the comment.
pub fn ends_source_line(comment: CssComment, source: SourceText<'_>) -> bool {
    matches!(
        source.next_byte_skipping(comment.span.end, |b| matches!(b, b' ' | b'\t')),
        Some(b'\n' | b'\r')
    )
}

/// A `//` comment deferred through `line_suffix`: cannot swallow later tokens, not measured.
#[must_use = "formatted comments must be written to the formatter"]
#[derive(Clone, Copy, Debug)]
pub struct FormatLineCommentSuffix {
    comment: CssComment,
    leading_space: bool,
    expand_parent: bool,
}

impl FormatLineCommentSuffix {
    pub const fn new(comment: CssComment) -> Self {
        Self { comment, leading_space: false, expand_parent: false }
    }

    pub const fn with_leading_space(mut self) -> Self {
        self.leading_space = true;
        self
    }

    /// A `line_suffix` alone never breaks the enclosing group.
    pub const fn with_expand_parent(mut self) -> Self {
        self.expand_parent = true;
        self
    }
}

impl<'a> Format<'a, CssFormatContext<'a>> for FormatLineCommentSuffix {
    fn fmt(&self, f: &mut CssFormatter<'_, 'a>) {
        debug_assert!(self.comment.inline, "expected a line comment");
        let comment = self.comment;
        let leading_space = self.leading_space;
        let content = format_with(move |f: &mut CssFormatter<'_, 'a>| {
            write!(f, maybe_space(leading_space));
            write_comment_text(comment, f);
        });
        write!(f, [line_suffix(&content), self.expand_parent.then_some(expand_parent())]);
    }
}

/// Emits the formatter element that reproduces the vertical spacing implied by `gap`.
pub fn write_gap(gap: &[u8], f: &mut CssFormatter<'_, '_>) {
    match classify_gap(gap) {
        Gap::None => write!(f, space()),
        Gap::Line => write!(f, hard_line_break()),
        Gap::Blank => write!(f, empty_line()),
    }
}

/// The separator before a statement or a statement-level comment: a hardline,
/// or `soft_line_break_or_space` where statements share a line (`share_line`, a `style` attribute); a blank line is kept.
pub fn write_statement_separator(gap: Gap, share_line: bool, f: &mut CssFormatter<'_, '_>) {
    if share_line {
        write!(f, soft_line_break_or_space());
    } else {
        write!(f, hard_line_break());
    }
    if gap == Gap::Blank {
        write!(f, empty_line());
    }
}

/// Emit a run of statement-level comments (same-line pairs `*/ /*!` stay together, others take the statement separator);
/// the break after the last one is the caller's, a `//` still ends its line.
pub fn write_comments(comments: &[CssComment], share_line: bool, f: &mut CssFormatter<'_, '_>) {
    let source = f.context().source_text();
    for (i, &comment) in comments.iter().enumerate() {
        write!(f, FormatCommentBeforeContent::new(comment, BlockCommentAfter::None));
        if let Some(next) = comments.get(i + 1) {
            match classify_gap(source.bytes_range(comment.span.end, next.span.start)) {
                Gap::None => write!(f, space()),
                gap => write_statement_separator(gap, share_line, f),
            }
        }
    }
}

/// Drains and emits the run of pending comments sitting on the same line
/// as `prev_end` as trailing comments (`red; /* x */ /* y */`); a `//` comment ends the run.
/// Look-alike of `scss::write_same_line_trailing_comments`, which deliberately differs:
/// no `expand_parent` there (its map/config bodies already hard-break).
/// For the run on a list comma's line, see `value::flush_line_comment_after_comma`.
pub fn write_trailing_same_line_comments(
    mut prev_end: u32,
    upper: u32,
    f: &mut CssFormatter<'_, '_>,
) {
    let source = f.context().source_text();
    while let Some(comment) = f.context().comments().peek() {
        if comment.span.end > upper
            || classify_gap(source.bytes_range(prev_end, comment.span.start)) != Gap::None
        {
            return;
        }

        f.context().comments().take_before(comment.span.end);

        // NOTE: Prettier does not distinguish between `// c` and `/* c */` at EOL only for CSS/SCSS/Less.
        // All other formatters treat EOL-line comments as line suffixes, so we are consistent with them.
        if comment.inline {
            write!(
                f,
                FormatLineCommentSuffix::new(comment).with_leading_space().with_expand_parent()
            );
            return;
        }

        write!(f, [space(), FormatCommentBeforeContent::new(comment, BlockCommentAfter::None)]);
        prev_end = comment.span.end;
    }
}

/// Emit comments that sit between the last child of a container and its closing delimiter.
pub fn write_trailing_inside_comments<'a>(
    comments: &[CssComment],
    lower_bound: u32,
    f: &mut CssFormatter<'_, 'a>,
) {
    let source = f.context().source_text();
    let mut prev_end = lower_bound;
    for &comment in comments {
        let gap_start = prev_end;
        let content = format_with(move |f: &mut CssFormatter<'_, 'a>| {
            let gap = source.bytes_range(gap_start, comment.span.start);
            write_gap(gap, f);
            write_comment_text(comment, f);
        });
        write!(f, [line_suffix(&content), expand_parent()]);
        prev_end = comment.span.end;
    }
}

/// Drains comments before `upper_bound` (typically a closing-delimiter position) and
/// writes them via [`write_trailing_inside_comments`].
pub fn flush_trailing_inside_comments(
    lower_bound: u32,
    upper_bound: u32,
    f: &mut CssFormatter<'_, '_>,
) {
    let trailing = f.context().comments().take_before(upper_bound);
    write_trailing_inside_comments(trailing, lower_bound, f);
}

/// Returns `true` if `comment` is an ignore marker (`/* oxfmt-ignore */` / `/* prettier-ignore */`).
pub fn is_suppression_comment(source: SourceText<'_>, comment: CssComment) -> bool {
    let content = source.text_for(&comment.span);
    let content = content
        .strip_circumfix("/*", "*/")
        .or_else(|| content.strip_prefix("//"))
        .unwrap_or(content);
    is_suppression_marker(content)
}

/// Prettier's `lastLineHasInlineComment`: does the last line of a raw
/// prelude/selector slice carry a `//` comment? When it does, `{` drops to
/// the next line instead of following on the same one.
pub fn last_line_has_inline_comment(raw: &str) -> bool {
    raw.rsplit('\n').next().unwrap_or(raw).contains("//")
}
