use oxc_allocator::ArenaVec;
use oxc_ast::ast::*;

pub mod child_list;
pub mod element;
pub mod opening_element;

use child_list::{FormatChildrenResult, FormatJsxChildList, JsxChildListLayout};
use element::AnyJsxTagWithChildren;
use opening_element::FormatOpeningElement;
use oxc_span::{GetSpan, Span};

use crate::{
    Format,
    ast_nodes::{AstNode, AstNodes},
    format_args,
    formatter::{
        prelude::*,
        trivia::{
            DanglingIndentMode, FormatDanglingComments, FormatLeadingComments,
            FormatTrailingComments,
        },
    },
    utils::{
        expression::{
            as_call_expression_without_chain_wrappers, expression_comments_start,
            outer_comments_end,
        },
        format_node_without_trailing_comments::format_content_hiding_comments_after,
        tailwindcss::tailwind_context_for_jsx_attribute,
        typecast::is_inline_block,
    },
    write,
};

use super::{FormatWrite, semicolon::right_edge_leaf_end};

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, JSXElement<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        AnyJsxTagWithChildren::Element(self).fmt(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, JSXOpeningElement<'a>> {
    fn write(&self, _f: &mut JsFormatter<'_, 'a>) {
        unreachable!("`AnyJsxTagWithChildren` will print it.")
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, JSXClosingElement<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let name = self.name();
        let comments = f.comments().comments_before(name.span().start);
        let name_has_leading_comment = !comments.is_empty();
        let name_has_leading_line_comment = comments.iter().any(Comment::is_line);

        let format_name = format_with(|f| {
            if name_has_leading_line_comment {
                write!(f, [hard_line_break(), block_indent(&name), hard_line_break()]);
            } else {
                if name_has_leading_comment {
                    write!(f, [space()]);
                }
                write!(f, [name]);
            }
        });

        // A line comment ends its line before the `>`: behind it, it would be text
        let has_line_comment =
            f.comments().comments_before(self.span.end).iter().any(Comment::is_line);
        write!(f, ["</", &format_name]);
        let comments = f.context().comments().comments_before(self.span.end);
        write!(f, FormatTrailingComments::Comments(comments));
        write!(f, [has_line_comment.then_some(line_suffix_boundary()), ">"]);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, JSXFragment<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        AnyJsxTagWithChildren::Fragment(self).fmt(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, JSXOpeningFragment> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let comments = f.context().comments().comments_before(self.span.end);

        if comments.is_empty() {
            write!(f, "<>");
            return;
        }

        let has_line_comment = comments.iter().any(Comment::is_line);

        let format_comments = format_with(|f| {
            if has_line_comment {
                write!(f, [hard_line_break()]);
            }

            write!(
                f,
                [FormatDanglingComments::Comments { comments, indent: DanglingIndentMode::None }]
            );
        });

        write!(
            f,
            ["<", indent(&format_comments), has_line_comment.then_some(hard_line_break()), ">"]
        );
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, JSXClosingFragment> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let comments = f.context().comments().comments_before(self.span.end);

        if comments.is_empty() {
            write!(f, "</>");
            return;
        }

        let has_line_comment = comments.iter().any(Comment::is_line);

        let format_comments = format_with(|f| {
            if has_line_comment {
                write!(f, [hard_line_break()]);
            } else {
                write!(f, [space()]);
            }

            write!(
                f,
                [FormatDanglingComments::Comments { comments, indent: DanglingIndentMode::None }]
            );
        });

        write!(
            f,
            ["</", indent(&format_comments), has_line_comment.then_some(hard_line_break()), ">"]
        );
    }
}

/// Writes `a:b` or `a.b`, which reads as one word: the comments inside it trail it.
fn write_tag_name<'a>(
    span: Span,
    name: &impl Format<'a, JsFormatContext<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    format_content_hiding_comments_after(name, span.start, f);
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, JSXNamespacedName<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write_tag_name(self.span, &format_args!(self.namespace(), ":", self.name()), f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, JSXMemberExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write_tag_name(self.span, &format_args!(self.object(), ".", self.property()), f);
    }
}

