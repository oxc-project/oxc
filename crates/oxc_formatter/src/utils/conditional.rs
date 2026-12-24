use std::ops::Deref;

use oxc_ast::ast::*;
use oxc_span::{GetSpan, Span};

use crate::{
    Format,
    ast_nodes::{AstNode, AstNodeKind, AstNodes},
    formatter::{
        JsFormatter,
        comments::Comments,
        prelude::*,
        trivia::{
            FormatCommentBeforeContent, FormatLeadingComments, FormatTrailingComments,
            end_line_of_waiting_comment,
        },
    },
    parentheses::{NeedsParentheses, is_parenthesized_in_source},
    print::{
        host_pipe,
        semicolon::{kept_parens_content_end, write_comments_inside_source_parens},
        union_prints_itself,
    },
    utils::{
        expression::{left_edge_comments_start, may_have_left_edge_comment, outer_comments_end},
        format_node_without_trailing_comments::{
            FormatExpressionWithoutTrailingComments, FormatNodeWithoutTrailingComments,
            format_content_hiding_comments_after, write_right_edge,
        },
        statement_body::{
            has_line_ending_comment_before_type, write_behind_operator, write_indented_if,
        },
        typecast::{breaks_line, is_inline_block},
    },
    write,
};

/// Whether `conditional` holds a JSX element in its test or branches, through nested conditionals:
/// in a JSX file, it prints as a JSX chain, which re-adds the branches' parens.
pub fn is_jsx_chain(conditional: &ConditionalExpression<'_>) -> bool {
    fn has_jsx_expression(expr: &Expression) -> bool {
        expr.is_jsx()
            || matches!(expr, Expression::ConditionalExpression(conditional) if is_jsx_chain(conditional))
    }
    has_jsx_expression(&conditional.test)
        || has_jsx_expression(&conditional.consequent)
        || has_jsx_expression(&conditional.alternate)
}

pub enum ConditionalLike<'a, 'b> {
    ConditionalExpression(&'b AstNode<'b, 'a, ConditionalExpression<'a>>),
    TSConditionalType(&'b AstNode<'b, 'a, TSConditionalType<'a>>),
}

impl<'a> ConditionalLike<'a, '_> {
    #[inline]
    fn span(&self) -> Span {
        match self {
            ConditionalLike::ConditionalExpression(expr) => expr.span,
            ConditionalLike::TSConditionalType(ty) => ty.span,
        }
    }

    #[inline]
    fn parent(&self) -> &AstNodes<'_, 'a> {
        match self {
            ConditionalLike::ConditionalExpression(expr) => expr.parent(),
            ConditionalLike::TSConditionalType(ty) => ty.parent(),
        }
    }
}

/// Layout information for a conditional expression to determine formatting strategy
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConditionalLayout {
    /// This conditional isn't a child of another conditional.
    ///
    /// ```javascript
    /// return a ? b : c;
    /// ```
    Root {
        /// Whether this is part of a JSX conditional chain
        jsx_chain: bool,
    },
    /// Conditional that is the `test` of another conditional.
    ///
    /// ```javascript
    /// (
    ///     a              // <-- Note the extra indent here
    ///         ? b
    ///         : c
    ///  )
    ///     ? d
    ///     : e;
    /// ```
    NestedTest,
    /// Conditional that is the `consequent` of another conditional.
    ///
    /// ```javascript
    /// condition1
    ///     ? condition2
    ///         ? consequent2 // <-- consequent and alternate gets indented
    ///         : alternate2
    ///     : alternate1;
    /// ```
    NestedConsequent,
    /// Conditional that is the `alternate` of another conditional.
    ///
    /// The `test` condition of a nested alternated is aligned with the parent's `:`.
    ///
    /// ```javascript
    /// outerCondition
    ///     ? consequent
    ///     : nestedAlternate +
    ///       binary + // <- notice how the content is aligned to the `: `
    ///     ? consequentOfnestedAlternate
    ///     : alternateOfNestedAlternate;
    /// ```
    NestedAlternate,
}

