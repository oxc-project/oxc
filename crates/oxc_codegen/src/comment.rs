use std::borrow::Cow;

use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;

use oxc_ast::{
    Comment, CommentContent, CommentKind, CommentPlacement,
    ast::{Expression, Program, Statement},
};
use oxc_syntax::line_terminator::LineTerminatorSplitter;
use oxc_syntax::node::NodeId;

use crate::{Codegen, CodegenOptions, CommentOptions, LegalComment};

type CommentList = SmallVec<[Comment; 1]>;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Slot {
    Leading,
    Trailing,
    Dangling,
    Annotation,
}

impl Slot {
    const fn mask(self) -> u8 {
        1 << self as u8
    }
}

#[derive(Default)]
pub struct Comments {
    groups: FxHashMap<(NodeId, Slot), CommentList>,
    slots: Vec<u8>,
    available_slots: u8,
    has_property_key_annotations: bool,
    /// Kept separately because a call can also carry a pure annotation.
    no_inline: FxHashMap<u32, Comment>,
}

/// Whether [`Codegen::print_comments`] breaks the line between two adjacent comments.
fn breaks_line_between(prev: &Comment, comment: &Comment) -> bool {
    breaks_line_after(prev) || comment.preceded_by_newline() || comment.is_legal()
}

/// Whether [`Codegen::print_comments`] breaks the line after a group ending with `last`.
fn breaks_line_after(last: &Comment) -> bool {
    last.is_line() || last.followed_by_newline()
}

fn would_strand_comments(comments: &[Comment]) -> bool {
    // The comments before the first line break.
    let first_line =
        match comments.windows(2).position(|pair| breaks_line_between(&pair[0], &pair[1])) {
            Some(i) => &comments[..=i],
            None if comments.last().is_some_and(breaks_line_after) => comments,
            None => return false,
        };
    first_line.iter().any(|comment| !comment.is_property_key_annotation())
}

/// A `pife`-marked arrow or function expression prints its leading comments
/// inside its own `(` wrap, so operand emission sites must not consume them.
pub fn is_pife_function(expression: &Expression<'_>) -> bool {
    match expression {
        Expression::ArrowFunctionExpression(arrow) => arrow.pife,
        Expression::FunctionExpression(function) => function.pife,
        _ => false,
    }
}

#[derive(Clone, Copy)]
pub enum AnnotationKind {
    Pure,
    NoSideEffects,
}

impl AnnotationKind {
    /// Canonical literal to emit when no verbatim source is available.
    /// `newline_after = true` is used at statement-level emission sites
    /// (function declarations, exports), `false` at inline emission sites
    /// (call / new / function expressions).
    #[inline]
    fn canonical(self, newline_after: bool) -> &'static str {
        match (self, newline_after) {
            (Self::Pure, false) => "/* @__PURE__ */ ",
            (Self::Pure, true) => "/* @__PURE__ */\n",
            (Self::NoSideEffects, false) => "/* @__NO_SIDE_EFFECTS__ */ ",
            (Self::NoSideEffects, true) => "/* @__NO_SIDE_EFFECTS__ */\n",
        }
    }
}

impl Comments {
    pub(super) fn build(&mut self, program: &Program<'_>, options: &CodegenOptions) {
        let comments = &program.comments;
        if comments.is_empty() || options.comments == CommentOptions::disabled() {
            return;
        }
        for comment in comments {
            if comment.is_no_inline_annotation() {
                if options.print_annotation_comment() {
                    self.no_inline.insert(comment.attached_to, comment.clone());
                }
                continue;
            }

            let keep = if comment.is_legal() {
                options.print_legal_comment()
            } else if comment.is_jsdoc() {
                options.print_jsdoc_comment()
            } else if comment.is_annotation() {
                options.print_annotation_comment()
            } else {
                options.print_normal_comment()
            };
            if !keep {
                continue;
            }
            let (owner, slot) = if comment.content == CommentContent::CoverageIgnoreFile {
                (NodeId::ROOT, Slot::Leading)
            } else if let Some(owner) = comment.node_id.get() {
                let slot = match comment.content {
                    CommentContent::PureNotApplied | CommentContent::NoSideEffectsNotApplied => {
                        continue;
                    }
                    CommentContent::Pure | CommentContent::NoSideEffects => Slot::Annotation,
                    _ => match comment.placement {
                        CommentPlacement::Leading => Slot::Leading,
                        CommentPlacement::Trailing => Slot::Trailing,
                        CommentPlacement::Dangling => Slot::Dangling,
                    },
                };
                (owner, slot)
            } else if comment.is_legal() {
                (NodeId::ROOT, Slot::Trailing)
            } else {
                continue;
            };
            if self.groups.is_empty() {
                self.groups.reserve(comments.len());
                self.slots.resize(program.next_node_id.get() as usize, 0);
            }
            self.has_property_key_annotations |= comment.is_property_key_annotation();
            self.available_slots |= slot.mask();
            if let Some(slots) = self.slots.get_mut(owner.index()) {
                *slots |= slot.mask();
            }
            self.groups.entry((owner, slot)).or_default().push(comment.clone());
        }
    }

