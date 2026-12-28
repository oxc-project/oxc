//! On-demand comment processing architecture for the formatter.
//!
//! This module implements a fundamentally different approach to comment handling compared to
//! traditional formatters like Prettier. Instead of pre-processing and attaching comments to
//! AST nodes, we process comments on-demand during formatting using a cursor-based system.
//!
//! ## Core Architecture: On-Demand vs Pre-processes
//!
//! ### Why Not Pre-processes (like Prettier)?
//! Prettier's approach pre-processes all comments and attaches them to AST nodes before formatting:
//!
//! **Performance Issues:**
//! - **HashMap overhead**: Inserting comments into hash maps significantly hurts performance
//! - **AST visitor cost**: Requires an additional full AST traversal to process comments
//! - **Memory allocation**: Every node potentially stores comment arrays
//!
//! **Association Complexity:**
//! - **Hard to associate comments with nodes**: Determining which node "owns" a comment requires intricate heuristics
//! - **Edge case handling**: Many special cases require complex pre-processing logic
//!
//! ### Our On-Demand Approach
//! We process comments lazily during formatting, associating them by source position:
//!
//! **Performance Benefits:**
//! - **No hash map overhead**: We directly use the parser's comment array, no additional data structures
//! - **Single AST pass**: No additional traversal needed for comment processing
//! - **Zero memory allocation**: No comment storage on AST nodes, just reference the parser's data
//! - **Lazy evaluation**: Only process comments that actually need formatting
//!
//! **Simpler Association:**
//! - **Source-position logic**: Comments found by source position, not ownership rules
//! - **Flexible categorization**: Comment roles determined dynamically during formatting
//!
//! ### Trade-offs of On-Demand
//! **Complexity Cost:**
//! - **More utility methods needed**: Requires many comment-checking utilities (as seen in this module)
//! - **Distributed logic**: Comment handling spread across formatter instead of centralized
//! - **Extra checking work**: Each node must query and check for relevant comments
//!
//! ## How We Print Comments
//!
//! ### Leading Comments
//! **When**: Before formatting an AST node
//! **How**: Query `comments_before(node.span.start)` to find all unprinted comments that end at or before the node
//! **Logic**: Print each comment with appropriate spacing, then mark as printed
//! ```javascript
//! // Leading comment 1
//! /* Leading comment 2 */
//! function example() {}
//! ```
//!
//! ### Trailing Comments
//! **When**: After formatting an AST node
//! **How**: Use complex logic in `get_trailing_comments()` to determine which comments belong to this node vs following nodes
//! **Logic**: Consider comment position, type, and context to avoid "stealing" comments from following nodes
//! ```javascript
//! const a = 1, // Trailing comment for 'a'
//!       b = 2; // This could be trailing for 'a' or 'b' - complex ownership logic needed
//! ```
//!
//! ### Dangling Comments
//! **When**: Inside container nodes (objects, arrays, blocks) that are empty or have no children to attach comments to
//! **How**: Query `comments_before(container.span.end)` when the container is empty
//! **Logic**: Format with appropriate indentation within the empty container
//! ```javascript
//! {
//!   // Dangling comment in empty object
//! }
//!
//! [
//!   // Dangling comment in empty array
//! ]
//! ```
//!
//! ## Avoiding Comment Re-printing
//!
//! ### The `printed_count` Cursor System
//! The key to avoiding duplicate comments is our cursor-based tracking:
//!
//! 1. **All comments are sorted by position** in the original array
//! 2. **`printed_count` acts as a cursor** dividing processed from unprocessed comments
//! 3. **Query methods only search unprinted comments** (`comments[printed_count..]`)
//! 4. **After printing, we advance the cursor** to mark comments as processed
//!
//! ```md
//! Comments: [A, B, C, D, E, F]
//!           └─processed─┘ └─unprocessed─┘
//!           printed_count = 3
//! ```
//!
//! ### Why This Works
//! - **Sequential processing**: Comments are always processed in source order
//! - **No double-processing**: Once printed, comments are never considered again
//! - **Efficient queries**: We only search the remaining unprocessed comments
//! - **Simple state management**: Single counter tracks entire system state
//!
//! ### When the Cursor Is the Wrong Oracle
//! The cursor answers "what is left to print", so its answer changes as printing proceeds.
//! A layout decision evaluated more than once for the same node
//! (grouped call arguments re-format the grouped function with its body reused from cache,
//! a `write` asked after the node's leading comments are printed, a re-entered `fmt`)
//! must instead ask the position-based queries (`all_comments_in_range` and friends),
//! which read ALL comments and depend only on the source.
//! While nothing in the node is printed or hidden yet, both see the comments inside its span.
//!
//! Whether the node prints the comments before it itself, or a parent has, is derived from the tree
//! (`leading_comments` in `print/union_type.rs`), unless nothing prints between the question and the node.
//!
//! ### What a Printer Owes the Cursor
//! - It claims every comment inside what it printed, or hides the rest on purpose ([`Comments::limit_comments_up_to`]):
//!   one left behind prints at a later pass's place, or is lost (the fixture tests compare the comments and fail)
//! - What the cursor cannot tell a node is handed to it as a mark on its position
//!   ([`Comments::mark_as_type_cast_node`], [`Comments::carry_suppression`]).
//!   These stay; only [`Comments::set_paren_block`] is set back, once the block is printed
//!
//! ## Lexical Byte Scans
//! Some queries scan the source bytes between comments for a token (`)`, `;`, a keyword's first byte),
//! skipping comment interiors by span (see [`gap_segments`]). They are lexical, not syntactic:
//! the scanned range must hold only trivia and tokens that cannot contain the byte
//! (punctuation, or a keyword scanned for its first byte, e.g. `e` for `else`),
//! such as an expression end up to the statement end.
//! A range covering code would false-match the byte inside a string literal or nested syntax.
//!
//! ## References
//! - [Prettier handles special comments](https://github.com/prettier/prettier/blob/7584432401a47a26943dd7a9ca9a8e032ead7285/src/language-js/comments/handle-comments.js)
//! - [Prettier pre-processes comments](https://github.com/prettier/prettier/blob/7584432401a47a26943dd7a9ca9a8e032ead7285/src/main/comments/attach.js)
use oxc_allocator::{Allocator, ArenaVec};
use oxc_ast::{Comment, CommentContent};
use oxc_formatter_core::SourceText;
use oxc_span::{GetSpan, Span};
use oxc_syntax::identifier::is_identifier_part_ascii;

use super::trivia::is_jsdoc_comment;
use crate::{
    source_text::SourceTextExt,
    utils::typecast::{breaks_line, is_inline_block},
};

/// Saved comment cursor state for [`Comments::snapshot`] / [`Comments::restore`].
#[derive(Clone, Copy)]
pub struct CommentSnapshot {
    printed_count: usize,
    last_handled_type_cast_comment: usize,
    type_cast_node_span: Span,
    carried_suppression_start: Option<u32>,
    comment_may_wait: bool,
    view_limit: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct Comments<'a> {
    source_text: SourceText<'a>,
    inner: &'a [Comment],
    /// Whether the file has a pure annotation: rare, asked before a lookup.
    has_pure_comment: bool,
    /// Whether the file has a type cast comment followed by a `(`: as rare.
    has_type_cast: bool,
    /// **Critical state field**: Tracks how many comments have been processed.
    ///
    /// This acts as a cursor dividing the comments array into two sections:
    /// - `comments[0..printed_count]`: Already formatted (must not be processed again)
    /// - `comments[printed_count..]`: Available for processing
    ///
    /// This field MUST be incremented each time a comment is formatted to maintain
    /// system integrity, by [`Self::set_view`]. All comment query methods rely on this for correctness.
    printed_count: usize,
    /// The index of the type cast comment that has been printed already.
    /// Used to prevent duplicate processing of special TypeScript type cast comments.
    last_handled_type_cast_comment: usize,
    type_cast_node_span: Span,
    /// See [`Self::set_paren_block`].
    paren_block_span: Span,
    /// See [`Self::carry_suppression`].
    carried_suppression_start: Option<u32>,
    /// See [`Self::comment_may_wait`].
    comment_may_wait: bool,
    /// Optional limit for the unprinted_comments view.
    ///
    /// When set, [`Self::unprinted_comments()`] will only return comments up to this index,
    /// effectively hiding comments beyond this point from the formatter.
    view_limit: Option<usize>,
    /// See [`Self::next_comment_end`].
    next_comment_end: u32,
}