impl ConditionalLayout {
    #[inline]
    fn is_root(self) -> bool {
        matches!(self, Self::Root { .. })
    }

    #[inline]
    fn is_nested_test(self) -> bool {
        matches!(self, Self::NestedTest)
    }

    #[inline]
    fn is_nested_alternate(self) -> bool {
        matches!(self, Self::NestedAlternate)
    }

    #[inline]
    fn is_jsx_chain(self) -> bool {
        matches!(self, Self::Root { jsx_chain: true })
    }
}

/// The end of `node` past the source pair it re-prints, with or without a comment inside:
/// the `)` of a sequence that breaks is on a line of its own, a comment behind it is still on the node's line.
fn kept_parens_end<'a>(node: &AstNode<'_, 'a, Expression<'a>>, f: &JsFormatter<'_, 'a>) -> u32 {
    if node.needs_parentheses(f) && is_parenthesized_in_source(node.span(), node.parent(), f) {
        f.comments().position_after_character(node.span().end, b')')
    } else {
        kept_parens_content_end(node, f)
    }
}

fn format_trailing_comments<'a>(
    mut start: u32,
    end: u32,
    operator: u8,
    f: &mut JsFormatter<'_, 'a>,
) {
    let mut get_comments = |f: &mut JsFormatter<'_, 'a>| -> &'a [Comment] {
        let comments = f.context().comments().unprinted_comments();
        if comments.is_empty() {
            return &[];
        }

        let source_text = f.context().source_text();
        let mut index_before_operator = None;
        for (index, comment) in comments.iter().enumerate() {
            // This comment is after the `end` position, so we stop here and return the comments before this comment
            if comment.span.end > end {
                return &comments[..index_before_operator.unwrap_or(index)];
            }

            // `a /* c1 */ /* c2 */ ? b : c`
            //   ^        ^        ^
            //   |        |        |
            //   |        |        |
            //  these are the gaps between comments
            // If this comment is in a new line, we stop here and return the comments before this comment.
            // A comment starting before `start` is in the preceding node's dropped parens,
            // an own-line one its trailing pass deferred, so keep deferring it:
            // ```js
            // a ? (b ? c : (d
            // // comment
            // )) : e;
            // ```
            if comment.span.start < start
                || source_text.contains_newline_between(start, comment.span.start)
            {
                return &comments[..index];
            }
            // Store the index of the first comment behind the operator:
            // if no line comment or no new line is found, then return all comments before operator
            if index_before_operator.is_none()
                && source_text.bytes_contain(start, comment.span.start, operator)
            {
                index_before_operator = Some(index);
            }
            // One binding to the branch behind the operator stays right before it:
            // `a ? /** @type {T} */` + break + `// c` + break + `(b) : d`
            if let Some(index) = index_before_operator
                && f.comments().is_binding_comment(comment)
            {
                return &comments[..index];
            }
            // If this comment is a line comment or an end of line comment, so we stop here and return the comments with this comment
            if comment.is_line() || comment.followed_by_newline() {
                return &comments[..=index];
            }

            // Update the start position for the next iteration
            start = comment.span.end;
        }

        &comments[..index_before_operator.unwrap_or(comments.len())]
    };

    let comments = get_comments(f);
    FormatTrailingComments::Comments(comments).fmt(f);
}

