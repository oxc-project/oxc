use std::iter;

use oxc_allocator::Allocator;
use oxc_ast::ast::*;
use oxc_span::GetSpan;

use crate::{
    ast_nodes::{AstNode, AstNodes},
    formatter::{
        JsFormatContext, JsFormatter, JsFormatterExt as _,
        comments::Comments,
        prelude::{Format, block_indent, format_with},
        trivia::{FormatLeadingComments, FormatTrailingComments},
    },
    parentheses::{NeedsParentheses, is_parenthesized_in_source},
    utils::{
        format_node_without_trailing_comments::{
            format_content_hiding_comments_after, format_content_without_comments_after,
        },
        typecast::{breaks_line, cast_comments_start, is_cast_target},
    },
    write,
};

#[derive(Debug, Clone, Copy)]
pub enum ExpressionLeftSide<'a, 'b> {
    Expression(AstNode<'b, 'a, Expression<'a>>),
    AssignmentTarget(AstNode<'b, 'a, AssignmentTarget<'a>>),
    SimpleAssignmentTarget(AstNode<'b, 'a, SimpleAssignmentTarget<'a>>),
}

impl<'a, 'b> From<AstNode<'b, 'a, Expression<'a>>> for ExpressionLeftSide<'a, 'b> {
    fn from(value: AstNode<'b, 'a, Expression<'a>>) -> Self {
        Self::Expression(value)
    }
}

impl<'a, 'b> From<AstNode<'b, 'a, AssignmentTarget<'a>>> for ExpressionLeftSide<'a, 'b> {
    fn from(value: AstNode<'b, 'a, AssignmentTarget<'a>>) -> Self {
        Self::AssignmentTarget(value)
    }
}

impl<'a, 'b> From<AstNode<'b, 'a, SimpleAssignmentTarget<'a>>> for ExpressionLeftSide<'a, 'b> {
    fn from(value: AstNode<'b, 'a, SimpleAssignmentTarget<'a>>) -> Self {
        Self::SimpleAssignmentTarget(value)
    }
}

impl<'a, 'b> ExpressionLeftSide<'a, 'b> {
    /// Returns the leftmost expression that starts `expression` (`expression` itself if none).
    pub fn leftmost<'e>(expression: &'e Expression<'e>) -> &'e Expression<'e> {
        LeftSide::Expression(expression)
            .iter()
            .filter_map(|left| match left {
                LeftSide::Expression(expression) => Some(expression),
                _ => None,
            })
            .last()
            .unwrap()
    }

    /// See [Self::left_of].
    ///
    /// The node of `self` is in `allocator`, as it is the parent of the left side.
    pub fn left(&self, allocator: &'a Allocator) -> Option<Self> {
        let (node, assignment) = match self {
            Self::Expression(expression) => (expression.as_kind(), false),
            Self::AssignmentTarget(target) => (target.as_kind(), true),
            Self::SimpleAssignmentTarget(target) => (target.as_kind(), true),
        };
        // Allocate only when the walk continues
        LeftSide::of(&node.as_ast_nodes(), assignment)?;
        Self::left_of(&node.in_arena(allocator).as_ast_nodes(), assignment, allocator)
    }

    /// [LeftSide::of] with [AstNode]s, for a walk that needs the parents.
    fn left_of(
        node: &AstNodes<'b, 'a>,
        assignment: bool,
        allocator: &'a Allocator,
    ) -> Option<Self> {
        let left = match node {
            AstNodes::SequenceExpression(expr) => expr.expressions().first().map(Into::into),
            AstNodes::StaticMemberExpression(expr) => Some(expr.object().into()),
            AstNodes::ComputedMemberExpression(expr) => Some(expr.object().into()),
            AstNodes::PrivateFieldExpression(expr) => Some(expr.object().into()),
            AstNodes::TaggedTemplateExpression(expr) => Some(expr.tag().into()),
            AstNodes::CallExpression(expr) => Some(expr.callee().into()),
            AstNodes::ConditionalExpression(expr) => Some(expr.test().into()),
            AstNodes::TSAsExpression(expr) => Some(expr.expression().into()),
            AstNodes::TSSatisfiesExpression(expr) => Some(expr.expression().into()),
            AstNodes::TSNonNullExpression(expr) => Some(expr.expression().into()),
            AstNodes::TSInstantiationExpression(expr) => Some(expr.expression().into()),
            AstNodes::TSTypeAssertion(expr) if assignment => Some(expr.expression().into()),
            AstNodes::AssignmentExpression(expr) => Some(expr.left().into()),
            AstNodes::UpdateExpression(expr) => {
                if expr.prefix {
                    None
                } else {
                    Some(expr.argument().into())
                }
            }
            AstNodes::BinaryExpression(binary) => Some(binary.left().into()),
            AstNodes::LogicalExpression(logical) => Some(logical.left().into()),
            AstNodes::ChainExpression(chain) => {
                let element = chain.expression().as_kind().in_arena(allocator);
                Self::left_of(&element.as_ast_nodes(), false, allocator)
            }
            _ => None,
        };
        debug_assert_eq!(
            left.map(|left| left.span()),
            LeftSide::of(node, assignment).map(|left| left.span())
        );
        left
    }

    /// Same as [Self::left_of], but only reads the span, so no [AstNode] is created.
    pub fn left_span_of(node: &AstNodes<'_, '_>) -> Option<Span> {
        LeftSide::of(node, false).map(|left| left.span())
    }

    pub fn iter(
        &self,
        allocator: &'a Allocator,
    ) -> impl Iterator<Item = ExpressionLeftSide<'a, 'b>> {
        iter::successors(Some(*self), move |left| left.left(allocator))
    }

    pub fn span(&self) -> Span {
        match self {
            ExpressionLeftSide::Expression(expression) => expression.span(),
            ExpressionLeftSide::AssignmentTarget(target) => target.span(),
            ExpressionLeftSide::SimpleAssignmentTarget(target) => target.span(),
        }
    }
}