/// Whether [`Comments::new`] dropped the line break behind `comment`, for who counts the lines in the source.
pub fn is_layout_break_dropped(comment: &Comment, source_text: SourceText<'_>) -> bool {
    is_inline_block(comment) && source_text.lines_after(comment.span.end) > 0
}

/// Whether `text` ends with a token an operand follows, whatever the line: a lexical guess from its last line.
/// One it misses keeps the break, one it takes for another only joins a comment to what is behind it.
fn ends_with_token_before_operand(text: &[u8]) -> bool {
    let line_start = text.iter().rposition(|b| matches!(b, b'\n' | b'\r')).map_or(0, |i| i + 1);
    let line = text[line_start..].trim_ascii_start();
    let Some((last, before)) = line.split_last() else { return false };
    match last {
        // Behind a type alias's, a union prints each member on its line, with the comment above it.
        // Not where the alias starts on another line (broken type parameters): the first member's comment is then behind its `|`
        b'=' => {
            let line = line.strip_prefix(b"export ").unwrap_or(line);
            let line = line.strip_prefix(b"declare ").unwrap_or(line);
            !line.starts_with(b"type ")
        }
        b'^' | b'%' | b'*' | b'(' | b'[' | b'<' => true,
        // Not `a++`
        b'+' | b'-' => before.last() != Some(last),
        // `=>`, a comparison, a shift or a division: the `>` of `A<B>` or the end of a regex has no space before it
        b'>' | b'/' => {
            let operator = before.iter().rposition(|&b| b != b'>');
            operator.is_some_and(|i| matches!(before[i], b'=' | b' '))
        }
        // One starting its line keeps the break behind it, in a printed conditional (`write_branch_comments`) or union
        b'?' | b'|' | b'&' => !before.is_empty(),
        // Statements follow the one of a `case a:`
        b':' => {
            let is_case = before
                .strip_prefix(b"case")
                .is_some_and(|test| test.first().is_some_and(|&b| !is_identifier_byte(b)));
            !before.is_empty() && !is_case && before.trim_ascii_end() != b"default"
        }
        b'a'..=b'z' => {
            let word_start =
                before.iter().rposition(|b| !b.is_ascii_lowercase()).map_or(0, |i| i + 1);
            let previous = before[..word_start].last();
            if previous.is_some_and(|&b| is_identifier_byte(b) || matches!(b, b'.' | b'#')) {
                return false;
            }
            match &line[word_start..] {
                b"await" | b"case" | b"default" | b"delete" | b"extends" | b"in"
                | b"instanceof" | b"keyof" | b"new" | b"typeof" => true,
                // A name too, unless something is before it: `x = is`
                b"as" | b"is" | b"of" | b"satisfies" => {
                    before[..word_start].trim_ascii_end().last().is_some_and(|&b| {
                        is_identifier_byte(b)
                            || matches!(b, b')' | b']' | b'}' | b'"' | b'\'' | b'`' | b'!')
                    })
                }
                // Not a `return` or a `yield`, which end with the line, nor a `void`, a type too
                _ => false,
            }
        }
        _ => false,
    }
}

fn is_identifier_byte(byte: u8) -> bool {
    !byte.is_ascii() || is_identifier_part_ascii(byte as char)
}

// Construction and the printed cursor / view state
impl<'a> Comments<'a> {
    /// `code_start`: where the code starts in `source_text`, behind the wrapper an embedded expression parses in.
    pub fn new(
        source_text: SourceText<'a>,
        comments: &'a [Comment],
        code_start: u32,
        allocator: &'a Allocator,
    ) -> Self {
        let mut this = Comments {
            source_text,
            inner: comments,
            has_pure_comment: comments.iter().any(Self::is_pure_comment),
            has_type_cast: false,
            printed_count: 0,
            last_handled_type_cast_comment: 0,
            type_cast_node_span: Span::default(),
            paren_block_span: Span::default(),
            carried_suppression_start: None,
            comment_may_wait: false,
            view_limit: None,
            next_comment_end: u32::MAX,
        };
        this.has_type_cast =
            comments.iter().any(|comment| this.is_type_cast_comment_followed_by_paren(comment));
        this.inner = this.drop_layout_breaks(code_start, allocator);
        this.set_view(0, None);
        this
    }

    /// The comments as the formatter sees them: a block one in the middle of an expression loses the line break behind it
    /// (E6 of FORMATTER_POLICY.md "Comment placement").
    /// ```js
    /// a = /* c */
    /// b; // reads as `a = /* c */ b;`
    /// ```
    /// Decided here once, so that what prints it and what decides the layout around it never disagree.
    /// Who counts lines in the source instead of asking the comment asks [`is_layout_break_dropped`] first.
    /// Copies only for a file having one.
    fn drop_layout_breaks(&self, code_start: u32, allocator: &'a Allocator) -> &'a [Comment] {
        let mut resolved: Option<ArenaVec<'a, Comment>> = None;
        for index in 0..self.inner.len() {
            if self.is_break_of_layout(index, code_start) {
                resolved.get_or_insert_with(|| {
                    ArenaVec::from_iter_in(self.inner.iter().cloned(), &allocator)
                })[index]
                    .set_followed_by_newline(false);
            }
        }
        resolved.map_or(self.inner, ArenaVec::into_arena_slice)
    }

    /// Whether the line break behind the comment at `index` is the layout's:
    /// a block one, on the line of a token an operand follows, with that operand behind it.
    fn is_break_of_layout(&self, index: usize, code_start: u32) -> bool {
        let comment = &self.inner[index];
        if !comment.is_block() || !comment.followed_by_newline() || comment.preceded_by_newline() {
            return false;
        }
        match self.source_text.next_non_whitespace_byte(comment.span.end) {
            // No operand: a closer, a separator, the leading operator of a union or an intersection
            None | Some(b')' | b']' | b'}' | b',' | b';' | b'|' | b'&') => return false,
            // The next comment is alone on its line, and keeps the break before it
            Some(b'/')
                if self.inner.get(index + 1).is_some_and(|next| {
                    next.followed_by_newline()
                        && self.source_text.all_bytes_match(
                            comment.span.end,
                            next.span.start,
                            |byte| byte.is_ascii_whitespace(),
                        )
                }) =>
            {
                return false;
            }
            _ => {}
        }
        let run = self.comment_run_before(&self.inner[..=index], comment.span.end);
        // One before it on the line starts that line
        if run.iter().any(Comment::preceded_by_newline) {
            return false;
        }
        // Nothing before the first one of an embedded expression: it may be alone on its line in the host
        let text = self.source_text.bytes_range(code_start, run[0].span.start).trim_ascii_end();
        ends_with_token_before_operand(text)
            || (text.ends_with(b",") && self.is_for_next_element(run))
    }

    /// Whether the comments of `run`, behind a `,` on its line, lead the next element ([`Self::comments_behind_comma`]):
    /// with a type cast, or an annotation, which may go inside its parens. A suppression with that one is for the element before.
    fn is_for_next_element(&self, run: &[Comment]) -> bool {
        run.iter().any(|comment| self.is_type_cast_comment(comment))
            || (run.iter().any(Self::is_annotation_comment)
                && !run.iter().any(|comment| self.is_suppression_comment(comment)))
    }

    /// Marks the node at `span` as printed in a block of its parens (`write_in_kept_parens`), until its caller sets the returned one again.
    /// The node's `write` reads it: a quiet node ([`Self::is_quiet`]) has no such block, whatever comments its source has.
    pub fn set_paren_block(&mut self, span: Span) -> Span {
        std::mem::replace(&mut self.paren_block_span, span)
    }

    /// Whether the node at `span`, being written, is in a block of its parens, which indents it already.
    /// Every printer indenting its content inside its own parens asks, or the content is indented twice.
    #[inline]
    pub fn is_in_paren_block(&self, span: Span) -> bool {
        self.paren_block_span == span
    }

    /// Moves the cursor and the limit: nothing else may write them, as `next_comment_end` follows both.
    #[inline]
    fn set_view(&mut self, printed_count: usize, view_limit: Option<usize>) {
        self.printed_count = printed_count;
        self.view_limit = view_limit;
        self.next_comment_end = self.first_unprinted_span().map_or(u32::MAX, |span| span.end);
    }

    /// The end of the first unprinted comment, `u32::MAX` without one (no source is that long).
    /// Every node asks for the comments around it several times, and most have none:
    /// comparing a position with this is enough to tell.
    #[inline]
    fn next_comment_end(&self) -> u32 {
        debug_assert_eq!(
            self.next_comment_end,
            self.first_unprinted_span().map_or(u32::MAX, |span| span.end),
            "the cursor moved without `set_view`"
        );
        self.next_comment_end
    }

    /// Returns comments that have not been printed yet.
    #[inline]
    pub fn unprinted_comments(&self) -> &'a [Comment] {
        let end = self.view_limit.unwrap_or(self.inner.len());
        &self.inner[self.printed_count..end]
    }