impl<'a> FormatConditionalLike<'a, '_> {
    /// Determines the layout of this conditional based on its parent
    fn layout(&self, f: &JsFormatter<'_, 'a>) -> ConditionalLayout {
        let self_span = self.span();

        match self.parent() {
            AstNodes::ConditionalExpression(parent) => {
                let parent_expr = parent.as_ref();
                if parent_expr.test.span() == self_span {
                    ConditionalLayout::NestedTest
                } else if parent_expr.consequent.span() == self_span {
                    ConditionalLayout::NestedConsequent
                } else {
                    ConditionalLayout::NestedAlternate
                }
            }
            AstNodes::TSConditionalType(parent) => {
                let parent_type = parent.as_ref();
                // For TS conditional types, both check_type and extends_type are part of the test
                let is_test = parent_type.check_type.span() == self_span
                    || parent_type.extends_type.span() == self_span;
                if is_test {
                    ConditionalLayout::NestedTest
                } else if parent_type.true_type.span() == self_span {
                    ConditionalLayout::NestedConsequent
                } else {
                    ConditionalLayout::NestedAlternate
                }
            }
            _ => {
                let jsx_chain =
                    f.context().source_type().is_jsx() && self.is_jsx_conditional_chain();
                ConditionalLayout::Root { jsx_chain }
            }
        }
    }

    /// Checks if this conditional expression contains JSX elements
    #[inline]
    fn is_jsx_conditional_chain(&self) -> bool {
        match self.conditional {
            ConditionalLike::ConditionalExpression(conditional) => is_jsx_chain(conditional),
            ConditionalLike::TSConditionalType(_) => false, // Types can't contain JSX
        }
    }

    /// It is desired to add an extra indent if this conditional is a ConditionalExpression and is directly inside
    /// of a member chain:
    ///
    /// ```javascript
    /// // Input
    /// return (a ? b : c).member
    ///
    /// // Default
    /// return (a
    ///     ? b
    ///     : c
    /// ).member
    ///
    /// // Preferred
    /// return (
    ///     a
    ///         ? b
    ///         : c
    /// ).member
    /// ```
    fn should_extra_indent(&self, layout: ConditionalLayout) -> bool {
        if !layout.is_root() {
            return false;
        }

        // Only check for ConditionalExpression, not TS types
        let ConditionalLike::ConditionalExpression(expr) = self.conditional else {
            return false;
        };

        let mut expression_span = expr.span;
        let mut parent = expr.parent();

        // This tries to find the start of a member chain by iterating over all ancestors of the conditional.
        // The iteration "breaks" as soon as a non-member-chain node is found.
        loop {
            match parent {
                AstNodes::ChainExpression(chain) => {
                    if chain.expression.span() == expression_span {
                        expression_span = chain.span();
                        parent = chain.parent();
                    } else {
                        break;
                    }
                }
                member if member.is_member_object_span(expression_span) => {
                    expression_span = member.span();
                    parent = member.parent();
                }
                AstNodes::CallExpression(call) => {
                    if call.callee.span() == expression_span {
                        expression_span = call.span();
                        parent = call.parent();
                    } else {
                        break;
                    }
                }
                AstNodes::TSNonNullExpression(assertion) => {
                    if assertion.expression.span() == expression_span {
                        expression_span = assertion.span();
                        parent = assertion.parent();
                    } else {
                        break;
                    }
                }
                AstNodes::NewExpression(new_expr) => {
                    parent = new_expr.parent();
                    if new_expr.callee.span() == expression_span {
                        expression_span = new_expr.span();
                    }
                    break;
                }
                AstNodes::TSAsExpression(as_expr) => {
                    parent = as_expr.parent();
                    if as_expr.expression.span() == expression_span {
                        expression_span = as_expr.span();
                    }
                    break;
                }
                AstNodes::TSSatisfiesExpression(satisfies) => {
                    parent = satisfies.parent();
                    if satisfies.expression.span() == expression_span {
                        expression_span = satisfies.span();
                    }
                    break;
                }
                _ => break,
            }
        }

        // If we didn't find a member chain, no extra indent
        if expression_span == self.span() {
            return false;
        }

        // Check if the parent context requires extra indentation
        match parent {
            AstNodes::VariableDeclarator(decl) => {
                decl.init.as_ref().is_some_and(|init| init.span() == expression_span)
            }
            AstNodes::ReturnStatement(ret) => {
                ret.argument.as_ref().is_some_and(|arg| arg.span() == expression_span)
            }
            AstNodes::ThrowStatement(throw) => throw.argument.span() == expression_span,
            AstNodes::UnaryExpression(unary) => unary.argument.span() == expression_span,
            AstNodes::YieldExpression(yield_expr) => {
                yield_expr.argument.as_ref().is_some_and(|arg| arg.span() == expression_span)
            }
            AstNodes::AwaitExpression(await_expr) => await_expr.argument.span() == expression_span,
            AstNodes::AssignmentExpression(assign) => assign.right.span() == expression_span,
            _ => false,
        }
    }

    /// Formats the test part of the conditional
    fn format_test<'f>(&self, f: &mut JsFormatter<'f, 'a>, layout: ConditionalLayout) {
        let format_inner = format_with(|f| {
            let (start, end) = match self.conditional {
                ConditionalLike::ConditionalExpression(conditional) => {
                    write!(f, FormatExpressionWithoutTrailingComments(&conditional.test()));
                    // The common case
                    if !has_comment_up_to_leaf(conditional.consequent.span().start, f) {
                        return;
                    }
                    (
                        kept_parens_end(&conditional.test(), f),
                        branch_outer_end(conditional, &conditional.consequent(), f),
                    )
                }
                ConditionalLike::TSConditionalType(conditional) => {
                    // Those before the keyword trail the check type; the ones after it lead the extends type
                    // (`extends // a` + break + `// b` + break + `X`), in order, each keeping its line
                    // (one ending or starting a line before the keyword joins them: no line break may precede `extends`)
                    let extends_type = conditional.extends_type();
                    let check_type = conditional.check_type();
                    if f.comments().has_trailing_suppression_comment(check_type.span().end) {
                        // The suppressed check type prints with its comment and parens
                        write!(f, check_type);
                    } else {
                        write!(f, FormatNodeWithoutTrailingComments(&check_type));
                        let (before_keyword, _) =
                            f.context().comments().split_at_token_before(extends_type.span().start);
                        if !before_keyword.iter().any(breaks_line) {
                            write!(f, FormatTrailingComments::Comments(before_keyword));
                        }
                    }
                    write!(f, [space(), "extends"]);
                    let leads = has_line_ending_comment_before_type(&extends_type, f);
                    let extends_type = FormatNodeWithoutTrailingComments(&extends_type);
                    // One level deeper than the `?` and the `:`
                    let content = format_with(|f| write_behind_operator(&extends_type, leads, f));
                    write_indented_if(leads, &content, f);
                    (conditional.extends_type.span().end, conditional.true_type.span().start)
                }
            };

            format_trailing_comments(start, end, b'?', f);
        });

        if layout.is_nested_alternate() {
            // The leading comment should not be printed in the the `align`
            let start = match self.conditional {
                ConditionalLike::ConditionalExpression(conditional) => {
                    left_edge_comments_start(&AstNodes::ConditionalExpression(conditional), f)
                }
                ConditionalLike::TSConditionalType(conditional) => conditional.span.start,
            };
            let comments = f.context().comments().comments_before(start);
            FormatLeadingComments::Comments(comments).fmt(f);

            write!(f, [align(2, &format_inner)]);
        } else {
            write!(f, format_inner);
        }
    }

    /// Formats the consequent and alternate with proper formatting
    fn format_consequent_and_alternate<'f>(&self, f: &mut JsFormatter<'f, 'a>) {
        let (consequent, alternate) = match self.conditional {
            ConditionalLike::ConditionalExpression(conditional) => {
                (conditional.consequent.span(), conditional.alternate.span())
            }
            ConditionalLike::TSConditionalType(conditional) => {
                (conditional.true_type.span(), conditional.false_type.span())
            }
        };
        write_operator("?", consequent.start, f);
        // Asked once the comments before the branch are printed
        let outer_end = |is_alternate: bool, f: &JsFormatter<'_, 'a>| match self.conditional {
            ConditionalLike::ConditionalExpression(conditional) => {
                let branch =
                    if is_alternate { conditional.alternate() } else { conditional.consequent() };
                branch_outer_end(conditional, &branch, f)
            }
            ConditionalLike::TSConditionalType(conditional) => type_branch_outer_end(
                if is_alternate { &conditional.false_type } else { &conditional.true_type },
                f,
            ),
        };

        let format_consequent = format_with(|f| {
            let content = format_with(|f| match self.conditional {
                ConditionalLike::ConditionalExpression(conditional) => {
                    write!(f, FormatExpressionWithoutTrailingComments(&conditional.consequent()));
                }
                ConditionalLike::TSConditionalType(conditional) => {
                    write!(f, FormatNodeWithoutTrailingComments(&conditional.true_type()));
                }
            });
            let format_consequent_with_trailing_comments = format_with(|f| {
                // The common case
                if !has_comment_up_to_leaf(alternate.start, f) {
                    return content.fmt(f);
                }
                let needs_parentheses = |f: &JsFormatter<'_, 'a>| match self.conditional {
                    ConditionalLike::ConditionalExpression(conditional) => {
                        conditional.consequent().needs_parentheses(f)
                    }
                    ConditionalLike::TSConditionalType(_) => false,
                };
                write_branch_comments(consequent.start, outer_end(false, f), needs_parentheses, f);
                // One behind the `:` is for the alternate
                let end = if f.comments().has_comment_in_range(consequent.end, alternate.start) {
                    f.comments().position_after_character(consequent.end, b':')
                } else {
                    alternate.start
                };
                format_content_hiding_comments_after(&content, end, f);
                // Behind the `)` it keeps
                let (consequent_end, alternate_end) = match self.conditional {
                    ConditionalLike::ConditionalExpression(conditional) => {
                        (kept_parens_end(&conditional.consequent(), f), outer_end(true, f))
                    }
                    ConditionalLike::TSConditionalType(_) => (consequent.end, alternate.start),
                };
                format_trailing_comments(consequent_end, alternate_end, b':', f);
            });

            let format_consequent_with_proper_indentation = format_with(|f| {
                if f.options().indent_style.is_space() {
                    write!(f, [align(2, &format_consequent_with_trailing_comments)]);
                } else {
                    write!(f, [indent(&format_consequent_with_trailing_comments)]);
                }
            });

            let is_nested_consequent = match self.conditional {
                ConditionalLike::ConditionalExpression(conditional) => {
                    matches!(conditional.consequent, Expression::ConditionalExpression(_))
                }
                ConditionalLike::TSConditionalType(conditional) => {
                    matches!(conditional.true_type, TSType::TSConditionalType(_))
                }
            };

            if is_nested_consequent {
                // Add parentheses around the consequent if it is a conditional expression and fits on the same line
                // so that it's easier to identify the parts that belong to a conditional expression.
                // `a ? b ? c: d : e` -> `a ? (b ? c: d) : e`
                write!(
                    f,
                    [
                        if_group_fits_on_line(&token("(")),
                        format_consequent_with_proper_indentation,
                        if_group_fits_on_line(&token(")"))
                    ]
                );
            } else {
                write!(f, format_consequent_with_proper_indentation);
            }
        });

        let format_alternative = format_with(|f| match self.conditional {
            ConditionalLike::ConditionalExpression(conditional) => {
                let alternate = conditional.alternate();
                let parens = conditional.needs_parentheses(f);
                // Re-printing its source pair, the conditional keeps the alternate's comments inside it
                // (`a || (b ? c : (d /* c */))`); otherwise its trailing pass prints them after the whole conditional
                let keeps_comments = parens
                    && f.comments()
                        .has_comment_in_range(alternate.span().start, conditional.span.end)
                    && is_parenthesized_in_source(conditional.span, conditional.parent(), f);
                let fallback = format_with(|f| {
                    if keeps_comments {
                        write!(f, alternate);
                    } else {
                        write!(f, FormatExpressionWithoutTrailingComments(&alternate));
                    }
                });
                write_right_edge(
                    &alternate,
                    conditional.span,
                    |_| parens,
                    &alternate,
                    &fallback,
                    f,
                );
            }
            ConditionalLike::TSConditionalType(conditional) => {
                write!(f, [FormatNodeWithoutTrailingComments(&conditional.false_type())]);
            }
        });
        let format_alternative = format_with(|f| {
            let needs_parentheses = |f: &JsFormatter<'_, 'a>| match self.conditional {
                ConditionalLike::ConditionalExpression(conditional) => {
                    conditional.alternate().needs_parentheses(f)
                }
                ConditionalLike::TSConditionalType(_) => false,
            };
            write_branch_comments(alternate.start, outer_end(true, f), needs_parentheses, f);
            format_alternative.fmt(f);
        });
        let format_alternative = format_with(|f| {
            if f.options().indent_style.is_space() {
                write!(f, [align(2, &format_alternative)]);
            } else {
                write!(f, [indent(&format_alternative)]);
            }
        });

        write!(
            f,
            [
                format_consequent,
                format_with(|f| write_operator(":", alternate.start, f)),
                format_alternative
            ]
        );
    }
}