/// [ExpressionLeftSide] over the AST, without [AstNode]s.
#[derive(Debug, Clone, Copy)]
pub enum LeftSide<'a> {
    Expression(&'a Expression<'a>),
    AssignmentTarget(&'a AssignmentTarget<'a>),
    SimpleAssignmentTarget(&'a SimpleAssignmentTarget<'a>),
}

impl<'a> LeftSide<'a> {
    /// Returns the child that starts `node` (e.g. `a` of `a.b`, `a + b`, `a ? b : c`),
    /// or [None] if `node` starts with its own token.
    ///
    /// With `assignment` (`node` is an assignment target),
    /// a `TSTypeAssertion` is walked into as well (`(<T>a) = b`),
    /// as `get_left_side_of_assignment` did.
    ///
    /// The table of the left sides, [ExpressionLeftSide::left_of] follows it with [AstNode]s.
    pub fn of(node: &AstNodes<'_, 'a>, assignment: bool) -> Option<Self> {
        let left = match node {
            AstNodes::SequenceExpression(expr) => expr.inner().expressions.first()?,
            AstNodes::StaticMemberExpression(expr) => &expr.inner().object,
            AstNodes::ComputedMemberExpression(expr) => &expr.inner().object,
            AstNodes::PrivateFieldExpression(expr) => &expr.inner().object,
            AstNodes::TaggedTemplateExpression(expr) => &expr.inner().tag,
            AstNodes::CallExpression(expr) => &expr.inner().callee,
            AstNodes::ConditionalExpression(expr) => &expr.inner().test,
            AstNodes::TSAsExpression(expr) => &expr.inner().expression,
            AstNodes::TSSatisfiesExpression(expr) => &expr.inner().expression,
            AstNodes::TSNonNullExpression(expr) => &expr.inner().expression,
            AstNodes::TSInstantiationExpression(expr) => &expr.inner().expression,
            AstNodes::TSTypeAssertion(expr) if assignment => &expr.inner().expression,
            AstNodes::AssignmentExpression(expr) => {
                return Some(Self::AssignmentTarget(&expr.inner().left));
            }
            AstNodes::UpdateExpression(expr) => {
                let expr = expr.inner();
                return (!expr.prefix).then_some(Self::SimpleAssignmentTarget(&expr.argument));
            }
            AstNodes::BinaryExpression(binary) => &binary.inner().left,
            AstNodes::LogicalExpression(logical) => &logical.inner().left,
            AstNodes::ChainExpression(chain) => match &chain.inner().expression {
                ChainElement::CallExpression(call) => &call.callee,
                ChainElement::TSNonNullExpression(expr) => &expr.expression,
                element => element.as_member_expression()?.object(),
            },
            _ => return None,
        };
        Some(Self::Expression(left))
    }

