use oxc_allocator::ArenaStringBuilder;
use oxc_ast::Comment;
use oxc_formatter_core::{
    CarriageReturn, Format, SourceText, SpanCursor,
    builders::{
        block_indent, empty_line, expand_parent, group, hard_line_break, line_suffix, maybe_space,
        soft_block_indent, space, text,
    },
    normalize_newlines_in,
    spec::is_suppression_marker,
    write,
};
use oxc_span::Span;
use oxc_syntax::line_terminator::{
    LS_LAST_2_BYTES, LS_OR_PS_FIRST_BYTE, LineTerminatorSplitter, PS_LAST_2_BYTES,
    is_line_terminator,
};

use crate::{
    context::JsonFormatContext,
    print::{JsonFormatter, format_with},
};

/// Cursor over the sorted comment list.
pub type Comments<'a> = SpanCursor<'a, Comment>;

/// Emit comment content without its surrounding placement.
/// Re-aligns interior `*`-prefixed lines with the opening `/*`.
///
/// Mirrors `oxc_formatter`'s `FormatCommentText` (`formatter/trivia.rs`):
/// - Single-line comments (line and one-line block) emit as-is (trim trailing whitespace).
/// - Multi-line block comments whose interior lines all start with `*`
///   (an "indentable" / JSDoc-shaped comment) split into lines;
///   the first is emitted trimmed, and each subsequent line as `[hard_line_break, " ", trimmed]`
///   so the surrounding indent context re-indents the stars.
/// - Other multi-line block comments normalize `\r\n` → `\n` but otherwise stay verbatim;
///   their first line still gets its trailing whitespace trimmed.
fn write_comment_text(comment: &Comment, f: &mut JsonFormatter<'_, '_>) {
    let content = f.context().source_text().text_for(&comment.span);

    if !comment.is_multiline_block() {
        write!(f, text(content.trim_end()));
        return;
    }

    let mut lines = LineTerminatorSplitter::new(content);
    if is_alignable_comment(content) {
        // `unwrap` is safe because `content` contains at least one line.
        let first_line = lines.next().unwrap();
        write!(f, text(first_line.trim_end()));
        for line in lines {
            write!(f, [hard_line_break(), " ", text(line.trim())]);
        }
    } else {
        // Normalize line endings (`\r\n` → `\n`) but otherwise preserve the body.
        let mut builder = ArenaStringBuilder::with_capacity_in(content.len(), f.allocator());
        // `unwrap` is safe because `content` contains at least one line.
        builder.push_str(lines.next().unwrap().trim_end());
        for line in lines {
            builder.push('\n');
            builder.push_str(line);
        }
        write!(f, text(builder.into_str()));
    }
}

/// A comment written in place:
/// a line comment ends its line, a block comment gets nothing after.
/// Callers today pass block comments only; the line branch keeps the contract uniform.
#[must_use = "formatted comments must be written to the formatter"]
#[derive(Clone, Copy, Debug)]
pub struct FormatCommentBeforeContent<'c>(&'c Comment);

impl<'c> FormatCommentBeforeContent<'c> {
    pub const fn new(comment: &'c Comment) -> Self {
        Self(comment)
    }
}

impl<'a> Format<'a, JsonFormatContext<'a>> for FormatCommentBeforeContent<'_> {
    fn fmt(&self, f: &mut JsonFormatter<'_, 'a>) {
        write_comment_text(self.0, f);
        if self.0.is_line() {
            write!(f, [expand_parent(), hard_line_break()]);
        }
    }
}

/// A line comment deferred through `line_suffix`:
/// cannot swallow later tokens, not measured.
#[must_use = "formatted comments must be written to the formatter"]
#[derive(Clone, Copy, Debug)]
pub struct FormatLineCommentSuffix<'c> {
    comment: &'c Comment,
    leading_space: bool,
}

impl<'c> FormatLineCommentSuffix<'c> {
    pub const fn new(comment: &'c Comment) -> Self {
        Self { comment, leading_space: false }
    }

    pub const fn with_leading_space(mut self) -> Self {
        self.leading_space = true;
        self
    }
}

impl<'a> Format<'a, JsonFormatContext<'a>> for FormatLineCommentSuffix<'_> {
    fn fmt(&self, f: &mut JsonFormatter<'_, 'a>) {
        debug_assert!(self.comment.is_line(), "expected a line comment");
        let comment = self.comment;
        let leading_space = self.leading_space;
        let suffix = format_with(move |f: &mut JsonFormatter<'_, 'a>| {
            write!(f, maybe_space(leading_space));
            write_comment_text(comment, f);
        });
        write!(f, line_suffix(&suffix));
    }
}

