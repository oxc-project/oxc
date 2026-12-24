use oxc_ast::ast::*;
use oxc_span::{GetSpan, Span};

use crate::{
    Format,
    ast_nodes::AstNode,
    format_args,
    formatter::{
        prelude::*,
        trivia::{
            DanglingIndentMode, FormatDanglingComments, FormatTrailingComments,
            write_behind_waiting_comment, write_line_comment_suffix,
        },
    },
    parentheses::NeedsParentheses,
    print::semicolon::{
        OptionalSemicolon, has_same_line_block_comments_before_paren, is_same_line_block_run,
        kept_parens_content_end, right_edge_leaf_end,
    },
    utils::{
        expression::{ExpressionLeftSide, outer_comments_end},
        format_node_without_trailing_comments::{
            format_content_without_comments_after, write_right_edge,
        },
    },
    write,
};

use super::FormatWrite;

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ReturnStatement<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        ReturnAndThrowStatement::ReturnStatement(self).fmt(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ThrowStatement<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        ReturnAndThrowStatement::ThrowStatement(self).fmt(f);
    }
}

// `yield` lays out its argument as `return` and `throw` do
impl<'a> FormatWrite<'a> for AstNode<'_, 'a, YieldExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, ["yield", self.delegate().then_some("*")]);
        if let Some(argument) = &self.argument() {
            let parens = argument_parens(argument, f);
            let content = FormatAdjacentArgument { argument, parens };
            write!(f, space());
            if parens.leaves_comments_behind() {
                let parens = |f: &JsFormatter<'_, 'a>| self.needs_parentheses(f);
                write_right_edge(argument, self.span, parens, &content, &content, f);
            } else {
                write!(f, content);
            }
        }
    }
}

/// A `yield`'s argument the [`right_edge_leaf_end`] walk goes down to: not in the parens [`FormatAdjacentArgument`] keeps.
pub fn yield_right_edge_argument<'b, 'a>(
    node: &'b AstNode<'b, 'a, YieldExpression<'a>>,
    f: &JsFormatter<'_, 'a>,
) -> Option<AstNode<'b, 'a, Expression<'a>>> {
    node.argument().filter(|argument| argument_parens(argument, f).leaves_comments_behind())
}

impl ArgumentParens {
    /// Whether a `yield`'s comments at the argument's right edge print outside the parens
    fn leaves_comments_behind(self) -> bool {
        matches!(self, Self::None | Self::GroupFit)
    }
}

/// Unified enum for statements that have an optional argument (return/throw)
pub enum ReturnAndThrowStatement<'a, 'b> {
    ReturnStatement(&'b AstNode<'b, 'a, ReturnStatement<'a>>),
    ThrowStatement(&'b AstNode<'b, 'a, ThrowStatement<'a>>),
}