    /// Returns comments that have already been printed.
    #[inline]
    pub fn printed_comments(&self) -> &'a [Comment] {
        &self.inner[..self.printed_count]
    }

    /// Returns the span of the first not-yet-printed comment, if any.
    ///
    /// Used by [`SourceText::get_lines_before`], which only needs that comment's
    /// span (not the `Comment` itself) to skip leading trivia.
    #[inline]
    pub fn first_unprinted_span(&self) -> Option<Span> {
        self.unprinted_comments().first().map(|c| c.span)
    }

    /// **Critical method**: Advances the printed cursor by one.
    ///
    /// This MUST be called after formatting each comment to maintain system integrity.
    /// Failure to call this method will result in:
    /// - Comments being processed multiple times
    /// - Incorrect comment categorization in subsequent queries
    /// - Malformed formatter output
    ///
    /// This is automatically called by the trivia formatting functions, but must be
    /// called manually if comments are formatted through other means.
    #[inline]
    pub fn increment_printed_count(&mut self, comment: &Comment) {
        debug_assert_eq!(
            self.first_unprinted_span(),
            Some(comment.span),
            "the claimed comment must be the first unprinted one"
        );
        self.set_view(self.printed_count + 1, self.view_limit);
    }

    /// Advances the cursor past all comments ending before `pos`:
    /// comments a verbatim (suppressed) range already contains, or, before speculative formatting,
    /// comments outside the span of interest that would otherwise lead the speculatively formatted node.
    pub fn skip_comments_before(&mut self, pos: u32) {
        let count = self.comments_before_iter(pos).count();
        self.set_view(self.printed_count + count, self.view_limit);
    }

    /// Temporarily limits the unprinted comments view to only those before the given position.
    /// Returns the previous view limit to allow restoration.
    ///
    /// Check [`Self::has_trailing_suppression_comment`] BEFORE hiding a node's trailing comments,
    /// or the node loses its suppression.
    pub fn limit_comments_up_to(&mut self, end_pos: u32) -> Option<usize> {
        let original_limit = self.view_limit;
        let rest = &self.inner[self.printed_count..];
        // Mostly asked with nothing pending before `end_pos`
        let count = if rest.first().is_none_or(|c| c.span.start >= end_pos) {
            0
        } else {
            rest.partition_point(|c| c.span.start < end_pos)
        };
        let limit_index = self.printed_count + count;
        // Only update if we're actually limiting the view, never widening an enclosing limit
        // (a nested node's end can be past where its ancestor hides from)
        if limit_index < self.view_limit.unwrap_or(self.inner.len()) {
            self.set_view(self.printed_count, Some(limit_index));
        }
        original_limit
    }

    /// Restores the view limit to a previously saved value.
    /// This is typically used after temporarily limiting the view with `limit_comments_up_to`.
    #[inline]
    pub fn restore_view_limit(&mut self, limit: Option<usize>) {
        self.set_view(self.printed_count, limit);
    }

    /// Saves the current comment processing state for later restoration.
    ///
    /// Use with [`Comments::restore`] to safely perform speculative formatting
    /// without permanently advancing the comment cursor. This prevents comment
    /// deletion bugs when using `Formatter::intern` for `will_break` checks.
    ///
    /// NOTE: with [`Comments::restore`], only used by `speculate_will_break` for `is_complex_type_arguments` (`assignment_like.rs`).
    pub fn snapshot(&self) -> CommentSnapshot {
        CommentSnapshot {
            printed_count: self.printed_count,
            last_handled_type_cast_comment: self.last_handled_type_cast_comment,
            type_cast_node_span: self.type_cast_node_span,
            carried_suppression_start: self.carried_suppression_start,
            comment_may_wait: self.comment_may_wait,
            view_limit: self.view_limit,
        }
    }

    /// Whether a comment of this statement or member was written as a `line_suffix` and may still wait for the end of the line:
    /// what prints a comment or a line's end then leaves it to the printer, which knows (`line_suffix_boundary`, `LineSuffix::apart`).
    /// Never read it off the source or the written IR: a soft line in between may have broken,
    /// and a scan of the IR does not see into interned or `best_fitting` content.
    pub fn comment_may_wait(&self) -> bool {
        self.comment_may_wait
    }

    /// [`Self::comment_may_wait`] for a line comment printed by the node starting at `start`, the last one printed:
    /// one from further left ends the line of what is there, not this node's.
    pub fn line_comment_of_may_wait(&self, start: u32) -> bool {
        self.comment_may_wait && self.printed_line_comment_after(start).is_some()
    }

    /// Set by whoever writes one. Unset where a line certainly ends and it matters: a stale `true` is fine, the printer decides.
    pub fn set_comment_may_wait(&mut self, may_wait: bool) {
        self.comment_may_wait = may_wait;
    }

    /// Restores comment processing state from a previous snapshot.
    ///
    /// This rolls back the comment cursor so that any comments consumed
    /// during speculative formatting are available again for real formatting.
    pub fn restore(&mut self, snapshot: CommentSnapshot) {
        self.set_view(snapshot.printed_count, snapshot.view_limit);
        self.last_handled_type_cast_comment = snapshot.last_handled_type_cast_comment;
        self.type_cast_node_span = snapshot.type_cast_node_span;
        self.carried_suppression_start = snapshot.carried_suppression_start;
        self.comment_may_wait = snapshot.comment_may_wait;
    }
}

// Cursor-based queries: the unprinted view, for PRINTING.
// "Unprinted and before `pos`" means "this node's own leading comments" because printing follows source order.
impl<'a> Comments<'a> {
    /// Returns an iterator over comments that end before or at the given position.
    #[inline]
    pub fn comments_before_iter(&self, pos: u32) -> impl Iterator<Item = &Comment> {
        let comments = if self.next_comment_end() <= pos { self.unprinted_comments() } else { &[] };
        comments.iter().take_while(move |c| c.span.end <= pos)
    }