    /// See [Self::of].
    pub fn left(self) -> Option<Self> {
        let (node, assignment) = match self {
            Self::Expression(expression) => {
                (AstNode::new(expression, AstNodes::Dummy()).as_kind(), false)
            }
            Self::AssignmentTarget(target) => {
                (AstNode::new(target, AstNodes::Dummy()).as_kind(), true)
            }
            Self::SimpleAssignmentTarget(target) => {
                (AstNode::new(target, AstNodes::Dummy()).as_kind(), true)
            }
        };
        Self::of(&node.as_ast_nodes(), assignment)
    }

    pub fn iter(self) -> impl Iterator<Item = Self> {
        iter::successors(Some(self), |left| left.left())
    }
}

impl GetSpan for LeftSide<'_> {
    fn span(&self) -> Span {
        match self {
            Self::Expression(expression) => expression.span(),
            Self::AssignmentTarget(target) => target.span(),
            Self::SimpleAssignmentTarget(target) => target.span(),
        }
    }
}

/// Strip `ChainExpression` / `TSNonNullExpression` wrappers
/// and return the inner [`CallExpression`], if that is what they wrap.
///
/// Equivalent to Prettier's `isCallExpression(stripChainElementWrappers(node))`.
/// A general "strip" cannot return `&Expression` because [`ChainElement`] is a separate enum,
/// hence the call-expression-specialized shape;
/// see also the member-expression sibling [`is_member_expression_without_chain_wrappers`].
pub fn as_call_expression_without_chain_wrappers<'a, 'b>(
    expression: &'b Expression<'a>,
) -> Option<&'b CallExpression<'a>> {
    match expression {
        Expression::CallExpression(call) => Some(call),
        Expression::TSNonNullExpression(non_null) => {
            as_call_expression_without_chain_wrappers(&non_null.expression)
        }
        Expression::ChainExpression(chain) => match &chain.expression {
            ChainElement::CallExpression(call) => Some(call),
            ChainElement::TSNonNullExpression(non_null) => {
                as_call_expression_without_chain_wrappers(&non_null.expression)
            }
            _ => None,
        },
        _ => None,
    }
}

/// Strip `ChainExpression` / `TSNonNullExpression` wrappers
/// and check whether they wrap a [`MemberExpression`].
///
/// Equivalent to Prettier's `isMemberExpression(stripChainElementWrappers(node))`;
/// the member-expression sibling of [`as_call_expression_without_chain_wrappers`].
pub fn is_member_expression_without_chain_wrappers(expression: &Expression<'_>) -> bool {
    match expression {
        Expression::TSNonNullExpression(non_null) => {
            is_member_expression_without_chain_wrappers(&non_null.expression)
        }
        Expression::ChainExpression(chain) => match &chain.expression {
            ChainElement::TSNonNullExpression(non_null) => {
                is_member_expression_without_chain_wrappers(&non_null.expression)
            }
            element => element.as_member_expression().is_some(),
        },
        _ => expression.as_member_expression().is_some(),
    }
}

/// Where the comments printed before an expression end:
/// at the first paren the output prints at its left edge (its own, or one of what it starts with), or else at its leftmost leaf.
/// So the ones in the dropped parens there (the span starts at the outermost source `(`)
/// lead the outermost node, where a second pass finds them.
/// ```js
/// (/* c */ a).b || c;
/// // ->
/// /* c */ a.b || c;
/// ```
/// They end before a suppression in dropped parens too, which is for what is in them
/// (not for [outer_comments_end]: a parent only leaves the ones behind alone).
/// The span's start when there is no such comment.
///
/// For who prints them, a node's generated `fmt`. The same comments are asked for, and have to be the same, by
/// a layout decided before the node prints ([expression_comments_start])
/// and by a parent printing them before a token of its own ([outer_comments_end]).
pub fn left_edge_comments_start<'a>(node: &AstNodes<'_, 'a>, f: &JsFormatter<'_, 'a>) -> u32 {
    let start = node.span().start;
    if !has_comment_up_to_leaf(start, f) {
        return start;
    }
    paren_comments_start(node, f).unwrap_or_else(|| inner_comments_end(node, f))
}

