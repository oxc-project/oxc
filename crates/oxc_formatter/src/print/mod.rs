mod array_element_list;
mod array_expression;
mod array_pattern;
mod arrow_function_expression;
mod as_or_satisfies_expression;
mod assignment_pattern_property_list;
mod binary_like_expression;
mod binding_property_list;
mod block_statement;
pub mod call_like_expression;
mod class;
mod decorators;
mod embedded;
mod export_declarations;
mod function;
mod function_type;
mod import_declaration;
mod intersection_type;
mod jsx;
mod mapped_type;
mod member_expression;
mod object_like;
mod object_pattern_like;
mod parameters;
mod program;
mod return_or_throw_statement;
pub mod semicolon;
mod sequence_expression;
mod switch_statement;
mod template;
mod try_statement;
mod tuple_type;
mod type_parameters;
mod union_type;
mod variable_declaration;

pub use arrow_function_expression::{
    FormatJsArrowFunctionExpression, FormatJsArrowFunctionExpressionOptions,
};
pub use binary_like_expression::{BinaryLikeExpression, BinaryLikeOperator, should_flatten};
pub use call_like_expression::write_call_tail;
pub use class::write_static;
pub use embedded::{
    FormatName, FormatRoot, check_root, host_js_string, host_markup, host_pipe, host_raw_text,
    object_prints_double_brace, root_wrapper, split_host_suffix,
};
pub use semicolon::write_comments_before_closing_paren;
pub use template::embed_hug;
pub use union_type::{
    alias_union_breaks_after_operator, alias_union_owns_break,
    is_line_ending_trailing_jsdoc_comment, should_hug_type, type_alias_left_end,
    union_prints_itself,
};

use cow_utils::CowUtils;

use oxc_allocator::ArenaVec;
use oxc_ast::ast::*;
use oxc_formatter_core::{Format, arena_cow_str};
use oxc_span::{GetSpan, Span};

use crate::{
    ast_nodes::{AstNode, AstNodeKind, AstNodes},
    best_fitting, format_args,
    formatter::{
        JsFormatter, TopLevelSemicolons,
        prelude::*,
        separated::FormatSeparatedIter,
        token::number::{format_number_token, format_trimmed_number, is_simple_number},
        trivia::{
            DanglingIndentMode, FormatCommentBeforeContent, FormatDanglingComments,
            FormatLeadingComments, FormatTrailingComments, format_leading_comments,
            format_trailing_comments, write_behind_waiting_comment, write_comments_behind_comma,
            write_dotted_right, write_spread_token,
        },
    },
    options::{FormatTrailingCommas, Semicolons, TrailingSeparator},
    parentheses::NeedsParentheses,
    print::parameters::can_avoid_parentheses,
    utils::{
        array::write_array_node,
        assignment_like::{AssignmentLike, write_operator_line_run},
        conditional::ConditionalLike,
        expression::{
            ExpressionLeftSide, LeftSide, format_block_up_to, leaf_start_through_parens,
            left_edge_leaf_start, may_have_left_edge_comment, outer_comments_end,
            write_computed_key,
        },
        format_node_without_trailing_comments::{
            FormatExpressionWithoutTrailingComments, FormatNodeWithoutTrailingComments,
            format_content_hiding_comments_after, write_right_edge,
        },
        is_keyword_property_key,
        object::{
            format_property_key, is_quoted_new_method_signature, should_preserve_quote,
            should_preserve_quote_for_enum_member,
        },
        statement_body::{
            FormatBeforeOpener, FormatStatementBody, has_line_ending_comment_before_type,
            write_behind_operator, write_comments_between_blocks, write_fluid_right,
            write_head_body_separator, write_node_with_terminator,
            write_node_with_trailing_comments_before, write_trailing_comments_before,
            write_type_behind_operator,
        },
        string::{FormatLiteralStringToken, StringLiteralParentKind},
        tailwindcss::{tailwind_context_for_class_list, write_tailwind_string_literal},
        typecast::{BindingComment, breaks_line, is_cast_target, is_inline_block},
    },
    write,
};

use self::{
    array_expression::FormatArrayExpression,
    block_statement::is_empty_block,
    class::format_grouped_parameters_with_return_type_for_method,
    import_declaration::write_with_clause_keyword,
    object_like::ObjectLike,
    object_pattern_like::ObjectPatternLike,
    program::FormatStatementsWithImports,
    semicolon::{
        FormatContentWithSemicolon, OptionalSemicolon, kept_parens_content_end,
        right_edge_leaf_end, write_comments_inside_source_parens,
        write_trailing_comments_inside_parens,
    },
    type_parameters::{FormatTSTypeParameters, FormatTSTypeParametersOptions},
};

pub trait FormatWrite<'ast> {
    fn write(&self, f: &mut JsFormatter<'_, 'ast>);

    /// Where a comment binding to what follows it prints when the node gets formatter-added parentheses,
    /// unless the node starts with a child expression, which prints it ([`BindingComment::LeftToChild`]).
    /// Only asked for an expression.
    fn binding_comment(&self) -> BindingComment {
        BindingComment::Inside
    }

    /// Writes what is before the node's leading comments, only asked where it may have some.
    fn write_before_leading_comments(&self, _f: &mut JsFormatter<'_, 'ast>) {}

    /// Whether the node prints as written.
    fn is_suppressed(&self, f: &JsFormatter<'_, 'ast>) -> bool
    where
        Self: GetSpan,
    {
        f.comments().is_span_suppressed(self.span())
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, IdentifierName<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let text = text_without_whitespace(self.name().as_str());
        let is_property_key_parent = matches!(
            self.parent(),
            AstNodes::ObjectProperty(_)
                | AstNodes::ObjectMethodProperty(_)
                | AstNodes::BindingProperty(_)
                | AstNodes::AssignmentTargetPropertyProperty(_)
                | AstNodes::TSPropertySignature(_)
                | AstNodes::TSMethodSignature(_)
                | AstNodes::MethodDefinition(_)
                | AstNodes::PropertyDefinition(_)
                | AstNodes::AccessorProperty(_)
                | AstNodes::ImportAttribute(_)
                | AstNodes::TSEnumMember(_)
        );
        if is_property_key_parent && f.context().is_quote_needed() {
            let quote_str = f.context().string_quote_style().as_str();
            write!(f, [quote_str, text, quote_str]);
        } else {
            write!(f, text);
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, IdentifierReference<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, text_without_whitespace(self.name().as_str()));
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, BindingIdentifier<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, text_without_whitespace(self.name().as_str()));
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, LabelIdentifier<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, text_without_whitespace(self.name().as_str()));
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ThisExpression> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "this");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ArrayExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        FormatArrayExpression::new(self).fmt(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, Elision> {
    fn write(&self, _f: &mut JsFormatter<'_, 'a>) {}
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ObjectExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        if f.options().quote_properties.is_consistent() {
            let quote_needed = self
                .properties
                .iter()
                .any(|property| property.key().is_some_and(|key| should_preserve_quote(key, f)));
            f.context_mut().push_quote_needed(quote_needed);
        }

        ObjectLike::ObjectExpression(self).fmt(f);

        if f.options().quote_properties.is_consistent() {
            f.context_mut().pop_quote_needed();
        }
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for AstNode<'_, 'a, ArenaVec<'a, ObjectPropertyKind<'a>>> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let trailing_separator = FormatTrailingCommas::ES5.trailing_separator(f.options());
        f.join_nodes_with_soft_line().entries_with_trailing_separator(
            self.iter(),
            ",",
            trailing_separator,
        );
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ObjectProperty<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, AssignmentLike::ObjectProperty(self));
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ObjectMethodProperty<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        match self.kind() {
            ObjectMethodKind::Method => {}
            ObjectMethodKind::Get => write!(f, ["get", space()]),
            ObjectMethodKind::Set => write!(f, ["set", space()]),
        }

        let value = self.value();
        if value.r#async() {
            write!(f, ["async", space()]);
        }
        if value.generator() {
            write!(f, "*");
        }
        format_property_key(&self.key(), f);

        format_grouped_parameters_with_return_type_for_method(
            value.type_parameters(),
            value.this_param.as_deref(),
            &value.params(),
            value.return_type(),
            f,
        );

        if let Some(body) = &value.body() {
            write!(f, [space(), body]);
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ImportMeta> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write_meta_property(f, self.span, "import", "meta");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, NewTarget> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write_meta_property(f, self.span, "new", "target");
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "`import`, `meta`, `new`, `target`, and `.` have lengths that fit in `u32`"
)]
fn write_meta_property(
    f: &mut JsFormatter<'_, '_>,
    span: Span,
    meta: &'static str,
    property: &'static str,
) {
    debug_assert!(span.size() >= meta.len() as u32 + property.len() as u32 + ".".len() as u32);
    let property_span = Span::sized(span.end - property.len() as u32, span.end);
    write!(f, meta);
    let property = format_with(|f| write!(f, [format_leading_comments(property_span), property]));
    write_dotted_right(span.start + meta.len() as u32, property_span.start, &property, f);
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, SpreadElement<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let argument = self.argument();
        if f.comments().has_comment_before(self.span.end) {
            write_spread_token(outer_comments_end(&argument, f), f);
        } else {
            write!(f, "...");
        }
        write!(f, argument);
    }
}

/// `a as T`, `a satisfies T` or `<T>a`, which re-prints the parens it needs as an assignment target.
fn is_cast_target_expression(target: &SimpleAssignmentTarget<'_>) -> bool {
    matches!(
        target,
        SimpleAssignmentTarget::TSAsExpression(_)
            | SimpleAssignmentTarget::TSSatisfiesExpression(_)
            | SimpleAssignmentTarget::TSTypeAssertion(_)
    )
}

