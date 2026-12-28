use std::ops::Range;

use rustc_hash::FxHashMap;

use oxc_allocator::ArenaVec;
use oxc_ast::{
    AstKind, Comment, CommentPlacement,
    ast::{
        Argument, ArrayAssignmentTargetElement, ArrayExpressionElement, ArrayPatternElement,
        AssignmentTarget, BindingPattern, BindingProperty, BlockStatement, Class, ClassBody,
        ClassElement, Declaration, Decorator, ExportDefaultDeclarationKind, Expression,
        FormalParameter, FormalParameters, Function, FunctionBody, JSXAttributeItem, JSXChild,
        ObjectPropertyKind, PropertyKey, Statement, SwitchCase, TSInterfaceBody, TSSignature,
        TSTemplateLiteralType, TSThisParameter, TSType, TSTypeAnnotation,
        TSTypeParameterDeclaration, TSTypeParameterInstantiation, TemplateLiteral,
        VariableDeclarator,
    },
};
use oxc_ast_visit::{Visit, walk};
use oxc_data_structures::buffered_vec::BufferedVec;
use oxc_span::{GetSpan, Span};
use oxc_syntax::{
    identifier::is_white_space, line_terminator::is_line_terminator, node::NodeId,
    scope::ScopeFlags,
};

const INLINE_PENDING: usize = 64;
const INLINE_FRAMES: usize = 32;

/// Reusable buffers for walks, to avoid allocating for each walk.
#[derive(Default)]
pub struct CommentAttacher {
    pending: Vec<u32>,
    frames: Vec<Frame>,
    pub(super) stripped_parens: FxHashMap<NodeId, Span>,
}

impl CommentAttacher {
    /// Assign the unassigned comments in `range` by walking the node `visit` visits, which
    /// contains them. Returns the number of comments assigned.
    #[inline]
    #[expect(clippy::cast_possible_truncation, reason = "Comment counts fit within u32 offsets")]
    pub(super) fn walk<'a>(
        &mut self,
        comments: &mut [Comment],
        range: Range<usize>,
        source_text: &str,
        strip_parens: bool,
        visit: impl FnOnce(&mut Walker<'_, 'a>),
    ) -> u32 {
        let mut pending = BufferedVec::<&mut Vec<u32>, INLINE_PENDING>::new(&mut self.pending);
        for index in range {
            if comments[index].node_id.get().is_none() {
                pending.push(index as u32);
            }
        }
        let pending = pending.as_slice();
        if pending.is_empty() {
            return 0;
        }
        let assigned = pending.len() as u32;
        let mut walker = Walker::new(
            comments,
            pending,
            &mut self.frames,
            source_text,
            strip_parens.then_some(&self.stripped_parens),
        );
        visit(&mut walker);
        walker.finish();
        assigned
    }
}

/// A node containing pending comments, which are assigned in it unless a child contains them.
#[derive(Clone, Copy)]
struct Frame {
    node_id: NodeId,
    /// Depth of the node in the walk.
    depth: u32,
    /// Index in `pending` of the first comment after the children visited so far.
    cursor: u32,
    /// End of the range of `pending` inside the node.
    end: u32,
    /// Start offset of `pending[cursor]`, or `u32::MAX` when `cursor == end`.
    next_start: u32,
    /// Last child visited.
    preceding: Option<NodeId>,
    /// End of the last child visited. Children starting before it are out of source order.
    preceding_end: u32,
}

pub struct Walker<'w, 'a> {
    pending_this_param: Option<&'a TSThisParameter<'a>>,
    comments: &'w mut [Comment],
    pending: &'w [u32],
    /// Innermost active frame, kept inline to avoid stack indexing on every visited node.
    frame: Frame,
    frames: BufferedVec<&'w mut Vec<Frame>, INLINE_FRAMES>,
    source_text: &'w str,
    /// Outermost grouping parentheses omitted from the AST, excluding syntax delimiters.
    stripped_parens: Option<&'w FxHashMap<NodeId, Span>>,
    /// Depth of the current node. Only children of the innermost frame's node can own comments.
    depth: u32,
}