/// [left_edge_comments_start] inside the parens of `node` itself: the comments up to there lead its content.
pub fn inner_comments_end<'a>(node: &AstNodes<'_, 'a>, f: &JsFormatter<'_, 'a>) -> u32 {
    let start = node.span().start;
    let end = left_side_comments_start(node, f);
    if end == start {
        return start;
    }
    let comments = f.comments();
    comments
        .all_comments_in_range(start, end)
        .find(|comment| comments.is_suppression_comment(comment))
        .map_or(end, |comment| comment.span.start)
}

/// Where the comments inside the parens around what `node` starts with start, its leftmost leaf without such parens.
fn left_side_comments_start<'a>(node: &AstNodes<'_, 'a>, f: &JsFormatter<'_, 'a>) -> u32 {
    let start = node.span().start;
    let comments = f.context().comments();
    if !has_comment_up_to_leaf(start, f)
        // Printed as written, with the ones in its dropped parens
        || comments.is_suppressed(start)
    {
        return start;
    }
    let leaf_start = leaf_start_of(node, f);
    // The common case, an annotated call: before the walk, which allocates.
    // Without parens in the source these get none (`/* @__PURE__ */ a.b(c)`)
    if leaf_start == start
        && iter::successors(LeftSide::of(node, false), |side| side.left()).all(|side| {
            matches!(
                side,
                LeftSide::Expression(
                    Expression::Identifier(_)
                        | Expression::ThisExpression(_)
                        | Expression::StaticMemberExpression(_)
                        | Expression::ComputedMemberExpression(_)
                        | Expression::CallExpression(_)
                )
            )
        })
    {
        return leaf_start;
    }
    let suppression = comments
        .all_comments_in_range(start, leaf_start)
        .find(|comment| comments.is_suppression_comment(comment));
    for side in left_sides_of(node, f) {
        let paren_start = match side {
            ExpressionLeftSide::Expression(expression) => {
                paren_comments_start(&expression.as_kind().as_ast_nodes(), f)
            }
            // Never in parens but a cast's
            _ => cast_comments_start(side.span(), f),
        };
        if let Some(paren_start) = paren_start {
            return paren_start;
        }
        // Printed as written: no parens are added in it
        if suppression.is_some_and(|comment| comment.span.start < side.span().start) {
            break;
        }
    }
    leaf_start
}

/// Where the comments inside the parens the output prints around `node` start, `None` when it prints none for them.
/// Every question about the side of such a `(` a comment is on is answered from here.
///
/// - Source parens the output keeps, a cast's included, hold all of theirs
/// - Added ones hold a comment binding to what `node` starts with (`Comments::is_binding_comment`), and what is behind it,
///   from in front of the node or from its dropped parens:
/// ```js
/// /* @__PURE__ */ a() % b * c;
/// // ->
/// (/* @__PURE__ */ a() % b) * c;
/// ```
fn paren_comments_start<'a>(node: &AstNodes<'_, 'a>, f: &JsFormatter<'_, 'a>) -> Option<u32> {
    if let Some(start) = source_paren_comments_start(node, f) {
        return Some(start);
    }
    if !node.needs_parentheses(f) {
        return None;
    }
    let start = node.span().start;
    let comments = f.context().comments();
    let first = if let Some((_, bound)) = comments.split_binding_comment_before(start) {
        bound.first()?
    } else {
        let first = comments
            .all_comments_in_range(start, leaf_start_of(node, f))
            .find(|comment| comments.is_binding_comment(comment))?;
        // Not one inside parens of the source on the way
        let is_inside = left_sides_of(node, f).any(|side| {
            matches!(side, ExpressionLeftSide::Expression(expression)
                if source_paren_comments_start(&expression.as_kind().as_ast_nodes(), f)
                    .is_some_and(|start| start <= first.span.start))
        });
        if is_inside {
            return None;
        }
        first
    };
    // A pure annotation is for the call around these: none starts inside their own parens
    // (`(/* @__PURE__ */ function () {}()).a` -> `/* @__PURE__ */ (function () {})().a`)
    let is_for_call = matches!(
        node,
        AstNodes::Function(_)
            | AstNodes::ArrowFunctionExpression(_)
            | AstNodes::Class(_)
            | AstNodes::ObjectExpression(_)
    ) && Comments::is_pure_comment(first);
    (!is_for_call).then_some(first.span.start)
}

