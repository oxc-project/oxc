use std::ops::Deref;

use crate::{
    ast_nodes::{AstNode, AstNodes},
    format_args,
    formatter::{
        JsFormatter,
        prelude::*,
        trivia::{FormatLeadingComments, end_line_of_waiting_comment, format_trailing_comments},
    },
    print::write_call_tail,
    utils::{
        call_expression::callee_opener,
        format_node_without_trailing_comments::{
            FormatExpressionWithoutTrailingComments, FormatNodeWithoutTrailingComments,
        },
        statement_body::write_comments_before_opener,
        typecast::breaks_line,
    },
    write,
};
use oxc_ast::ast::*;
use oxc_formatter_core::Format;
use oxc_span::{GetSpan, Span};

#[derive(Copy, Clone, Debug)]
pub enum CallExpressionPosition {
    /// At the start of a call chain.
    /// `of` in `of().test`
    Start,
    /// Somewhere in the middle.
    ///
    /// `b` in `a.b().c()`
    Middle,
    /// At the end of a call chain (root)
    /// `c` in `a.b.c()`
    End,
}

/// Data structure that holds the node with its formatted version
#[derive(Clone, Debug)]
pub enum ChainMember<'a, 'b> {
    /// Holds onto a [oxc_ast::ast::StaticMemberExpression]
    StaticMember(&'b AstNode<'b, 'a, StaticMemberExpression<'a>>),
    /// Holds onto a [oxc_ast::ast::PrivateFieldExpression], treated the same as `StaticMember`
    PrivateField(&'b AstNode<'b, 'a, PrivateFieldExpression<'a>>),
    /// Holds onto a [oxc_ast::ast::CallExpression]
    CallExpression {
        expression: &'b AstNode<'b, 'a, CallExpression<'a>>,
        position: CallExpressionPosition,
    },
    /// Holds onto a [oxc_ast::ast::ComputedMemberExpression]
    ComputedMember(&'b AstNode<'b, 'a, ComputedMemberExpression<'a>>),
    TSNonNullExpression(&'b AstNode<'b, 'a, TSNonNullExpression<'a>>),
    /// Any other node that is not one of the above
    /// Are tracked using this variant
    Node(&'b AstNode<'b, 'a, Expression<'a>>),
}

impl<'a, 'b> ChainMember<'a, 'b> {
    pub(crate) const fn is_call_expression(&self) -> bool {
        matches!(self, Self::CallExpression { .. })
    }

    pub const fn is_computed_expression(&self) -> bool {
        matches!(self, Self::ComputedMember { .. })
    }

    /// The object, the property span and the property name of `a.b` or `a.#b`
    pub fn as_non_computed_member(
        &self,
    ) -> Option<(AstNode<'b, 'a, Expression<'a>>, Span, &'a str)> {
        match self {
            Self::StaticMember(member) => {
                let property = &member.inner().property;
                Some((member.object(), property.span, property.name.as_str()))
            }
            Self::PrivateField(member) => {
                let field = &member.inner().field;
                Some((member.object(), field.span, field.name.as_str()))
            }
            _ => None,
        }
    }

    /// Whether a comment ending its line is between the member and what is before it (not for `.b`, which starts a group then)
    pub fn starts_line_behind_comment(&self, f: &JsFormatter<'_, '_>) -> bool {
        let (start, opener) = match self {
            Self::ComputedMember(member) => (member.object.span().end, b'['),
            Self::CallExpression { expression, .. } => {
                (expression.callee.span().end, callee_opener(expression))
            }
            _ => return false,
        };
        f.comments().comments_before_character(start, opener).iter().any(breaks_line)
    }