/// Returns `true` if every line after the first starts with `*`.
/// (after stripping leading whitespace)
/// These comments are "alignable":
/// their interior lines can be re-indented so the stars line up with the opening `/*`.
fn is_alignable_comment(content: &str) -> bool {
    LineTerminatorSplitter::new(content).skip(1).all(|line| line.trim_start().starts_with('*'))
}

/// Emit comments that precede an AST value,
/// preserving the source's vertical spacing (0/1/blank) between each comment and the next position.
/// Another comment for in-group separators, or `value_start` for the last comment's break to the value.
pub fn write_leading_comments(
    comments: &[Comment],
    value_start: u32,
    f: &mut JsonFormatter<'_, '_>,
) {
    let source = f.context().source_text();
    for (i, comment) in comments.iter().enumerate() {
        write_comment_text(comment, f);
        let next_pos = comments.get(i + 1).map_or(value_start, |c| c.span.start);
        write_gap(source.bytes_range(comment.span.end, next_pos), f);
    }
}

/// Emit the comments in an array hole's slot, before its `,` at `comma`.
/// Like [`write_leading_comments`], except that a hole has no value:
/// the `,` follows a block comment directly (`[a, /* c */, b]`), as a separator follows any value (`[a /* c */, b]`),
/// even an own-line one, and only a line comment ends its line.
pub fn write_hole_comments(comma: u32, f: &mut JsonFormatter<'_, '_>) {
    let comments = f.context().comments().take_before(comma);
    let Some((last, rest)) = comments.split_last() else { return };
    // An own-line comment keeps its line, the glued `,` brings no break to expand the array
    if comments[0].preceded_by_newline() {
        write!(f, expand_parent());
    }
    write_leading_comments(rest, last.span.start, f);
    write_comment_text(last, f);
    if last.is_line() {
        write!(f, hard_line_break());
    }
}

/// Recognizes `\n`, lone `\r`, `\r\n`, and LS(U+2028) / PS(U+2029), the full ECMAScript line-terminator set.
///
/// LS/PS recognition is unconditional (no `JsonVariant` threading), keeping this a pure `&[u8]` helper.
/// It is required for JSON5 (ES5 lexis), and is not a no-op for `json` / `jsonc` either:
/// this crate parses every variant leniently as JS, so the lexer accepts a bare LS/PS in an inter-entry gap regardless of variant.
/// A spec-strict JSON document keeps them inside string literals, so the branch rarely fires for `json` / `jsonc`.
/// But when it does, treating it as a break matches Prettier (every variant goes through its JS printer).
///
/// `oxc_formatter`'s `line_breaks` (`source_text.rs`) counts the same set over a `&str`; keep them in sync.
pub fn count_newlines(slice: &[u8]) -> usize {
    let mut count = 0;
    let mut i = 0;
    while i < slice.len() {
        match slice[i] {
            b'\r' => {
                count += 1;
                // Collapse `\r\n` into one break so a single CRLF isn't read as a blank line.
                if slice.get(i + 1) == Some(&b'\n') {
                    i += 1;
                }
            }
            b'\n' => count += 1,
            // U+2028 / U+2029 are 3-byte sequences (`E2 80 A8` / `E2 80 A9`). `0xE2` also leads many
            // other characters, so the trailing two bytes must match before counting a break.
            LS_OR_PS_FIRST_BYTE => {
                if let Some(rest) = slice.get(i + 1..i + 3)
                    && (rest == LS_LAST_2_BYTES || rest == PS_LAST_2_BYTES)
                {
                    count += 1;
                    i += 2; // skip the trailing two bytes; the `i += 1` below clears the lead byte
                }
            }
            _ => {}
        }
        i += 1;
    }
    count
}

/// Does a line terminator precede the first property / `}`, treating a comment as transparent?
///
/// `text` is the source slice starting just after the opening `{` (up to the container's end).
/// Recognizes the full ECMAScript line-terminator set unconditionally, for the same reason as [`count_newlines`].
pub fn has_line_terminator_after_skipping_comments(text: &str) -> bool {
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            ' ' | '\t' => {}
            _ if is_line_terminator(c) => return true,
            '/' => match chars.peek() {
                Some(&'/') => {
                    chars.next();
                    // Line comment: a terminator anywhere up to its end counts.
                    return chars.any(is_line_terminator);
                }
                Some(&'*') => {
                    chars.next();
                    // Block comment: scan for `*/`, returning early on any inner terminator.
                    while let Some(c) = chars.next() {
                        if is_line_terminator(c) {
                            return true;
                        }
                        if c == '*' && chars.peek() == Some(&'/') {
                            chars.next();
                            break;
                        }
                    }
                }
                _ => return false,
            },
            _ => return false,
        }
    }
    false
}