/// [paren_comments_start] of source parens.
fn source_paren_comments_start<'a>(
    node: &AstNodes<'_, 'a>,
    f: &JsFormatter<'_, 'a>,
) -> Option<u32> {
    let span = node.span();
    if let Some(start) = cast_comments_start(span, f) {
        return Some(start);
    }
    // The braces hug the parens of an arrow's body: none on a line of its own in between
    if is_hugged_arrow_body(node) {
        return f.comments().inline_block_run_start(span.start);
    }
    (node.needs_parentheses(f) && is_parenthesized_in_source(span, node.parent(), f))
        .then(|| f.comments().comment_run_start(span.start))
}

fn is_hugged_arrow_body(node: &AstNodes<'_, '_>) -> bool {
    matches!(node, AstNodes::ObjectExpression(object)
        if matches!(object.parent(), AstNodes::ArrowFunctionExpression(_)))
}

/// The left edge of `node`, itself left out.
fn left_sides_of<'a, 'b>(
    node: &AstNodes<'b, 'a>,
    f: &JsFormatter<'_, 'a>,
) -> impl Iterator<Item = ExpressionLeftSide<'a, 'b>> {
    let allocator = f.allocator();
    iter::successors(ExpressionLeftSide::left_of(node, false, allocator), |side| {
        side.left(allocator)
    })
}

/// Where the inside of the parens around an expression starts when it prints as a block ([write_in_kept_parens]):
/// source parens the output keeps, or added ones ([paren_comments_start]).
/// `None` for JSX, which prints its parens itself, and for an object as an arrow's body, whose braces hug them.
///
/// A kept pair holds every comment in it: here in a block, or on the line when all are same-line block ones
/// (`block_comments_inside_source_parens`, [paren_comments_start]).
/// Whoever prints or hides a comment around such a pair asks these, or what is built on them
/// ([outer_comments_end] before the `(`, `kept_parens_content_end` behind the `)`), never the source:
/// otherwise a comment prints on the other side of the paren.
#[inline]
pub fn paren_block_start<'a>(node: &AstNodes<'_, 'a>, f: &JsFormatter<'_, 'a>) -> Option<u32> {
    // Asked for most expressions: inlined where the kind of the node is known
    let span = node.span();
    if f.comments().may_have_comment_beside(span) || may_have_left_edge_comment(span.start, f) {
        paren_block_start_beside_comment(node, span, f)
    } else {
        None
    }
}

#[cold]
fn paren_block_start_beside_comment<'a>(
    node: &AstNodes<'_, 'a>,
    span: Span,
    f: &JsFormatter<'_, 'a>,
) -> Option<u32> {
    if matches!(node, AstNodes::JSXElement(_) | AstNodes::JSXFragment(_))
        || is_hugged_arrow_body(node)
        || !node.needs_parentheses(f)
        // A function called in place in a cast (`/** @type {T} */ ((() => a)())`) is no target of it
        || (is_cast_target(span, f)
            && !matches!(node, AstNodes::Function(_) | AstNodes::ArrowFunctionExpression(_)))
    {
        return None;
    }
    let start = paren_comments_start(node, f)?;
    let comments = f.comments();
    // The ones inside the parens of what it starts with are in the block of those
    let mut leading = comments.all_comments_in_range(start, left_side_comments_start(node, f));
    let breaks = if is_parenthesized_in_source(span, node.parent(), f) {
        leading.any(Comment::followed_by_newline)
            || comments.has_line_before_closing_paren(span.end)
    } else {
        leading.any(|comment| comments.is_line_or_own_line_comment(comment))
    };
    breaks.then_some(start)
}