impl<'w> Walker<'w, '_> {
    #[expect(clippy::cast_possible_truncation, reason = "Comment counts fit within u32 offsets")]
    fn new(
        comments: &'w mut [Comment],
        pending: &'w [u32],
        frames_overflow: &'w mut Vec<Frame>,
        source_text: &'w str,
        stripped_parens: Option<&'w FxHashMap<NodeId, Span>>,
    ) -> Self {
        let next_start =
            pending.first().map_or(u32::MAX, |&index| comments[index as usize].span.start);
        // The root node of the walk is the only child of this frame, and contains every comment.
        let root = Frame {
            node_id: NodeId::ROOT,
            depth: 0,
            cursor: 0,
            end: pending.len() as u32,
            next_start,
            preceding: None,
            preceding_end: 0,
        };
        Self {
            comments,
            pending,
            frame: root,
            frames: BufferedVec::new(frames_overflow),
            source_text,
            stripped_parens,
            depth: 0,
            pending_this_param: None,
        }
    }

    fn finish(mut self) {
        self.assign_rest(self.frame);
        while let Some(frame) = self.frames.pop() {
            self.assign_rest(frame);
        }
    }

    /// Visit a child of the innermost frame's node. Returns whether it contains pending comments.
    fn child(&mut self, node_id: NodeId, span: Span) -> bool {
        if self.frame.cursor == self.frame.end {
            return false;
        }
        if span.start < self.frame.preceding_end {
            return false;
        }
        if span.end <= self.frame.next_start {
            self.frame.preceding = Some(node_id);
            self.frame.preceding_end = span.end;
            return false;
        }
        self.advance_gap_before(span.start, node_id);
        let start = self.frame.cursor;
        let end = self.find_span_end(start, span.end);
        self.frame.cursor = end;
        self.frame.next_start = self.next_comment_start(end, self.frame.end);
        self.frame.preceding = Some(node_id);
        self.frame.preceding_end = span.end;
        if start == end {
            return false;
        }
        self.push_frame(node_id, span.start, start, end);
        true
    }

    /// Visit a decorator preceding the span of `statement`, the next child of the innermost
    /// frame's node, e.g. `@dec export class C {}`. Comments before the decorator are assigned
    /// as if the statement started at the decorator. Returns whether the decorator contains
    /// pending comments.
    fn decorator_before_statement(&mut self, decorator: &Decorator<'_>, statement: NodeId) -> bool {
        if self.frame.cursor == self.frame.end {
            return false;
        }
        self.advance_gap_before(decorator.span.start, statement);
        let start = self.frame.cursor;
        let end = self.find_span_end(start, decorator.span.end);
        self.frame.cursor = end;
        self.frame.next_start = self.next_comment_start(end, self.frame.end);
        if start == end {
            return false;
        }
        self.push_frame(decorator.node_id(), decorator.span.start, start, end);
        true
    }

    #[inline]
    fn advance_gap_before(&mut self, target_start: u32, target_id: NodeId) {
        let before_start = self.frame.cursor;
        while self.frame.cursor < self.frame.end {
            let index = self.pending[self.frame.cursor as usize];
            if self.comments[index as usize].span.end > target_start {
                break;
            }
            self.frame.cursor += 1;
        }
        if before_start < self.frame.cursor {
            let frame = self.frame;
            self.assign_gap(before_start..frame.cursor, &frame, Some((target_id, target_start)));
        }
    }

    #[expect(clippy::cast_possible_truncation, reason = "Comment counts fit within u32 offsets")]
    fn find_span_end(&self, start: u32, span_end: u32) -> u32 {
        let mut end = start;
        if end < self.frame.end && self.comment_start(end) < span_end {
            let linear_limit = (end + 8).min(self.frame.end);
            end += 1;
            while end < linear_limit && self.comment_start(end) < span_end {
                end += 1;
            }
            if end == linear_limit && end < self.frame.end {
                if self.comment_start(self.frame.end - 1) < span_end {
                    end = self.frame.end;
                } else {
                    let mut jump = 8u32;
                    while self.frame.end - end > jump && self.comment_start(end + jump) < span_end {
                        end += jump;
                        jump = jump.saturating_mul(2);
                    }
                    let hi = end.saturating_add(jump).min(self.frame.end);
                    end += self.pending[end as usize..hi as usize].partition_point(|&index| {
                        self.comments[index as usize].span.start < span_end
                    }) as u32;
                }
            }
        }
        end
    }

    #[inline]
    fn push_frame(&mut self, node_id: NodeId, span_start: u32, start: u32, end: u32) {
        let parent_depth = self.frame.depth;
        let next_start = self.comment_start(start);
        self.frames.push(self.frame);
        self.frame = Frame {
            node_id,
            depth: parent_depth + 1,
            cursor: start,
            end,
            next_start,
            preceding: None,
            preceding_end: span_start,
        };
    }

    #[inline]
    fn comment_start(&self, position: u32) -> u32 {
        self.comments[self.pending[position as usize] as usize].span.start
    }

    #[inline]
    fn next_comment_start(&self, cursor: u32, end: u32) -> u32 {
        if cursor < end { self.comment_start(cursor) } else { u32::MAX }
    }

    #[inline]
    fn frame_exhausted(&self) -> bool {
        self.depth > self.frame.depth
            || (self.depth == self.frame.depth && self.frame.cursor == self.frame.end)
    }

    /// Visit a node without walking it unless it contains pending comments.
    #[inline]
    fn enter_pruned(&mut self, node_id: NodeId, span: Span) -> bool {
        if self.depth == self.frame.depth {
            self.frame.cursor < self.frame.end && self.child(node_id, span)
        } else {
            // A frame was pushed for this node by an enclosing enum, or it is in a child without
            // pending comments.
            self.frame.depth == self.depth + 1 && self.frame.node_id == node_id
        }
    }

    /// Assign comments after the last child of a frame's node.
    fn assign_rest(&mut self, frame: Frame) {
        if frame.cursor < frame.end {
            self.assign_gap(frame.cursor..frame.end, &frame, None);
        }
    }

    /// Assign a contiguous run of pending comments in a frame's node, after its children visited
    /// so far and before `following`.
    ///
    /// `following` is the next child and its start.
    fn assign_gap(
        &mut self,
        pending_range: Range<u32>,
        frame: &Frame,
        following: Option<(NodeId, u32)>,
    ) {
        let first_comment = self.pending[pending_range.start as usize] as usize;
        let last_comment = self.pending[(pending_range.end - 1) as usize] as usize;

        // Comments inside stripped parentheses belong to that operand. Only comments
        // between the groups can switch sides based on a comma or line break.
        let parens = |id| self.stripped_parens.and_then(|spans| spans.get(&id));
        let (follows_start, follows_end) = if let Some(id) = frame.preceding {
            let mut first = first_comment;
            let mut end = frame.preceding_end;
            if let Some(span) = parens(id) {
                end = span.end;
                while first <= last_comment && self.comments[first].span.start < end {
                    first += 1;
                }
            }
            self.follows_range(first, last_comment, end)
        } else {
            (first_comment, first_comment)
        };

        let (precedes_start, after_end) = if let Some((id, mut start)) = following {
            let mut after = last_comment + 1;
            if let Some(span) = parens(id) {
                start = span.start;
                while after > first_comment && self.comments[after - 1].span.end > start {
                    after -= 1;
                }
            }
            self.precedes_range(first_comment, after, start)
        } else {
            (usize::MAX, last_comment + 1)
        };

        let trailing_end =
            if frame.preceding.is_some() && following.is_some() && precedes_start < follows_end {
                trailing_prefix_end(self.comments, follows_start..after_end)
            } else {
                0
            };

        let preceding_id = frame.preceding.unwrap_or(NodeId::ROOT);
        let following_id = following.map_or(NodeId::ROOT, |(id, _)| id);

        for position in pending_range {
            let index = self.pending[position as usize] as usize;
            let has_preceding = frame.preceding.is_some() && index < follows_end;
            let has_following = following.is_some() && index >= precedes_start;
            let (node_id, placement) = match (has_preceding, has_following) {
                (true, true) => {
                    if index < trailing_end {
                        (preceding_id, CommentPlacement::Trailing)
                    } else {
                        (following_id, CommentPlacement::Leading)
                    }
                }
                (true, false) => (preceding_id, CommentPlacement::Trailing),
                (false, true) => (following_id, CommentPlacement::Leading),
                (false, false) => (frame.node_id, CommentPlacement::Dangling),
            };
            let comment = &mut self.comments[index];
            comment.node_id.set(Some(node_id));
            comment.placement = placement;
        }
    }

    /// Return `(follows_start, follows_end)` where `follows_start` is the first comment at or
    /// after `preceding_end`, and `follows_end` is the exclusive end (up to `last_comment + 1`) of
    /// comments separated from `preceding_end` by only whitespace and comments, or also a single
    /// comma on the same line.
    fn follows_range(
        &self,
        first_comment: usize,
        last_comment: usize,
        preceding_end: u32,
    ) -> (usize, usize) {
        if first_comment > last_comment || self.comments[first_comment].span.start < preceding_end {
            return (first_comment, first_comment);
        }
        let mut follows_start = first_comment;
        while follows_start > 0 && self.comments[follows_start - 1].span.start >= preceding_end {
            follows_start -= 1;
        }
        let mut pos = preceding_end;
        let mut saw_comma = false;
        let mut follows_end = follows_start;
        for index in follows_start..=last_comment {
            let comment = &self.comments[index];
            let gap = &self.source_text[pos as usize..comment.span.start as usize];
            if saw_comma {
                if !is_horizontal_whitespace_str(gap) {
                    break;
                }
                follows_end = index + 1;
                if comment.followed_by_newline() {
                    break;
                }
            } else {
                match classify_gap_before_comment(gap, self.stripped_parens.is_some()) {
                    GapKind::Whitespace => {
                        follows_end = index + 1;
                    }
                    GapKind::SameLineComma => {
                        saw_comma = true;
                        follows_end = index + 1;
                        if comment.followed_by_newline() {
                            break;
                        }
                    }
                    GapKind::Other => break,
                }
            }
            pos = comment.span.end;
        }
        (follows_start, follows_end)
    }

    /// Return `(precedes_start, after_end)` where `after_end` is the first comment starting at or
    /// after `following_start`, and `precedes_start` is the earliest index in
    /// `first_comment..=after_end` separated from `following_start` by only whitespace and comments.
    fn precedes_range(
        &self,
        first_comment: usize,
        mut after_end: usize,
        following_start: u32,
    ) -> (usize, usize) {
        while after_end < self.comments.len()
            && self.comments[after_end].span.start < following_start
        {
            after_end += 1;
        }
        let mut pos = following_start;
        let mut precedes_start = after_end;
        while precedes_start > first_comment {
            let comment = &self.comments[precedes_start - 1];
            if comment.span.end > pos {
                break;
            }
            if !is_whitespace_str(&self.source_text[comment.span.end as usize..pos as usize]) {
                break;
            }
            pos = comment.span.start;
            precedes_start -= 1;
        }
        (precedes_start, after_end)
    }
}