/// Where the operand of a prefix `++` / `--` ends, for [`right_edge_leaf_end`].
fn prefix_update_leaf_end(update: &UpdateExpression<'_>, f: &JsFormatter<'_, '_>) -> u32 {
    let end = update.argument.span().end;
    if is_cast_target_expression(&update.argument) {
        f.comments().position_after_character(end, b')')
    } else {
        end
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, UpdateExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        if self.prefix() {
            write!(f, self.operator().as_str());
            let argument = self.argument();
            // Behind a comment ending its line the operand is in parens where it breaks, as a `yield*`'s
            let start = if is_cast_target_expression(&argument) {
                argument.span().start
            } else {
                left_edge_leaf_start(&argument.as_kind().as_ast_nodes(), f)
            };
            let comments = f.comments();
            if comments.has_own_line_comment_in_range(self.span.start, start) {
                write!(
                    f,
                    [group(&format_args!(
                        if_group_breaks(&token("(")),
                        soft_block_indent(&argument),
                        if_group_breaks(&token(")"))
                    ))]
                );
                return;
            }
            // The ones behind it are left to the outermost node ending there, as at any right edge
            let end = prefix_update_leaf_end(self, f);
            if comments.has_comment_in_range(end, self.span.end) && !self.needs_parentheses(f) {
                format_content_hiding_comments_after(&argument, end, f);
                return;
            }
        }
        write!(f, self.argument());
        if !self.prefix() {
            write!(f, self.operator().as_str());
        }
    }
}

/// Whether a `UnaryExpression` wraps its argument in its own parentheses
/// to keep the comments around the argument inside them.
/// Three comment positions qualify:
/// - before the argument: `!(/* c */ a && b)`
/// - after it, before the closing source paren: `!(a && b /* c */)`
/// - at the argument's left edge, which prints right after the operator once the parens around it drop:
///   `!(/* c */ a).b` prints as `!/* c */ a.b` does, `!(/* c */ a.b)`
///
/// When this holds, these parentheses are the only pair:
/// the argument must skip its own `needs_parentheses` and any paren-driven indent layout.
/// Evaluated at several stages of the same node's formatting, hence the printed-state-independent comment queries.
pub fn unary_argument_takes_comment_parens(
    unary: &UnaryExpression<'_>,
    f: &JsFormatter<'_, '_>,
) -> bool {
    let unary_span = unary.span();
    let comments = f.comments();
    let argument = LeftSide::Expression(&unary.argument);
    let argument_start = if may_have_left_edge_comment(argument.span().start, f) {
        leaf_start_through_parens(argument.span().start, argument.iter(), comments)
    } else {
        argument.span().start
    };
    comments.has_any_comment_in_range(unary_span.start, argument_start)
        || comments.has_any_comment_in_range(unary.argument.span().end, unary_span.end)
}