    /// Returns comments that end before or at the given position.
    pub fn comments_before(&self, pos: u32) -> &'a [Comment] {
        &self.unprinted_comments()[..self.comments_before_iter(pos).count()]
    }

    /// Returns the line comments that end before or at the given position.
    pub fn line_comments_before(&self, pos: u32) -> &'a [Comment] {
        let count = self.comments_before_iter(pos).take_while(|c| c.is_line()).count();
        &self.unprinted_comments()[..count]
    }

    /// Returns comments that end at or after the given position.
    #[inline]
    pub fn comments_after(&self, pos: u32) -> &'a [Comment] {
        let comments = self.unprinted_comments();
        // Mostly asked with nothing pending before `pos`
        if self.next_comment_end() >= pos {
            return comments;
        }
        &comments[comments.partition_point(|c| c.span.end < pos)..]
    }

    /// Returns comments between the given positions.
    /// Unlike [`Self::all_comments_in_range`], a comment ending exactly at `start` is included.
    pub fn comments_in_range(&self, start: u32, end: u32) -> &'a [Comment] {
        let comments = self.comments_after(start);
        let end_index = comments.iter().take_while(|c| c.span.end <= end).count();
        &comments[..end_index]
    }

    /// Returns end-of-line comments that are after the given position.
    pub fn end_of_line_comments_after(&self, pos: u32) -> &'a [Comment] {
        self.end_of_line_run(self.comments_after(pos), pos)
    }

    /// Returns comments that occur before the first instance of a specific character (a lexical byte scan, see the module doc).
    /// Not on [`gap_segments`]: the result is a comment count, and the gap after the last comment is not scanned.
    pub(crate) fn comments_before_character(&self, mut start: u32, character: u8) -> &'a [Comment] {
        let comments = self.comments_after(start);

        for (index, comment) in comments.iter().enumerate() {
            if self.source_text.bytes_contain(start, comment.span.start, character) {
                return &comments[..index];
            }
            start = comment.span.end;
        }

        comments
    }

    /// The pending comments before `end`, split at the one token among them (a keyword such as `extends`),
    /// found from `end` backwards as the first gap holding anything but whitespace and the `(`s an expression's span leaves out
    /// (a lexical byte scan, see the module doc); `([], all)` when no gap holds it.
    pub(crate) fn split_at_token_before(&self, end: u32) -> (&'a [Comment], &'a [Comment]) {
        let comments = self.comments_before(end);
        let mut gap_end = end;
        for (index, comment) in comments.iter().enumerate().rev() {
            if !self
                .source_text
                .slice_range(comment.span.end, gap_end)
                .trim_matches(|c: char| c.is_whitespace() || c == '(')
                .is_empty()
            {
                return comments.split_at(index + 1);
            }
            gap_end = comment.span.start;
        }
        (&[], comments)
    }

    /// Comments sitting between `pos` and a closing source paren (a lexical byte scan, see the module doc).
    /// `None` when there is no such comment or another token intervenes.
    pub(crate) fn comments_before_closing_paren(&self, pos: u32) -> Option<&'a [Comment]> {
        self.comment_run_before_closing_paren(self.comments_after(pos), pos)
    }

    /// Gets trailing comments for a node based on its context.
    /// Returns comments that should be printed as trailing comments for `preceding_node`.
    ///
    /// `following_span_start` is the start position of the following sibling node, or 0 if none.
    pub fn get_trailing_comments(
        &self,
        enclosing_span: Span,
        preceding_span: Span,
        following_span_start: u32,
    ) -> &'a [Comment] {
        let comments =
            self.trailing_comments_of_node(enclosing_span, preceding_span, following_span_start);
        if comments.is_empty() {
            return comments;
        }
        // Left for whoever writes the `,`
        let is_last = following_span_start == 0 || following_span_start >= enclosing_span.end;
        let Some(first) = self.comments_behind_comma(preceding_span.end, is_last).first() else {
            return comments;
        };
        let count = comments.iter().take_while(|c| c.span.start < first.span.start).count();
        &comments[..count]
    }

    /// The comments that end the line behind the `,` of a list's element ending at `pos`, a block comment first,
    /// or none (a lexical byte scan, see the module doc).
    /// Behind the last element's, all up to the closer.
    ///
    /// They stay behind the `,`: `write_comments_behind_comma` prints them, not the element.
    /// A line comment coming first does not need it, as a `line_suffix` it never ends up before the `,`.
    pub fn comments_behind_comma(&self, pos: u32, is_last: bool) -> &'a [Comment] {
        let after = self.all_comments_after(pos);
        let mut start = pos;
        let mut has_comma = false;
        for (index, comment) in after.iter().enumerate() {
            for byte in self.source_text.bytes_range(start, comment.span.start) {
                match byte {
                    b',' if !has_comma => has_comma = true,
                    // The element's dropped parens. The list's own `)` would lead to the `,` of an outer list
                    b')' if !has_comma && !is_last => {}
                    _ if byte.is_ascii_whitespace() => {}
                    _ => return &[],
                }
            }
            start = comment.span.end;
            if !has_comma {
                continue;
            }

            if breaks_line(comment) {
                return &[];
            }
            let run = self.comment_run_after(&after[index..], comment.span.start);
            let run = if is_last {
                run
            } else if let Some(line_end) = run.iter().position(Comment::followed_by_newline) {
                &run[..=line_end]
            } else {
                return &[];
            };
            return if !is_last && self.is_for_next_element(run) { &[] } else { run };
        }
        &[]
    }

    fn trailing_comments_of_node(
        &self,
        enclosing_span: Span,
        preceding_span: Span,
        following_span_start: u32,
    ) -> &'a [Comment] {
        let comments = self.unprinted_comments();
        if comments.is_empty() {
            return &[];
        }

        let source_text = self.source_text;

        // All of the comments before this node are printed already.
        debug_assert!(
            comments.first().is_none_or(|comment| comment.span.end > preceding_span.start)
        );

        if following_span_start == 0 {
            // Find dangling comments at the end of the enclosing node
            let comments = self.comments_before(enclosing_span.end);

            // When the enclosing statement ends at the very position the preceding node does
            // (a single-statement body sharing its distant `;`),
            // ```js
            // if (1) foo
            // // c
            // ;
            // ```
            // every comment here sits inside the preceding node,
            // and own-line comments the preceding statement deferred must escape the enclosing statement
            // to stay own-line for a later pass (the next statement's leading comments),
            // like Prettier whose statement `locEnd` excludes the trailing `;`.
            // When the enclosing node continues past the preceding one (e.g. a block's last statement),
            // the loop below keeps them inside as trailing comments instead.
            if enclosing_span.end == preceding_span.end {
                for (idx, comment) in comments.iter().enumerate() {
                    if !comment.preceded_by_newline() {
                        continue;
                    }
                    // Everything from here to the terminator must be trivia:
                    // a run of own-line comments separated by whitespace, then the `;`.
                    let mut pos = comment.span.end;
                    let mut deferrable = true;
                    for next in &comments[idx + 1..] {
                        if !next.preceded_by_newline()
                            || !source_text
                                .all_bytes_match(pos, next.span.start, |b| b.is_ascii_whitespace())
                        {
                            deferrable = false;
                            break;
                        }
                        pos = next.span.end;
                    }
                    if deferrable
                        && source_text.all_bytes_match(pos, preceding_span.end, |b| {
                            b.is_ascii_whitespace() || b == b';'
                        })
                        && source_text.bytes_contain(pos, preceding_span.end, b';')
                    {
                        return &comments[..idx];
                    }
                }
                return comments;
            }

            let mut start = preceding_span.end;
            for (idx, comment) in comments.iter().enumerate() {
                // Comments inside the preceding node, which should be printed without checking
                if start > comment.span.start {
                    continue;
                }

                // One in between may be printed already, in the parens the node keeps (`((b, c // c` + break + `) /* d */)`)
                let printed = self
                    .all_comments_in_range(start, comment.span.start)
                    .filter(|_| !comment.preceded_by_newline());
                if !gap_segments(printed, start, comment.span.start).all(|(from, to)| {
                    source_text.all_bytes_match(from, to, |b| {
                        b.is_ascii_whitespace() || matches!(b, b')' | b',' | b';')
                    })
                }) {
                    return &comments[..idx];
                }

                start = comment.span.end;
            }

            return comments;
        }

        let mut comment_index = 0;
        let mut bound_comment = None;
        // The following node starts at or after the enclosing end (spans are half-open),
        // so every comment inside the enclosing node is trailing.
        let following_is_outside = following_span_start >= enclosing_span.end;

        while let Some(comment) = comments.get(comment_index) {
            // Stop if the comment:
            // 1. is over the following node
            // 2. is after the enclosing node, which means the comment should be printed in the parent node.
            if comment.span.end > following_span_start || comment.span.end > enclosing_span.end {
                break;
            }

            if following_is_outside {
                // Inside the enclosing node by the check above, so continue checking the next comment.
            } else if self.is_bound_to_following(comment, following_span_start) {
                // `A || /* @type {Number} */ (B)`:
                //      ^^^^^^^^^^^^^^^^^^^^^^^^
                // Type cast comments and pure annotations should always be treated as leading comment to the following node
                bound_comment = Some(comment);
                break;
            } else if comment.preceded_by_newline()
                // One in the parens of the next element of a list is that one's: `a, ( // c` + break + `b, c)`
                || (source_text.previous_non_whitespace_byte(comment.span.start) == Some(b'(')
                    && self.has_character_in_range(preceding_span.end, comment.span.start, b','))
            {
                // Own-line comments should be treated as leading comments to the following node
                break;
            } else if comment.followed_by_newline()
                // But a block one behind the `|` or `&` starting the line of a type's next member, which keeps that break
                && !(comment.is_block()
                    && self
                        .comment_run_before(&comments[..=comment_index], comment.span.end)
                        .first()
                        .is_some_and(|first| {
                            matches!(
                                source_text.previous_non_whitespace_byte(first.span.start),
                                Some(b'|' | b'&')
                            )
                        }))
            {
                // End-of-line comments are always trailing comments to the preceding node.
                return &comments[..=comment_index];
            }

            comment_index += 1;
        }

        // Find the first comment (from the end) that has non-whitespace/non-paren content after it
        // (or before a comment binding to what follows, or hidden from this node)
        let mut gap_end = bound_comment
            .or_else(|| self.inner.get(self.printed_count + comments.len()))
            .map_or(following_span_start, |c| c.span.start.min(following_span_start));

        for (idx, comment) in comments[..comment_index].iter().enumerate().rev() {
            if source_text.all_bytes_match(comment.span.end, gap_end, |b| {
                b.is_ascii_whitespace() || b == b'('
            }) {
                gap_end = comment.span.start;
            } else {
                // If there is a non-whitespace character, we stop here
                return &comments[..=idx];
            }
        }

        &[]
    }

    /// End of the content including its source parentheses:
    /// the position after the last `)` between `content_end` and `node_end` (`)` bytes inside comments don't count),
    /// or `content_end` itself when the content is not parenthesized.
    ///
    /// Comments before this position sit inside the parentheses and belong to the content;
    /// only comments after it may move behind the semicolon (a lexical byte scan, see the module doc).
    pub(crate) fn end_including_source_parens(&self, content_end: u32, node_end: u32) -> u32 {
        #[expect(clippy::cast_possible_truncation)] // Offsets fit in `u32`, source length does
        let position_after_last_close_paren = |from: u32, to: u32| {
            let offset = self.source_text.bytes_range(from, to).iter().rposition(|&b| b == b')')?;
            Some(from + offset as u32 + 1)
        };

        gap_segments(self.comments_in_range(content_end, node_end), content_end, node_end)
            .filter_map(|(from, to)| position_after_last_close_paren(from, to))
            .last()
            .unwrap_or(content_end)
    }

    /// Checks if there are any comments between the given positions.
    pub fn has_comment_in_range(&self, start: u32, end: u32) -> bool {
        self.comments_before_iter(end).any(|comment| comment.span.end > start)
    }

    /// Checks if there are any comments within the given span.
    #[inline]
    pub fn has_comment_in_span(&self, span: Span) -> bool {
        self.has_comment_in_range(span.start, span.end)
    }

    /// Checks if there are any comments before the given position.
    #[inline]
    pub fn has_comment_before(&self, start: u32) -> bool {
        self.next_comment_end() <= start
    }

    /// Checks if there are any leading own-line comments before the given position.
    pub fn has_leading_own_line_comment(&self, start: u32) -> bool {
        self.comments_before_iter(start).any(Comment::followed_by_newline)
    }

    /// Whether a comment before `start` ends its line, but for a block one on the line of the token before it.
    pub fn has_line_or_own_line_comment(&self, start: u32) -> bool {
        self.comments_before_iter(start).any(|comment| self.is_line_or_own_line_comment(comment))
    }

    /// Whether `comment` ends its line, but for a block one on the line of the token before it.
    pub fn is_line_or_own_line_comment(&self, comment: &Comment) -> bool {
        comment.followed_by_newline()
            && (breaks_line(comment) || self.is_behind_own_line_comment(comment))
    }

    /// Whether the line of `comment` starts with another one: what is below them then stays on the next line,
    /// `/* eslint-disable-next-line */ /* c */` + break + `a`.
    pub fn is_behind_own_line_comment(&self, comment: &Comment) -> bool {
        let start = comment.span.start;
        self.all_comment_run_before(start)
            .iter()
            .rev()
            .take_while(|comment| !comment.followed_by_newline())
            .any(Comment::preceded_by_newline)
    }

    /// Whether the comments before `start` begin with a line of their own.
    pub fn starts_with_comment_line(&self, start: u32) -> bool {
        self.is_comment_line(self.comments_before(start))
    }

    /// Whether the first of `comments` starts a line, and one of them ends it, with nothing but a `,` or an operator in between.
    pub fn is_comment_line(&self, comments: &[Comment]) -> bool {
        comments.first().is_some_and(|first| {
            first.preceded_by_newline()
                && (first.is_line()
                    || first.followed_by_newline()
                    || !self.end_of_line_run(comments, first.span.start).is_empty())
        })
    }

    /// The last printed comment when it is a line comment starting at `pos` or after it:
    /// a pending `line_suffix` the printer flushes past an operator.
    /// ```ts
    /// const a // c
    /// = 1
    ///
    /// (foo // c
    /// ) as T
    /// ```
    /// For layout decisions that run after the left side printed, where cursor-based queries no longer see it.
    pub fn printed_line_comment_after(&self, pos: u32) -> Option<&'a Comment> {
        self.printed_comments()
            .last()
            .filter(|comment| comment.is_line() && comment.span.start >= pos)
    }

    /// Index into [`Self::unprinted_comments`] of the first cast comment
    /// ([`Self::is_type_cast_comment_followed_by_paren`]) before the given span.
    /// Cursor-based on purpose: printing peels nested casts one per pass (see `utils/typecast.rs`).
    pub fn get_type_cast_comment_index(&self, span: Span) -> Option<usize> {
        self.comments_before_iter(span.start)
            .position(|comment| self.is_type_cast_comment_followed_by_paren(comment))
    }

    pub fn has_end_of_line_comment_after(&self, pos: u32) -> bool {
        !self.end_of_line_comments_after(pos).is_empty()
    }

    /// Checks if the node has a suppression comment:
    /// an unprinted one before it, or one already printed in its place ([`Self::carry_suppression`]).
    pub fn is_suppressed(&self, start: u32) -> bool {
        self.carried_suppression_start == Some(start)
            || self.comments_before_iter(start).any(|comment| self.is_suppression_comment(comment))
    }

    /// ```ts
    /// const a = // oxfmt-ignore
    ///   1+2;
    /// ```
    /// In this case, suppression line comment ending the operator's line is:
    /// - printed right after the operator for placement (it keeps its line)
    /// - and still targets the right-hand side
    ///
    /// So does one printed before any other token (an opener, a conditional's `?`, a JSX spread's `...`)
    /// or a body, and the one behind an `if` block, printed after it.
    /// Whoever prints `comments` in the place of the node marks the node at `start` behind it,
    /// and the node's own `fmt` then takes the suppressed path.
    /// The mark is never cleared: no ancestor shares the node's start (it follows the token),
    /// its descendants are not visited after the verbatim print, and a re-format of the same node must answer the same.
    pub fn carry_suppression(&mut self, comments: &[Comment], start: u32) {
        if comments.iter().any(|comment| self.is_suppression_comment(comment)) {
            self.carried_suppression_start = Some(start);
        }
    }

    /// Checks if there is a trailing suppression comment on the same line.
    ///
    /// This supports patterns like:
    /// `statement(); // prettier-ignore`
    /// `statement(); /* prettier-ignore */`
    /// `value, // prettier-ignore`
    #[inline]
    pub fn has_trailing_suppression_comment(&self, pos: u32) -> bool {
        // Asked once per node: gate on the (cache-hot) source bytes before searching the comment array.
        // A same-line comment follows only the gap bytes and starts with `/`
        self.source_text.next_byte_skipping(pos, is_end_of_line_gap_byte) == Some(b'/')
            && self
                .end_of_line_comments_after(pos)
                .iter()
                .any(|comment| self.is_suppression_comment(comment))
    }

    /// Whether no comment is for the generated `fmt` of the node at `span` to print or to act on,
    /// so that it can skip all of its comment queries:
    /// - every unprinted comment ends after the node and after its parent (`enclosing_span`)
    ///   - none leads it, none is in it
    ///   - its trailing pass only claims comments that end in the parent ([`Self::get_trailing_comments`])
    /// - nothing suppresses it ([`Self::is_span_suppressed`])
    ///   - no unprinted comment ends before it, so only the carried mark is left of [`Self::is_suppressed`]
    /// - if it `can_be_cast_target`, no printed type cast comment makes it one ([`Self::printed_type_cast_comment_before`])
    ///
    /// Every comment the node's `write` prints is after these, so its trailing pass would still find none.
    /// Debug builds assert that the skipped queries agree (the type cast one in the generated `fmt`).
    #[inline]
    pub fn is_quiet(
        &self,
        span: Span,
        enclosing_span: impl Fn() -> Span,
        following_span_start: u32,
        can_be_cast_target: bool,
    ) -> bool {
        let next_end = self.next_comment_end();
        let quiet = (next_end == u32::MAX
            || (next_end > span.end
                && next_end > enclosing_span().end
                && !self.has_trailing_suppression_comment(span.end)))
            && self.carried_suppression_start != Some(span.start)
            && !(can_be_cast_target
                && self.has_type_cast
                && self.printed_type_cast_comment_before(span.start).is_some());
        debug_assert!(
            !quiet
                || (self.comments_before(span.start).is_empty()
                    && self
                        .get_trailing_comments(enclosing_span(), span, following_span_start)
                        .is_empty()
                    && !self.is_span_suppressed(span)),
            "a quiet node at {span:?} has comments to format"
        );
        quiet
    }

    /// The last printed comment, if it is a type cast comment followed by `(` before `start`
    /// that no cast target has handled yet (see `classify_type_cast`).
    pub fn printed_type_cast_comment_before(&self, start: u32) -> Option<&'a Comment> {
        if self.is_handled_type_cast_comment() {
            return None;
        }
        self.printed_comments().last().filter(|comment| {
            comment.span.end <= start && self.is_type_cast_comment_followed_by_paren(comment)
        })
    }

    /// Whether a type cast comment is right before `start`, with no `(` in between:
    /// parentheses added there would turn it from an annotation into a cast.
    pub fn is_right_behind_type_cast_comment(&self, start: u32) -> bool {
        self.source_text.previous_non_whitespace_byte(start) == Some(b'/')
            && self
                .all_comment_run_before(start)
                .last()
                .is_some_and(|comment| self.is_type_cast_comment(comment))
    }

    /// The first of the same-line block comments right before `pos`, with only whitespace in between.
    pub fn inline_block_run_start(&self, pos: u32) -> Option<u32> {
        // Asked for most nodes in parens
        if self.source_text.previous_non_whitespace_byte(pos) != Some(b'/') {
            return None;
        }
        self.all_comment_run_before(pos)
            .iter()
            .rev()
            .take_while(|comment| is_inline_block(comment))
            .last()
            .map(|comment| comment.span.start)
    }

    /// The unprinted comments before the expression at `span`, split at the `(` of its own source pair.
    ///
    /// Every path printing that pair keeps the second half inside, the one of a suppressed node too:
    /// a `return` or a `throw` counts on it and adds no parens for them (`has_argument_leading_comments`),
    /// so outside, one ending its line would end the statement.
    pub fn split_comments_at_own_paren(
        &self,
        span: Span,
    ) -> Option<(&'a [Comment], &'a [Comment])> {
        let comments = self.comments_before(span.start);
        let run = self.comment_run_before(comments, span.start);
        let first = run.first()?;
        (self.source_text.previous_non_whitespace_byte(first.span.start) == Some(b'(')
            && self.is_followed_by_closing_paren(span.end))
        .then(|| comments.split_at(comments.len() - run.len()))
    }

    /// Whether a comment may be right before or right behind `span`, with only whitespace in between.
    /// The printed cursor is only a hint, `false` is exact in any state:
    /// for most nodes the comments around them are the ones around the cursor.
    #[inline]
    pub fn may_have_comment_beside(&self, span: Span) -> bool {
        // The byte next to the node rejects most: `f(a || b)`, `x = a || b;`
        let bytes = self.source_text.as_str().as_bytes();
        let is_edge =
            |index: usize| bytes.get(index).is_some_and(|&b| b == b'/' || b.is_ascii_whitespace());
        let touches_before = is_edge((span.start as usize).wrapping_sub(1));
        let touches_after = is_edge(span.end as usize);
        if !touches_before && !touches_after {
            return false;
        }
        let (before, after) = self.inner.split_at(self.printed_count);
        let (before, after) = (before.last(), after.first());
        if before.is_some_and(|comment| comment.span.end > span.start)
            || after.is_some_and(|comment| comment.span.start < span.end)
        {
            return true;
        }
        let is_blank = |start: u32, end: u32| {
            self.source_text.all_bytes_match(start, end, |b| b.is_ascii_whitespace())
        };
        (touches_before && before.is_some_and(|comment| is_blank(comment.span.end, span.start)))
            || (touches_after
                && after.is_some_and(|comment| is_blank(span.end, comment.span.start)))
    }

    /// Where the comments right before `pos`, printed or not, with only whitespace in between start: `pos` without one.
    pub fn comment_run_start(&self, pos: u32) -> u32 {
        self.all_comment_run_before(pos).first().map_or(pos, |comment| comment.span.start)
    }

    /// Whether a comment between `pos` and the `)` behind it needs a line of its own.
    pub fn has_line_before_closing_paren(&self, pos: u32) -> bool {
        self.comment_run_before_closing_paren(self.all_comments_after(pos), pos)
            .is_some_and(|trailing| trailing.iter().any(breaks_line))
    }

    /// Whether only `(`s, whitespace and comments are between `start` and `end`.
    pub fn is_only_parens_between(&self, start: u32, end: u32) -> bool {
        gap_segments(self.all_comments_in_range(start, end), start, end).all(|(from, to)| {
            self.source_text.all_bytes_match(from, to, |b| b.is_ascii_whitespace() || b == b'(')
        })
    }

    /// Whether a leading comment or one trailing the node's end suppresses it
    /// (`A = 1, // prettier-ignore`); the check every generated `fmt` runs.
    #[inline]
    pub fn is_span_suppressed(&self, span: Span) -> bool {
        self.is_suppressed(span.start) || self.has_trailing_suppression_comment(span.end)
    }

    /// [`Self::is_span_suppressed`], plus the shape a formatter-owned terminator adds: a trailing comment after the content
    /// when the source `;` sits on a later line (`foo() // prettier-ignore` + `;[].sort()`, the `semi: false` style).
    /// `content_end` is asked only for that shape (the span's last comment is a suppression comment).
    /// The import sorter asks it too, so that an import printed as written is also a boundary to it.
    pub fn is_node_suppressed(
        &self,
        span: Span,
        content_end: impl FnOnce() -> Option<u32>,
    ) -> bool {
        // The common case, every statement pays this check
        if self.unprinted_comments().is_empty()
            && self.carried_suppression_start != Some(span.start)
        {
            return false;
        }
        if self.is_span_suppressed(span) {
            return true;
        }
        let Some(last) = self.all_comments_before(span.end).last() else { return false };
        last.span.start >= span.start
            && self.is_suppression_comment(last)
            && content_end().is_some_and(|end| self.has_trailing_suppression_comment(end))
    }

    /// Whether the range holds a `;` or a `)` outside comments (`foo /* ; */` doesn't count).
    /// Why a `)` counts as a statement terminator: see `trailing_comments_to_move_behind_semicolon`
    /// (a lexical byte scan, see the module doc).
    pub(crate) fn has_semicolon_or_closing_paren_in_range(&self, start: u32, end: u32) -> bool {
        gap_segments(self.comments_in_range(start, end), start, end).any(|(from, to)| {
            self.source_text.bytes_range(from, to).iter().any(|&b| matches!(b, b';' | b')'))
        })
    }
}