/// Return the exclusive end of the prefix of `comments[range]` that trails the preceding node.
///
/// A comment in `range` trails the preceding node iff no comment from `range.start` through it is
/// preceded by a newline, and some comment from it through `range.end` is followed by a newline.
pub(super) fn trailing_prefix_end(comments: &[Comment], range: Range<usize>) -> usize {
    let mut same_line_end = range.start;
    while same_line_end < range.end && !comments[same_line_end].preceded_by_newline() {
        same_line_end += 1;
    }
    if same_line_end == range.start {
        return range.start;
    }
    if comments[same_line_end..range.end].iter().any(Comment::followed_by_newline) {
        return same_line_end;
    }
    let mut end = same_line_end;
    while end > range.start && !comments[end - 1].followed_by_newline() {
        end -= 1;
    }
    end
}

/// Decorators preceding a statement's span, e.g. `@dec export class C {}`.
pub(super) fn decorators_before<'s, 'a>(statement: &'s Statement<'a>) -> &'s [Decorator<'a>] {
    let class = match statement {
        Statement::ExportDeclaration(decl) => match &decl.declaration {
            Declaration::ClassDeclaration(class) => class,
            _ => return &[],
        },
        Statement::ExportDefaultDeclaration(decl) => match &decl.declaration {
            ExportDefaultDeclarationKind::ClassDeclaration(class) => class,
            _ => return &[],
        },
        _ => return &[],
    };
    let start = statement.span().start;
    let len = class.decorators.partition_point(|decorator| decorator.span.start < start);
    &class.decorators[..len]
}