/// Whether every comment of [`unary_argument_takes_comment_parens`] is in a pair the argument starts with, or is in, and re-prints:
/// `!(/* c */ a || b).c` and `!(() => a /* c */)` need no second one. A binary-like argument gets the unary's pair either way.
fn unary_argument_starts_with_kept_parens<'a>(
    unary: &AstNode<'_, 'a, UnaryExpression<'a>>,
    f: &JsFormatter<'_, 'a>,
) -> bool {
    let argument = unary.argument();
    if argument.is_binaryish() {
        return false;
    }
    let outer_end = outer_comments_end(&argument, f);
    let comments = f.comments();
    !comments.has_any_comment_in_range(unary.span.start, outer_end)
        && !comments.has_any_comment_in_range(kept_parens_content_end(&argument, f), unary.span.end)
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, UnaryExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, self.operator().as_str());
        if self.operator().is_keyword() {
            write!(f, space());
        }
        // NOTE: The only construct where a comment on the operand's own line adds parens (`!(/* c */ a)`),
        // kept because Prettier has the same special case for `UnaryExpression`.
        // Do not extend it: `await`, `yield`, `new` and `++` print one bare (`await /* c */ a`).
        if unary_argument_takes_comment_parens(self, f)
            && !unary_argument_starts_with_kept_parens(self, f)
        {
            let argument = self.argument();
            let end = kept_parens_content_end(&argument, f);
            let content = format_with(|f| {
                write!(f, argument);
                // Behind the pair the operand re-prints: `!((a ? b : c /* c */) /* d */)`
                write_comments_before_closing_paren(f, end);
            });
            write!(f, [group(&format_args!(token("("), soft_block_indent(&content), token(")")))]);
        } else {
            write!(f, self.argument());
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, BinaryExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        BinaryLikeExpression::BinaryExpression(self).fmt(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, PrivateInExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, [self.left(), space(), "in", space(), self.right()]);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, LogicalExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        BinaryLikeExpression::LogicalExpression(self).fmt(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ConditionalExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        ConditionalLike::ConditionalExpression(self).fmt(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, AssignmentExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        AssignmentLike::AssignmentExpression(self).fmt(f);
        write_trailing_comments_inside_parens(f, self.parent(), self.span().end);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ArrayAssignmentTarget<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "[");

        if self.elements.is_empty() && self.rest.is_none() {
            write!(f, [format_dangling_comments(self.span()).with_soft_block_indent()]);
        } else {
            write!(
                f,
                group(&soft_block_indent(&format_with(|f| {
                    let has_element = !self.elements.is_empty();
                    if has_element {
                        write_array_node(
                            self.span(),
                            self.rest.as_ref().map(|rest| rest.span.start),
                            self.elements().iter(),
                            ArrayAssignmentTargetElement::is_elision,
                            f,
                        );
                    }
                    if let Some(rest) = self.rest() {
                        write!(f, [has_element.then_some(soft_line_break_or_space()), rest]);
                    }
                })))
            );
        }

        write!(f, "]");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ObjectAssignmentTarget<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        ObjectPatternLike::ObjectAssignmentTarget(self).fmt(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, AssignmentTargetRest<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write_spread_token(self.target.span().start, f);
        write!(f, self.target());
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, AssignmentTargetWithDefault<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write_with_default_value(
            &FormatNodeWithoutTrailingComments(&self.binding()),
            self.init(),
            f,
        );
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, AssignmentTargetPropertyIdentifier<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        if let Some(init) = self.init() {
            write_with_default_value(&FormatNodeWithoutTrailingComments(&self.binding()), init, f);
        } else {
            write!(f, self.binding());
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, AssignmentTargetPropertyProperty<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        AssignmentLike::AssignmentTargetPropertyProperty(self).fmt(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, Super> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "super");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, AwaitExpression<'a>> {
    fn binding_comment(&self) -> BindingComment {
        // `write` prints it
        BindingComment::LeftToChild
    }

    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        // The comments staying inside its parens are left to it, for the block they may indent
        let format_inner = format_with(|f| {
            write!(f, [format_leading_comments(self.span), "await", space()]);
            let argument = self.argument();
            let parens = |f: &JsFormatter<'_, 'a>| self.needs_parentheses(f);
            write_right_edge(&argument, self.span, parens, &argument, &argument, f);
        });

        let is_callee_or_object = self.parent().is_member_object_span(self.span)
            || self.parent().is_call_like_callee_span(self.span);

        // The block of its parens indents it already (`write_in_kept_parens`)
        if !is_callee_or_object || f.comments().is_in_paren_block(self.span) {
            write!(f, [format_inner]);
            return;
        }

        // Only the nearest enclosing `await` matters:
        // the leftmost walk below never crosses a statement or function boundary.
        let enclosing_await = self
            .ancestors()
            .skip(1)
            // PERF: Early exit only; past any of these, the leftmost check below always fails.
            .take_while(|ancestor| {
                !matches!(
                    ancestor,
                    AstNodes::ArrowFunctionExpression(_)
                        | AstNodes::BlockStatement(_)
                        | AstNodes::FunctionBody(_)
                        | AstNodes::SwitchCase(_)
                        | AstNodes::Program(_)
                        | AstNodes::TSModuleBlock(_)
                )
            })
            .find_map(|ancestor| match ancestor {
                AstNodes::AwaitExpression(expr) => Some(expr),
                _ => None,
            });

        let indented = format_with(|f| {
            write!(
                f,
                [soft_block_indent(&format_with(|f| {
                    write!(f, format_inner);
                    write_comments_inside_source_parens(self.span, self.parent(), f);
                }))]
            );
        });

        // Group unless the enclosing `await`'s argument starts with this expression,
        // to avoid printing `await (await` on one line.
        let should_group = enclosing_await
            .is_none_or(|expr| ExpressionLeftSide::leftmost(&expr.argument).span() != self.span());
        if should_group {
            write!(f, [group(&indented)]);
        } else {
            write!(f, [indented]);
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ChainExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        self.expression().fmt(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ParenthesizedExpression<'a>> {
    fn write(&self, _f: &mut JsFormatter<'_, 'a>) {
        unreachable!("No `ParenthesizedExpression` as we disabled `preserve_parens` in the parser")
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, EmptyStatement> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        if matches!(
            self.parent(),
            AstNodes::DoWhileStatement(_)
                | AstNodes::IfStatement(_)
                | AstNodes::WhileStatement(_)
                | AstNodes::ForStatement(_)
                | AstNodes::ForInStatement(_)
                | AstNodes::ForOfStatement(_)
                | AstNodes::WithStatement(_)
                | AstNodes::LabeledStatement(_)
        ) {
            write!(f, ";");
        }
    }
}

/// Returns `true` if the expression needs a leading semicolon to prevent ASI issues.
///
/// `verbatim` is set for a suppressed statement, whose printed form is the source text:
/// that keeps source parens the reprint would drop, so a leading `(` is a hazard the AST checks below cannot see.
///
/// Decided from this statement alone, never from the output of the one before it:
/// sound because no statement leaves its own trailing `;` (a suppressed one hands it back to the formatter),
/// except a verbatim empty-statement body (`with (1) ;`, where the `;` is the body).
/// There the guard re-parses as one extra `EmptyStatement`, which is inert and a fixpoint: accepted.
fn expression_statement_needs_semicolon<'a>(
    stmt: &AstNode<'_, 'a, ExpressionStatement<'a>>,
    f: &JsFormatter<'_, 'a>,
    verbatim: bool,
) -> bool {
    // The embedded program omits its semicolon (`TopLevelSemicolons::Omitted`): no ASI guard either
    if f.context().top_level_semicolons() == TopLevelSemicolons::Omitted(stmt.span) {
        return false;
    }
    // The program writes the `;` that ends the previous statement (`TopLevelSemicolons::Separated`)
    if f.context().top_level_semicolons() == TopLevelSemicolons::Separated
        && matches!(stmt.parent(), AstNodes::Program(_))
    {
        return false;
    }

    if matches!(
        stmt.parent(),
        // `if (true) (() => {})`
        AstNodes::IfStatement(_)
        // `do ({} => {}) while (true)`
        | AstNodes::DoWhileStatement(_)
        // `while (true) (() => {})`
        | AstNodes::WhileStatement(_)
        // `for (;;) (() => {})`
        | AstNodes::ForStatement(_)
        // `for (i in o) (() => {})`
        | AstNodes::ForInStatement(_)
        // `for (i of o) (() => {})`
        | AstNodes::ForOfStatement(_)
        // `with(true) (() => {})`
        | AstNodes::WithStatement(_)
        // `label: (() => {})`
        | AstNodes::LabeledStatement(_)
    ) {
        return false;
    }

    if verbatim && f.source_text().as_bytes()[stmt.span().start as usize] == b'(' {
        return true;
    }

    // Arrow functions need semicolon only if they will have parentheses
    // e.g., `(a) => {}` needs `;(a) => {}` but `a => {}` doesn't need semicolon
    if let Expression::ArrowFunctionExpression(arrow) = &stmt.expression {
        return !can_avoid_parentheses(arrow, f);
    }

    // Expressions starting with keywords don't need ASI protection
    if matches!(
        &stmt.expression,
        Expression::NewExpression(_)
            | Expression::AwaitExpression(_)
            | Expression::YieldExpression(_)
    ) {
        return false;
    }

    // First check if the expression itself needs protection
    let expr = stmt.expression();

    // Get the leftmost expression to check what the line starts with
    ExpressionLeftSide::from(expr).iter(f.allocator()).any(|current| match current {
        ExpressionLeftSide::Expression(expr) => {
            expr.needs_parentheses(f)
                || match expr.as_ref() {
                    Expression::ArrayExpression(_)
                    | Expression::RegExpLiteral(_)
                    | Expression::TSTypeAssertion(_)
                    | Expression::ArrowFunctionExpression(_)
                    | Expression::JSXElement(_)
                    | Expression::JSXFragment(_)
                    | Expression::TemplateLiteral(_) => true,
                    Expression::UnaryExpression(unary) => {
                        matches!(
                            unary.operator,
                            UnaryOperator::UnaryPlus | UnaryOperator::UnaryNegation
                        )
                    }
                    _ => false,
                }
                // A type cast comment forces parentheses around the expression,
                // so the line starts with `(` even though `needs_parentheses` is false:
                // `/** @type {string} */ (this.s).length`
                // Checked last: this scans source text/comments, unlike the checks above.
                || is_cast_target(expr.span(), f)
        }
        ExpressionLeftSide::AssignmentTarget(assignment) => {
            matches!(
                assignment.as_ref(),
                AssignmentTarget::ArrayAssignmentTarget(_)
                    | AssignmentTarget::TSTypeAssertion(_)
                    | AssignmentTarget::TSAsExpression(_)
                    | AssignmentTarget::TSSatisfiesExpression(_)
            ) || is_cast_target(assignment.span(), f)
        }
        ExpressionLeftSide::SimpleAssignmentTarget(assignment) => {
            matches!(
                assignment.as_ref(),
                SimpleAssignmentTarget::TSTypeAssertion(_)
                    | SimpleAssignmentTarget::TSAsExpression(_)
                    | SimpleAssignmentTarget::TSSatisfiesExpression(_)
            ) || is_cast_target(assignment.span(), f)
        }
    })
}

/// Prints the statement's leading comments with the `semi: false` ASI guard spliced in
/// before a type cast comment or a bundler annotation ending them: `;/** @type {string[]} */ ([]).forEach(...)`.
/// Before the `;` (`/** @type {string[]} */ ;([]).forEach(...)`) it would be for nothing.
/// For `verbatim`, see [`expression_statement_needs_semicolon`].
fn write_leading_comments_with_asi_guard<'a>(
    stmt: &AstNode<'_, 'a, ExpressionStatement<'a>>,
    verbatim: bool,
    f: &mut JsFormatter<'_, 'a>,
) {
    let start = stmt.span().start;
    let needs_semicolon = f.options().semicolons == Semicolons::AsNeeded
        && expression_statement_needs_semicolon(stmt, f, verbatim);
    let mut suppressed_start = None;
    let start = if verbatim {
        start
    } else if needs_semicolon {
        // The ones in the dropped parens at the left edge print before the guard too, where a second pass finds them,
        // but those in what a suppression is for
        let end = outer_comments_end(&stmt.expression(), f);
        suppressed_start = f
            .comments()
            .comments_before_iter(end)
            .find(|comment| f.comments().is_suppression_comment(comment))
            .and_then(|suppression| {
                LeftSide::Expression(&stmt.expression)
                    .iter()
                    .map(|side| side.span().start)
                    .find(|start| *start >= suppression.span.end)
            });
        suppressed_start.map_or(end, |start| end.min(start))
    } else if f.comments().split_binding_comment_before(start).is_some() {
        // But the ones that go inside parens added to the expression
        outer_comments_end(&stmt.expression(), f).min(start)
    } else {
        start
    };
    let leading_comments = f.context().comments().comments_before(start);
    let split = if needs_semicolon
        && leading_comments
            .last()
            .is_some_and(|last| f.comments().is_cast_or_annotation_comment(last))
    {
        leading_comments.len() - 1
    } else {
        leading_comments.len()
    };
    write!(f, FormatLeadingComments::CommentsOfNode(&leading_comments[..split], start));
    if needs_semicolon {
        write!(f, ";");
        if let Some(start) = suppressed_start {
            f.context_mut().comments_mut().carry_suppression(leading_comments, start);
        }
    }
    // A cast or an annotation stays before its target, on the guard's line, which has to start with the `;`
    if let Some(comment) = leading_comments.get(split) {
        write!(f, FormatCommentBeforeContent::new(comment));
        match f.source_text().lines_after(comment.span.end) {
            0 => write!(f, space()),
            1 => write!(f, hard_line_break()),
            _ => write!(f, empty_line()),
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ExpressionStatement<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write_leading_comments_with_asi_guard(self, false, f);

        let expression = self.expression();
        if f.context().top_level_semicolons() == TopLevelSemicolons::Omitted(self.span) {
            write!(f, expression);
            return;
        }

        let content_end = right_edge_leaf_end(&expression, f);
        write!(f, FormatContentWithSemicolon::new(&expression, content_end, self.span().end));
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, DoWhileStatement<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let body = self.body();
        let is_block_body = matches!(body.as_ref(), Statement::BlockStatement(_));
        if is_block_body {
            // The block's trailing pass would claim a comment past the `while` keyword;
            // the keyword site splits the comments instead.
            write!(f, "do");
            write_head_body_separator(body.span().start, f);
            FormatNodeWithoutTrailingComments(&body).fmt(f);
        } else {
            write!(f, group(&format_args!("do", FormatStatementBody::new(&body))));
        }

        // The gap holds only trivia and `while`
        let while_start = f.comments().position_after_character(body.span().end, b'w') - 1;
        // Also an own-line one before the body's `;`, which that body leaves
        let comments = f.context().comments().comments_before(while_start);
        if write_comments_between_blocks(comments, f) {
            if is_block_body {
                write!(f, space());
            } else {
                write!(f, hard_line_break());
            }
        }

        // Comments inside the parens belong to the test and stay there;
        // only comments between `)` and `;` move behind the semicolon.
        // Scan for the `)` only when a comment is actually around;
        // otherwise `FormatContentWithSemicolon` prints as-is from either position.
        let node_end = self.span().end;
        let test = self.test();
        let test_end = test.span().end;
        let rparen_end = if f.comments().has_comment_in_range(test_end, node_end) {
            f.comments().end_including_source_parens(test_end, node_end)
        } else {
            test_end
        };
        let condition = FormatHeadCondition {
            expression: &test,
            comments_start: while_start,
            head_end: node_end,
        };
        let content = format_with(|f| {
            write!(f, ["while", space(), "(", condition, ")"]);
        });
        write!(f, FormatContentWithSemicolon::new(&content, rparen_end, node_end));
    }
}

/// The rightmost expression inside a statement head's parentheses
/// (if/while/do-while test, switch discriminant, for-in/for-of right, with object),
/// printed without its generic trailing pass so the head's `)` bounds its comments.
/// Comments past the `)` are left pending for the statement body's leading pass.
struct FormatParenHeadExpression<'a, 'b> {
    expression: &'b AstNode<'b, 'a, Expression<'a>>,
    /// Start of the statement's body;
    /// the last `)` before it is the head's closing paren,
    /// and it bounds the lexical scan (see `Comments::end_including_source_parens`).
    body_start: u32,
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatParenHeadExpression<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        // It already handles suppression comments internally,
        // so no separate `has_trailing_suppression_comment` check is needed here.
        write!(f, FormatExpressionWithoutTrailingComments(self.expression));
        // Comments before the head's closing paren print inside the parens,
        // also from between a parenthesized expression's re-printed `)` and it
        // (`if ((0, 0) /* c */) {}` keeps the comment inside);
        // comments after it lead the body instead.
        let expression_end = self.expression.span().end;
        if !f.comments().has_comment_in_range(expression_end, self.body_start) {
            return;
        }

        let rparen_end = f.comments().end_including_source_parens(expression_end, self.body_start);
        // `comments_before` returns a prefix of the unprinted comments,
        // as the printed-count cursor requires;
        // the range check above fences out stale pre-`expression_end` entries.
        let comments = f.context().comments().comments_before(rparen_end);
        if !comments.is_empty() {
            // Nothing may escape the head's `)`:
            // a grouped head (if/while/do-while/with) flushes a pending line comment at its own break;
            // an ungrouped head (for-in/for-of) must emit `line_suffix_boundary()` before its `)` instead.
            // (The boundary must NOT be emitted here for grouped heads:
            // its presence poisons the enclosing fits measurement, breaking content that fits.)
            write!(f, [space(), FormatTrailingComments::Comments(comments)]);
        }
    }
}

/// A statement head's condition between its `(` `)` (if / while / do-while test, `with` object).
///
/// A negated logical expression (`!(a || b)`, `!!(a || b)`, not `!!!`) hugs the head's parens:
/// it breaks only inside its own parens, keeping the same inner indent as without the `!`.
///
/// ```js
/// if (!(
///   a ||
///   b
/// )) {}
/// ```
///
/// Anything else breaks in the head's own group (`if (` + break),
/// also a negated one with a comment of its own outside its parens (before it, or before the head's `)`):
/// that group's break is what keeps such a comment on its side of the head's parens.
///
/// A `switch` discriminant and a `for` test never hug (as Prettier), so they do not use this.
struct FormatHeadCondition<'a, 'b> {
    expression: &'b AstNode<'b, 'a, Expression<'a>>,
    /// Start of the gap holding the condition's leading comments (from the head's keyword)
    comments_start: u32,
    /// The head's `)` is the last one before it: the body's start, or a do-while's end
    /// (see `FormatParenHeadExpression::body_start`)
    head_end: u32,
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatHeadCondition<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        // A cast keeps its parens, so a cast operand is not the `!`'s direct argument
        let is_negated_logical = match self.expression.as_ref() {
            Expression::UnaryExpression(unary) if unary.operator.is_not() => {
                let argument = match &unary.argument {
                    Expression::UnaryExpression(inner)
                        if inner.operator.is_not() && !is_cast_target(inner.span, f) =>
                    {
                        &inner.argument
                    }
                    argument => argument,
                };
                matches!(argument, Expression::LogicalExpression(_))
                    && !is_cast_target(argument.span(), f)
            }
            _ => false,
        };
        let span = self.expression.span();
        let comments = f.comments();
        let hugs = is_negated_logical
            && !comments.has_any_comment_in_range(self.comments_start, span.start)
            && !comments.has_any_comment_in_range(
                span.end,
                comments.end_including_source_parens(span.end, self.head_end),
            );
        let content =
            FormatParenHeadExpression { expression: self.expression, body_start: self.head_end };
        if hugs {
            write!(f, content);
        } else {
            write!(f, group(&soft_block_indent(&content)));
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, WhileStatement<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let body = self.body();
        let test = self.test();
        write!(
            f,
            group(&format_args!(
                "while",
                space(),
                "(",
                FormatHeadCondition {
                    expression: &test,
                    comments_start: self.span().start,
                    head_end: body.span().start,
                },
                ")",
                FormatStatementBody::new(&body)
            ))
        );
    }
}

/// A for-head `;`-terminated slot (init/test):
/// the node (if any) with its trailing comments bounded at the slot's closing `;`,
/// the `;` itself, and the `;`'s end-of-line trail
/// (`for (a; // c`: this very shape's re-parse must keep the comment on the slot's line,
/// not lead the next slot's node).
/// Returns the scan cursor advanced past the `;`
/// (the next slot's anchor when that slot has no node).
///
/// The update slot is different:
/// its closing token is the head's `)`, which a parenthesized update's own `)` would false-match.
/// It reuses `FormatParenHeadExpression` (whose `end_including_source_parens` scan resolves the right `)`) instead.
fn write_for_head_slot<'a, T>(node: Option<&T>, cursor: u32, f: &mut JsFormatter<'_, 'a>) -> u32
where
    T: Format<'a, JsFormatContext<'a>> + GetSpan,
{
    let anchor = node.map_or(cursor, |node| node.span().end);
    // Discarded flush obligation:
    // a riding line comment's `expand_parent` breaks the head group,
    // so a real break already follows this slot's `;`
    let _line_comment_riding = if let Some(node) = node {
        write_node_with_trailing_comments_before(node, b';', f)
    } else {
        write_trailing_comments_before(anchor, b';', f)
    };
    write!(f, ";");
    let cursor = f.comments().position_after_character(anchor, b';');
    let comments = f.context().comments();
    let mut end_of_line = comments.end_of_line_comments_after(cursor);
    if end_of_line.iter().any(|comment| comments.is_cast_or_annotation_comment(comment)) {
        end_of_line = &[];
    }
    FormatTrailingComments::Comments(end_of_line).fmt(f);
    cursor
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ForStatement<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let init = self.init();
        let test = self.test();
        let update = self.update();
        let body = self.body();
        // `for (;;)` prints without the slot separator spaces
        let is_headless = init.is_none() && test.is_none() && update.is_none();

        let format_head = format_once(|f| {
            // Comments keep their side of the head's `;`s and its `)` (comments after the `)` lead the body);
            // each slot owns the comments before its closing token, with or without a node to anchor on.
            // Lexical scans: each gap holds only trivia and `;`.
            if f.comments().has_comment_before(body.span().start) {
                // From the `for`: a comment before the `(` goes into the first slot
                let mut cursor = write_for_head_slot(init.as_ref(), self.span().start, f);
                if !is_headless {
                    write!(f, soft_line_break_or_space());
                }
                cursor = write_for_head_slot(test.as_ref(), cursor, f);
                if update.is_some() {
                    write!(f, soft_line_break_or_space());
                }
                if let Some(update) = update {
                    FormatParenHeadExpression {
                        expression: &update,
                        body_start: body.span().start,
                    }
                    .fmt(f);
                } else {
                    // Discarded flush obligation:
                    // a riding line comment flushes at the expanded head's closing break,
                    // still before the `)`.
                    let _line_comment_riding = write_trailing_comments_before(cursor, b')', f);
                }
            } else {
                // No comment can need placing; skip the lexical scans
                write!(f, [init, ";"]);
                if !is_headless {
                    write!(f, soft_line_break_or_space());
                }
                write!(f, [test, ";"]);
                if update.is_some() {
                    write!(f, soft_line_break_or_space());
                }
                write!(f, update);
            }
        });
        write!(
            f,
            group(&format_args!(
                "for",
                space(),
                "(",
                group(&soft_block_indent(&format_head)),
                ")",
                FormatStatementBody::new(&body)
            ))
        );
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ForInStatement<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write_for_in_of("for", &self.left(), "in", &self.right(), &self.body(), f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ForOfStatement<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let keyword = if self.r#await() { "for await" } else { "for" };
        write_for_in_of(keyword, &self.left(), "of", &self.right(), &self.body(), f);
    }
}

fn write_for_in_of<'a>(
    keyword: &'static str,
    left: &AstNode<'_, 'a, ForStatementLeft<'a>>,
    operator: &'static str,
    right: &AstNode<'_, 'a, Expression<'a>>,
    body: &AstNode<'_, 'a, Statement<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    let head = format_with(|f| {
        // NOTE: The head is deliberately not grouped, unlike if/while/with:
        // Prettier never breaks a for-in/for-of head at its parens,
        // and a plain `group` would expand on multiline content (arrow bodies, array literals),
        // breaking the hugged layout.
        let format_right =
            FormatParenHeadExpression { expression: right, body_start: body.span().start };
        let right_start = outer_comments_end(right, f);
        if f.comments().has_comment_before(right_start) {
            // The comments around the operator keep their side and their line
            write!(f, FormatNodeWithoutTrailingComments(left));
            let (before_operator, _) = f.context().comments().split_at_token_before(right_start);
            if !before_operator.is_empty() {
                write!(f, indent(&FormatTrailingComments::Comments(before_operator)));
            }
            // One deferred by a break before it defers the ones behind it
            if before_operator.iter().any(Comment::preceded_by_newline)
                || before_operator.last().is_some_and(Comment::followed_by_newline)
            {
                write!(f, indent(&format_args!(hard_line_break(), operator)));
            } else {
                write!(f, [space(), operator]);
            }
            write_right_with_leading_comments(right_start, right.span().start, &format_right, f);
        } else {
            if f.comments().has_comment_before(right.span().start) {
                // The ones inside the parens of the right side are not the left one's
                write!(f, FormatNodeWithoutTrailingComments(left));
            } else {
                write!(f, left);
            }
            write!(f, [space(), operator, space(), format_right]);
        }
        // Flushes a pending in-paren line comment before the `)`
        // (this head is ungrouped, so no break would flush it otherwise)
        write!(f, line_suffix_boundary());
    });
    let format_head = format_with(|f| {
        let right_end = right.span().end;
        let comments = f.context().comments();
        // A comment on a line of its own in the head, or ending the line behind the `(` or the operator, breaks it at its parens:
        // what is behind the break would be at the column of the body
        let is_block = comments.has_comment_before(right_end) && {
            let (before_operator, after_operator) =
                comments.split_at_token_before(outer_comments_end(right, f));
            let left_start = match left.as_ref() {
                ForStatementLeft::VariableDeclaration(declaration) => {
                    declaration.declarations.first().map_or(0, |first| first.span.start)
                }
                _ => left_edge_leaf_start(&left.as_kind().as_ast_nodes(), f),
            };
            after_operator.iter().any(breaks_line)
                || before_operator
                    .iter()
                    .any(|c| c.span.start >= left.span().end && c.preceded_by_newline())
                || comments.has_leading_own_line_comment(left_start)
        };
        if is_block {
            let close_end = comments.end_including_source_parens(right_end, body.span().start);
            let end = comments
                .comments_in_range(right_end, close_end)
                .last()
                .map_or(right_end, |comment| comment.span.end);
            write!(f, ["(", block_indent(&format_block_up_to(&head, end)), ")"]);
        } else {
            write!(f, ["(", head, ")"]);
        }
    });
    write!(f, group(&format_args!(keyword, space(), format_head, FormatStatementBody::new(body))));
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, IfStatement<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let test = self.test();
        let consequent = self.consequent();
        let alternate = self.alternate();

        let consequent_end = consequent.span().end;
        let is_block = matches!(consequent.as_ref(), Statement::BlockStatement(_));
        let is_suppressed =
            alternate.is_some() && f.comments().has_trailing_suppression_comment(consequent_end);

        let format_consequent = format_with(|f| {
            let body = FormatStatementBody::new(&consequent);
            // The consequent's trailing pass would claim a comment past the `else` keyword;
            // leave everything after it for the split below.
            // A trailing suppression comment is handed to a block, and must stay visible to
            // the gate of any other consequent (`write_suppressed_statement`).
            if alternate.is_none() || (is_suppressed && !is_block) {
                return body.fmt(f);
            }
            if is_suppressed {
                let comments = f.context().comments().end_of_line_comments_after(consequent_end);
                f.context_mut().comments_mut().carry_suppression(comments, consequent.span().start);
            }
            format_content_hiding_comments_after(&body, consequent_end, f);
        });
        write!(
            f,
            group(&format_args!(
                "if",
                space(),
                "(",
                FormatHeadCondition {
                    expression: &test,
                    comments_start: self.span().start,
                    head_end: consequent.span().start,
                },
                ")",
                format_consequent,
            ))
        );
        if let Some(alternate) = alternate {
            // Lexical scan for the keyword's first byte: the gap holds only trivia and `else`.
            // From the cursor on: the consequent leaves the own-line ones before its `;`
            let keyword_start = f.comments().position_after_character(consequent_end, b'e') - 1;
            let comments = f.context().comments().comments_before(keyword_start);
            if write_comments_between_blocks(comments, f) {
                // A block's suppression comment ends its line
                if is_block && !is_suppressed {
                    write!(f, space());
                } else {
                    write!(f, hard_line_break());
                }
            }

            write!(
                f,
                [
                    "else",
                    line_suffix_boundary(),
                    group(&FormatStatementBody::new(&alternate).with_forced_space(matches!(
                        alternate.as_ref(),
                        Statement::IfStatement(_)
                    )))
                ]
            );
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ContinueStatement<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        if let Some(label) = self.label() {
            let content = format_with(|f| write!(f, ["continue", space(), label]));
            write!(f, FormatContentWithSemicolon::new(&content, label.span().end, self.span().end));
        } else {
            write!(f, ["continue", OptionalSemicolon]);
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, BreakStatement<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        if let Some(label) = self.label() {
            let content = format_with(|f| write!(f, ["break", space(), label]));
            write!(f, FormatContentWithSemicolon::new(&content, label.span().end, self.span().end));
        } else {
            write!(f, ["break", OptionalSemicolon]);
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, WithStatement<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let body = self.body();
        let object = self.object();
        write!(
            f,
            group(&format_args!(
                "with",
                space(),
                "(",
                FormatHeadCondition {
                    expression: &object,
                    comments_start: self.span().start,
                    head_end: body.span().start,
                },
                ")",
                FormatStatementBody::new(&body)
            ))
        );
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, LabeledStatement<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let label = self.label();
        let body = self.body();
        write_node_with_terminator(&label, ":", f);
        if matches!(body.as_ref(), Statement::EmptyStatement(_)) {
            write!(f, FormatStatementBody::new(&body));
        } else {
            // Not `FormatStatementBody`:
            // a labeled non-block body stays on the label's line instead of soft-indenting.
            write_head_body_separator(body.span().start, f);
            write!(f, body);
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, DebuggerStatement> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, ["debugger", OptionalSemicolon]);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, BindingPattern<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        Format::fmt(self, f);
        if let AstNodes::VariableDeclarator(declarator) = self.parent() {
            write!(f, declarator.definite.then_some("!"));
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, FormalParameterRest<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let content = format_with(|f| {
            write!(f, [self.rest()]);
            write!(f, self.type_annotation());
        });
        // Decorators are laid out as on `FormalParameter`, an undecorated rest parameter stays ungrouped
        let decorators = self.decorators();
        if decorators.is_empty() {
            write!(f, [content]);
        } else {
            write!(f, [group(&decorators), group(&content)]);
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, AssignmentPattern<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write_with_default_value(&FormatNodeWithoutTrailingComments(&self.left()), self.right(), f);
    }
}

/// A pattern or a parameter with its default value, an enum member with its initializer: `left = right`.
/// The comments around the `=` follow the rules of `AssignmentLike`: they keep their side and their line
/// (DIVERGENCES.md#default-value-comment).
fn write_with_default_value<'a>(
    left: &impl Format<'a, JsFormatContext<'a>>,
    right: AstNode<'_, 'a, Expression<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    // Including the ones in the dropped parens of the value (`a = (// c` + break + `b, c).d`)
    let right_start = outer_comments_end(&right, f);
    let comments = f.context().comments();
    if !comments.has_comment_before(right_start) {
        return write!(f, [group(left), space(), "=", space(), right]);
    }

    // The left side does not see the ones behind the `=`
    let (_, after_operator) = comments.split_at_token_before(right_start);
    let left_end = after_operator.first().map_or(right_start, |comment| comment.span.start);
    format_content_hiding_comments_after(&group(left), left_end, f);
    let before_operator = f.context().comments().comments_before(left_end);
    let same_line = before_operator.iter().take_while(|c| !c.preceded_by_newline()).count();
    write!(f, [FormatTrailingComments::Comments(&before_operator[..same_line]), space(), "="]);

    write_right_with_leading_comments(right_start, right.span().start, &right, f);
}

/// Writes `right` behind an operator already written, with the comments before `right_start`:
/// `= // c` keeps its line, and `right` is indented on the next one, as behind an own-line comment.
/// `suppressed_start` is the start of the node a suppression comment there is for.
fn write_right_with_leading_comments<'a>(
    right_start: u32,
    suppressed_start: u32,
    right: &impl Format<'a, JsFormatContext<'a>>,
    f: &mut JsFormatter<'_, 'a>,
) {
    let comments = f.context().comments();
    // The ones behind a cast comment are inside the cast's parens
    let pending = comments
        .comments_before(right_start)
        .split_inclusive(|comment| comments.is_type_cast_comment_followed_by_paren(comment))
        .next()
        .unwrap_or_default();
    let line_run = pending
        .iter()
        .position(Comment::is_line)
        .map(|index| &pending[..=index])
        .filter(|run| !run.iter().any(Comment::preceded_by_newline))
        // A suppression inside `right` stays before the node it is for (`a = (// prettier-ignore` + break + `b).c`)
        .filter(|run| {
            !run.iter().any(|comment| {
                comment.span.start > suppressed_start && comments.is_suppression_comment(comment)
            })
        })
        .unwrap_or_default();
    let rest = &pending[line_run.len()..];
    if !line_run.is_empty() {
        write_operator_line_run(line_run, Some(suppressed_start), f);
    }
    if !line_run.is_empty() || rest.iter().any(breaks_line) {
        write!(f, indent(&format_args!(hard_line_break(), right)));
    } else if f.comments().comment_may_wait() {
        // A line comment of the left side ends the line if it still waits
        f.context_mut().comments_mut().set_comment_may_wait(false);
        write_fluid_right(right, "operator_right", f);
    } else {
        write!(f, [space(), right]);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ObjectPattern<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        ObjectPatternLike::ObjectPattern(self).fmt(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, BindingProperty<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        AssignmentLike::BindingProperty(self).fmt(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, BindingRestElement<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write_spread_token(self.argument.span().start, f);
        write!(f, self.argument());
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, V8IntrinsicExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, ["%", self.name(), self.arguments()]);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, BooleanLiteral> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, if self.value() { "true" } else { "false" });
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, NullLiteral> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "null");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, NumericLiteral<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let source_text = f.source_text().text_for(self);
        // JS keeps one trailing decimal zero (`x.00000` -> `x.0`); see `format_trimmed_number`.
        let keep_one_trailing_decimal_zero = true;

        // Check if this numeric literal is a property key (not a value) that should be quoted
        // when quoteProps is "consistent" and another property requires quotes.
        // We need to check that this literal's span matches the key's span, not just that the parent is a property.
        // Computed keys like `[1]` are expressions, so they are never quoted.
        let (key_span, computed) = match self.parent() {
            AstNodes::ObjectProperty(prop) => (prop.key.span(), prop.key.is_computed()),
            AstNodes::ObjectMethodProperty(prop) => (prop.key.span(), prop.key.is_computed()),
            AstNodes::BindingProperty(prop) => (prop.key.span(), prop.key.is_computed()),
            AstNodes::AssignmentTargetPropertyProperty(prop) => {
                (prop.name.span(), prop.name.is_computed())
            }
            AstNodes::TSPropertySignature(prop) => (prop.key.span(), prop.key.is_computed()),
            AstNodes::TSMethodSignature(prop) => (prop.key.span(), prop.key.is_computed()),
            AstNodes::MethodDefinition(prop) => (prop.key.span(), prop.key.is_computed()),
            AstNodes::PropertyDefinition(prop) => (prop.key.span(), prop.key.is_computed()),
            AstNodes::AccessorProperty(prop) => (prop.key.span(), prop.key.is_computed()),
            _ => (Span::default(), true),
        };
        let is_property_key = !computed && key_span == self.span();

        if is_property_key && f.context().is_quote_needed() {
            // Get the formatted number text
            let formatted = format_trimmed_number(source_text, keep_one_trailing_decimal_zero);

            // Check if the number is "simple" (only digits, or digits.digits)
            // and the value matches the formatted representation.
            // This follows Prettier's behavior in shouldQuotePropertyKey.
            //
            // For TypeScript, quoting numbers is not safe (it changes the type),
            // so we skip this logic for TypeScript files.
            let should_quote =
                !f.context().source_type().is_typescript() && is_simple_number(&formatted) && {
                    // Check if String(value) === formatted
                    // In JavaScript: String(1.0) = "1", String(1.5) = "1.5"
                    let value = self.value;
                    let value_str = if value.fract() == 0.0 && value.abs() < 1e15 {
                        // Integer-like values: format without decimal point
                        format!("{value:.0}")
                    } else {
                        // Use default float formatting
                        format!("{value}")
                    };
                    value_str == *formatted
                };

            if should_quote {
                let quote_str = f.context().string_quote_style().as_str();
                write!(f, [quote_str, text(f.allocator().alloc_str(&formatted)), quote_str]);
                return;
            }
        }

        format_number_token(source_text, keep_one_trailing_decimal_zero).fmt(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, StringLiteral<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        // Check if we're in a Tailwind context via stack (O(1) lookup)
        // This handles nested string literals inside JSXAttribute/CallExpression values
        if let Some(ctx) = tailwind_context_for_class_list(self, f) {
            // We're inside a Tailwind context - sort this string literal as Tailwind classes
            write_tailwind_string_literal(self, ctx, f);
        } else {
            // Not in Tailwind context - use normal string literal formatting
            FormatLiteralStringToken::of_literal(self, f).fmt(f);
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, BigIntLiteral<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        // Already-lowercase bigints (the common case, e.g. `123n`) stay `Cow::Borrowed`, so the
        // arena copy is avoided; only an uppercase literal (e.g. `0xFFn`) is copied.
        let lowered = self.raw().unwrap().as_str().cow_to_ascii_lowercase();
        write!(f, text(arena_cow_str(&lowered, f)));
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, RegExpLiteral<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let raw = self.raw().unwrap().as_str();

        let Some((pattern, flags)) = raw.rsplit_once('/') else {
            return write!(f, text(raw));
        };

        // Regex flags are ASCII and limited to at most 8 unique: d, g, i, m, s, u, v, y
        debug_assert!(flags.len() <= 8 && flags.is_ascii());
        let mut flags_buf = [0u8; 8];
        let len = flags.len();
        flags_buf[..len].copy_from_slice(flags.as_bytes());
        flags_buf[..len].sort_unstable();
        let flags = str::from_utf8(&flags_buf[..len]).unwrap();
        let s = f.allocator().alloc_concat_strs_array([pattern, "/", flags]);
        write!(f, text(s));
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSEnumDeclaration<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        if self.declare() {
            write!(f, ["declare", space()]);
        }
        if self.r#const() {
            write!(f, ["const", space()]);
        }
        let body = self.body();
        write!(f, ["enum", space(), FormatNodeWithoutTrailingComments(&self.id())]);
        write_head_body_separator(body.span().start, f);
        write!(f, body);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSEnumBody<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "{");
        if self.members().is_empty() {
            write!(f, format_dangling_comments(self.span()).with_soft_block_indent());
        } else {
            write!(f, block_indent(&self.members()));
        }
        write!(f, "}");
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for AstNode<'_, 'a, ArenaVec<'a, TSEnumMember<'a>>> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        if f.options().quote_properties.is_consistent() {
            let quote_needed = self
                .as_ref()
                .iter()
                .any(|member| should_preserve_quote_for_enum_member(&member.id, f));
            f.context_mut().push_quote_needed(quote_needed);
        }

        let trailing_separator = FormatTrailingCommas::ES5.trailing_separator(f.options());
        f.join_nodes_with_soft_line().entries_with_trailing_separator(
            self.iter(),
            ",",
            trailing_separator,
        );

        if f.options().quote_properties.is_consistent() {
            f.context_mut().pop_quote_needed();
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSEnumMember<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let id = self.id();
        let name = format_with(|f| {
            // Enum member names behave like object property keys for `quoteProps`;
            // intercept them here (like `ImportAttribute`) so the generic `StringLiteral` writer stays context-free.
            if matches!(id.as_ref(), TSEnumMemberName::ComputedTemplateString(_)) {
                write_computed_key(
                    |f| left_edge_leaf_start(&id.as_kind().as_ast_nodes(), f),
                    id.span().end,
                    self.span.end,
                    &id,
                    f,
                );
            } else if let (
                // NOTE: `ComputedString` (`['baz']`, rejected by TSC but parsed by Oxc) is included
                TSEnumMemberName::String(_) | TSEnumMemberName::ComputedString(_),
                AstNodeKind::StringLiteral(string),
            ) = (id.as_ref(), id.as_kind())
            {
                let format = FormatLiteralStringToken::new(
                    f.source_text().text_for(&string),
                    /* jsx */ false,
                    StringLiteralParentKind::Member,
                )
                .clean_text(f);

                string.format_leading_comments(f);
                write!(f, format);
                string.format_trailing_comments(f);
            } else {
                write!(f, [id]);
            }
        });

        if let Some(init) = self.initializer() {
            write_with_default_value(&name, init, f);
        } else {
            write!(f, name);
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSTypeAnnotation<'a>> {
    fn write_before_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        // One alone on its line before the `:` stays there (`let a` + break + `// c` + break + `: B`), any other gets a space
        if !matches!(
            self.parent(),
            AstNodes::TSFunctionType(_)
                | AstNodes::TSConstructorType(_)
                | AstNodes::TSTypePredicate(_)
        ) && f.comments().has_comment_before(self.span.start)
        {
            write!(f, space());
        }
    }

    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        match self.parent() {
            AstNodes::TSFunctionType(_) | AstNodes::TSConstructorType(_) => {
                write!(f, "=>");
                write_type_behind_operator(&self.type_annotation(), f);
            }
            AstNodes::TSTypePredicate(_) => {
                write!(f, [self.type_annotation()]);
            }
            _ => {
                // The name printed one ending its line: `a /* c */` + break + `: B` -> `a /* c */ : B`, as with no break.
                // Not where a token printed behind it is in between (`[k: string] /* c */`, `a? /* c */`)
                let source = f.source_text();
                if source.previous_non_whitespace_byte(self.span.start) == Some(b'/')
                    && !matches!(self.parent(), AstNodes::TSIndexSignature(_))
                    && f.comments().printed_comments().last().is_some_and(|comment| {
                        comment.is_block()
                            && comment.followed_by_newline()
                            && !comment.preceded_by_newline()
                            && source.previous_non_whitespace_byte(comment.span.start) != Some(b'?')
                    })
                {
                    write!(f, space());
                }
                write!(f, ":");
                let type_annotation = self.type_annotation();
                // The common case
                if !f.comments().has_comment_before(self.span.end) {
                    write!(f, [space(), type_annotation]);
                } else if has_line_ending_comment_before_type(&type_annotation, f)
                    // One waiting for the end of the line, with another behind the `:`
                    || (f.comments().comment_may_wait()
                        && f.comments().has_comment_before(type_annotation.span().start))
                {
                    write_behind_operator(&type_annotation, true, f);
                } else if f
                    .comments()
                    .has_comment_in_range(self.span.start, type_annotation.span().start)
                {
                    // A group of its own, or an enclosing break (a member list's) puts a block comment after `:`
                    // on its own line: `a: /** c */ B` stays on one line when it fits
                    write!(f, [space(), group(&type_annotation)]);
                } else {
                    write!(f, [space(), type_annotation]);
                }
            }
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSLiteralType<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        self.literal().fmt(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSConditionalType<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        ConditionalLike::TSConditionalType(self).fmt(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSParenthesizedType<'a>> {
    fn write(&self, _f: &mut JsFormatter<'_, 'a>) {
        unreachable!("No `TSParenthesizedType` as we disabled `preserve_parens` in the parser")
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSTypeOperator<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, self.operator().to_str());
        write_type_behind_operator(&self.type_annotation(), f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSArrayType<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, [self.element_type(), "["]);
        // One block comment stays inside the brackets, others go behind the type
        let comments = f.context().comments().comments_before(self.span.end);
        if matches!(comments, [comment] if is_inline_block(comment)) {
            let comment =
                FormatDanglingComments::Comments { comments, indent: DanglingIndentMode::None };
            // Behind the element's own line comment if that still waits
            write_behind_waiting_comment(&comment, f);
        }
        write!(f, "]");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSIndexedAccessType<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let index = self.index_type();
        write!(f, [self.object_type(), "["]);
        // Alone on its line before the index, it stays there
        if has_line_ending_comment_before_type(&index, f) {
            write!(f, block_indent(&index));
        } else {
            write!(f, index);
        }
        write!(f, "]");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSNamedTupleMember<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, self.label());
        if self.optional() {
            write!(f, "?");
        }
        write!(f, ":");
        let element = self.element_type();
        let leads =
            element.as_ts_type().is_some_and(|ty| has_line_ending_comment_before_type(ty, f));
        write_behind_operator(&element, leads, f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSOptionalType<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, [self.type_annotation(), "?"]);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSRestType<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write_spread_token(self.type_annotation.span().start, f);
        write!(f, self.type_annotation());
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSAnyKeyword> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "any");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSStringKeyword> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "string");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSBooleanKeyword> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "boolean");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSNumberKeyword> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "number");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSNeverKeyword> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "never");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSIntrinsicKeyword> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "intrinsic");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSUnknownKeyword> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "unknown");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSNullKeyword> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "null");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSUndefinedKeyword> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "undefined");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSVoidKeyword> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "void");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSSymbolKeyword> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "symbol");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSThisType> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "this");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSObjectKeyword> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "object");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSBigIntKeyword> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "bigint");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSTypeReference<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let wrap = is_leftmost_intrinsic_in_type_alias(self);
        write!(
            f,
            [wrap.then_some("("), self.type_name(), self.type_arguments(), wrap.then_some(")")]
        );
    }
}