/// Emits the formatter element that reproduces the vertical spacing implied by `gap`:
/// `space` for 0 newlines, `hard_line_break` for 1, `empty_line` for 2+ (blank line).
fn write_gap(gap: &[u8], f: &mut JsonFormatter<'_, '_>) {
    match count_newlines(gap) {
        0 => write!(f, space()),
        1 => write!(f, hard_line_break()),
        _ => write!(f, empty_line()),
    }
}

/// Emit dangling comments inside an empty container, between its brackets.
/// - Block comments only: stays inline when it fits (`[/* x */]`)
/// - Any line comment: always expanded, the closing bracket needs its own line
///
/// Multiple comments are joined by hard line breaks, so they expand the group anyway.
pub fn write_empty_container_comments(comments: &[Comment], f: &mut JsonFormatter<'_, '_>) {
    if comments.is_empty() {
        return;
    }
    let inner = format_with(move |f| {
        for (i, comment) in comments.iter().enumerate() {
            if i > 0 {
                write!(f, hard_line_break());
            }
            write_comment_text(comment, f);
        }
    });
    if comments.iter().any(Comment::is_line) {
        write!(f, block_indent(&inner));
    } else {
        write!(f, group(&soft_block_indent(&inner)));
    }
}

/// Emit comments that sit between the last child of a container and its closing delimiter.
///
/// Like [`write_leading_comments`], preserves the source's vertical spacing (0/1/blank)
/// in front of each comment.
/// `lower_bound` is the position immediately after the last emitted content
/// (typically the container's last child's `span.end`)
/// and seeds the gap measurement for the first comment.
pub fn write_trailing_inside_comments(
    comments: &[Comment],
    lower_bound: u32,
    f: &mut JsonFormatter<'_, '_>,
) {
    let source = f.context().source_text();
    let mut prev_end = lower_bound;
    for comment in comments {
        let gap = source.bytes_range(prev_end, comment.span.start);
        if comment.is_line() {
            // Defer a trailing line comment to the `line_suffix()`,
            // so its width is not counted toward the `fits` measurement of the preceding group
            // (mirrors `oxc_formatter`'s `FormatTrailingComments`).
            // `expand_parent()` keeps the enclosing container multi-line,
            // so `[a, // comment -> ]` doesn't collapse.
            let content = format_with(move |f: &mut JsonFormatter<'_, '_>| {
                write_gap(gap, f);
                write_comment_text(comment, f);
            });
            write!(f, [line_suffix(&content), expand_parent()]);
        } else {
            write_gap(gap, f);
            write_comment_text(comment, f);
        }
        prev_end = comment.span.end;
    }
}

/// `Format` adapter that drains and prints all pending comments ending at or before
/// `span.start`. Lets callers replace the 3-line `comments().take_before` + `if !empty`
/// dance with `write!(f, [FormatLeadingComments(span), value])`.
pub struct FormatLeadingComments(pub Span);

impl<'a> Format<'a, JsonFormatContext<'a>> for FormatLeadingComments {
    fn fmt(&self, f: &mut JsonFormatter<'_, 'a>) {
        let leading = f.context().comments().take_before(self.0.start);
        write_leading_comments(leading, self.0.start, f);
    }
}

/// `Format` adapter that drains comments before `upper_bound`
/// (typically the container's closing-delimiter position) and writes them.
/// `lower_bound` is the position right after the last emitted child
/// so the first comment's gap can be measured for blank-line preservation;
/// pass `upper_bound` when there is no prior child.
pub struct FormatTrailingInsideComments {
    pub lower_bound: u32,
    pub upper_bound: u32,
}

impl<'a> Format<'a, JsonFormatContext<'a>> for FormatTrailingInsideComments {
    fn fmt(&self, f: &mut JsonFormatter<'_, 'a>) {
        let trailing = f.context().comments().take_before(self.upper_bound);
        write_trailing_inside_comments(trailing, self.lower_bound, f);
    }
}

/// Returns `true` if `comment` is an ignore marker (`oxfmt-ignore` / `prettier-ignore`).
/// Mirrors `oxc_formatter`'s suppression rule so JSON honors the same authoring convention as JS/TS.
pub fn is_suppression_comment(source: SourceText<'_>, comment: &Comment) -> bool {
    is_suppression_marker(source.text_for(&comment.content_span()))
}