#[inline]
fn is_whitespace(c: char) -> bool {
    is_white_space(c) || is_line_terminator(c)
}

#[inline]
fn is_horizontal_whitespace_str(s: &str) -> bool {
    for (i, &b) in s.as_bytes().iter().enumerate() {
        if !matches!(b, b' ' | b'\t' | b'\x0b' | b'\x0c') {
            return b >= 0x80 && s[i..].chars().all(is_white_space);
        }
    }
    true
}

#[inline]
fn is_whitespace_str(s: &str) -> bool {
    for (i, &b) in s.as_bytes().iter().enumerate() {
        if !matches!(b, b' ' | b'\t' | b'\n' | b'\r' | b'\x0b' | b'\x0c') {
            return b >= 0x80 && s[i..].chars().all(is_whitespace);
        }
    }
    true
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GapKind {
    Whitespace,
    SameLineComma,
    Other,
}

fn classify_gap_before_comment(s: &str, allow_paren_before_comma: bool) -> GapKind {
    let bytes = s.as_bytes();
    let mut saw_paren = false;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b' ' | b'\t' | b'\n' | b'\r' | b'\x0b' | b'\x0c' => i += 1,
            b')' if allow_paren_before_comma => {
                saw_paren = true;
                i += 1;
            }
            b',' => {
                return if is_horizontal_whitespace_str(&s[i + 1..]) {
                    GapKind::SameLineComma
                } else {
                    GapKind::Other
                };
            }
            b if b >= 0x80 => {
                let ch = s[i..].chars().next().unwrap();
                if !is_whitespace(ch) {
                    return GapKind::Other;
                }
                i += ch.len_utf8();
            }
            _ => return GapKind::Other,
        }
    }
    if saw_paren { GapKind::Other } else { GapKind::Whitespace }
}