    pub(super) fn group_count(&self) -> usize {
        self.groups.len()
    }

    /// Only node-owned groups count here. Calls check `@__NOINLINE__` separately.
    #[inline]
    pub(super) fn is_empty(&self) -> bool {
        self.groups.is_empty()
    }

    /// Whether the program had comments in this slot before printing began.
    #[inline]
    pub(super) fn has_slot(&self, slot: Slot) -> bool {
        self.available_slots & slot.mask() != 0
    }

    #[inline]
    pub(super) fn has_leading(&self, id: NodeId) -> bool {
        self.has(id, Slot::Leading)
    }

    #[inline]
    pub(super) fn has(&self, id: NodeId, slot: Slot) -> bool {
        self.has_slot(slot)
            && self.slots.get(id.index()).map_or_else(
                || self.groups.contains_key(&(id, slot)),
                |bits| bits & slot.mask() != 0,
            )
    }

    pub(super) fn has_leading_or_trailing(&self, id: NodeId) -> bool {
        self.slots.get(id.index()).map_or_else(
            || self.has_leading(id) || self.groups.contains_key(&(id, Slot::Trailing)),
            |bits| bits & (Slot::Leading.mask() | Slot::Trailing.mask()) != 0,
        )
    }

    #[inline]
    fn may_have_statement_comments(&self, id: NodeId) -> bool {
        self.slots
            .get(id.index())
            .is_none_or(|bits| bits & (Slot::Leading.mask() | Slot::Dangling.mask()) != 0)
    }

    fn has_property_key_annotation(&self, id: NodeId) -> bool {
        self.has_property_key_annotations
            && self
                .get(id, Slot::Leading)
                .is_some_and(|comments| comments.iter().any(Comment::is_property_key_annotation))
    }

    pub(super) fn get(&self, id: NodeId, slot: Slot) -> Option<&[Comment]> {
        self.groups.get(&(id, slot)).map(SmallVec::as_slice)
    }

    pub(super) fn breaks_line(&self, id: NodeId, slot: Slot) -> bool {
        self.has_slot(slot)
            && self.get(id, slot).is_some_and(|comments| {
                comments.iter().any(|comment| comment.is_line() || comment.is_multiline_block())
            })
    }

    #[inline]
    pub(super) fn take(&mut self, id: NodeId, slot: Slot) -> Option<CommentList> {
        if !self.has_slot(slot) {
            return None;
        }
        if let Some(bits) = self.slots.get_mut(id.index()) {
            let mask = slot.mask();
            if *bits & mask == 0 {
                return None;
            }
            *bits &= !mask;
        }
        self.remove(id, slot)
    }

    #[cold]
    fn remove(&mut self, id: NodeId, slot: Slot) -> Option<CommentList> {
        self.groups.remove(&(id, slot))
    }

    fn take_no_inline(&mut self, start: u32) -> Option<Comment> {
        self.no_inline.remove(&start)
    }

    fn take_program_trailing(&mut self, inline_legal: bool) -> CommentList {
        let mut trailing = self.take(NodeId::ROOT, Slot::Trailing).unwrap_or_default();
        // Inline licenses must survive even when a transform removes their owner.
        if inline_legal && !self.groups.is_empty() {
            trailing
                .extend(self.groups.drain().flat_map(|(_, group)| group).filter(Comment::is_legal));
            trailing.sort_unstable_by_key(|comment| comment.span.start);
        }
        trailing
    }
}