// Position-based queries: ALL comments (printed and hidden ones included), for LAYOUT DECISIONS.
impl<'a> Comments<'a> {
    /// Position-based variant of [`Self::comments_in_range`] (contained in `[start, end]`).
    pub fn all_comments_in_range(&self, start: u32, end: u32) -> impl Iterator<Item = &'a Comment> {
        let first = self.inner.partition_point(|comment| comment.span.start < start);
        self.inner[first..].iter().take_while(move |comment| comment.span.end <= end)
    }

    /// Position-based variant of [`Self::comments_before`].
    pub fn all_comments_before(&self, pos: u32) -> &'a [Comment] {
        &self.inner[..self.inner.partition_point(|comment| comment.span.end <= pos)]
    }

    /// Position-based variant of [`Self::comments_after`].
    pub fn all_comments_after(&self, pos: u32) -> &'a [Comment] {
        &self.inner[self.inner.partition_point(|comment| comment.span.end <= pos)..]
    }

    /// Position-based variant of [`Self::has_trailing_suppression_comment`].
    pub fn has_any_trailing_suppression_comment(&self, pos: u32) -> bool {
        self.source_text.next_byte_skipping(pos, is_end_of_line_gap_byte) == Some(b'/')
            && self
                .end_of_line_run(
                    &self.inner[self.inner.partition_point(|c| c.span.end < pos)..],
                    pos,
                )
                .iter()
                .any(|comment| self.is_suppression_comment(comment))
    }

    /// Position-based variant of [`Self::has_comment_in_range`].
    pub fn has_any_comment_in_range(&self, start: u32, end: u32) -> bool {
        self.all_comments_in_range(start, end).next().is_some()
    }

    /// Position-based analog of [`Self::has_leading_own_line_comment`], over a range.
    pub fn has_own_line_comment_in_range(&self, start: u32, end: u32) -> bool {
        self.all_comments_in_range(start, end).any(Comment::followed_by_newline)
    }

    /// Whether the first non-whitespace byte after `pos` outside comments is `)`.
    pub(crate) fn is_followed_by_closing_paren(&self, pos: u32) -> bool {
        // Only a comment can hide the `)`, so anything but `/` answers without touching the comments;
        // a `/` that is an operator instead is settled by the comment spans below (no adjacent comment: `false`)
        match self.source_text.next_non_whitespace_byte(pos) {
            Some(b')') => return true,
            Some(b'/') => {}
            _ => return false,
        }
        self.comment_run_before_closing_paren(self.all_comments_after(pos), pos).is_some()
    }

    /// Whether `character` is in the range, outside its comments (a lexical byte scan, see the module doc).
    pub(crate) fn has_character_in_range(&self, start: u32, end: u32, character: u8) -> bool {
        gap_segments(self.all_comments_in_range(start, end), start, end)
            .any(|(from, to)| self.source_text.bytes_contain(from, to, character))
    }

    /// Position just past the first instance of `character` at or after `start`
    /// (a lexical byte scan, see the module doc);
    /// `character` must occur in the scanned range (guaranteed by grammar at the call sites).
    pub(crate) fn position_after_character(&self, start: u32, character: u8) -> u32 {
        let source_end = u32::try_from(self.source_text.as_str().len()).unwrap();
        for (from, to) in gap_segments(self.all_comments_after(start), start, source_end) {
            if let Some(offset) =
                self.source_text.bytes_range(from, to).iter().position(|&byte| byte == character)
            {
                return from + u32::try_from(offset).unwrap() + 1;
            }
        }
        unreachable!("the caller guarantees the character occurs outside a comment")
    }
}

