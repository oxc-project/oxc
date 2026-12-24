use oxc_ast::{
    Comment,
    ast::{Statement, TSType},
};
use oxc_formatter_core::Format;
use oxc_span::GetSpan;

use crate::{
    ast_nodes::{AstNode, AstNodeKind, AstNodes},
    format_args,
    formatter::{
        JsFormatContext, JsFormatter, JsFormatterExt as _,
        prelude::{
            empty_line, format_once, format_with, group, hard_line_break, indent,
            indent_if_group_breaks, line_suffix_boundary, soft_line_break_or_space,
            soft_line_indent_or_space, space,
        },
        trivia::{
            FormatCommentBeforeContent, FormatLeadingComments, FormatTrailingComments,
            end_line_of_waiting_comment, format_comment_text, write_line_comment_suffix,
        },
    },
    print::{
        semicolon::{
            right_edge_leaf_end, suppressed_statement_content_end,
            trailing_comments_to_move_behind_semicolon, write_suppressed_statement,
        },
        union_prints_itself,
    },
    utils::{
        format_node_without_trailing_comments::{
            FormatNodeWithoutTrailingComments, format_content_without_comments_after,
        },
        typecast::breaks_line,
        typescript::left_edge_type_start,
    },
    write,
};

/// The separator between a construct's head and its `{`-delimited body,
/// followed by the pending head-side comments, which stay OUTSIDE the braces (head-body comment policy):
/// a same-line comment follows the space,
/// a line comment then forces the `{` onto the next line via its own break,
/// and an own-line comment keeps its own line:
///
/// ```js
/// while (x) /* c */ {}
///
/// while (x) // c
/// {}
///
/// if (x)
/// // c
/// {
/// }
/// ```
///
/// The caller prints the body (or its `{`) right after;
/// when the head ends with a node, print it via `FormatNodeWithoutTrailingComments`,
/// so its generic trailing pass cannot claim a line comment first.
/// A pending `space()` a caller has already emitted is safe:
/// the printer coalesces consecutive spaces and drops them at a line start.
pub fn write_head_body_separator(body_start: u32, f: &mut JsFormatter<'_, '_>) {
    // One of the head (`class A implements B. // c` + break + `C {}`) ends its line
    end_line_of_waiting_comment(f);
    let comments = f.context().comments().comments_before(body_start);
    if comments.first().is_some_and(Comment::preceded_by_newline) {
        write!(f, hard_line_break());
    } else {
        write!(f, space());
    }
    f.context_mut().comments_mut().carry_suppression(comments, body_start);
    // A block one on the head's line joins the `{`, as with no break in the source
    if let Some((last, rest)) = comments.split_last()
        && last.is_block()
        && last.followed_by_newline()
        && !comments.iter().any(Comment::preceded_by_newline)
    {
        FormatLeadingComments::Comments(rest).fmt(f);
        write!(f, [FormatCommentBeforeContent::new(last), space()]);
    } else {
        FormatLeadingComments::Comments(comments).fmt(f);
    }
}

/// Writes `right` behind an operator already written, on a line of its own where it does not fit
/// or a line comment waits for the end of the operator's line.
pub fn write_fluid_right<'a>(
    right: &impl Format<'a, JsFormatContext<'a>>,
    group_name: &'static str,
    f: &mut JsFormatter<'_, 'a>,
) {
    let group_id = f.group_id(group_name);
    write!(
        f,
        [
            group(&indent(&soft_line_break_or_space())).with_group_id(Some(group_id)),
            line_suffix_boundary(),
            indent_if_group_breaks(right, group_id)
        ]
    );
}

/// Prints `node` with its generic trailing pass suppressed, then its trailing
/// comments bounded at the next `character` (a `:` clause colon, a head's `)`).
/// The caller prints that token next; comments past it are left pending
/// (they lead whatever follows). Without the bound, the generic pass would
/// claim an end-of-line comment and flush it past the following body's `{`.
///
/// Returns whether a claimed line comment is riding a `line_suffix`:
/// the caller must guarantee a line break RIGHT AFTER its token (write one, or already have one),
/// or the flush drags the comment past whatever else follows.
/// [`write_node_with_terminator`] wraps the token-plus-flush half.
#[must_use = "a riding line comment needs a line break right after the caller's token"]
pub fn write_node_with_trailing_comments_before<'a, T>(
    node: &T,
    character: u8,
    f: &mut JsFormatter<'_, 'a>,
) -> bool
where
    T: Format<'a, JsFormatContext<'a>> + GetSpan,
{
    FormatNodeWithoutTrailingComments(node).fmt(f);
    write_trailing_comments_before(node.span().end, character, f)
}

