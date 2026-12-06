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
//! they apply to. They are assigned while parsing, when they are applied, and unassigned if that
//! node is discarded, as when the parser rewinds.
//!
//! The other comments are assigned by walking Program after parsing. The walk only descends into
//! children containing unassigned comments.
//!
//! A comment whose owner is [`NodeId::ROOT`] is unassigned until parsing finishes. Program is the
//! only node with that ID and is not complete until then.

mod walker;

use std::ops::Range;

use oxc_ast::{Comment, CommentContent, CommentPlacement, ast::Program};
use oxc_ast_visit::Visit;
use oxc_span::Span;
use oxc_syntax::node::NodeId;

use crate::{ParserConfig as Config, ParserImpl};

pub use walker::CommentAttacher;
use walker::Walker;

/// Comment state before parsing nodes which are discarded without rewinding.
#[derive(Clone, Copy)]
pub struct CommentCheckpoint {
    prev_token_end: u32,
    token_start: u32,
    assigned_comments: u32,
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

    /// Assign an unassigned comment.
    fn assign_comment(&mut self, index: usize, node_id: NodeId, placement: CommentPlacement) {
        let trivia = &mut self.lexer.trivia_builder;
        let comment = &mut trivia.comments[index];
        debug_assert_eq!(comment.node_id.get(), NodeId::ROOT);
        comment.node_id.set(node_id);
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
            visit,
        );
        trivia.unassigned_comments -= assigned;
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
            self.unassign_comments_cold(span);
        }
    }

    #[cold]
    #[inline(never)]
    fn unassign_comments_cold(&mut self, span: Span) {
        let trivia = &mut self.lexer.trivia_builder;
        let start = trivia.comments.partition_point(|comment| comment.span.start < span.start);
        for comment in &mut trivia.comments[start..] {
            if comment.span.start >= span.end {
                break;
            }
            if comment.node_id.get() != NodeId::ROOT {
                comment.node_id.set(NodeId::ROOT);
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
            if comment.node_id.get() != NodeId::ROOT
                && (comment.span.start >= token_start
                    || comment.placement != CommentPlacement::Trailing)
            {
                comment.node_id.set(NodeId::ROOT);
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
    /// /* @__PURE__ */ -> ROOT (pending) -> eligible for the enclosing walk
    /// ```
    pub(crate) fn discard_comments(&mut self, checkpoint: CommentCheckpoint) {
        if self.assigned_comments_count() != checkpoint.assigned_comments {
            self.rewind_comments(checkpoint.prev_token_end, checkpoint.token_start);
        }
    }

    /// Restore the comment state before the current token, after resuming parsing at it with the
    /// comments before it last, maybe at other indices. Only parsing from the token assigns them.
    pub(crate) fn resume_comments(&mut self) {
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
                && comment.node_id.get() == NodeId::ROOT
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
        comment.node_id.set(NodeId::ROOT);
        comment.placement = CommentPlacement::Dangling;
    }
}