// Classification of a single comment (no cursor involved)
impl<'a> Comments<'a> {
    /// Checks if a comment is a suppression comment (`oxfmt-ignore`).
    ///
    /// `prettier-ignore` is also supported for compatibility.
    pub fn is_suppression_comment(&self, comment: &Comment) -> bool {
        oxc_formatter_core::spec::is_suppression_marker(
            self.source_text.text_for(&comment.content_span()),
        )
    }

    /// Checks if a comment is a type cast comment containing `@type` or `@satisfies`.
    pub fn is_type_cast_comment(&self, comment: &Comment) -> bool {
        const TYPE_PATTERN: &[u8] = b"@type";
        const SATISFIES_PATTERN: &[u8] = b"@satisfies";

        /// Checks if a pattern matches at the given position.
        fn matches_pattern_at(bytes: &[u8], pos: usize, pattern: &[u8]) -> bool {
            bytes[pos..].starts_with(pattern)
                && bytes
                    .get(pos + pattern.len())
                    .is_some_and(|&byte| byte.is_ascii_whitespace() || byte == b'{')
        }

        if !is_jsdoc_comment(comment) {
            return false;
        }

        let text = self.source_text.text_for(&comment.span);
        let bytes = text.as_bytes();
        for (i, _) in text.match_indices('@') {
            if matches_pattern_at(bytes, i, TYPE_PATTERN)
                || matches_pattern_at(bytes, i, SATISFIES_PATTERN)
            {
                return true;
            }
        }
        false
    }