/// Whether a comment is pending before the branch at `start`, the ones in dropped parens at its left edge included.
fn has_comment_up_to_leaf(start: u32, f: &JsFormatter<'_, '_>) -> bool {
    f.comments().has_comment_before(start) || may_have_left_edge_comment(start, f)
}

/// Where the comments before a `branch` of `conditional` outside the parens it keeps end.
fn branch_outer_end<'a>(
    conditional: &AstNode<'_, 'a, ConditionalExpression<'a>>,
    branch: &AstNode<'_, 'a, Expression<'a>>,
    f: &JsFormatter<'_, 'a>,
) -> u32 {
    // The common case, no comment in the whole conditional
    if f.comments().has_comment_before(conditional.span.end) {
        outer_comments_end(branch, f)
    } else {
        branch.span().start
    }
}

/// [`branch_outer_end`] of a type. A union prints the ones on the line of its first member itself.
fn type_branch_outer_end(ty: &TSType<'_>, f: &JsFormatter<'_, '_>) -> u32 {
    let comments = f.comments();
    let start = ty.span().start;
    if !comments.has_comment_before(start) || !union_prints_itself(ty, comments) {
        return start;
    }
    comments
        .comments_before_iter(start)
        .filter(|comment| {
            // One binding to the union joins it
            comment.followed_by_newline()
                && !(comment.is_block() && comments.is_binding_comment(comment))
        })
        .last()
        .map_or(0, |comment| comment.span.end)
}