macro_rules! prune {
    ($($visit:ident, $walk:ident, $ty:ident;)*) => {
        $(
            fn $visit(&mut self, it: &$ty<'a>) {
                if self.enter_pruned(it.node_id(), it.span()) {
                    walk::$walk(self, it);
                }
            }
        )*
    };
}

macro_rules! prune_list {
    ($($visit:ident, $visit_item:ident, $ty:ident;)*) => {
        $(
            fn $visit(&mut self, items: &ArenaVec<'a, $ty<'a>>) {
                for item in items {
                    if self.frame_exhausted() {
                        break;
                    }
                    self.$visit_item(item);
                }
            }
        )*
    };
}

impl<'a> Visit<'a> for Walker<'_, 'a> {
    fn enter_node(&mut self, kind: AstKind<'a>) {
        self.depth += 1;
        if self.depth == self.frame.depth + 1 && self.frame.cursor < self.frame.end {
            self.child(kind.node_id(), kind.span());
        }
    }

    fn leave_node(&mut self, _kind: AstKind<'a>) {
        if self.frame.depth == self.depth {
            let frame = self.frame;
            self.frame = self.frames.pop().unwrap();
            self.assign_rest(frame);
        }
        self.depth -= 1;
    }

    fn visit_ts_type_annotation(&mut self, it: &TSTypeAnnotation<'a>) {
        // In `x is (T)` the annotation shares T's span. Include the stripped group
        // for comment attachment without changing the range exposed by ESTree.
        let mut span = it.span;
        if let Some(parens) = self.stripped_parens
            && span == it.type_annotation.span()
            && let Some(group) = parens.get(&it.type_annotation.node_id())
        {
            span = *group;
        }
        if self.enter_pruned(it.node_id(), span) {
            walk::walk_ts_type_annotation(self, it);
        }
    }

