//! Assign source comments to AST nodes.
//!
//! Each comment is owned by the deepest node containing it, or by a child of that node next to it.
//! A child is next to the comment if only whitespace and comments are between them, or for the
//! preceding child, also a comma on the comment's line.
//!
//! * If both children are next to it, the comment trails the preceding child if it is on the same
//!   line as the end of that child or the comma after it, and a line break follows it before the
//!   following child. Otherwise it leads the following child.
//! * If only one is, the comment leads or trails that child.
//! * If neither is, the comment is dangling on the containing node.
//!
//! Annotation comments (`@__PURE__` and `#__NO_SIDE_EFFECTS__`) instead lead the call or function
//! they apply to.
//!
//! Leading comments in delimited lists, object property values, and computed member expressions
//! are assigned during parsing when their owner follows directly from the preceding delimiter.
//! These produce the same result as the general rules.
//!
//! Lists without separators (statements, class elements and switch cases) keep a
//! [`ListComments`]. When an element is complete, comments between the previous element and it
//! lead it or trail the previous element. Comments inside it which no nested node took are
//! assigned by walking the element. The walk only descends into children containing unassigned
//! comments. Checking whether there is any such comment is a single comparison with the number of
//! comments lexed, so elements without comments around them cost almost nothing.
//!
//! Some comments are left for the walk of the enclosing list element, or for a walk of Program
//! after parsing if there is none:
//!
//! * Comments before an element whose first token is before its span, e.g. decorators before
//!   `export`.
//! * Comments before an empty class element `;`, which is not a node.
//! * Comments lexed before a rewind.
//! * Annotation comments after a delimiter which were not applied to the following node, e.g.
//!   `f(a, /* @__PURE__ */ b)`. Applied annotations lead the node they apply to instead.
//! * Comments not inside any list element.
//!
//! A comment whose owner is [`NodeId::ROOT`] is unassigned until parsing finishes. Program is the
//! only node with that ID and is not complete until then.

mod walker;

use std::ops::Range;

use oxc_ast::{
    Comment, CommentContent, CommentPlacement,
    ast::{AssignmentTarget, ClassElement, Directive, Program, Statement, SwitchCase},
};
use oxc_ast_visit::Visit;
use oxc_span::{GetSpan, Span};
use oxc_syntax::node::{GetNodeId, NodeId};

use crate::{Kind, ParserConfig as Config, ParserImpl};

pub use walker::CommentAttacher;
use walker::{Walker, decorators_before, trailing_prefix_end};

/// Comment state before parsing nodes which are discarded without rewinding.
#[derive(Clone, Copy)]
pub struct CommentCheckpoint {
    prev_token_end: u32,
    token_start: u32,
    assigned_comments: u32,
}

/// Comment state of a list without separators: statements, class elements or switch cases.
pub struct ListComments {
    /// End of the previous element or opening token. Comments after it may trail that element
    /// or lead the next element.
    from: u32,
    /// Node ID of the previous element when `from` is its end and comments follow it.
    prev_id: Option<NodeId>,
    /// Number of unassigned comments outside the list (lexed before the list or left for the
    /// enclosing walk).
    outside: u32,
    /// Number of comments lexed before the next element, when comments preceded it.
    comments_before_next: u32,
}

impl<'a, C: Config> ParserImpl<'a, C> {
    #[inline]
    pub(crate) fn has_assigned_comments(&self) -> bool {
        let trivia = &self.lexer.trivia_builder;
        trivia.comments.len() != trivia.unassigned_comments as usize
    }

    #[inline]
    fn assigned_comments_count(&self) -> u32 {
        let trivia = &self.lexer.trivia_builder;
        #[expect(clippy::cast_possible_truncation, reason = "Comment counts fit within u32")]
        let len = trivia.comments.len() as u32;
        len - trivia.unassigned_comments
    }