impl<'a, 'b> ReturnAndThrowStatement<'a, 'b> {
    /// Get the keyword token for this statement
    fn keyword(&self) -> &'static str {
        match self {
            Self::ReturnStatement(_) => "return",
            Self::ThrowStatement(_) => "throw",
        }
    }

    /// Get the argument expression if present
    fn argument(&self) -> Option<AstNode<'b, 'a, Expression<'a>>> {
        match self {
            Self::ReturnStatement(node) => node.argument(),
            Self::ThrowStatement(node) => Some(node.argument()),
        }
    }

    fn span(&self) -> Span {
        match self {
            Self::ReturnStatement(node) => node.span,
            Self::ThrowStatement(node) => node.span,
        }
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for ReturnAndThrowStatement<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, self.keyword());
        // The comments of a group-fit argument, printed behind the `;` when it fits
        let mut fitting_comments = None;

        if let Some(argument) = self.argument() {
            write!(f, space());
            let argument_leaf_end = right_edge_leaf_end(&argument, f);
            let parens = argument_parens(&argument, f);
            if let Some(comments) =
                group_fit_comments(&argument, parens, argument_leaf_end, self.span(), f)
            {
                let comments = FormatTrailingComments::Comments(comments).memoized();
                let group_id = f.group_id("return-argument");
                let content = format_with(|f| {
                    format_content_without_comments_after(&argument, argument_leaf_end, f);
                    write!(f, if_group_breaks(&comments));
                });
                write!(
                    f,
                    group(&format_args!(
                        if_group_breaks(&token("(")),
                        soft_block_indent(&content),
                        if_group_breaks(&token(")"))
                    ))
                    .with_group_id(Some(group_id))
                );
                fitting_comments = Some((comments, group_id));
            } else if f.comments().has_comment_in_range(argument_leaf_end, self.span().end) {
                // Comments inside the argument's source parentheses belong to the argument
                // and stay in place (`return (\n  a && b // c\n);` keeps the comment inside, like Prettier);
                // only comments after the closing paren are dangling comments.
                // Unlike `FormatContentWithSemicolon` they move even without a source `;` (ASI),
                // matching Prettier's dangling-comment handling for return/throw.
                // ... except when the right edge walk descended into the argument
                // and no comment follows it inside those parens:
                // the parens around its leaf are dropped, so comments inside them move too
                // ... and when the argument never takes the statement's parens (a call, an object, ...):
                // its source parens are dropped, so comments inside them move too (`return (a() /* c */);`)
                let argument_end = if (argument_leaf_end < argument.span().end
                    && !f.comments().has_comment_in_range(argument.span().end, self.span().end))
                    || (parens == ArgumentParens::None
                        && (!argument.is_jsx()
                            || has_same_line_block_comments_before_paren(argument.span().end, f)))
                {
                    argument_leaf_end
                } else {
                    f.comments().end_including_source_parens(argument.span().end, self.span().end)
                };
                let adjacent = FormatAdjacentArgument { argument: &argument, parens };
                if f.comments().has_trailing_suppression_comment(argument_end) {
                    // Keep a trailing suppression comment visible to the argument,
                    // so it preserves its original text.
                    write!(f, adjacent);
                } else {
                    // Hide the argument's dangling comments so they are printed
                    // after the semicolon by the dangling comments logic below.
                    format_content_without_comments_after(&adjacent, argument_end, f);
                }
            } else {
                // The common case:
                // no comment between the argument and the end of the statement, nothing to relocate.
                write!(f, FormatAdjacentArgument { argument: &argument, parens });
            }
        }

        // The semicolon goes before the dangling comments, like Prettier:
        // `return foo /* comment */;` -> `return foo; /* comment */`
        // Own-line comments stay own-line:
        // from the first one on, comments are left for a later pass (the next node's leading comments),
        // also like Prettier, whose statement `locEnd` excludes the trailing `;`.
        let dangling_comments = f.context().comments().comments_before(self.span().end);
        let same_line_count =
            dangling_comments.iter().take_while(|c| !c.preceded_by_newline()).count();
        let dangling_comments = &dangling_comments[..same_line_count];

        write!(f, OptionalSemicolon);
        if let Some((comments, group_id)) = fitting_comments {
            write!(f, if_group_fits_on_line(&comments).with_group_id(Some(group_id)));
        }

        if let Some(last) = dangling_comments.last() {
            let comments = format_with(|f| {
                let comments = FormatDanglingComments::Comments {
                    comments: dangling_comments,
                    indent: DanglingIndentMode::None,
                };
                write!(f, [space(), comments]);
            });
            // A line comment ends the line: the ones another pass prints go behind it
            if last.is_line() {
                write_line_comment_suffix(&comments, true, f);
            } else {
                write_behind_waiting_comment(&comments, f);
            }
        }
    }
}

/// The parentheses [`FormatAdjacentArgument`] wraps the argument in, decided once per statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArgumentParens {
    /// A leading comment needs them (`return (` + break + `// c` + break + `a`)
    Always,
    /// A binary-like argument: re-printed only when it breaks (group-fit)
    GroupFit,
    Sequence,
    None,
}

fn argument_parens<'a>(
    argument: &AstNode<'_, 'a, Expression<'a>>,
    f: &JsFormatter<'_, 'a>,
) -> ArgumentParens {
    if !argument.is_jsx() && has_argument_leading_comments(argument, f) {
        ArgumentParens::Always
    } else if argument.is_binaryish() {
        ArgumentParens::GroupFit
    } else if matches!(argument.as_ref(), Expression::SequenceExpression(_)) {
        ArgumentParens::Sequence
    } else {
        ArgumentParens::None
    }
}

/// The same-line block comments inside a binary-like argument's source parens, after its right edge leaf,
/// whose parens the statement re-prints only when the argument breaks (a group-fit pair):
/// printed inside them when it breaks, behind the `;` when it fits, so either output is a fixpoint.
/// ```js
/// return (a && b /* c */);
/// // flat:   return a && b; /* c */
/// // broken: return (\n  aaaa &&\n  bbbb /* c */\n);
/// ```
/// `None` for any other argument, a run holding a line or own-line comment (it breaks the group, so stays inside),
/// and a trailing suppression comment, which stays visible to the argument.
fn group_fit_comments<'a>(
    argument: &AstNode<'_, 'a, Expression<'a>>,
    parens: ArgumentParens,
    leaf_end: u32,
    statement: Span,
    f: &JsFormatter<'_, 'a>,
) -> Option<&'a [Comment]> {
    if parens != ArgumentParens::GroupFit {
        return None;
    }
    let comments = f.context().comments();
    let close_end = comments.end_including_source_parens(argument.span().end, statement.end);
    if close_end == argument.span().end || comments.has_trailing_suppression_comment(leaf_end) {
        return None;
    }
    let inside = comments.comments_in_range(leaf_end, close_end);
    is_same_line_block_run(inside).then_some(inside)
}

struct FormatAdjacentArgument<'a, 'b> {
    argument: &'b AstNode<'b, 'a, Expression<'a>>,
    parens: ArgumentParens,
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatAdjacentArgument<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let argument = self.argument;