/// [`write_node_with_trailing_comments_before`] plus the terminator itself
/// and the flush break a riding line comment requires.
/// For an in-head terminator whose following content brings no break of its own
/// (a label's or a single-block case test's `:`).
pub fn write_node_with_terminator<'a, T>(
    node: &T,
    terminator: &'static str,
    f: &mut JsFormatter<'_, 'a>,
) where
    T: Format<'a, JsFormatContext<'a>> + GetSpan,
{
    let needs_flush = write_node_with_trailing_comments_before(node, terminator.as_bytes()[0], f);
    write!(f, terminator);
    if needs_flush {
        write!(f, hard_line_break());
    }
}

/// Writes a line break when the first comment leading the node at `start` is alone on its line.
/// `FormatLeadingComments` does so itself for a block comment,
/// while a line comment ends the current line, except where this is called.
///
/// Returns whether it did.
pub fn write_break_before_own_line_comment(start: u32, f: &mut JsFormatter<'_, '_>) -> bool {
    let is_own_line = f.comments().starts_with_comment_line(start);
    if is_own_line {
        write!(f, hard_line_break());
    }
    is_own_line
}

/// Writes a space and `right` behind an operator or a keyword already written (`is`, an import's `=`),
/// or, when a comment ending its line `leads` it, `right` indented, as behind an assignment's `=`:
/// ```ts
/// import a =
///   // c
///   b.c;
/// let d: // c
///   E;
/// ```
pub fn write_behind_operator<'a>(
    right: &impl Format<'a, JsFormatContext<'a>>,
    leads: bool,
    f: &mut JsFormatter<'_, 'a>,
) {
    if leads {
        // One on the operator's line stays on it
        let is_own_line =
            f.comments().unprinted_comments().first().is_none_or(Comment::preceded_by_newline);
        let separator = format_with(|f| {
            if is_own_line {
                write!(f, hard_line_break());
            } else {
                write!(f, space());
            }
        });
        write!(f, indent(&format_args!(separator, right)));
    } else {
        write!(f, [space(), right]);
    }
}

/// [`write_behind_operator`] for a type.
pub fn write_type_behind_operator<'a>(
    ty: &AstNode<'_, 'a, TSType<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    let leads = has_line_ending_comment_before_type(ty, f);
    write_behind_operator(ty, leads, f);
}

/// Whether a comment ending its line leads `ty` ([`write_behind_operator`]).
/// Not for a union: it breaks and indents itself.
pub fn has_line_ending_comment_before_type(ty: &TSType<'_>, f: &JsFormatter<'_, '_>) -> bool {
    let comments = f.comments();
    // The common case
    if !comments.has_comment_before(ty.span().end) {
        return false;
    }
    let start = left_edge_type_start(ty);
    // The break behind a block one on the operator's line is the layout's
    comments.has_line_or_own_line_comment(start)
        && !(union_prints_itself(ty, comments)
            // One of a single member (`| A`) prints as that
            && matches!(ty, TSType::TSUnionType(union) if union.types.len() > 1))
}

/// Formats a node, then [`write_comments_before_opener`] for the `opener` after it.
pub struct FormatBeforeOpener<'b, T>(pub &'b T, pub u8);

impl<'a, T> Format<'a, JsFormatContext<'a>> for FormatBeforeOpener<'_, T>
where
    T: Format<'a, JsFormatContext<'a>> + GetSpan,
{
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        FormatNodeWithoutTrailingComments(self.0).fmt(f);
        write_comments_before_opener(self.0.span().end, self.1, f);
    }
}

/// Prints the pending comments before `opener` on the preceding node's side:
/// the first byte of a call's `?.`, a `<`, `(`, `[` or `]`, a module's `from`, `with` or `assert`,
/// the same as before a `}`-to-keyword gap's keyword ([`write_comments_between_blocks`]).
pub fn write_comments_before_opener(start: u32, opener: u8, f: &mut JsFormatter<'_, '_>) {
    let comments = f.context().comments().comments_before_character(start, opener);
    write_comments_between_blocks(comments, f);

    // It targets the list behind the opener (`f /* prettier-ignore */ <A,B>()`, `function f /* prettier-ignore */ ( a ) {}`)
    if !comments.is_empty() {
        let opener_start = f.context().comments().position_after_character(start, opener) - 1;
        f.context_mut().comments_mut().carry_suppression(comments, opener_start);
    }
}

/// [`write_comments_before_opener`], then `tail` starting with that opener, which continues an expression:
/// behind a comment that ends its line, the rest is indented as a member on a line of its own is.
/// ```js
/// a // c
///   [b];
/// a // c
///   (b);
/// ```
pub fn write_tail_behind_opener_comments<'a>(
    start: u32,
    opener: u8,
    tail: &impl Format<'a, JsFormatContext<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    let breaks = f.comments().comments_before_character(start, opener).iter().any(breaks_line);
    let content = format_with(|f| {
        write_comments_before_opener(start, opener, f);
        write!(f, tail);
    });
    write_indented_if(breaks, &content, f);
}