/// What is between the braces of an expression container at `span` that holds no expression, only comments (`{/* c */}`),
/// for a host's braces too ([`crate::JsRoot::EmptyJsxContainer`]):
/// on lines of their own, block-indented, where one is a line comment, which would take in the `}`.
pub fn write_empty_container(span: Span, f: &mut JsFormatter<'_, '_>) {
    let comments = f.context().comments().comments_before(span.end);
    let has_line_comment = comments.iter().any(Comment::is_line);
    let indent =
        if has_line_comment { DanglingIndentMode::Block } else { DanglingIndentMode::None };
    write!(f, [FormatDanglingComments::Comments { comments, indent }]);
    if has_line_comment {
        write!(f, [format_dangling_comments(span).with_block_indent(), hard_line_break()]);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, JSXExpressionContainer<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        // Expression child
        if matches!(self.parent(), AstNodes::JSXElement(_) | AstNodes::JSXFragment(_)) {
            if let JSXExpression::EmptyExpression(_) = self.expression {
                let format_comments = format_with(|f| write_empty_container(self.span, f));
                write!(f, [group(&format_args!("{", format_comments, "}"))]);
            } else {
                let should_inline = self.expression().as_expression().is_some_and(|expression| {
                    container_inlines(&expression, true, self.span.end, f)
                });

                let format_expression = format_with(|f| {
                    if should_inline {
                        write!(f, self.expression());
                    } else {
                        write!(f, soft_block_indent(&self.expression()));
                    }
                });

                write!(
                    f,
                    [group(&format_args!("{", format_expression, line_suffix_boundary(), "}"))]
                );
            }
        } else {
            // JSXAttributeValue
            let should_inline = self
                .expression()
                .as_expression()
                .is_some_and(|expression| container_inlines(&expression, false, self.span.end, f));

            if should_inline {
                write!(f, ["{", self.expression(), line_suffix_boundary(), "}"]);
            } else {
                write!(
                    f,
                    [group(&format_args!(
                        "{",
                        soft_block_indent(&self.expression()),
                        line_suffix_boundary(),
                        "}"
                    ))]
                );
            }
        }
    }
}

/// A container holding `expression` (a child's, `child`, or an attribute's value), its `}` at `end`, prints it inline:
/// the expression [`inlines_in_jsx_container`] names (a conditional or a binary too, in a child's),
/// with no comment before it or between it and the `}`,
/// counting from its right edge leaf ([`right_edge_leaf_end`]): `{ok ? b : (c // c` + break + `)}` too.
/// Also for a host whose braces lay out as a container's (`ExpressionLayout::JsxContainer`).
pub fn container_inlines<'a>(
    expression: &AstNode<'_, 'a, Expression<'a>>,
    child: bool,
    end: u32,
    f: &JsFormatter<'_, 'a>,
) -> bool {
    let inlines = inlines_in_jsx_container(expression)
        || (child
            && matches!(
                expression.inner(),
                Expression::ConditionalExpression(_)
                    | Expression::LogicalExpression(_)
                    | Expression::BinaryExpression(_)
            ));
    inlines
        && !f.comments().has_comment_before(expression_comments_start(expression.inner(), f))
        && !f.comments().has_comment_in_range(right_edge_leaf_end(expression, f), end)
}

/// Tests if an expression inside of a [`JSXExpressionContainer`] should be inlined.
/// Good:
/// ```jsx
///  <ColorPickerPage
///     colors={[
///        "blue",
///        "brown",
///        "green",
///        "orange",
///        "purple",
///     ]} />
/// ```
///
/// Bad:
/// ```jsx
///  <ColorPickerPage
///     colors={
///       [
///         "blue",
///          "brown",
///         "green",
///         "orange",
///         "purple",
///       ]
///     } />
/// ```
fn inlines_in_jsx_container(expression: &Expression<'_>) -> bool {
    match expression {
        Expression::ArrayExpression(_)
        | Expression::ObjectExpression(_)
        | Expression::ArrowFunctionExpression(_)
        | Expression::CallExpression(_)
        | Expression::ImportExpression(_)
        | Expression::ImportMeta(_)
        | Expression::NewTarget(_)
        | Expression::FunctionExpression(_)
        | Expression::TemplateLiteral(_)
        | Expression::TaggedTemplateExpression(_) => true,
        // A call wrapped in `?.` chains and/or `!` assertions still inlines.
        Expression::ChainExpression(_) | Expression::TSNonNullExpression(_) => {
            as_call_expression_without_chain_wrappers(expression).is_some()
        }
        Expression::AwaitExpression(await_expression) => {
            matches!(
                await_expression.argument,
                Expression::ArrayExpression(_)
                    | Expression::ObjectExpression(_)
                    | Expression::ArrowFunctionExpression(_)
                    | Expression::CallExpression(_)
                    | Expression::ImportExpression(_)
                    | Expression::ImportMeta(_)
                    | Expression::NewTarget(_)
                    | Expression::FunctionExpression(_)
                    | Expression::TemplateLiteral(_)
                    | Expression::TaggedTemplateExpression(_)
                    | Expression::JSXElement(_)
                    | Expression::JSXFragment(_)
            )
        }
        _ => false,
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, JSXEmptyExpression> {
    fn write(&self, _f: &mut JsFormatter<'_, 'a>) {}
}

impl<'a> Format<'a, JsFormatContext<'a>> for AstNode<'_, 'a, ArenaVec<'a, JSXAttributeItem<'a>>> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        if f.options().single_attribute_per_line {
            f.join_nodes_with_hardline().entries(self.iter());
        } else {
            f.join_nodes_with_soft_line().entries(self.iter());
        }
    }
}