    pub fn parent(&self) -> &'b AstNodes<'b, 'a> {
        match self {
            Self::StaticMember(member) => member.parent(),
            Self::PrivateField(member) => member.parent(),
            Self::ComputedMember(member) => member.parent(),
            Self::TSNonNullExpression(e) => e.parent(),
            Self::CallExpression { expression, .. } => expression.parent(),
            Self::Node(node) => node.parent(),
        }
    }

    pub fn span(&self) -> oxc_span::Span {
        match self {
            Self::StaticMember(member) => member.span(),
            Self::PrivateField(member) => member.span(),
            Self::TSNonNullExpression(e) => e.span(),
            Self::CallExpression { expression, .. } => expression.span(),
            Self::ComputedMember(member) => member.span(),
            Self::Node(node) => node.span(),
        }
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for ChainMember<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        match self {
            Self::StaticMember(member) => {
                write_member_lookup(
                    member.object.span().end,
                    member.optional(),
                    member.property(),
                    f,
                );
            }
            Self::PrivateField(member) => {
                write_member_lookup(member.object.span().end, member.optional(), member.field(), f);
            }
            Self::TSNonNullExpression(e) => {
                e.format_leading_comments(f);
                write!(f, ["!"]);
                e.format_trailing_comments(f);
            }
            Self::CallExpression { expression, position } => match *position {
                CallExpressionPosition::Start => {
                    if prints_comments_before_opener(expression.parent(), f) {
                        write!(f, FormatNodeWithoutTrailingComments(expression));
                    } else {
                        write!(f, expression);
                    }
                }
                CallExpressionPosition::Middle => {
                    expression.format_leading_comments(f);
                    write_comments_before_call(expression, f);
                    write_call_tail(expression, f);
                    if !prints_comments_before_opener(expression.parent(), f) {
                        expression.format_trailing_comments(f);
                    }
                }
                CallExpressionPosition::End => {
                    write_comments_before_call(expression, f);
                    write_call_tail(expression, f);
                }
            },
            Self::ComputedMember(member) => {
                end_line_of_waiting_comment(f);
                if f.comments().has_comment_before(member.span.end) {
                    write_comments_before_opener(member.object.span().end, b'[', f);
                }
                FormatComputedMemberExpressionWithoutObject(member).fmt(f);
                if !prints_comments_before_opener(member.parent(), f) {
                    member.format_trailing_comments(f);
                }
            }
            Self::Node(node) => {
                if prints_comments_before_opener(node.parent(), f) {
                    write!(f, FormatExpressionWithoutTrailingComments(node));
                } else {
                    write!(f, node);
                }
            }
        }
    }
}

/// Writes `.b` of `a.b` or `.#b` of `a.#b` with its comments.
fn write_member_lookup<'b, 'a, P: GetSpan>(
    object_end: u32,
    optional: bool,
    property: AstNode<'b, 'a, P>,
    f: &mut JsFormatter<'_, 'a>,
) where
    AstNode<'b, 'a, P>: Format<'a, JsFormatContext<'a>>,
{
    // The member expression itself
    let member = property.parent();
    // A same-line comment behind the `.` stays there, as outside a chain
    let property_start = property.span().start;
    let comments = f.context().comments();
    let comments = if !comments.has_comment_before(property_start) {
        &[][..]
    } else if comments.has_leading_own_line_comment(property_start) {
        comments.comments_before(property_start)
    } else {
        comments.comments_before_character(object_end, b'.')
    };
    write!(f, [FormatLeadingComments::Comments(comments), optional.then_some("?"), ".", property]);

    if !prints_comments_before_opener(member.parent(), f) {
        format_trailing_comments(
            member.parent().span(),
            member.span(),
            property.following_span_start(),
        )
        .fmt(f);
    }
}

/// Whether the `parent` of a chain's member is a call or a computed member (`A.b(c)`, `A.b<T>(c)`, `A[b]`) with a comment to print:
/// it prints the ones before its opener itself.
fn prints_comments_before_opener(parent: &AstNodes<'_, '_>, f: &JsFormatter<'_, '_>) -> bool {
    matches!(parent, AstNodes::CallExpression(_) | AstNodes::ComputedMemberExpression(_))
        && f.comments().has_comment_before(parent.span().end)
}

/// The comments between the callee and the opener of `call` keep their side of it.
fn write_comments_before_call(call: &CallExpression<'_>, f: &mut JsFormatter<'_, '_>) {
    if f.comments().has_comment_before(call.span.end) {
        write_comments_before_opener(call.callee.span().end, callee_opener(call), f);
    }
}

pub struct FormatComputedMemberExpressionWithoutObject<'a, 'b>(
    pub &'b AstNode<'b, 'a, ComputedMemberExpression<'a>>,
);

impl<'a, 'b> Deref for FormatComputedMemberExpressionWithoutObject<'a, 'b> {
    type Target = AstNode<'b, 'a, ComputedMemberExpression<'a>>;

    fn deref(&self) -> &Self::Target {
        self.0
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatComputedMemberExpressionWithoutObject<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        if matches!(self.expression, Expression::NumericLiteral(_))
            && !f.comments().has_comment_before(self.span.end)
        {
            write!(f, [self.optional().then_some("?."), "[", self.expression(), "]"]);
        } else {
            write!(
                f,
                group(&format_args!(
                    self.optional().then_some("?."),
                    "[",
                    soft_block_indent(&self.expression()),
                    "]"
                ))
            );
        }
    }
}