    /// Whether `comment` binds to the node right after it, so no `(` may come in between:
    /// a type cast, a suppression, and an annotation for a bundler, which would apply to another call or function
    /// (`(/* @__PURE__ */ a() || b)()` -> `/* @__PURE__ */ (a() || b)()`).
    pub fn is_binding_comment(&self, comment: &Comment) -> bool {
        self.is_cast_or_annotation_comment(comment) || self.is_suppression_comment(comment)
    }

    /// [`Self::is_binding_comment`], but only to what follows it: a suppression may trail its target.
    pub fn is_cast_or_annotation_comment(&self, comment: &Comment) -> bool {
        Self::is_annotation_comment(comment) || self.is_type_cast_comment(comment)
    }

    /// The unprinted comments before the node starting at `start`, split before the first one binding to it.
    pub fn split_binding_comment_before(
        &self,
        start: u32,
    ) -> Option<(&'a [Comment], &'a [Comment])> {
        let comments = self.comments_before(start);
        self.binding_comment_index(comments, start).map(|index| comments.split_at(index))
    }

    /// The first binding comment of the run at the end of `comments` with only whitespace up to `start`:
    /// others may follow it (`/* @__PURE__ */ /* c */ a()`).
    fn binding_comment_index(&self, comments: &[Comment], start: u32) -> Option<usize> {
        let run = self.comment_run_before(comments, start);
        let index = run.iter().position(|comment| self.is_binding_comment(comment))?;
        Some(comments.len() - run.len() + index)
    }

    /// A pure annotation, applied by the parser or not
    /// (what follows it may become a call's callee once its parens move).
    pub fn is_pure_comment(comment: &Comment) -> bool {
        matches!(comment.content, CommentContent::Pure | CommentContent::PureNotApplied)
    }

    /// Whether any node of the file is in the parens of a type cast.
    #[inline]
    pub fn has_type_cast(&self) -> bool {
        self.has_type_cast
    }