/// Writes the `?` or `:` before the branch starting at `start`, on its own line when the conditional breaks.
/// The comments before it move behind it ([`write_branch_comments`]),
/// unless one would bind to the branch from there: a pure annotation or a type cast comment, which does not before the operator.
/// ```js
/// a
///   /* @__PURE__ */
///   ? b()
///   : c;
/// ```
fn write_operator(operator: &'static str, start: u32, f: &mut JsFormatter<'_, '_>) {
    write!(f, soft_line_break_or_space());
    let comments = f.context().comments();
    if comments.has_comment_before(start) {
        let (before, _) = comments.split_at_token_before(start);
        if before.iter().any(|comment| {
            Comments::is_annotation_comment(comment) || comments.is_type_cast_comment(comment)
        }) {
            f.context_mut().comments_mut().carry_suppression(before, start);
            write!(f, FormatLeadingComments::Comments(before));
        }
    }
    write!(f, [token(operator), space()]);
}

/// Writes the comments leading the branch starting at `start` right behind its `?` or `:`,
/// also those alone on their lines before it, each line or block one keeping the break after it:
/// ```js
/// a
///   ? // why b
///     b
///   : /* why c */
///     c;
/// ```
/// `outer_end`: where the ones outside the parens the branch keeps end.
/// One binding to the branch joins it.
/// A type cast comment and what follows it are left to the branch,
/// as is any binding one when the branch gets parens (`needs_parentheses`): it is for what is inside them.
/// A suppression before the operator still targets the branch.
fn write_branch_comments<'a>(
    start: u32,
    outer_end: u32,
    needs_parentheses: impl Fn(&JsFormatter<'_, 'a>) -> bool,
    f: &mut JsFormatter<'_, 'a>,
) {
    let comments = f.context().comments();
    if !comments.has_comment_before(outer_end) {
        return;
    }
    let leading = comments.comments_before(outer_end);
    let len = leading
        .iter()
        .position(|comment| {
            comments.is_type_cast_comment(comment)
                || (comments.is_binding_comment(comment) && needs_parentheses(f))
        })
        .unwrap_or(leading.len());
    let comments = &leading[..len];
    end_line_of_waiting_comment(f);
    f.context_mut().comments_mut().carry_suppression(comments, start);
    for comment in comments {
        write!(f, FormatCommentBeforeContent::new(comment));
        match f.source_text().lines_after(comment.span.end) {
            _ if is_inline_block(comment) => write!(f, space()),
            1 if comment.is_block() && f.comments().is_binding_comment(comment) => {
                write!(f, space());
            }
            0 | 1 => write!(f, hard_line_break()),
            _ => write!(f, empty_line()),
        }
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for ConditionalLike<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        FormatConditionalLike {
            conditional: self,
            options: FormatConditionalLikeOptions { jsx_chain: false },
        }
        .fmt(f);
    }
}