        match self.parens {
            ArgumentParens::Always => {
                write!(f, [token("("), &block_indent(&argument), token(")")]);
            }
            ArgumentParens::GroupFit => {
                write!(
                    f,
                    [group(&format_args!(
                        if_group_breaks(&token("(")),
                        soft_block_indent(&argument),
                        if_group_breaks(&token(")"))
                    ))]
                );
            }
            ArgumentParens::Sequence => {
                write!(
                    f,
                    [group(&format_args!(token("("), soft_block_indent(&argument), token(")")))]
                );
            }
            ArgumentParens::None => write!(f, argument),
        }
    }
}

/// Whether `comment` binds to the left side starting at `start` and prints on its line in the parens that one gets,
/// so it puts no break behind the keyword:
/// `return (/* @__PURE__ */` + break + `a() || b).c` -> `return (/* @__PURE__ */ a() || b).c`
fn joins_added_parens<'a>(
    argument: &AstNode<'_, 'a, Expression<'a>>,
    comment: &Comment,
    start: u32,
    f: &JsFormatter<'_, 'a>,
) -> bool {
    comment.is_block()
        && !comment.is_multiline_block()
        && !comment.preceded_by_newline()
        && comment.span.start >= argument.span().start
        // It, or one after it. Not in front of another `(` (`(/** @type {T} */` + break + `(a || b)).c`): printed outside then
        && f.comments().split_binding_comment_before(start).is_some_and(|(_, bound)| {
            bound.first().is_some_and(|first| first.span.start <= comment.span.start)
        })
        // Gets lines of its own in the parens (`write_suppressed_expression`)
        && !f.comments().is_suppressed(start)
        && ExpressionLeftSide::from(*argument).iter(f.allocator()).any(|side| {
            matches!(side, ExpressionLeftSide::Expression(side)
                if side.span().start == start && side.needs_parentheses(f))
        })
}

/// Tests if the passed in argument has any leading comments. This is the case if
/// * the argument has any leading comment
/// * the argument's left side has any leading comment.
///
/// Traversing the left nodes is necessary in case the first node is parenthesized because
/// parentheses will be removed (and be re-added by the return statement, but only if the argument breaks)
fn has_argument_leading_comments<'a>(
    argument: &AstNode<'_, 'a, Expression<'a>>,
    f: &JsFormatter<'_, 'a>,
) -> bool {
    let comments = f.context().comments();
    if !comments.has_comment_before(argument.span().end) {
        return false;
    }
    // Not one ending right at it: a `yield` is asked before its own leading comments print
    let behind_keyword = argument.parent().span().start + 1;

    // Comments inside type cast parens (e.g., `/** @type {X} */ (/* here */ expr)`) are handled
    // by `format_type_cast_comment_node` and should not trigger outer parenthesization.
    let type_cast_comment_end = comments
        .get_type_cast_comment_index(argument.span())
        .map(|idx| comments.unprinted_comments()[idx].span.end);

    // The ones inside parens the argument starts with stay there, behind their `(` on the line of the keyword
    let outer_end = outer_comments_end(argument, f);

    for left_side in ExpressionLeftSide::from(*argument).iter(f.allocator()) {
        let start = left_side.span().start;
        let leading_comments = comments.comments_in_range(behind_keyword, start.min(outer_end));

        if leading_comments.iter().any(|comment| {
            (comment.is_multiline_block() || comment.followed_by_newline())
                && type_cast_comment_end.is_none_or(|end| comment.span.start < end)
                && !joins_added_parens(argument, comment, start, f)
        }) {
            return true;
        }

        let is_own_line_comment_or_multi_line_comment = |leading_comments: &[Comment]| {
            leading_comments.iter().any(|comment| {
                (comment.is_multiline_block() || comment.preceded_by_newline())
                    && type_cast_comment_end.is_none_or(|end| comment.span.start < end)
            })
        };

        // Only for Prettier compatibility, the syntax does not need these parens:
        // the argument still starts on the line of `return`, `throw` or `yield`.
        // ```js
        // return (
        //   a
        //     // c
        //     .b()
        // );
        // ```
        // Prettier attaches an own-line comment after a member's object as the member's leading comment,
        // so the argument has a leading comment and gets wrapped.
        if let ExpressionLeftSide::Expression(left_side) = left_side {
            let member = match left_side.as_ref() {
                Expression::ChainExpression(chain) => chain.expression.as_member_expression(),
                expression => expression.as_member_expression(),
            };
            let object = member
                .filter(|member| !member.is_computed())
                .and_then(|_| ExpressionLeftSide::from(left_side).left(f.allocator()));
            // `a.b` and `a.#b`, the comments after the object
            let has_leading_own_line_comment = matches!(object, Some(ExpressionLeftSide::Expression(object)) if {
                is_own_line_comment_or_multi_line_comment(f.comments().comments_in_range(
                    kept_parens_content_end(&object, f),
                    left_side.span().end,
                ))
            });

            if has_leading_own_line_comment {
                return true;
            }
        }
    }

    false
}