    // Quasis and expressions are visited in source order, interleaved.
    fn visit_template_literal(&mut self, it: &TemplateLiteral<'a>) {
        let kind = AstKind::TemplateLiteral(self.alloc(it));
        self.enter_node(kind);
        for (index, quasi) in it.quasis.iter().enumerate() {
            self.visit_template_element(quasi);
            if let Some(expression) = it.expressions.get(index) {
                self.visit_expression(expression);
            }
        }
        self.leave_node(kind);
    }

    fn visit_ts_template_literal_type(&mut self, it: &TSTemplateLiteralType<'a>) {
        let kind = AstKind::TSTemplateLiteralType(self.alloc(it));
        self.enter_node(kind);
        for (index, quasi) in it.quasis.iter().enumerate() {
            self.visit_template_element(quasi);
            if let Some(ts_type) = it.types.get(index) {
                self.visit_ts_type(ts_type);
            }
        }
        self.leave_node(kind);
    }

    // The generated visitors visit the sibling `this_param` immediately before
    // `FormalParameters`. Its span belongs inside the parentheses, alongside the other items.
    fn visit_ts_this_parameter(&mut self, it: &TSThisParameter<'a>) {
        self.pending_this_param = Some(self.alloc(it));
    }

    fn visit_formal_parameters(&mut self, it: &FormalParameters<'a>) {
        if self.enter_pruned(it.node_id(), it.span) {
            walk::walk_formal_parameters(self, it);
        } else {
            self.pending_this_param = None;
        }
    }

    fn visit_formal_parameter_list(&mut self, items: &ArenaVec<'a, FormalParameter<'a>>) {
        if let Some(this_param) = self.pending_this_param.take() {
            walk::walk_ts_this_parameter(self, this_param);
        }
        walk::walk_formal_parameter_list(self, items);
    }

    fn visit_function(&mut self, it: &Function<'a>, flags: ScopeFlags) {
        if self.enter_pruned(it.node_id(), it.span) {
            walk::walk_function(self, it, flags);
        }
    }

    fn visit_class(&mut self, it: &Class<'a>) {
        if !self.enter_pruned(it.node_id(), it.span) {
            return;
        }
        let implements_before_heritage = it.heritage.as_ref().is_some_and(|heritage| {
            it.implements
                .first()
                .is_some_and(|first| first.span.start < heritage.expression.span().start)
        });
        if !implements_before_heritage {
            walk::walk_class(self, it);
            return;
        }
        let kind = AstKind::Class(self.alloc(it));
        self.enter_node(kind);
        self.visit_decorators(&it.decorators);
        if let Some(id) = &it.id {
            self.visit_binding_identifier(id);
        }
        if let Some(type_parameters) = &it.type_parameters {
            self.visit_ts_type_parameter_declaration(type_parameters);
        }
        self.visit_ts_class_implements_list(&it.implements);
        if let Some(heritage) = &it.heritage {
            self.visit_class_heritage(heritage);
        }
        self.visit_class_body(&it.body);
        self.leave_node(kind);
    }