struct FormatConditionalLikeOptions {
    /// Whether the parent is a jsx conditional chain.
    /// Gets passed through from the root to the consequent and alternate of [`ConditionalExpression`]s.
    ///
    /// Doesn't apply for [`TSConditionalType`].
    jsx_chain: bool,
}

struct FormatConditionalLike<'a, 'b> {
    conditional: &'b ConditionalLike<'a, 'b>,
    options: FormatConditionalLikeOptions,
}

impl<'a, 'b> Deref for FormatConditionalLike<'a, 'b> {
    type Target = ConditionalLike<'a, 'b>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        self.conditional
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatConditionalLike<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let layout = self.layout(f);
        // The block of its parens indents it already (`write_in_kept_parens`)
        let is_block_in_parens = f.comments().is_in_paren_block(self.span());
        let should_extra_indent = !is_block_in_parens && self.should_extra_indent(layout);
        let is_jsx_chain = self.options.jsx_chain || layout.is_jsx_chain();

        let format_inner = format_with(|f| {
            self.format_test(f, layout);

            let format_tail_with_indent = format_with(|f| {
                if is_jsx_chain
                    && let ConditionalLike::ConditionalExpression(conditional) = self.conditional
                {
                    write!(
                        f,
                        [
                            space(),
                            "?",
                            space(),
                            format_jsx_chain_consequent(&conditional.consequent()),
                            space(),
                            ":",
                            space(),
                            format_jsx_chain_alternate(&conditional.alternate())
                        ]
                    );
                } else {
                    match &layout {
                        ConditionalLayout::Root { .. } | ConditionalLayout::NestedTest => {
                            write!(
                                f,
                                [indent(&format_with(|f| {
                                    self.format_consequent_and_alternate(f);
                                }))]
                            );
                        }
                        // This may look silly but the `dedent` is to remove the outer `align` added by the parent's formatting of the consequent.
                        // The `indent` is necessary to indent the content by one level with a tab.
                        // Adding an `indent` without the `dedent` would result in the `outer` align being converted
                        // into a `indent` + the `indent` added here, ultimately resulting in a two-level indention.
                        ConditionalLayout::NestedConsequent => {
                            write!(
                                f,
                                [dedent(&indent(&format_with(|f| {
                                    self.format_consequent_and_alternate(f);
                                })))]
                            );
                        }
                        ConditionalLayout::NestedAlternate => {
                            self.format_consequent_and_alternate(f);
                        }
                    }
                }
            });

            format_tail_with_indent.fmt(f);

            if let ConditionalLike::ConditionalExpression(conditional) = self.conditional
                && conditional.needs_parentheses(f)
            {
                write_comments_inside_source_parens(self.span(), self.parent(), f);
            }

            // Add a soft line break in front of the closing `)` in case it is the object of a member expression
            // ```text
            // (veryLongCondition
            //      ? a
            //      : b // <- enforce line break here if the conditional breaks
            // ).more // or `)[more]`
            // ```
            // A pipe's left side, too (`(a⏎  ? b⏎  : c⏎) | p`, prettier#5389)
            if !should_extra_indent
                && !is_jsx_chain
                && !is_block_in_parens
                && (self.parent().is_member_object_span(self.span())
                    || host_pipe::is_left_of_pipe(self.span(), self.parent(), f))
            {
                write!(f, [soft_line_break()]);
            }
        });