/// Writes `content`, indented if `condition` holds.
pub fn write_indented_if<'a>(
    condition: bool,
    content: &impl Format<'a, JsFormatContext<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    if condition {
        write!(f, indent(content));
    } else {
        write!(f, content);
    }
}

/// The node-less half of [`write_node_with_trailing_comments_before`]:
/// prints the pending comments bounded at the next `character` as trailing comments
/// (e.g. an empty for-head slot's comments before its `;`),
/// with the same returned flush obligation.
#[must_use = "a riding line comment needs a line break right after the caller's token"]
pub fn write_trailing_comments_before(
    start: u32,
    character: u8,
    f: &mut JsFormatter<'_, '_>,
) -> bool {
    let comments = f.context().comments().comments_before_character(start, character);
    write_trailing_comments(comments, f)
}

/// [`write_trailing_comments_before`] for an already bounded run of pending `comments`
/// (e.g. an array hole's before its `,`).
///
/// Right after an opener (`(`, `[`) nothing precedes to trail, so every comment prints in place:
/// same-line block comments glue to it (`for (/* c */;;)`, `[/* c */, a]`),
/// and a same-line run ending in a line comment moves to its own line as a whole (the opener rule).
#[must_use = "a riding line comment needs a line break right after the caller's token"]
pub fn write_trailing_comments<'a>(comments: &'a [Comment], f: &mut JsFormatter<'_, 'a>) -> bool {
    let Some(first) = comments.first() else { return false };
    let same_line_count =
        comments.iter().take_while(|comment| !comment.preceded_by_newline()).count();
    let after_opener =
        matches!(f.source_text().previous_non_whitespace_byte(first.span.start), Some(b'(' | b'['));
    let (same_line, in_place) = if after_opener {
        if comments[..same_line_count].last().is_some_and(Comment::is_line) {
            write!(f, hard_line_break());
        }
        (&[][..], comments)
    } else {
        comments.split_at(same_line_count)
    };

    FormatTrailingComments::Comments(same_line).fmt(f);
    // Own-line comments print in place, never via `line_suffix`:
    // deferred, they would escape past the caller's token (and whatever follows before the flush).
    // The hard break both flushes a pending same-line line comment and expands the enclosing group,
    // as FORMATTER_POLICY's best-effort "comment position kept" applied here requires;
    // the caller's token follows a block comment directly (`/* c */;`),
    // the stable form its own broken output re-parses to.
    for (index, comment) in in_place.iter().enumerate() {
        if !comment.preceded_by_newline() {
            // Glued to the opener, or continuing the previous comment's line (`/* a */ // b`)
            if index > 0 {
                write!(f, space());
            }
        } else if f.lines_before(comment.span) > 1 {
            write!(f, empty_line());
        } else {
            write!(f, hard_line_break());
        }
        write!(f, FormatCommentBeforeContent::new(comment));
    }
    // The in-place loop's breaks have already flushed a pending same-line line comment
    in_place.is_empty() && same_line.last().is_some_and(Comment::is_line)
}

/// Comments between a block's `}` and a following keyword (`else`/`catch`/`finally`)
/// keep their positions: the same-line prefix trails the previous block,
/// own-line comments keep their own lines (ending with their own break or space).
///
/// A same-line line comment rides a `line_suffix` and flushes at the emitted
/// hard break — NEVER at a `line_suffix_boundary`, whose presence would
/// poison the preceding group's fits measurement and expand content that fits.
///
/// Returns whether the caller still has to write its default separator
/// before the keyword (`false` when the comments ended with their own).
pub fn write_comments_between_blocks<'a>(
    comments: &'a [Comment],
    f: &mut JsFormatter<'_, 'a>,
) -> bool {
    let same_line_count =
        comments.iter().take_while(|comment| !comment.preceded_by_newline()).count();
    let (same_line, own_line) = comments.split_at(same_line_count);

    if !same_line.is_empty() {
        FormatTrailingComments::Comments(same_line).fmt(f);
    }
    if let Some(first) = own_line.first() {
        // Flushes a pending same-line line comment, then starts the own-line run
        write!(f, hard_line_break());
        if f.lines_before(first.span) > 1 {
            write!(f, empty_line());
        }
        FormatLeadingComments::Comments(own_line).fmt(f);
        false
    } else if same_line.iter().any(Comment::is_line) {
        // One behind it is behind a dropped `)` in the source (`(a // c` + break + `) /* d */ (b)`)
        write!(f, hard_line_break());
        false
    } else {
        true
    }
}

pub struct FormatStatementBody<'a, 'b> {
    body: &'b AstNode<'b, 'a, Statement<'a>>,
    force_space: bool,
}