/// The parser treats a leading `intrinsic` identifier in a type alias annotation
/// as `TSIntrinsicKeyword` (e.g. `type t = intrinsic`).
/// Source like `type t = (intrinsic);` loses its parens (`preserve_parens: false`),
/// so without re-emitting them the output re-parses as `TSIntrinsicKeyword`.
/// (or fails to parse when followed by `|`/`&`)
///
/// See: <https://github.com/oxc-project/oxc/issues/20205>
fn is_leftmost_intrinsic_in_type_alias(reference: &AstNode<'_, '_, TSTypeReference<'_>>) -> bool {
    let TSTypeName::IdentifierReference(ident) = &reference.type_name else {
        return false;
    };
    if ident.name != "intrinsic" || reference.type_arguments.is_some() {
        return false;
    }
    let span_start = reference.span().start;
    let mut parent = reference.parent();
    loop {
        match parent {
            AstNodes::TSTypeAliasDeclaration(_) => return true,
            AstNodes::TSUnionType(union) => {
                if union.types.first().is_none_or(|t| t.span().start != span_start) {
                    return false;
                }
                parent = union.parent();
            }
            AstNodes::TSIntersectionType(intersection) => {
                if intersection.types.first().is_none_or(|t| t.span().start != span_start) {
                    return false;
                }
                parent = intersection.parent();
            }
            AstNodes::TSConditionalType(cond) => {
                if cond.check_type().span().start != span_start {
                    return false;
                }
                parent = cond.parent();
            }
            AstNodes::TSArrayType(array) => {
                parent = array.parent();
            }
            _ => return false,
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSQualifiedName<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, FormatNodeWithoutTrailingComments(&self.left()));
        write_dotted_right(self.left.span().end, self.right.span.start, &self.right(), f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSTypeParameterDeclaration<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        FormatTSTypeParameters::new(self, FormatTSTypeParametersOptions::default()).fmt(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSTypeAliasDeclaration<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let content = AssignmentLike::TSTypeAliasDeclaration(self);
        write!(
            f,
            FormatContentWithSemicolon::new(
                &content,
                self.type_annotation.span().end,
                self.span.end
            )
        );
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSInterfaceDeclaration<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let id = self.id();
        let type_parameters = self.type_parameters();
        let extends = self.extends();
        let body = self.body();

        // Determines whether to use group mode for formatting the `extends` clause.
        // 1. If there are multiple `extends`, we always use group mode.
        // 2. If there is a single `extends` that is a member expression without type arguments, we use group mode.
        // 3. If there are comments between the `id` and the `extends`, we use group mode.
        let group_mode = extends.len() > 1
            || extends.as_ref().first().is_some_and(|first| {
                (first.type_name.is_qualified_name() && first.type_arguments.is_none()) || {
                    let prev_span = type_parameters.as_ref().map_or(id.span(), GetSpan::span);
                    f.comments().has_comment_in_range(prev_span.end, first.span().start)
                }
            });

        let format_id = format_with(|f| {
            // The id's trailing pass would cross `extends`; `format_extends` splits there
            if type_parameters.is_none() {
                FormatNodeWithoutTrailingComments(&id).fmt(f);
            } else {
                write!(f, FormatBeforeOpener(&id, b'<'));
            }

            if let Some(type_parameters) = type_parameters {
                let type_parameters_group = Some(f.group_id("type_parameters"));
                write!(
                    f,
                    FormatTSTypeParameters::new(
                        &type_parameters,
                        FormatTSTypeParametersOptions {
                            group_id: type_parameters_group,
                            is_type_or_interface_decl: true
                        }
                    )
                );
            }
        });

        let format_extends = format_with(|f| {
            let Some(first_extend) = extends.as_ref().first() else {
                return;
            };

            // Those before the keyword trail the id; the ones after it lead the first type
            // (`extends // c` + break + `B`), so `B` still starts the line after an own-line one
            let (before_keyword, _) =
                f.context().comments().split_at_token_before(first_extend.span().start);
            write!(f, FormatTrailingComments::Comments(before_keyword));

            if extends.len() > 1 {
                write!(
                    f,
                    [
                        soft_line_break_or_space(),
                        "extends",
                        group(&soft_line_indent_or_space(&extends))
                    ]
                );
            } else {
                let format_extends = format_with(|f| {
                    write!(f, ["extends", space(), extends]);
                });
                if group_mode {
                    write!(f, [soft_line_break_or_space(), group(&format_extends)]);
                } else {
                    write!(f, [space(), format_extends]);
                }
            }
        });

        let content = format_with(|f| {
            if self.declare() {
                write!(f, ["declare", space()]);
            }

            write!(f, ["interface", space()]);

            if extends.is_empty() {
                write!(f, [format_id, format_extends]);
            } else if group_mode {
                let indented = format_with(|f| write!(f, [format_id, indent(&format_extends)]));
                let heritage_id = f.group_id("heritageGroup");
                write!(f, [group(&indented).with_group_id(Some(heritage_id)), space()]);
            } else {
                write!(f, [&format_args!(format_id, format_extends)]);
            }

            write_head_body_separator(body.span().start, f);
            write!(f, body);
        });

        write!(f, group(&content));
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSInterfaceBody<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, [space(), "{"]);

        if self.body.is_empty() {
            write!(f, format_dangling_comments(self.span).with_block_indent());
        } else {
            write!(f, block_indent(&self.body()));
        }

        write!(f, "}");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSPropertySignature<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        if self.readonly() {
            write!(f, ["readonly", space()]);
        }
        format_property_key(&self.key(), f);
        if self.optional() {
            write!(f, "?");
        }
        write!(f, self.type_annotation());
    }
}

struct FormatTSSignature<'a, 'b> {
    signature: &'b AstNode<'b, 'a, TSSignature<'a>>,
    next_signature: Option<AstNode<'b, 'a, TSSignature<'a>>>,
}

impl GetSpan for FormatTSSignature<'_, '_> {
    fn span(&self) -> Span {
        self.signature.span()
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatTSSignature<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        // A suppressed member prints whole: its `;`/`,` is a separator, not a terminator
        if f.comments().is_span_suppressed(self.signature.span()) {
            return write!(f, [self.signature]);
        }

        // The comments behind the source separator (inside the span) stay behind the printed one
        write!(f, FormatNodeWithoutTrailingComments(self.signature));
        self.write_separator(f);
        let (parent, following) =
            (self.signature.parent().span(), self.signature.following_span_start());
        format_trailing_comments(parent, self.signature.span(), following).fmt(f);
    }
}

impl<'a> FormatTSSignature<'a, '_> {
    fn write_separator(&self, f: &mut JsFormatter<'_, 'a>) {
        match f.options().semicolons {
            Semicolons::Always => {
                if self.next_signature.is_none() {
                    write!(f, [if_group_breaks(&token(";"))]);
                } else {
                    token(";").fmt(f);
                }
            }
            Semicolons::AsNeeded => {
                // Needs semicolon anyway when omitting it would change how the members parse:
                // 1. It's a property signature without type annotation named `static`, `get` or `set`,
                //    which would otherwise parse as a modifier or accessor of the following member
                // 2. It's a property signature without type annotation followed by
                //    a call signature, e.g. `a` + `(): void` -> `a(): void`
                let needs_semicolon = matches!(
                    self.signature.as_ref(), TSSignature::TSPropertySignature(property)
                    if property.type_annotation.is_none()
                    && (is_keyword_property_key(&property.key)
                        || self.next_signature.is_some_and(|next| {
                            matches!(next.as_ref(), TSSignature::TSCallSignatureDeclaration(_))
                        }))
                );

                if needs_semicolon {
                    write!(f, [";"]);
                } else if self.next_signature.is_some() {
                    write!(f, [if_group_fits_on_line(&token(";"))]);
                }
            }
        }
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for AstNode<'_, 'a, ArenaVec<'a, TSSignature<'a>>> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        if f.options().quote_properties.is_consistent() {
            let quote_needed = self.as_ref().iter().any(|signature| {
                match signature {
                    TSSignature::TSPropertySignature(property) => {
                        should_preserve_quote(&property.key, f)
                    }
                    TSSignature::TSMethodSignature(method) => {
                        // A quoted `new` method keeps its quotes, so it forces quoting the sibling members as well
                        is_quoted_new_method_signature(method)
                            || should_preserve_quote(&method.key, f)
                    }
                    _ => false,
                }
            });
            f.context_mut().push_quote_needed(quote_needed);
        }

        let mut joiner = f.join_nodes_with_soft_line();

        let mut iter = self.iter().peekable();
        while let Some(signature) = iter.next() {
            joiner.entry(
                signature.span(),
                &FormatTSSignature { signature: &signature, next_signature: iter.peek().copied() },
            );
        }

        if f.options().quote_properties.is_consistent() {
            f.context_mut().pop_quote_needed();
        }
    }
}