/// Writes an expression's `content`, `in_parens` or not, with every comment of its kept source parens inside them,
/// in a block when one of them needs a line of its own:
/// ```js
/// (
///   // c
///   a || b
/// ).d;
/// ```
/// A JSDoc comment types a function only from inside them.
pub fn write_in_kept_parens<'a>(
    node: &AstNodes<'_, 'a>,
    in_parens: bool,
    content: &impl Format<'a, JsFormatContext<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    if !in_parens || paren_block_start(node, f).is_none() {
        return content.fmt(f);
    }
    let block = format_with(|f| {
        // Those in dropped parens at the left edge too
        let span = node.span();
        let end = inner_comments_end(node, f);
        let comments = f.context().comments().comments_before(end);
        write!(f, [FormatLeadingComments::Comments(comments), content]);
        // And those at the right edge
        if is_parenthesized_in_source(span, node.parent(), f) {
            let end = f.comments().position_after_character(span.end, b')');
            write!(
                f,
                FormatTrailingComments::Comments(f.context().comments().comments_before(end))
            );
        }
    });
    let outer = f.context_mut().comments_mut().set_paren_block(node.span());
    write!(f, block_indent(&block));
    f.context_mut().comments_mut().set_paren_block(outer);
}

/// [left_edge_comments_start] for a parent, asking before the node prints.
pub fn outer_comments_end<'a>(
    expression: &AstNode<'_, 'a, Expression<'a>>,
    f: &JsFormatter<'_, 'a>,
) -> u32 {
    // Asked for most expressions: before creating the node
    let start = expression.span().start;
    if !has_comment_up_to_leaf(start, f) {
        return start;
    }
    let node = expression.as_kind();
    let node = node.as_ast_nodes();
    paren_comments_start(&node, f).unwrap_or_else(|| left_side_comments_start(&node, f))
}

/// [left_edge_leaf_start] of an expression, for the layout decisions made before it prints.
/// Past a binding comment too: whichever side of a `(` it prints on, a second pass finds it before the leaf.
/// Never ask from `span().start`: a comment in dropped parens would change the layout on the second pass only.
pub fn expression_comments_start<'a>(
    expression: &AstNode<'_, 'a, Expression<'a>>,
    f: &JsFormatter<'_, 'a>,
) -> u32 {
    // Asked for most expressions: before creating the node
    let start = expression.span().start;
    if !has_comment_up_to_leaf(start, f) {
        return start;
    }
    left_edge_leaf_start(&expression.as_kind().as_ast_nodes(), f)
}

/// Whether a comment may be right after the `(`s at `start`.
/// Without one no comment is before the leaf, so any position up to it answers a query for them the same.
#[inline]
pub fn may_have_left_edge_comment(start: u32, f: &JsFormatter<'_, '_>) -> bool {
    f.source_text().next_byte_skipping(start, |b| b == b'(' || b.is_ascii_whitespace())
        == Some(b'/')
}

/// Whether a comment may be pending before the expression at `start`, the ones in dropped parens at its left edge included.
#[inline]
pub fn has_comment_up_to_leaf(start: u32, f: &JsFormatter<'_, '_>) -> bool {
    f.comments().has_comment_before(start) || may_have_left_edge_comment(start, f)
}

/// Writes a `for` head's `inner` in its parens, which take no line break except for a comment ending its line right behind the `(`
/// (`left_start`: [left_edge_leaf_start] of `inner`, which ends at `end`).
pub fn write_for_head<'a>(
    left_start: impl FnOnce(&JsFormatter<'_, 'a>) -> u32,
    end: u32,
    inner: &impl Format<'a, JsFormatContext<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    // Not for a line comment at its end, which may be one of its operands'
    if f.comments().has_comment_before(end)
        && f.comments().has_leading_own_line_comment(left_start(f))
    {
        let comments = f.context().comments().comments_before_character(end, b')');
        let end = comments.last().map_or(end, |comment| comment.span.end);
        write!(f, ["(", block_indent(&format_block_up_to(inner, end)), ")"]);
    } else {
        write!(f, ["(", inner, ")"]);
    }
}