        let grouped = format_with(|f| {
            if layout.is_root() || layout.is_nested_test() {
                write!(f, [group(&format_inner)]);
            } else {
                format_inner.fmt(f);
            }
        });

        if (layout.is_nested_test() && !is_block_in_parens) || should_extra_indent {
            write!(f, [group(&soft_block_indent(&grouped))]);
        } else {
            grouped.fmt(f);
        }
    }
}

/// Formats JSX consequent with conditional wrapping
fn format_jsx_chain_consequent<'a, 'b>(
    expression: &'b AstNode<'b, 'a, Expression<'a>>,
) -> impl Format<'a, JsFormatContext<'a>> + 'b {
    FormatJsxChainExpression { expression, alternate: false }
}

/// Formats JSX alternate with conditional wrapping
fn format_jsx_chain_alternate<'a, 'b>(
    expression: &'b AstNode<'b, 'a, Expression<'a>>,
) -> impl Format<'a, JsFormatContext<'a>> + 'b {
    FormatJsxChainExpression { expression, alternate: true }
}

/// A [ConditionalExpression] that itself or any of its parent's [ConditionalExpression] have a [JSXElement]
/// as its test, consequent or alternate.
///
/// Parenthesizes the `consequent` and `alternate` if the group breaks except if the expressions are
/// * `null`
/// * `undefined`
/// * or a nested ConditionalExpression in the alternate branch
///
/// ```javascript
/// abcdefgh? (
///   <Element>
///     <Sub />
///     <Sub />
///   </Element>
/// ) : (
///   <Element2>
///     <Sub />
///     <Sub />
///   </Element2>
/// );
/// ```
struct FormatJsxChainExpression<'a, 'b> {
    expression: &'b AstNode<'b, 'a, Expression<'a>>,
    alternate: bool,
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatJsxChainExpression<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let no_wrap = match self.expression.as_ref() {
            Expression::Identifier(ident) => ident.name == "undefined",
            Expression::NullLiteral(_) => true,
            Expression::ConditionalExpression(_) if self.alternate => true,
            _ => false,
        };

        let format_expression = format_with(|f| {
            if let AstNodeKind::ConditionalExpression(conditional) = &self.expression.as_kind() {
                FormatConditionalLike {
                    conditional: &ConditionalLike::ConditionalExpression(conditional),
                    options: FormatConditionalLikeOptions { jsx_chain: true },
                }
                .fmt(f);
            } else {
                self.expression.fmt(f);
            }
        });

        if no_wrap {
            write!(f, [format_expression]);
        } else {
            write!(
                f,
                [
                    if_group_breaks(&token("(")),
                    soft_block_indent(&format_expression),
                    if_group_breaks(&token(")"))
                ]
            );
        }
    }
}