    /// Number of comments lexed before the current token, minus the number assigned.
    #[inline]
    #[expect(clippy::cast_possible_truncation, reason = "Comment counts fit within u32 offsets")]
    fn unassigned_comments(&self) -> u32 {
        let trivia = &self.lexer.trivia_builder;
        let trailing_before_cur = if self.cur_token().follows_comment() {
            trivia.comments.len() as u32 - trivia.token_comments_start
        } else {
            0
        };
        trivia.unassigned_comments.wrapping_sub(trailing_before_cur)
    }

    /// Record comment state before parsing a list, which starts after the previous token.
    ///
    /// ```text
    /// /* outer */ function f() { /* inner */ g(); }
    ///                           ^ start of the body list
    ///                            <---------- first element
    /// outside counts earlier pending comments such as /* outer */.
    /// ```
    #[inline]
    pub(crate) fn start_list_comments(&self) -> ListComments {
        #[expect(clippy::cast_possible_truncation, reason = "Comment counts fit within u32")]
        let comments_len = self.lexer.trivia_builder.comments.len() as u32;
        ListComments {
            from: self.prev_token_end,
            prev_id: None,
            outside: self.unassigned_comments(),
            comments_before_next: comments_len,
        }
    }

    /// Synchronize a statement list's comment state after a rewind or resume.
    pub(crate) fn sync_statement_list_comments(
        &self,
        list: &mut ListComments,
        statements: &[Statement<'a>],
        directives: &[Directive<'a>],
    ) {
        let (from, prev_id) = match statements.last() {
            Some(stmt) => (stmt.span().end, Some(stmt.node_id())),
            None => match directives.last() {
                Some(dir) => (dir.span.end, Some(dir.node_id())),
                None => (0, None),
            },
        };
        #[expect(clippy::cast_possible_truncation, reason = "Comment counts fit within u32")]
        let comments_len = self.lexer.trivia_builder.comments.len() as u32;
        list.from = from;
        list.prev_id = prev_id;
        list.outside = self.unassigned_comments();
        list.comments_before_next = comments_len;
    }

    /// Assign comments preceding and inside a completed list element which are not owned by its
    /// nested statements or list elements. There is nothing to do when no new unassigned comments
    /// were lexed inside or after the element.
    ///
    /// ```text
    /// foo(); // x
    /// /* y */ bar();
    ///         ^^^^^^ completed element
    ///
    /// // x     -> Trailing on foo();
    /// /* y */  -> Leading on bar();
    /// ```
    #[inline]
    pub(crate) fn finish_list_element_comments<T: ListElement<'a>>(
        &mut self,
        element: &T,
        list: &mut ListComments,
    ) {
        if self.lexer.trivia_builder.unassigned_comments != list.outside {
            self.finish_list_element_comments_cold(element, list);
        }
    }

    #[cold]
    #[inline(never)]
    fn finish_list_element_comments_cold<T: ListElement<'a>>(
        &mut self,
        element: &T,
        list: &mut ListComments,
    ) {
        // Comments before the current token are after the element, and lead the next one.
        // Others are assigned once the element is complete, so the list has no unassigned
        // comments unless some precede or are inside this element.
        let trivia = &self.lexer.trivia_builder;
        let cur_follows_comment = self.cur_token().follows_comment();
        let comments_len = trivia.comments.len();
        let lexed =
            if cur_follows_comment { trivia.token_comments_start as usize } else { comments_len };
        debug_assert!(
            trivia.comments[lexed..comments_len].iter().all(|c| c.node_id.get().is_none())
        );
        let pending = self.unassigned_comments().wrapping_sub(list.outside) as usize;
        let span = element.span_in(self.row_context());
        let node_id = element.node_id_in(self.row_context());

        if pending != 0 {
            let from = list.from;
            let sibling = list.prev_id;
            let comments_before = list.comments_before_next as usize;
            let comments = &self.lexer.trivia_builder.comments;
            // Usually all pending comments are the comments immediately before this element (even
            // when this element contains comments that were already assigned during parsing).
            let end = comments_before;
            if let Some(start) = end.checked_sub(pending)
                && end <= lexed
                && comments[end - 1].span.start < span.start
                && comments[start].span.start >= from
                && (start == 0 || comments[start - 1].span.start < from)
                && !element.starts_before_span()
                && comments[start..end].iter().all(|comment| comment.node_id.get().is_none())
            {
                debug_assert!(comments[end..lexed].iter().all(|c| c.node_id.get().is_some()));
                let trivia = &mut self.lexer.trivia_builder;
                assign_between_range(&mut trivia.comments, start..end, sibling, node_id);
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "Comment counts fit within u32"
                )]
                {
                    trivia.unassigned_comments -= pending as u32;
                }
            } else {
                self.attach_list_element_comments(element, list, lexed, pending);
            }
        }

        // Record this element for comments between it and the next element.
        list.from = span.end;
        list.prev_id = if cur_follows_comment { Some(node_id) } else { None };
        #[expect(clippy::cast_possible_truncation, reason = "Comment counts fit within u32")]
        {
            list.comments_before_next = self.lexer.trivia_builder.comments.len() as u32;
        }
    }

    /// Assign `pending` comments before and inside a list element, which may be followed by
    /// comments lexed before a rewind. The comments lexed before the element precede its span,
    /// except comments among decorators before the span, and all of them for the dummy element
    /// after a fatal error.
    #[cold]
    #[inline(never)]
    fn attach_list_element_comments<T: ListElement<'a>>(
        &mut self,
        element: &T,
        list: &mut ListComments,
        lexed: usize,
        pending: usize,
    ) {
        let span = element.span_in(self.row_context());
        let node_id = element.node_id_in(self.row_context());
        let from = list.from;
        let sibling = list.prev_id;
        let comments_before = list.comments_before_next as usize;
        let comments = &self.lexer.trivia_builder.comments;
        let mut inside_end = lexed;
        while inside_end > 0 && comments[inside_end - 1].span.start >= span.end {
            inside_end -= 1;
        }
        let mut inside_start = inside_end;
        while inside_start > 0 && comments[inside_start - 1].span.start >= span.start {
            inside_start -= 1;
        }
        let mut leading_start = inside_start;
        while leading_start > 0 && comments[leading_start - 1].span.start >= from {
            leading_start -= 1;
        }
        let unassigned_leading = comments[leading_start..inside_start]
            .iter()
            .filter(|comment| comment.node_id.get().is_none())
            .count();
        if element.starts_before_span() || inside_start > comments_before {
            // Comments before decorators preceding the span are assigned by walking the enclosing
            // node. Count them as outside so following elements stay on the fast path.
            #[expect(clippy::cast_possible_truncation, reason = "Comment counts fit within u32")]
            {
                list.outside = list.outside.wrapping_add(unassigned_leading as u32);
            }
        } else if unassigned_leading > 0 {
            let trivia = &mut self.lexer.trivia_builder;
            let assigned = assign_between_range(
                &mut trivia.comments,
                leading_start..inside_start,
                sibling,
                node_id,
            );
            #[expect(clippy::cast_possible_truncation, reason = "Comment counts fit within u32")]
            {
                trivia.unassigned_comments -= assigned as u32;
            }
        }
        // If any other pending comments remain, they are inside the element.
        if inside_start < inside_end && (pending != unassigned_leading || inside_end != lexed) {
            self.walk_comments(inside_start..inside_end, |walker| element.visit(walker));
        }
    }

    /// Assign an unassigned comment.
    fn assign_comment(&mut self, index: usize, node_id: NodeId, placement: CommentPlacement) {
        let trivia = &mut self.lexer.trivia_builder;
        let comment = &mut trivia.comments[index];
        debug_assert_eq!(comment.node_id.get(), None);
        comment.node_id.set(Some(node_id));
        comment.placement = placement;
        trivia.unassigned_comments -= 1;
    }

    /// Assign the unassigned comments in `range` by walking the node `visit` visits, which
    /// contains them.
    #[cold]
    #[inline(never)]
    fn walk_comments(&mut self, range: Range<usize>, visit: impl FnOnce(&mut Walker<'_, 'a>)) {
        let trivia = &mut self.lexer.trivia_builder;
        let assigned = self.comment_attacher.walk(
            &mut trivia.comments,
            range,
            self.source_text,
            !self.options.preserve_parens,
            oxc_allocator::GetAllocator::allocator(&self.ast).row_context(),
            visit,
        );
        trivia.unassigned_comments -= assigned;
    }

    /// Assign comments between the last element of a list and the current token, a separator or
    /// closing token `expected`, as trailing on that element. The token is checked first, as it
    /// rarely follows a comment and this runs for every list.
    ///
    /// ```text
    /// f(a /* c */, b)            f(a /* c */)
    ///   ^        ^                 ^        ^
    ///   last     current token     last     current token
    /// ```
    ///
    /// In both cases `/* c */` trails `a`. In `f(a, /* c */)`, the previous token at `)`
    /// is the comma, so `a` no longer ends at `prev_token_end` and this helper skips the gap.
    #[inline]
    pub(crate) fn attach_comments_after_last<T: GetSpan + GetNodeId>(
        &mut self,
        list: &[T],
        expected: Kind,
    ) {
        if self.cur_token().follows_comment() {
            self.attach_comments_after_last_cold(list, expected);
        }
    }

    #[cold]
    #[inline(never)]
    fn attach_comments_after_last_cold<T: GetSpan + GetNodeId>(
        &mut self,
        list: &[T],
        expected: Kind,
    ) {
        if self.at(expected)
            && let Some(last) = list.last()
            && last.span_in(self.row_context()).end == self.prev_token_end
        {
            let start = self.lexer.trivia_builder.token_comments_start as usize;
            let end = self.lexer.trivia_builder.comments.len();
            debug_assert_eq!(start, self.leading_comments_start() as usize);
            self.assign_comments(
                start..end,
                last.node_id_in(self.row_context()),
                CommentPlacement::Trailing,
            );
        }
    }

    /// Cover grammar drops all the parentheses in `(/* a */ (x) /* b */) /* c */ = y`.
    /// The operator is still the current token, so every comment after the target trails it.
    #[cold]
    pub(crate) fn attach_parenthesized_target_comments(
        &mut self,
        start: u32,
        target: &AssignmentTarget<'_>,
    ) {
        let span = target.span_in(self.row_context());
        let comments = &self.lexer.trivia_builder.comments;
        let first = comments.partition_point(|c| c.span.start < start);
        let leading_end = first + comments[first..].partition_point(|c| c.span.end <= span.start);
        let trailing =
            leading_end + comments[leading_end..].partition_point(|c| c.span.start < span.end);
        let end = comments.len();
        self.assign_comments(
            first..leading_end,
            target.node_id_in(self.row_context()),
            CommentPlacement::Leading,
        );
        self.assign_comments(
            trailing..end,
            target.node_id_in(self.row_context()),
            CommentPlacement::Trailing,
        );
    }

    fn assign_comments(
        &mut self,
        range: Range<usize>,
        node_id: NodeId,
        placement: CommentPlacement,
    ) {
        for index in range {
            if self.lexer.trivia_builder.comments[index].node_id.get().is_none() {
                self.assign_comment(index, node_id, placement);
            }
        }
    }

    /// Parse a node which follows a token without a node of its own, such as an opening bracket
    /// or a separator. Comments after that token lead the node.
    ///
    /// ```text
    /// f(/* x */ g(a))
    ///   |       ^   ^
    ///   |       g   end of g(a)
    ///   save gap -> parse g(a) -> attach /* x */ to the completed call
    /// ```
    #[expect(clippy::inline_always)]
    #[inline(always)]
    pub(crate) fn parse_after_delimiter<T: GetSpan + GetNodeId>(
        &mut self,
        parse: impl FnOnce(&mut Self) -> T,
    ) -> T {
        if self.cur_token().follows_comment() {
            self.parse_after_delimiter_cold(parse)
        } else {
            parse(self)
        }
    }

    #[cold]
    #[inline(never)]
    fn parse_after_delimiter_cold<T: GetSpan + GetNodeId>(
        &mut self,
        parse: impl FnOnce(&mut Self) -> T,
    ) -> T {
        let start = self.lexer.trivia_builder.token_comments_start as usize;
        let end = self.lexer.trivia_builder.comments.len();
        debug_assert_eq!(start, self.leading_comments_start() as usize);
        self.parse_with_leading_comments(start..end, parse)
    }

    /// Parse an element in a delimited list when comments precede the current token.
    ///
    /// Comments after the opening delimiter all lead the element. Comments after a separator may
    /// begin with a same-line trailing prefix that belongs to the preceding element, which is
    /// left unassigned for the enclosing walk.
    #[cold]
    #[inline(never)]
    pub(crate) fn parse_delimited_list_element_with_comments<T: GetSpan + GetNodeId>(
        &mut self,
        parse: impl FnOnce(&mut Self) -> T,
        opening_end: u32,
    ) -> T {
        let trivia = &self.lexer.trivia_builder;
        let mut start = trivia.token_comments_start as usize;
        let end = trivia.comments.len();
        debug_assert_eq!(start, self.leading_comments_start() as usize);
        if self.prev_token_end != opening_end {
            start = trailing_prefix_end(&trivia.comments, start..end);
        }
        self.parse_with_leading_comments(start..end, parse)
    }

    #[inline]
    fn parse_with_leading_comments<T: GetSpan + GetNodeId>(
        &mut self,
        range: Range<usize>,
        parse: impl FnOnce(&mut Self) -> T,
    ) -> T {
        let to = self.cur_token().start();
        let node = parse(self);
        if !range.is_empty() {
            self.assign_delimited_leading_comments(
                range,
                to,
                node.span_in(self.row_context()),
                node.node_id_in(self.row_context()),
            );
        }
        node
    }

    fn assign_delimited_leading_comments(
        &mut self,
        range: Range<usize>,
        to: u32,
        span: Span,
        node_id: NodeId,
    ) {
        // The node does not own the comments if they are inside it, e.g. `(/* c */ a)` without
        // parenthesized expressions, or if parsing failed without consuming the token at `to`.
        if span.start == to && self.cur_token().start() != to {
            for index in range {
                let comment = &self.lexer.trivia_builder.comments[index];
                if comment.node_id.get().is_none() && !is_unapplied_annotation(comment) {
                    self.assign_comment(index, node_id, CommentPlacement::Leading);
                }
            }
        }
    }

    /// Index of the first comment between the previous token and the current token.
    #[expect(clippy::cast_possible_truncation, reason = "Comment counts fit within u32 offsets")]
    fn leading_comments_start(&self) -> u32 {
        let comments = &self.lexer.trivia_builder.comments;
        let mut start = comments.len();
        while start > 0 && comments[start - 1].span.start >= self.prev_token_end {
            start -= 1;
        }
        start as u32
    }

    /// Unassign comments in source which is parsed again, or whose nodes are discarded.
    ///
    /// ```text
    /// await /x/u; f(/* @__PURE__ */ g()); import 'z';
    /// |__________________________________|
    ///  parsed again as a module, after `import` is found
    ///
    /// /* @__PURE__ */: owner g() from the first parse -> ROOT (pending) -> assigned again
    /// ```
    #[inline]
    pub(crate) fn unassign_comments(&mut self, span: Span) {
        if self.has_assigned_comments() {
            self.unassign_comments_in(span, false);
        }
    }

    /// Unassign comments in a node which is discarded, except applied annotation comments, when
    /// the calls and functions which own them are kept.
    ///
    /// ```text
    /// ({ a = /* @__PURE__ */ f() } = obj)
    ///        |               |
    ///        annotation      call survives conversion to a target
    ///
    /// applied annotation -> keeps the call ID
    /// ordinary assigned comment in the converted span -> ROOT (pending)
    /// ```
    #[inline]
    pub(crate) fn unassign_comments_keeping_annotations(&mut self, span: Span) {
        if self.has_assigned_comments() {
            self.unassign_comments_in(span, true);
        }
    }

    #[cold]
    #[inline(never)]
    fn unassign_comments_in(&mut self, span: Span, keep_annotations: bool) {
        let trivia = &mut self.lexer.trivia_builder;
        let start = trivia.comments.partition_point(|comment| comment.span.start < span.start);
        for comment in &mut trivia.comments[start..] {
            if comment.span.start >= span.end {
                break;
            }
            if comment.node_id.get().is_some()
                && !(keep_annotations && (comment.is_pure() || comment.is_no_side_effects()))
            {
                comment.node_id.set(None);
                trivia.unassigned_comments += 1;
            }
        }
    }

    /// Unassign comments assigned after a checkpoint, whose owners may be discarded.
    /// `prev_token_end` and `token_start` are the end of the previous token and the start of the
    /// current token at the checkpoint.
    ///
    /// Nodes completed after the checkpoint start at or after `token_start`, so they own comments
    /// after `prev_token_end` as leading or dangling comments. Comments between the tokens which
    /// trail a node were assigned before the checkpoint.
    ///
    /// ```text
    /// previous token end     checkpoint token start
    ///                   | gap |-------------------- reparsed region
    /// trailing in gap   -> keep its earlier owner
    /// leading in gap    -> release owner
    /// assigned in reparsed region -> release owner
    /// ```
    #[cold]
    #[inline(never)]
    pub(crate) fn rewind_comments(&mut self, prev_token_end: u32, token_start: u32) {
        let trivia = &mut self.lexer.trivia_builder;
        for comment in trivia
            .comments
            .iter_mut()
            .rev()
            .take_while(|comment| comment.span.start >= prev_token_end)
        {
            if comment.node_id.get().is_some()
                && (comment.span.start >= token_start
                    || comment.placement != CommentPlacement::Trailing)
            {
                comment.node_id.set(None);
                trivia.unassigned_comments += 1;
            }
        }
    }

    pub(crate) fn comment_checkpoint(&self) -> CommentCheckpoint {
        CommentCheckpoint {
            prev_token_end: self.prev_token_end,
            token_start: self.cur_token().start(),
            assigned_comments: self.assigned_comments_count(),
        }
    }

    /// Unassign comments owned by nodes parsed after `checkpoint`, which are discarded, as when
    /// rewinding to it.
    ///
    /// ```text
    /// interface I extends a, /* @__PURE__ */ f() {}
    ///                       ^                ^^^
    ///                       checkpoint       invalid heritage, discarded
    /// /* @__PURE__ */ -> None (pending) -> eligible for the enclosing walk
    /// ```
    pub(crate) fn discard_comments(&mut self, checkpoint: CommentCheckpoint) {
        if self.assigned_comments_count() != checkpoint.assigned_comments {
            self.rewind_comments(checkpoint.prev_token_end, checkpoint.token_start);
        }
    }

    /// Restore the comment state before the current token, after resuming parsing at it with the
    /// comments before it last, maybe at other indices. Only parsing from the token assigns them.
    pub(crate) fn resume_comments(&mut self) {
        self.lexer.trivia_builder.token_comments_start = self.leading_comments_start();
        self.unassign_comments(Span::new(self.prev_token_end, u32::MAX));
    }

    /// Assign comments to the node an annotation applies to.
    ///
    /// ```text
    /// f(a, /* @__PURE__ */
    ///      g())
    ///      ^^^
    ///      call receiving the annotation
    /// /* @__PURE__ */ -> Leading on g()
    /// ```
    pub(crate) fn attach_annotation_comments(&mut self, start: u32, end: u32, node_id: NodeId) {
        for index in start as usize..end as usize {
            let comment = &self.lexer.trivia_builder.comments[index];
            if matches!(comment.content, CommentContent::Pure | CommentContent::NoSideEffects)
                && comment.node_id.get().is_none()
            {
                self.assign_comment(index, node_id, CommentPlacement::Leading);
            }
        }
    }

    /// Unassign comments in initializers of `CoverInitializedName`s which were not converted to
    /// assignment targets. These are syntax errors, and the initializers are discarded.
    #[cold]
    #[inline(never)]
    fn unassign_cover_initialized_name_comments(&mut self) {
        for expr in std::mem::take(&mut self.state.cover_initialized_name).into_values() {
            self.unassign_comments(expr.span);
        }
    }

    /// Assign the remaining comments by walking Program.
    ///
    /// ```text
    /// source: /* only */       assigned = 0, lexed = 1
    ///               |
    ///               v
    ///           walk Program -> Dangling on Program
    /// ```
    pub(crate) fn attach_remaining_comments(&mut self, program: &Program<'a>) {
        if !self.state.cover_initialized_name.is_empty() {
            self.unassign_cover_initialized_name_comments();
        }
        if self.lexer.trivia_builder.unassigned_comments != 0 {
            let len = self.lexer.trivia_builder.comments.len();
            self.walk_comments(0..len, |walker| walker.visit_program(program));
        }
    }
}