/// Writes a computed `key`, ending at `end`, in its `[ ]`: as a block when a comment in it needs a line of its own.
/// The ones behind the `]` are left.
/// ```js
/// a = {
///   [
///     /* c */
///     b
///   ]: 1,
/// };
/// ```
/// `left_start`: [left_edge_leaf_start] of the key. `parent_end`: where the node of the key ends.
pub fn write_computed_key<'a>(
    left_start: impl FnOnce(&JsFormatter<'_, 'a>) -> u32,
    end: u32,
    parent_end: u32,
    key: &impl Format<'a, JsFormatContext<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    // The common case. Its trailing pass claims none behind the parent
    if !f.comments().has_comment_before(parent_end) {
        return write!(f, ["[", key, "]"]);
    }
    let comments = f.context().comments();
    let trailing = comments.comments_before_character(end, b']');
    let content_end = trailing.last().map_or(end, |comment| comment.span.end);
    let is_block = trailing.iter().any(breaks_line)
        // One inside the key breaks it too (`[(// c` + break + `a + b) * c]`)
        || comments
            .comments_before_iter(end)
            .any(|c| c.is_line() || (c.preceded_by_newline() && c.followed_by_newline()))
        || (comments.has_comment_before(end)
            && comments.has_leading_own_line_comment(left_start(f)));
    write!(f, "[");
    if is_block {
        write!(f, block_indent(&format_block_up_to(key, content_end)));
    } else {
        format_content_hiding_comments_after(key, content_end, f);
    }
    write!(f, "]");
}

/// `content` without the comments behind `end`, then the own-line ones before it that it deferred.
fn format_block_up_to<'a>(
    content: &impl Format<'a, JsFormatContext<'a>>,
    end: u32,
) -> impl Format<'a, JsFormatContext<'a>> {
    format_with(move |f| {
        format_content_without_comments_after(content, end, f);
        let comments = f.context().comments().comments_before(end);
        write!(f, FormatTrailingComments::Comments(comments));
    })
}

/// The first half of [`left_edge_leaf_start`]: the leaf, whether parens on the way are kept or not.
pub fn leaf_start_through_parens<'b>(
    start: u32,
    sides: impl Iterator<Item = LeftSide<'b>>,
    comments: &Comments<'_>,
) -> u32 {
    let mut leaf_start = start;
    for side in sides {
        let span = side.span();
        if !comments.is_only_parens_between(leaf_start, span.start) {
            break;
        }
        leaf_start = span.start;
        // Printed verbatim, with the comments inside it
        if comments.has_trailing_suppression_comment(span.end) {
            break;
        }
    }
    leaf_start
}

/// The start of the leftmost leaf of `node`, reached through source parens and comments only
/// (`(<T>a) = b` stops at the `<`), of the suppressed node on the way, or of the comments kept parens hold in a block.
pub fn left_edge_leaf_start<'a>(node: &AstNodes<'_, 'a>, f: &JsFormatter<'_, 'a>) -> u32 {
    let leaf_start = leaf_start_of(node, f);
    let start = node.span().start;
    if !f.comments().has_any_comment_in_range(start, leaf_start)
        // One before the node is in a block when its parens are added (`paren_block_start`)
        && !f
            .comments()
            .split_binding_comment_before(start)
            .is_some_and(|(_, bound)| bound.iter().any(Comment::is_line))
    {
        return leaf_start;
    }
    // Those in a block all stay inside ([write_in_kept_parens])
    left_sides_of(node, f)
        .take_while(|side| side.span().start <= leaf_start)
        .find_map(|side| match side {
            ExpressionLeftSide::Expression(expression) => {
                paren_block_start(&expression.as_kind().as_ast_nodes(), f)
            }
            _ => None,
        })
        .map_or(leaf_start, |block_start| leaf_start.min(block_start))
}

/// [leaf_start_through_parens] from the start of `node`.
fn leaf_start_of<'a>(node: &AstNodes<'_, 'a>, f: &JsFormatter<'_, 'a>) -> u32 {
    let sides = iter::successors(LeftSide::of(node, false), |side| side.left());
    leaf_start_through_parens(node.span().start, sides, f.comments())
}