/// Returns `true` if any pending comment up to `before` is a suppression marker.
/// `before` is typically the next AST node's `span.start`.
pub fn is_suppressed_before(f: &JsonFormatter<'_, '_>, before: u32) -> bool {
    let source = f.context().source_text();
    f.context().comments().iter_before(before).any(|c| is_suppression_comment(source, c))
}

/// `Format` adapter that emits a node's leading comments, then the node's source
/// verbatim, then advances the comment cursor past the span. Used for both
/// `oxfmt-ignore` / `prettier-ignore` suppression and JSON-invalid fallback paths.
pub struct FormatSuppressedNode(pub Span);

impl<'a> Format<'a, JsonFormatContext<'a>> for FormatSuppressedNode {
    fn fmt(&self, f: &mut JsonFormatter<'_, 'a>) {
        write!(f, FormatLeadingComments(self.0));
        // The IR only supports `\n` as a line break. Normalize CRLF / CR to LF;
        // the printer will re-emit the configured `LineEnding` at the final stage.
        // LS / PS stay as written, as Prettier keeps them: a line break would end a string they're in.
        let raw = f.context().source_text().text_for(&self.0);
        let normalized = normalize_newlines_in(raw, CarriageReturn, f.allocator());
        write!(f, text(normalized));
        // The verbatim text already includes inside-span comments;
        // advance the cursor so they aren't re-emitted as leading comments of a later node.
        let _ = f.context().comments().take_before(self.0.end);
    }
}

#[cfg(test)]
mod tests {
    use super::{count_newlines, has_line_terminator_after_skipping_comments};

    // NOTE: source fixtures are LF-only (enforced via `.gitattributes`),
    // so CR / CRLF / mixed / Unicode endings are exercised here instead.
    #[test]
    fn count_newlines_is_crlf_aware() {
        // Lone LF
        assert_eq!(count_newlines(b"a\nb"), 1);
        assert_eq!(count_newlines(b"a\n\nb"), 2);
        // CRLF must collapse to one break, never two (otherwise blank lines are invented).
        assert_eq!(count_newlines(b"a\r\nb"), 1);
        assert_eq!(count_newlines(b"a\r\n\r\nb"), 2);
        // Lone CR (previously uncounted, now consistent with core newline checks).
        assert_eq!(count_newlines(b"a\rb"), 1);
        assert_eq!(count_newlines(b"a\r\rb"), 2);
        // Mixed endings.
        assert_eq!(count_newlines(b"a\n\r\nb"), 2);
        assert_eq!(count_newlines(b"a\r\n\nb"), 2);
        // No terminators.
        assert_eq!(count_newlines(b"abc"), 0);
    }

    #[test]
    fn count_newlines_recognizes_u2028_u2029() {
        // U+2028 LINE SEPARATOR / U+2029 PARAGRAPH SEPARATOR (3 bytes each).
        assert_eq!(count_newlines("a\u{2028}b".as_bytes()), 1);
        assert_eq!(count_newlines("a\u{2029}b".as_bytes()), 1);
        assert_eq!(count_newlines("a\u{2028}\u{2029}b".as_bytes()), 2);
        // Mixed with ASCII terminators.
        assert_eq!(count_newlines("a\n\u{2028}b".as_bytes()), 2);
        assert_eq!(count_newlines("a\r\n\u{2029}b".as_bytes()), 2);
        // Other `0xE2`-led characters must NOT be counted (em dash U+2014, bullet U+2022).
        assert_eq!(count_newlines("a\u{2014}b\u{2022}c".as_bytes()), 0);
    }

    #[test]
    fn has_line_terminator_after_skipping_comments_is_ls_ps_aware() {
        // `text` is the slice just after `{`. A bare terminator before the first token → true.
        for src in ["\nx", "\rx", "\r\nx", "\u{2028}x", "\u{2029}x", "  \u{2028}x"] {
            assert!(has_line_terminator_after_skipping_comments(src), "{src:?}");
        }
        // Terminator hidden behind a comment is still detected.
        assert!(has_line_terminator_after_skipping_comments(" /* c */\u{2028}x"));
        assert!(has_line_terminator_after_skipping_comments(" /* c\u{2029} */ x"));
        assert!(has_line_terminator_after_skipping_comments(" // c\u{2028}x"));
        // No terminator before the next token (incl. other 0xE2-led chars).
        for src in [" x", " /* c */ x", "\u{2014}x"] {
            assert!(!has_line_terminator_after_skipping_comments(src), "{src:?}");
        }
    }
}