/// Whether a comment alone on its line is behind an attribute's `=`: it stays so, the value below it.
fn has_comment_line_before_value(value_start: u32, f: &JsFormatter<'_, '_>) -> bool {
    f.comments()
        .comments_before_iter(value_start)
        .next()
        .is_some_and(|comment| comment.preceded_by_newline() && comment.followed_by_newline())
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, JSXAttribute<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        // The host's attribute JSX cannot read (Astro's `@click="a"`, `{a}`)
        if crate::print::host_markup::write_hole(self.span.start, f) {
            return;
        }
        write!(f, self.name());

        if let Some(value) = &self.value() {
            let tailwind_ctx_to_push = match self.parent() {
                AstNodes::JSXOpeningElement(element) => {
                    tailwind_context_for_jsx_attribute(self, &element.name, f)
                }
                _ => None,
            };

            if let Some(ctx) = tailwind_ctx_to_push {
                f.context_mut().push_tailwind_context(ctx);
            }

            write!(f, "=");
            let value_start = value.span().start;
            // Behind a line comment before the `=`, the ones behind it start a line too
            if has_comment_line_before_value(value_start, f)
                || (f.comments().has_comment_before(value_start)
                    && f.comments().line_comment_of_may_wait(self.span.start))
            {
                write!(f, indent(&format_args!(hard_line_break(), value)));
            } else {
                write!(f, value);
            }

            if tailwind_ctx_to_push.is_some() {
                f.context_mut().pop_tailwind_context();
            }
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, JSXSpreadAttribute<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write_jsx_spread(self.span, self.argument(), f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, JSXIdentifier<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, text_without_whitespace(self.name().as_str()));
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, JSXSpreadChild<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write_jsx_spread(self.span, self.expression(), f);
    }
}

/// Writes `{...argument}` for a spread attribute or child.
fn write_jsx_spread<'a>(
    span: Span,
    argument: AstNode<'_, 'a, Expression<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    let argument_span = argument.span();
    // Those in the dropped parens at the argument's left edge too
    let comments_start = outer_comments_end(&argument, f);
    let comments = f.context().comments();
    // One staying on the argument's line, behind the `...`, needs no line of its own
    let has_comment = comments
        .comments_before(comments_start)
        .iter()
        .any(|c| !(comments.is_binding_comment(c) && is_inline_block(c)))
        || comments.has_comment_in_range(argument_span.end, span.end);
    let format_inner = format_with(|f| {
        // Before the `...`, except one behind it that binds to the argument
        // (DIVERGENCES.md#jsx-spread-suppression)
        let comments = f.context().comments();
        let (before, after) = comments.split_at_token_before(comments_start);
        let count = after.iter().take_while(|c| !comments.is_binding_comment(c)).count();
        let leading = &comments.comments_before(comments_start)[..before.len() + count];
        f.context_mut().comments_mut().carry_suppression(leading, argument_span.start);
        write!(f, [FormatLeadingComments::Comments(leading), "...", argument]);
    });

    write!(f, "{");

    if has_comment {
        write!(f, [soft_block_indent(&format_inner)]);
    } else {
        write!(f, [format_inner]);
    }

    write!(f, "}");
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, JSXText<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        // As the host wrote it where it masks its syntax
        let Some(pieces) = crate::print::host_markup::printed_pieces(self.span, f) else {
            write!(f, text(self.value().as_str()));
            return;
        };
        for piece in pieces {
            write!(f, text(piece));
        }
    }
}