impl<'a> Format<'a, JsFormatContext<'a>>
    for AstNode<'_, 'a, ArenaVec<'a, TSInterfaceHeritage<'a>>>
{
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let last_index = self.len().saturating_sub(1);
        let mut joiner = f.join_with(soft_line_break_or_space());

        for (i, heritage) in FormatSeparatedIter::new(self.into_iter(), ",")
            .with_trailing_separator(TrailingSeparator::Disallowed)
            .enumerate()
        {
            if i == last_index {
                // The trailing comments of the last heritage should be printed inside the interface declaration
                joiner.entry(&FormatNodeWithoutTrailingComments(&heritage));
            } else {
                joiner.entry(&heritage);
            }
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSInterfaceHeritage<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        class::write_heritage(&self.type_name(), self.type_arguments(), f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSTypePredicate<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        if self.asserts() {
            write!(f, ["asserts", space()]);
        }
        let name = self.parameter_name();
        if let Some(type_annotation) = self.type_annotation() {
            // No line break may precede the `is`: the comments behind it stay there
            let comments = f.context().comments();
            if comments.has_comment_before(type_annotation.span.start) {
                let end = comments.position_after_character(name.span().end, b'i') - 1;
                format_content_hiding_comments_after(&name, end, f);
            } else {
                write!(f, name);
            }
            write!(f, [space(), "is"]);
            let leads = has_line_ending_comment_before_type(&type_annotation.type_annotation, f);
            write_behind_operator(&type_annotation, leads, f);
        } else {
            write!(f, name);
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSExternalModuleDeclaration<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        if self.declare() {
            write!(f, ["declare", space()]);
        }

        write!(f, ["module", space()]);
        let id = self.id();
        let attributes = self.attributes();
        if let Some(attributes) = &attributes {
            write_with_clause_keyword(&id, attributes, f);
        }
        if let Some(body) = self.body() {
            if let Some(attributes) = &attributes {
                write!(f, FormatNodeWithoutTrailingComments(attributes));
            } else {
                write!(f, FormatNodeWithoutTrailingComments(&id));
            }
            write_head_body_separator(body.span().start, f);
            write!(f, body);
        } else if let Some(attributes) = attributes {
            write!(f, [attributes, OptionalSemicolon]);
        } else {
            write!(f, [id, OptionalSemicolon]);
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSNamespaceDeclaration<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        if self.declare() {
            write!(f, ["declare", space()]);
        }

        write!(f, [self.kind().as_str(), space()]);

        let mut id = self.id();
        let mut body = self.body();
        write!(f, FormatNodeWithoutTrailingComments(&id));
        loop {
            match body.as_kind() {
                AstNodeKind::TSNamespaceDeclaration(namespace) => {
                    // In the arena, as it is the parent of the next `id` and `body`
                    let namespace = namespace.in_arena(f.allocator());
                    let left_end = id.span().end;
                    id = namespace.id();
                    body = namespace.body();
                    write_dotted_right(
                        left_end,
                        id.span().start,
                        &FormatNodeWithoutTrailingComments(&id),
                        f,
                    );
                }
                AstNodeKind::TSModuleBlock(block) => {
                    write_head_body_separator(block.span().start, f);
                    write!(f, block);
                    break;
                }
                _ => {
                    unreachable!()
                }
            }
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSGlobalDeclaration<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        if self.declare {
            write!(f, ["declare", space()]);
        }
        let comments_before_global = f.context().comments().comments_before(self.global_span.start);
        write!(f, FormatLeadingComments::Comments(comments_before_global));
        let body = self.body();
        write!(f, "global");
        write_head_body_separator(body.span().start, f);
        write!(f, body);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSModuleBlock<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let directives = self.directives();
        let body = self.body();
        let span = self.span();

        write!(f, "{");
        if is_empty_block(&self.body) && directives.is_empty() {
            write!(f, [format_dangling_comments(span).with_block_indent()]);
        } else {
            // Use `FormatStatementsWithImports` formatter (instead of generic `AstNode<Vec<Statement>>` impl)
            // so imports inside ambient modules (`declare module "foo" { ... }`) are sorted when sorting is enabled
            write!(
                f,
                [block_indent(&format_args!(directives, FormatStatementsWithImports(&body)))]
            );
        }
        write!(f, "}");
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSTypeLiteral<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        ObjectLike::TSTypeLiteral(self).fmt(f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSInferType<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, ["infer", space(), self.type_parameter()]);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSTypeQuery<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, ["typeof", space(), self.expr_name(), self.type_arguments()]);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSImportType<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, ["import("]);

        let has_comment = f.context().comments().has_comment_before(self.source.span().start);

        let format_argument = self.source().memoized();
        let format_comma = format_with(|f| {
            write!(f, ",");
            write_comments_behind_comma(self.source.span.end, false, f);
        })
        .memoized();
        let format_options = self.options().memoized();

        if has_comment || self.options().is_some() {
            let format_inner = format_with(|f| {
                write!(
                    f,
                    [
                        format_argument,
                        &format_with(|f| {
                            if self.options.is_some() {
                                write!(
                                    f,
                                    [format_comma, soft_line_break_or_space(), format_options]
                                );
                            }
                        }),
                    ]
                );
            });
            if has_comment {
                write!(f, [&soft_block_indent(&format_inner)]);
            } else if self.options().is_some() {
                write!(f, [best_fitting!(format_inner, &soft_block_indent(&format_inner))]);
            } else {
                write!(f, [format_inner]);
            }
        } else {
            write!(f, self.source());
        }

        write!(f, ")");
        if let Some(qualified_name) = &self.qualifier() {
            let end =
                self.options.as_ref().map_or(self.source.span.end, |options| options.span.end);
            write_dotted_right(end, qualified_name.span().start, qualified_name, f);
        }
        write!(f, self.type_arguments());
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSImportTypeQualifiedName<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, FormatNodeWithoutTrailingComments(&self.left()));
        write_dotted_right(self.left.span().end, self.right.span.start, &self.right(), f);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSTypeAssertion<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let break_after_cast = !matches!(
            self.expression,
            Expression::ArrayExpression(_) | Expression::ObjectExpression(_)
        );

        let format_cast = format_with(|f| {
            write!(f, ["<", group(&soft_block_indent(&self.type_annotation())), ">",]);
        });

        if break_after_cast {
            let format_cast = format_cast.memoized();
            format_cast.inspect(f);
            let comments = f.comments().snapshot();
            let preserved_objects = f.context().preserved_objects();
            let format_expression = self.expression().memoized();
            format_expression.inspect(f);

            let content = format_with(|f| write!(f, [format_cast, format_expression]));
            let in_parens = format_with(|f| {
                let parens = format_with(|f| {
                    write!(f, ["(", block_indent(&format_expression), ")"]);
                });
                write!(f, [format_cast, group(&parens)]);
            });

            if f.context().preserved_objects() != preserved_objects
                && let Some(collapsed) = f.format_collapsed(comments, &self.expression())
            {
                let collapsed = format_with(|f| {
                    write!(f, [format_cast]);
                    f.write_element(collapsed.clone());
                });
                let probe = group(&collapsed).probe();
                write!(f, [expand_parent(), best_fitting!(content, probe, in_parens, content)]);
            } else {
                write!(f, [best_fitting!(content, in_parens, content)]);
            }
        } else {
            write!(f, [format_cast, self.expression()]);
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSNonNullExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, [self.expression(), "!"]);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, TSInstantiationExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, [self.expression(), self.type_arguments()]);
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, JSDocNullableType<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        if self.postfix() {
            write!(f, [self.type_annotation(), "?"]);
        } else {
            write!(f, ["?", self.type_annotation()]);
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, JSDocNonNullableType<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        if self.postfix() {
            write!(f, [self.type_annotation(), "!"]);
        } else {
            write!(f, ["!", self.type_annotation()]);
        }
    }
}

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, JSDocUnknownType> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        write!(f, "?");
    }
}