/// Assign every comment to Program after the parsed AST has been discarded.
///
/// ```text
/// foo(/* x */               fatal parse error
///     |                     parsed tree discarded
///     +-------------------> Dangling on the replacement Program
/// ```
pub fn attach_comments_to_program(comments: &mut [Comment]) {
    for comment in comments {
        comment.node_id.set(Some(NodeId::ROOT));
        comment.placement = CommentPlacement::Dangling;
    }
}

/// Whether the comment is an annotation which has not been applied. Annotations are assigned when
/// they are applied to the following node, and by a walk if they are not.
fn is_unapplied_annotation(comment: &Comment) -> bool {
    matches!(
        comment.content,
        CommentContent::PureNotApplied | CommentContent::NoSideEffectsNotApplied
    )
}

/// Assign all unassigned comments in `range` between a list element with ID `sibling` and one
/// with ID `node_id`. Returns the number of comments assigned.
fn assign_between_range(
    comments: &mut [Comment],
    range: Range<usize>,
    sibling: Option<NodeId>,
    node_id: NodeId,
) -> usize {
    let trailing_end = match sibling {
        Some(_) => trailing_prefix_end(comments, range.clone()),
        None => range.start,
    };
    let mut assigned = 0;
    if let Some(sibling) = sibling {
        for comment in &mut comments[range.start..trailing_end] {
            if comment.node_id.get().is_none() {
                comment.node_id.set(Some(sibling));
                comment.placement = CommentPlacement::Trailing;
                assigned += 1;
            }
        }
    }
    for comment in &mut comments[trailing_end..range.end] {
        if comment.node_id.get().is_none() {
            comment.node_id.set(Some(node_id));
            comment.placement = CommentPlacement::Leading;
            assigned += 1;
        }
    }
    assigned
}