impl Codegen<'_> {
    pub(crate) fn print_soft_space_before_comments(&mut self, id: NodeId) {
        if !self.options.minify
            && !self
                .comments
                .get(id, Slot::Leading)
                .is_some_and(|group| group[0].preceded_by_newline() || would_strand_comments(group))
        {
            self.print_hard_space();
        }
    }

    pub(crate) fn print_soft_space_after_comments(&mut self) {
        if !matches!(self.last_byte(), Some(b'\n' | b'\t' | b' ')) {
            self.print_soft_space();
        }
    }

    #[inline]
    pub(crate) fn print_jsx_comments(&mut self, id: NodeId, slot: Slot) {
        if let Some(comments) = self.comments.take(id, slot) {
            if slot == Slot::Trailing {
                self.print_after_token(&comments);
            } else {
                if !comments[0].preceded_by_newline() && !would_strand_comments(&comments) {
                    self.print_hard_space();
                }
                self.print_inline_comment_group(&comments);
            }
        }
    }

    pub(crate) fn print_ts_member_end(&mut self, id: NodeId) {
        if let Some(comments) = self.comments.take(id, Slot::Trailing)
            && let Some((last, rest)) = comments.split_last()
        {
            self.print_after_token(rest);
            self.print_soft_space();
            self.print_comment(last);
            if last.is_line() {
                self.print_hard_newline();
                return;
            }
        }
        self.print_soft_newline();
    }

    pub(crate) fn print_comments_before_punctuation(&mut self, id: NodeId) {
        if self.comments.has_leading(id) {
            self.print_soft_space_before_comments(id);
            self.print_leading_comments(id);
            self.clear_pending_indent_space();
            if self.last_byte() == Some(b'\n') {
                self.print_indent();
            }
        }
    }

    #[inline]
    pub(crate) fn print_ts_comments_after_token(&mut self, id: NodeId, slot: Slot) {
        if let Some(comments) = self.comments.take(id, slot) {
            if slot == Slot::Leading && comments[0].preceded_by_newline() {
                self.print_inline_comment_group(&comments);
            } else {
                self.print_after_token(&comments);
            }
        }
    }

    #[inline]
    pub(crate) fn print_no_inline_annotation(&mut self, start: u32) {
        let Some(comment) = self.comments.take_no_inline(start) else { return };
        self.separate_comment_from_division();
        // A line break after `return` or `throw` would change the program.
        if comment.kind == CommentKind::SingleLineBlock && self.source_text.is_some() {
            self.print_comment(&comment);
        } else {
            self.print_str("/* @__NOINLINE__ */");
        }
        self.print_soft_space();
    }

    pub(crate) fn print_annotation_comment(
        &mut self,
        id: NodeId,
        kind: AnnotationKind,
        newline_after: bool,
    ) {
        self.separate_comment_from_division();
        let Some(comments) = self.comments.take(id, Slot::Annotation) else {
            self.print_str(kind.canonical(newline_after));
            return;
        };
        if self.restricted_start == Some(self.code_len())
            && comments.iter().any(|comment| comment.is_line() || comment.is_multiline_block())
        {
            self.wrap_restricted_argument();
        }
        for comment in &comments {
            self.print_comment(comment);
            if newline_after || comment.is_line() {
                self.print_hard_newline();
            } else {
                self.print_hard_space();
            }
        }
    }

    #[inline]
    pub(crate) fn print_leading_comments(&mut self, id: NodeId) {
        if let Some(comments) = self.comments.take(id, Slot::Leading) {
            self.print_comments(&comments);
        }
    }

    pub(crate) fn print_standalone_comments(&mut self, comments: &[Comment]) {
        self.clear_pending_indent_space();
        if !matches!(self.last_byte(), None | Some(b'\n')) {
            self.print_hard_newline();
        }
        for comment in comments {
            self.print_indent();
            self.print_comment(comment);
            self.print_hard_newline();
        }
    }

    #[inline]
    pub(crate) fn print_statement_comments(&mut self, stmt: &Statement<'_>) {
        let id = stmt.node_id();
        if !self.comments.may_have_statement_comments(id) {
            return;
        }
        let prints_dangling = match stmt {
            Statement::BlockStatement(_)
            | Statement::ExpressionStatement(_)
            | Statement::ReturnStatement(_)
            | Statement::ThrowStatement(_) => true,
            Statement::SwitchStatement(s) => s.cases.is_empty(),
            Statement::ImportDeclaration(s) => {
                s.specifiers.as_ref().is_some_and(|specs| specs.is_empty())
            }
            Statement::ExportNamedDeclaration(s) => s.specifiers.is_empty(),
            Statement::ExportFromDeclaration(s) => s.specifiers.is_empty(),
            Statement::ExportAllDeclaration(s) => s.exported.is_some(),
            _ => false,
        };
        self.print_statement_comment_groups(id, prints_dangling);
    }

    #[cold]
    fn print_statement_comment_groups(&mut self, id: NodeId, prints_dangling: bool) {
        let mut leading = self.comments.take(id, Slot::Leading);
        if !prints_dangling && let Some(dangling) = self.comments.take(id, Slot::Dangling) {
            leading.get_or_insert_default().extend(dangling);
        }
        if let Some(comments) = leading {
            self.print_comments(&comments);
        }
    }

    pub(crate) fn print_program_trailing_comments(&mut self) {
        if self.comments.is_empty() {
            return;
        }
        let trailing = self.comments.take_program_trailing(self.options.comments.legal.is_inline());
        if !trailing.is_empty() {
            self.print_standalone_comments(&trailing);
        }
    }

    #[inline]
    pub(crate) fn print_trailing_comments(&mut self, id: NodeId) {
        if let Some(comments) = self.comments.take(id, Slot::Trailing) {
            self.print_semicolon_if_needed();
            self.print_standalone_comments(&comments);
        }
    }

    #[inline]
    pub(crate) fn print_inline_trailing_comments(&mut self, id: NodeId) {
        self.print_inline_comments(id, Slot::Trailing);
    }

    #[inline]
    pub(crate) fn print_inline_comments(&mut self, id: NodeId, slot: Slot) {
        if let Some(comments) = self.comments.take(id, slot) {
            self.print_after_token(&comments);
            self.inline_comment_end = self.code_len();
        }
    }

    pub(crate) fn print_before_token(&mut self, comments: &[Comment]) {
        for comment in comments {
            self.print_comment(comment);
            if comment.is_line() {
                self.print_hard_newline();
                self.print_indent();
            } else {
                self.print_soft_space();
            }
        }
    }

    pub(crate) fn print_after_token(&mut self, comments: &[Comment]) {
        for comment in comments {
            self.print_soft_space();
            self.print_comment(comment);
            if comment.is_line() {
                self.print_hard_newline();
                self.print_indent();
            }
        }
    }

    #[inline]
    pub(crate) fn print_dangling_comments(&mut self, id: NodeId) {
        if let Some(comments) = self.comments.take(id, Slot::Dangling) {
            self.print_comments(&comments);
            self.clear_pending_indent_space();
        }
    }

    #[inline]
    pub(crate) fn print_inline_leading_comments(&mut self, id: NodeId) {
        if let Some(comments) = self.comments.take(id, Slot::Leading) {
            self.print_inline_comment_group(&comments);
        }
    }

    pub(crate) fn print_inline_comment_group(&mut self, comments: &[Comment]) {
        self.print_comments(comments);
        if self.last_byte() == Some(b'\n') {
            self.print_indent();
        } else {
            self.consume_pending_indent_space();
        }
    }

    /// Print a property-key annotation attached directly to a string or template literal.
    #[inline]
    pub(crate) fn print_property_key_annotation(&mut self, id: NodeId) {
        if self.comments.has_property_key_annotation(id) {
            self.print_inline_leading_comments(id);
        }
    }

    pub(crate) fn has_expression_leading_comment(&self, mut expr: &Expression<'_>) -> bool {
        while !is_pife_function(expr) {
            if self.comments.has_leading(expr.node_id()) {
                return true;
            }
            let Expression::ParenthesizedExpression(paren) = expr else { break };
            expr = &paren.expression;
        }
        false
    }

    pub(crate) fn print_dangling_operand_comments(&mut self, id: NodeId) {
        if let Some(comments) = self.comments.take(id, Slot::Dangling) {
            self.print_inline_comment_group(&comments);
        }
    }

    pub(crate) fn print_leading_comments_before_expression(&mut self, expression: &Expression<'_>) {
        self.print_expression_comments(expression, false);
    }

    #[inline]
    pub(crate) fn print_expression_comments(&mut self, expression: &Expression<'_>, space: bool) {
        if self.comments.is_empty()
            || (!matches!(expression, Expression::ParenthesizedExpression(_))
                && !self.comments.has_leading(expression.node_id()))
        {
            if space {
                self.print_soft_space();
            }
            return;
        }
        self.print_expression_comment_groups(expression, space);
    }

    fn print_expression_comment_groups(&mut self, mut expression: &Expression<'_>, space: bool) {
        let mut merged = CommentList::new();
        while !is_pife_function(expression) {
            if let Some(group) = self.comments.take(expression.node_id(), Slot::Leading) {
                if merged.is_empty() {
                    merged = group;
                } else {
                    merged.extend(group);
                }
            }
            let Expression::ParenthesizedExpression(paren) = expression else { break };
            expression = &paren.expression;
        }
        if space
            && merged
                .first()
                .is_none_or(|first| !first.preceded_by_newline() && !would_strand_comments(&merged))
        {
            self.print_soft_space();
        }
        if !merged.is_empty() {
            self.print_inline_comment_group(&merged);
        }
    }

    fn separate_comment_from_division(&mut self) {
        if self.prev_op_end == self.code_len() && self.last_byte() == Some(b'/') {
            self.print_hard_space();
        }
    }

    pub(crate) fn print_comments(&mut self, comments: &[Comment]) {
        let Some((first, rest)) = comments.split_first() else {
            return;
        };
        self.wrap_restricted_argument();

        if first.preceded_by_newline() || would_strand_comments(comments) {
            // Skip printing newline if this comment is already on a newline.
            if let Some(b) = self.last_byte() {
                match b {
                    b'\n' => self.print_indent(),
                    b'\t' => { /* noop */ }
                    _ => {
                        self.print_hard_newline();
                        self.print_indent();
                    }
                }
            }
        } else if !self.consume_pending_indent_space()
            && matches!(self.last_byte(), None | Some(b'\n'))
        {
            // Only indent at a line start. Mid-line emission sites (`a ?? /* c */ b`,
            // `key: /* c */ value`, `${/* c */ expr}`) would otherwise get a full
            // indent injected mid-line, growing indentation on every codegen pass.
            self.print_indent();
        }
        self.separate_comment_from_division();
        self.print_comment(first);

        let mut prev = first;
        for comment in rest {
            if breaks_line_between(prev, comment) {
                self.print_hard_newline();
                self.print_indent();
            } else {
                self.print_soft_space();
            }
            self.print_comment(comment);
            prev = comment;
        }
        if breaks_line_after(prev) {
            self.print_hard_newline();
        } else {
            self.print_next_indent_as_space = true;
        }
    }

    fn print_comment(&mut self, comment: &Comment) {
        let Some(source_text) = self.source_text else {
            return;
        };
        let comment_source = comment.span.source_text(source_text);
        match comment.kind {
            CommentKind::Line | CommentKind::HtmlOpen | CommentKind::SingleLineBlock => {
                self.print_str_escaping_script_close_tag(comment_source);
            }
            CommentKind::HtmlClose => {
                // `-->` is only a comment at the start of a line, allowing indentation.
                // Annotation emission can place it after code even without minification.
                let is_mid_line = self
                    .code()
                    .as_bytes()
                    .iter()
                    .rfind(|&&byte| !matches!(byte, b' ' | b'\t'))
                    .is_some_and(|&byte| byte != b'\n');
                let text = if is_mid_line {
                    self.print_str("//");
                    comment.content_span().source_text(source_text)
                } else {
                    comment_source
                };
                self.print_str_escaping_script_close_tag(text);
            }
            CommentKind::MultiLineBlock => {
                for line in LineTerminatorSplitter::new(comment_source) {
                    if !line.starts_with("/*") {
                        self.print_indent();
                    }
                    self.print_str_escaping_script_close_tag(line.trim_start());
                    if !line.ends_with("*/") {
                        self.print_hard_newline();
                    }
                }
            }
        }
    }

    /// Handle Eof / Linked / External Comments.
    /// Return a list of comments of linked or external.
    pub(crate) fn handle_eof_linked_or_external_comments(
        &mut self,
        program: &Program<'_>,
    ) -> Vec<Comment> {
        let legal_comments = &self.options.comments.legal;
        if matches!(legal_comments, LegalComment::None | LegalComment::Inline) {
            return vec![];
        }

        // Dedupe legal comments for smaller output size.
        let mut set = FxHashSet::default();
        let mut comments = vec![];

        let source_text = program.source_text;
        for comment in program.comments.iter().filter(|c| c.is_legal()) {
            let mut text = Cow::Borrowed(comment.span.source_text(source_text));
            if comment.is_multiline_block() {
                let mut buffer = String::with_capacity(text.len());
                // Print block comments with our own indentation.
                for line in LineTerminatorSplitter::new(&text) {
                    if !line.starts_with("/*") {
                        buffer.push('\t');
                    }
                    buffer.push_str(line.trim_start());
                    if !line.ends_with("*/") {
                        buffer.push('\n');
                    }
                }
                text = Cow::Owned(buffer);
            }
            if set.insert(text) {
                comments.push(comment.clone());
            }
        }

        if comments.is_empty() {
            return vec![];
        }

        match legal_comments {
            LegalComment::Eof => {
                self.print_hard_newline();
                // Clear the flag to ensure consistent formatting for all EOF comments
                self.print_next_indent_as_space = false;
                for c in comments {
                    self.print_comment(&c);
                    self.print_hard_newline();
                }
                vec![]
            }
            LegalComment::Linked(path) => {
                let path = path.clone();
                self.print_hard_newline();
                self.print_str("/*! For license information please see ");
                self.print_str(&path);
                self.print_str(" */");
                comments
            }
            LegalComment::External => comments,
            LegalComment::None | LegalComment::Inline => unreachable!(),
        }
    }
}