    /// Whether a pure annotation is right before `pos`, comments in between left out.
    /// Asked for every call and member: most files have none.
    #[inline]
    pub fn is_preceded_by_pure_comment(&self, pos: u32) -> bool {
        self.has_pure_comment && self.pure_comment_run_ends_at(pos)
    }

    #[cold]
    fn pure_comment_run_ends_at(&self, pos: u32) -> bool {
        self.all_comment_run_before(pos).iter().any(Self::is_pure_comment)
    }

    /// An annotation for a bundler: a pure one, or a `/* @__NO_SIDE_EFFECTS__ */` for the function behind it.
    pub fn is_annotation_comment(comment: &Comment) -> bool {
        Self::is_pure_comment(comment)
            || matches!(
                comment.content,
                CommentContent::NoSideEffects | CommentContent::NoSideEffectsNotApplied
            )
    }

    /// Whether `comment` always leads the node starting at `start`, even when it ends the line of the node before:
    /// a type cast (also behind a `;`, which goes before it) and an annotation for a bundler, with only `(`s and comments in between.
    /// Not a suppression, which targets the node it trails too.
    pub fn is_bound_to_following(&self, comment: &Comment, start: u32) -> bool {
        let is_type_cast = self.is_type_cast_comment(comment);
        (is_type_cast || Self::is_annotation_comment(comment))
            && gap_segments(
                self.all_comments_in_range(comment.span.end, start),
                comment.span.end,
                start,
            )
            .all(|(from, to)| {
                self.source_text.all_bytes_match(from, to, |b| {
                    b.is_ascii_whitespace() || b == b'(' || (is_type_cast && b == b';')
                })
            })
    }

    /// Checks if a comment forms the type cast pattern:
    /// a type cast comment immediately followed by an opening parenthesis of an expression.
    pub fn is_type_cast_comment_followed_by_paren(&self, comment: &Comment) -> bool {
        self.source_text.next_non_whitespace_byte_is(comment.span.end, b'(')
            && self.is_type_cast_comment(comment)
            && !self.is_before_syntax_paren(comment)
    }

    /// Whether the `(` behind `comment` belongs to the token before it, not to an expression:
    /// `if /** @type {T} */ (a)`, `import a = require /** @type {T} */ ("b")`, `a?. /** @type {T} */ (b)`.
    /// The one of a call's arguments is not told from the source alone, see [`Self::mark_type_cast_comment_as_handled`].
    #[cold]
    fn is_before_syntax_paren(&self, comment: &Comment) -> bool {
        matches!(
            self.word_before(comment.span.start),
            // The end of a `?.`
            b"." | b"if" | b"import" | b"require" | b"switch" | b"while" | b"with"
        )
    }

    /// The source up to the end of the code before `pos`, whitespace and comments in between left out.
    pub(crate) fn code_before(&self, pos: u32) -> &'a [u8] {
        self.source_text.bytes_range(0, self.comment_run_start(pos)).trim_ascii_end()
    }

    /// The name or keyword right before `pos`, whitespace and comments in between left out,
    /// with the `.` or `#` of a member's name (`a.if`): empty behind any other token.
    #[cold]
    pub(crate) fn word_before(&self, pos: u32) -> &'a [u8] {
        let code = self.code_before(pos);
        let start = code
            .iter()
            .rposition(|&b| !is_identifier_byte(b) && !matches!(b, b'.' | b'#'))
            .map_or(0, |index| index + 1);
        &code[start..]
    }
}

// Type cast printing state (cursor-based), see `utils/typecast.rs`
impl Comments<'_> {
    /// Marks the given span as a type cast node.
    pub fn mark_as_type_cast_node(&mut self, node: &impl GetSpan) {
        self.type_cast_node_span = node.span();
        self.mark_type_cast_comment_as_handled();
    }

    /// Marks the last printed comment as handled: the `(` behind it is not an expression's, so it is no cast
    /// (`f /** @type {T} */ (a)`).
    pub fn mark_type_cast_comment_as_handled(&mut self) {
        self.last_handled_type_cast_comment = self.printed_count;
    }

    /// Checks if the most recently printed type cast comment has been handled.
    pub fn is_handled_type_cast_comment(&self) -> bool {
        self.printed_count == self.last_handled_type_cast_comment
    }

    /// Checks if the node is the one currently being formatted as a cast target
    /// (the read side of [`Comments::mark_as_type_cast_node`];
    /// not the source-based classification, see `classify_type_cast`).
    #[inline]
    pub fn is_marked_as_type_cast_node(&self, node: &impl GetSpan) -> bool {
        self.type_cast_node_span == node.span()
    }
}

// View-neutral scans over a comment slice the caller picked (cursor-based or position-based)
impl<'a> Comments<'a> {
    /// The non-empty run of comments after `pos` ([`Self::comment_run_after`])
    /// when the next non-whitespace byte after it is `)`.
    fn comment_run_before_closing_paren(
        &self,
        comments: &'a [Comment],
        pos: u32,
    ) -> Option<&'a [Comment]> {
        let run = self.comment_run_after(comments, pos);
        let end = run.last()?.span.end;
        self.source_text.next_non_whitespace_byte_is(end, b')').then_some(run)
    }

    /// The comments after `pos` still on its line, up to the one ending it (a prefix of `comments`, or empty)
    fn end_of_line_run<'c>(&self, comments: &'c [Comment], mut pos: u32) -> &'c [Comment] {
        for (index, comment) in comments.iter().enumerate() {
            if self.source_text.all_bytes_match(pos, comment.span.start, is_end_of_line_gap_byte) {
                if comment.is_line() || comment.followed_by_newline() {
                    return &comments[..=index];
                }
                pos = comment.span.end;
            } else {
                break;
            }
        }
        &[]
    }

    /// The run of comments after `pos` separated only by whitespace (a prefix of `comments`).
    fn comment_run_after(&self, comments: &'a [Comment], pos: u32) -> &'a [Comment] {
        let mut cursor = pos;
        let mut count = 0;
        for comment in comments {
            if comment.span.start < cursor
                || !self
                    .source_text
                    .all_bytes_match(cursor, comment.span.start, |b| b.is_ascii_whitespace())
            {
                break;
            }
            count += 1;
            cursor = comment.span.end;
        }
        &comments[..count]
    }

    /// [`Self::comment_run_before`] of printed comments and unprinted ones.
    fn all_comment_run_before(&self, pos: u32) -> &'a [Comment] {
        self.comment_run_before(self.all_comments_before(pos), pos)
    }

    /// The run of comments before `pos` separated only by whitespace (a suffix of `comments`).
    fn comment_run_before<'c>(&self, comments: &'c [Comment], mut pos: u32) -> &'c [Comment] {
        let count = comments
            .iter()
            .rev()
            .take_while(|comment| {
                let is_right_before =
                    self.source_text
                        .all_bytes_match(comment.span.end, pos, |b| b.is_ascii_whitespace());
                pos = comment.span.start;
                is_right_before
            })
            .count();
        &comments[comments.len() - count..]
    }
}

/// The bytes that may sit between a node's end and a comment still on its line
/// (`a = // c`, `key: // c`, `x, // c`).
fn is_end_of_line_gap_byte(byte: u8) -> bool {
    matches!(byte, b'\t' | b' ' | b'=' | b':' | b',')
}

/// Byte segments between `start` and `bound` lying outside the given comment spans:
/// one `(gap_start, gap_end)` pair per gap, ending with the tail segment up to `bound`.
/// The caller picks the view (cursor-based or position-based).
pub fn gap_segments<'c>(
    comments: impl IntoIterator<Item = &'c Comment> + 'c,
    start: u32,
    bound: u32,
) -> impl Iterator<Item = (u32, u32)> + 'c {
    let mut pos = start;
    comments
        .into_iter()
        .map(|comment| comment.span)
        .chain(std::iter::once(Span::empty(bound)))
        .filter_map(move |span| {
            // A comment ending exactly at `pos` lies before the range
            if span.start < pos {
                return None;
            }
            let segment = (pos, span.start);
            pos = span.end;
            Some(segment)
        })
}