/// A node in a list without separators, which owns the comments before it.
pub trait ListElement<'a>: GetSpan + GetNodeId {
    /// Visit the node with a walker.
    ///
    /// ```text
    /// completed list element       walker entry point
    /// Statement       -----------> visit_statement
    /// ClassElement    -----------> visit_class_element
    /// SwitchCase      -----------> visit_switch_case
    /// ```
    fn visit(&self, walker: &mut Walker<'_, 'a>);

    /// Whether the node's first token is before its span, so comments before it are not next to
    /// it.
    ///
    /// ```text
    /// /* doc */ @dec export class C {}
    ///           ^    ^
    ///           |    start of the export statement span
    ///           first decorator -> starts_before_span() is true
    /// ```
    fn starts_before_span(&self) -> bool {
        false
    }
}

impl<'a> ListElement<'a> for Statement<'a> {
    fn visit(&self, walker: &mut Walker<'_, 'a>) {
        walker.visit_statement(self);
    }

    /// Decorators can precede `export`, e.g. `@dec export class C {}`.
    fn starts_before_span(&self) -> bool {
        !decorators_before(self).is_empty()
    }
}

impl<'a> ListElement<'a> for Directive<'a> {
    fn visit(&self, walker: &mut Walker<'_, 'a>) {
        walker.visit_directive(self);
    }
}

impl<'a> ListElement<'a> for ClassElement<'a> {
    fn visit(&self, walker: &mut Walker<'_, 'a>) {
        walker.visit_class_element(self);
    }
}

impl<'a> ListElement<'a> for oxc_allocator::ArenaRow<'a, SwitchCase<'a>> {
    fn visit(&self, walker: &mut Walker<'_, 'a>) {
        walker.visit_switch_case(self);
    }
}