impl<'a, 'b> FormatStatementBody<'a, 'b> {
    pub fn new(body: &'b AstNode<'b, 'a, Statement<'a>>) -> Self {
        Self { body, force_space: false }
    }

    /// Prevents that the consequent is formatted on its own line and indented by one level and
    /// instead gets separated by a space.
    pub fn with_forced_space(mut self, forced: bool) -> Self {
        self.force_space = forced;
        self
    }
}

impl<'a> FormatStatementBody<'a, '_> {
    /// The body's same-line comments ending with a line one, when its `;` or a dropped `)` is on a later line:
    /// ```js
    /// if (a) b() // c
    /// ;[d].e()
    /// ```
    /// It rides behind the `;` without breaking the head's group:
    /// on the next pass it is behind the whole statement, which prints it.
    /// Not before a do-while's `while`: the comment ends the body's line there.
    ///
    /// Returns the body's content end, the comments before the line one, and the line one.
    fn riding_line_comment(
        &self,
        f: &JsFormatter<'_, 'a>,
    ) -> Option<(u32, &'a [Comment], &'a Comment)> {
        let body_span = self.body.span();
        if matches!(self.body.parent(), AstNodes::DoWhileStatement(_))
            || !f.comments().has_comment_before(body_span.end)
            || f.comments().is_span_suppressed(body_span)
        {
            return None;
        }
        let content_end = match self.body.as_kind() {
            AstNodeKind::ExpressionStatement(statement) => {
                right_edge_leaf_end(&statement.expression(), f)
            }
            AstNodeKind::VariableDeclaration(declaration) => {
                let declarator = declaration.declarations().last()?;
                declarator.init().map_or(declarator.span.end, |init| right_edge_leaf_end(&init, f))
            }
            AstNodeKind::BreakStatement(_)
            | AstNodeKind::ContinueStatement(_)
            | AstNodeKind::DebuggerStatement(_) => {
                suppressed_statement_content_end(self.body.as_ref(), f)?
            }
            _ => return None,
        };
        let mut comments =
            trailing_comments_to_move_behind_semicolon(f, content_end, body_span.end)?;
        if comments.is_empty() {
            // Behind the dropped parens (`(b) // c`)
            let parens_end = f.comments().end_including_source_parens(content_end, body_span.end);
            comments = f.context().comments().end_of_line_comments_after(parens_end);
        }
        if comments.iter().any(|comment| f.comments().is_suppression_comment(comment)) {
            return None;
        }
        let (line_comment, comments) = comments.split_last()?;
        line_comment.is_line().then_some((content_end, comments, line_comment))
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatStatementBody<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let kind = self.body.as_kind();
        if let AstNodeKind::EmptyStatement(empty) = &kind {
            // The `;` IS the body (content), so the head-body separator applies before it too;
            // without comments no separator is written (`while (x);`).
            if f.context().comments().has_comment_before(empty.span.start) {
                write_head_body_separator(empty.span.start, f);
            }
            write!(f, empty);
        } else if let AstNodeKind::BlockStatement(block) = &kind {
            write_head_body_separator(block.span().start, f);
            write!(f, [block]);
        } else if self.force_space {
            write!(f, [space(), self.body]);
        } else if let Some((content_end, comments, line_comment)) = self.riding_line_comment(f) {
            let content = soft_line_indent_or_space(self.body);
            format_content_without_comments_after(&content, content_end, f);
            write!(f, FormatTrailingComments::Comments(comments));
            f.context_mut().comments_mut().increment_printed_count(line_comment);
            let line_comment = format_with(|f| {
                write!(f, [space(), format_comment_text(line_comment)]);
            });
            write_line_comment_suffix(&line_comment, comments.is_empty(), f);
        } else {
            write!(
                f,
                [soft_line_indent_or_space(&format_once(|f| {
                    // Only live for a suppressed `if` consequent (`stuff() // oxfmt-ignore` before `else`):
                    // print it verbatim, then flush its end-of-line comments.
                    // Otherwise the `IfStatement` wrapper has hidden everything past the consequent already,
                    // and this reduces to the `else` arm.
                    let body_span = self.body.span();
                    let is_consequent_of_if_statement_parent = matches!(
                        self.body.parent(),
                        AstNodes::IfStatement(if_stmt)
                        if if_stmt.consequent.span() == body_span && if_stmt.alternate.is_some()
                    );
                    if is_consequent_of_if_statement_parent {
                        // A suppressed consequent still hands its terminator to the formatter
                        if !write_suppressed_statement(self.body, f) {
                            write!(f, FormatNodeWithoutTrailingComments(self.body));
                        }
                        let comments =
                            f.context().comments().end_of_line_comments_after(body_span.end);
                        FormatTrailingComments::Comments(comments).fmt(f);
                    } else {
                        write!(f, self.body);
                    }
                }))]
            );
        }
    }
}