    fn visit_binding_property(&mut self, it: &BindingProperty<'a>) {
        if !it.shorthand {
            return walk::walk_binding_property(self, it);
        }
        let kind = AstKind::BindingProperty(self.alloc(it));
        self.enter_node(kind);
        self.visit_binding_pattern(&it.value);
        self.leave_node(kind);
    }

    // Decorators before `export` precede the statement's span, so they are visited before it.
    fn visit_statement(&mut self, it: &Statement<'a>) {
        if self.depth == self.frame.depth {
            if self.frame.cursor == self.frame.end {
                return;
            }
            let decorators = decorators_before(it);
            if !decorators.is_empty() {
                let statement = it.node_id();
                for decorator in decorators {
                    if self.decorator_before_statement(decorator, statement) {
                        self.visit_decorator(decorator);
                    }
                }
            }
            if self.child(it.node_id(), it.span()) {
                walk::walk_statement(self, it);
            }
        } else if self.frame.depth == self.depth + 1 && self.frame.node_id == it.node_id() {
            walk::walk_statement(self, it);
        }
    }

    fn visit_arguments(&mut self, items: &ArenaVec<'a, Argument<'a>>) {
        for item in items {
            if self.frame_exhausted() {
                break;
            }
            match item {
                Argument::SpreadElement(spread) => self.visit_spread_element(spread),
                _ => self.visit_expression(item.to_expression()),
            }
        }
    }

    prune_list! {
        visit_statements, visit_statement, Statement;
        visit_object_property_kinds, visit_object_property_kind, ObjectPropertyKind;
        visit_array_expression_elements, visit_array_expression_element, ArrayExpressionElement;
        visit_class_elements, visit_class_element, ClassElement;
        visit_switch_cases, visit_switch_case, SwitchCase;
        visit_expressions, visit_expression, Expression;
        visit_variable_declarators, visit_variable_declarator, VariableDeclarator;
        visit_jsx_children, visit_jsx_child, JSXChild;
    }

    prune! {
        visit_expression, walk_expression, Expression;
        visit_binding_pattern, walk_binding_pattern, BindingPattern;
        visit_object_property_kind, walk_object_property_kind, ObjectPropertyKind;
        visit_class_element, walk_class_element, ClassElement;
        visit_jsx_child, walk_jsx_child, JSXChild;
        visit_ts_type, walk_ts_type, TSType;
        visit_ts_signature, walk_ts_signature, TSSignature;
        visit_argument, walk_argument, Argument;
        visit_array_expression_element, walk_array_expression_element, ArrayExpressionElement;
        visit_array_pattern_element, walk_array_pattern_element, ArrayPatternElement;
        visit_array_assignment_target_element, walk_array_assignment_target_element, ArrayAssignmentTargetElement;
        visit_assignment_target, walk_assignment_target, AssignmentTarget;
        visit_property_key, walk_property_key, PropertyKey;
        visit_declaration, walk_declaration, Declaration;
        visit_block_statement, walk_block_statement, BlockStatement;
        visit_function_body, walk_function_body, FunctionBody;
        visit_class_body, walk_class_body, ClassBody;
        visit_switch_case, walk_switch_case, SwitchCase;
        visit_variable_declarator, walk_variable_declarator, VariableDeclarator;
        visit_formal_parameter, walk_formal_parameter, FormalParameter;
        visit_ts_interface_body, walk_ts_interface_body, TSInterfaceBody;
        visit_ts_type_parameter_declaration, walk_ts_type_parameter_declaration, TSTypeParameterDeclaration;
        visit_ts_type_parameter_instantiation, walk_ts_type_parameter_instantiation, TSTypeParameterInstantiation;
        visit_decorator, walk_decorator, Decorator;
        visit_jsx_attribute_item, walk_jsx_attribute_item, JSXAttributeItem;
    }
}
