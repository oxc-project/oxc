use oxc_ast::ast::*;
use oxc_formatter_core::Format;
use oxc_span::{GetSpan, Span};

use crate::{
    ast_nodes::{AstNode, AstNodeKind, AstNodes},
    format_args,
    formatter::{
        JsFormatContext, JsFormatter,
        prelude::*,
        trivia::{FormatLeadingComments, FormatTrailingComments},
    },
    options::FormatTrailingCommas,
    parentheses::NeedsParentheses,
    print::{
        embed_hug,
        function::FormatContentWithCacheMode,
        semicolon::{arrow_right_edge_body, write_comments_inside_source_parens},
    },
    utils::{
        assignment_like::AssignmentLikeLayout,
        expression::{ExpressionLeftSide, left_edge_comments_start, left_edge_leaf_start},
        format_node_without_trailing_comments::{
            FormatNodeWithoutTrailingComments, write_right_edge,
        },
        suppressed::write_suppressed_expression,
        tailwindcss::tailwind_collapses_template_line_breaks,
        typecast::{BindingComment, is_cast_target},
    },
    write,
};

use super::{FormatWrite, parameters::has_only_simple_parameters};

impl<'a> FormatWrite<'a> for AstNode<'_, 'a, ArrowFunctionExpression<'a>> {
    fn write(&self, f: &mut JsFormatter<'_, 'a>) {
        let options = FormatJsArrowFunctionExpressionOptions {
            // Handed over by `WithAssignmentLayout` when this arrow is the RHS of an assignment-like;
            // the span key ensures only this arrow can consume it.
            assignment_layout: f.context_mut().take_arrow_assignment_layout(self.span()),
            ..FormatJsArrowFunctionExpressionOptions::default()
        };
        let content = FormatJsArrowFunctionExpression::new_with_options(self, options);
        write!(f, content);
    }
}

#[derive(Clone, Copy)]
pub struct FormatJsArrowFunctionExpression<'a, 'b> {
    arrow: &'b AstNode<'b, 'a, ArrowFunctionExpression<'a>>,
    options: FormatJsArrowFunctionExpressionOptions,
}

#[derive(Default, Clone, Copy)]
pub struct FormatJsArrowFunctionExpressionOptions {
    pub assignment_layout: Option<AssignmentLikeLayout>,
    pub call_argument_layout: Option<GroupedCallArgumentLayout>,
    // Determine whether the signature and body should be cached.
    pub cache_mode: FunctionCacheMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupedCallArgumentLayout {
    /// Group the first call argument.
    GroupedFirstArgument,

    /// Group the last call argument.
    GroupedLastArgument,
}

impl GroupedCallArgumentLayout {
    pub fn is_grouped_first(self) -> bool {
        matches!(self, GroupedCallArgumentLayout::GroupedFirstArgument)
    }

    pub fn is_grouped_last(self) -> bool {
        matches!(self, GroupedCallArgumentLayout::GroupedLastArgument)
    }
}

#[derive(Default, Debug, Clone, Copy)]
pub enum FunctionCacheMode {
    /// Format the body without caching it or retrieving it from the cache.
    #[default]
    NoCache,

    /// Cache the body during the next [formatting](Format::fmt).
    Cache,
}

impl<'a, 'b> FormatJsArrowFunctionExpression<'a, 'b> {
    pub fn new_with_options(
        arrow: &'b AstNode<'b, 'a, ArrowFunctionExpression<'a>>,
        options: FormatJsArrowFunctionExpressionOptions,
    ) -> Self {
        Self { arrow, options }
    }

    #[inline]
    pub fn format(&self, f: &mut JsFormatter<'_, 'a>) {
        let layout = ArrowFunctionLayout::for_arrow(self.arrow, self.options, f);

        match layout {
            ArrowFunctionLayout::Chain(chain) => {
                write!(f, chain);
            }
            ArrowFunctionLayout::Single(arrow) => {
                let body = &arrow.body();

                let formatted_signature = format_with(|f| {
                    write!(
                        f,
                        [
                            format_signature(
                                arrow,
                                self.options.call_argument_layout.is_some(),
                                true,
                                self.options.cache_mode
                            ),
                            space(),
                            "=>"
                        ]
                    );
                });

                let format_body =
                    format_with(|f| write_body(arrow, body, self.options.cache_mode, f));

                // With arrays, arrow self and objects, they have a natural line breaking strategy:
                // Arrays and objects become blocks:
                //
                //    [
                //      100000,
                //      200000,
                //      300000
                //    ]
                //
                // Arrow self get line broken after the `=>`:
                //
                //  (foo) => (bar) =>
                //     (foo + bar) * (foo + bar)
                //
                // Therefore if our body is an arrow self, array, or object, we
                // do not have a soft line break after the arrow because the body is
                // going to get broken anyways.
                let arrow_expression = arrow.get_expression();

                if let Some(AstNodeKind::SequenceExpression(sequence)) =
                    arrow.body().as_expression().map(|body| body.as_kind())
                {
                    return if let Some(format_sequence) =
                        format_sequence_with_leading_comment(&sequence, &format_body, f)
                    {
                        write!(f, [group(&format_args!(formatted_signature, format_sequence))]);
                    } else {
                        write!(
                            f,
                            [group(&format_args!(
                                formatted_signature,
                                space(),
                                token("("),
                                format_body,
                                token(")")
                            ))]
                        );
                    };
                }

                write!(f, formatted_signature);

                let body_has_soft_line_break = arrow_expression.is_none_or(|expression| {
                    let body_kind_hugs = match expression {
                        Expression::ArrowFunctionExpression(_)
                        | Expression::ArrayExpression(_)
                        | Expression::ObjectExpression(_) => {
                            !has_own_line_comment_before_body(arrow, f)
                        }
                        Expression::JSXElement(_) | Expression::JSXFragment(_) => true,
                        _ => embed_hug(expression, None, f).unwrap_or_else(|| {
                            is_multiline_template_starting_on_same_line(expression, f)
                        }),
                    };
                    // A cast-wrapped body has no kind (see `is_cast_target`)
                    // Prettier also keeps a parens-adding conditional on the same line (its hug layout);
                    // we don't, see DIVERGENCES.md#arrow-exact-fill-signature
                    body_kind_hugs && !is_cast_target(expression.span(), f)
                });

                if body_has_soft_line_break {
                    // A block body pushed down by its head-side comments is indented under the arrow:
                    // ```js
                    // g = () =>
                    //   // c
                    //   {};
                    // ```
                    // Without comments no break exists and the indent would be inert,
                    // but it must not wrap the block's own inner breaks.
                    if arrow.get_expression().is_none()
                        && f.comments().has_comment_before(body.span().start)
                    {
                        write!(f, [space(), indent(&format_body)]);
                    } else {
                        write!(f, [space(), format_body]);
                    }
                } else {
                    let should_add_parens = body.as_expression().is_some_and(should_add_parens);

                    let is_last_call_arg = matches!(
                        self.options.call_argument_layout,
                        Some(GroupedCallArgumentLayout::GroupedLastArgument)
                    );

                    let should_add_soft_line = is_last_call_arg
                        // if it's inside a JSXExpression (e.g. an attribute; or an embedded expression's root laid out as one) we should align the expression's closing } with the line with the opening {.
                        || (f.context().reads_as_jsx_container(self.arrow.parent()).is_some()
                            && !f.context().comments().has_comment_in_range(arrow.span.end, self.arrow.parent().span().end));

                    write!(
                        f,
                        group(&format_args!(
                            soft_line_indent_or_space(&format_args!(
                                should_add_parens.then_some(if_group_fits_on_line(&token("("))),
                                format_body,
                                should_add_parens.then_some(if_group_fits_on_line(&token(")")))
                            )),
                            is_last_call_arg.then_some(&FormatTrailingCommas::All),
                            should_add_soft_line.then_some(soft_line_break())
                        ))
                    );
                }
            }
        }
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatJsArrowFunctionExpression<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        self.format(f);
    }
}

enum ArrowFunctionLayout<'a, 'b> {
    /// Arrow function with a non-arrow function body
    Single(&'b AstNode<'b, 'a, ArrowFunctionExpression<'a>>),

    /// A chain of at least two arrow functions.
    ///
    /// An arrow function is part of the chain when it is the body of the parent arrow function.
    ///
    /// The idea of arrow chains is that they break after the `=>` token
    ///
    /// ```javascript
    /// const x =
    ///   (a): string =>
    ///   (b) =>
    ///   (c) =>
    ///   (d) =>
    ///   (e) =>
    ///     f;
    /// ```
    Chain(ArrowChain<'a, 'b>),
}

impl<'a, 'b> ArrowFunctionLayout<'a, 'b> {
    /// Determines the layout for the passed arrow function. See [ArrowFunctionLayout] for a description
    /// of the different layouts.
    fn for_arrow(
        arrow: &'b AstNode<'b, 'a, ArrowFunctionExpression<'a>>,
        options: FormatJsArrowFunctionExpressionOptions,
        f: &JsFormatter<'_, 'a>,
    ) -> ArrowFunctionLayout<'a, 'b> {
        let mut head = None;
        let mut middle = Vec::new();
        let mut current = arrow;
        let mut should_break = false;
        let is_non_grouped_or_grouped_last_argument = matches!(
            options.call_argument_layout,
            None | Some(GroupedCallArgumentLayout::GroupedLastArgument)
        );

        loop {
            if is_non_grouped_or_grouped_last_argument
                && let AstNodeKind::ArrowFunctionExpression(next) = current.body().as_kind()
                // A type cast keeps its parens: `(a) => /** @type {T} */ ((b) => c)`
                && !is_cast_target(next.span(), f)
            {
                should_break = should_break || Self::should_break_chain(current);

                should_break = should_break || Self::should_break_chain(&next);

                if head.is_none() {
                    head = Some(current);
                } else {
                    middle.push(current);
                }

                // In the arena, as it is the parent of the next arrow function
                current = next.in_arena(f.allocator());
                continue;
            }
            break match head {
                None => ArrowFunctionLayout::Single(current),
                Some(head) => ArrowFunctionLayout::Chain(ArrowChain {
                    head,
                    middle,
                    tail: current,
                    expand_signatures: should_break,
                    options,
                }),
            };
        }
    }

    /// Returns a `true` result if the arrow function contains any elements which
    /// should force the chain to break onto multiple lines. This includes any kind
    /// of return type annotation if the function also takes parameters (e.g.,
    /// `(a, b): bool => ...`), any kind of rest/object/array binding parameter
    /// (e.g., `({a, b: foo}) => ...`), and any kind of initializer for a parameter
    /// (e.g., `(a = 2) => ...`).
    ///
    /// The complexity of these expressions limits their legibility when printed
    /// inline, so they force the chain to break to preserve clarity. Any other
    /// cases are considered simple enough to print in a single line.
    fn should_break_chain(arrow: &ArrowFunctionExpression<'a>) -> bool {
        if arrow.type_parameters.is_some() {
            return true;
        }

        let parameters = &arrow.params;

        // This matches Prettier, which allows type annotations when
        // grouping arrow expressions, but disallows them when grouping
        // normal function expressions.
        if !has_only_simple_parameters(parameters, None, true) {
            return true;
        }

        let has_parameters = !parameters.items.is_empty();
        let has_type_and_parameters = arrow.return_type.is_some() && has_parameters;
        has_type_and_parameters || has_rest_object_or_array_parameter(parameters)
    }
}

/// Returns `true` for a template that starts on the same line as the previous token and contains a line break.
///
///
/// # Examples
///
/// ```javascript
/// "test" + `
///   some content
/// `;
/// ```
///
/// Returns `true` because the template starts on the same line as the `+` token and its text contains a line break.
///
/// ```javascript
/// "test" + `no line break`
/// ```
///
/// Returns `false` because the template text contains no line break.
///
/// ```javascript
/// "test" +
///     `template
///     with line break`;
/// ```
///
/// Returns `false` because the template isn't on the same line as the '+' token.
///
/// A template whose line breaks Tailwind sorting collapses,
/// is printed on one line, so it returns `false` too.
pub fn is_multiline_template_starting_on_same_line(
    expression: &Expression,
    f: &JsFormatter<'_, '_>,
) -> bool {
    let (template, tag) = match expression {
        Expression::TemplateLiteral(template) => (template.as_ref(), None),
        Expression::TaggedTemplateExpression(tagged) => (&tagged.quasi, Some(&tagged.tag)),
        _ => return false,
    };

    let source_text = f.source_text();
    template.quasis.iter().any(|quasi| source_text.contains_newline(quasi.span))
        && (!source_text.has_line_terminator_before(expression.span().start)
            || f.comments().inline_block_run_start(expression.span().start).is_some())
        && !tailwind_collapses_template_line_breaks(tag, f)
}

struct ArrowChain<'a, 'b> {
    /// The top most arrow function in the chain
    head: &'b AstNode<'b, 'a, ArrowFunctionExpression<'a>>,

    /// The arrow functions in the chain that are neither the first nor the last.
    /// Empty for chains consisting only of two arrow functions.
    middle: Vec<&'b AstNode<'b, 'a, ArrowFunctionExpression<'a>>>,

    /// The last arrow function in the chain
    tail: &'b AstNode<'b, 'a, ArrowFunctionExpression<'a>>,

    options: FormatJsArrowFunctionExpressionOptions,

    /// Whether the group wrapping the signatures should be expanded or not.
    expand_signatures: bool,
}

impl<'a, 'b> ArrowChain<'a, 'b> {
    /// Returns an iterator over all arrow functions in this chain
    fn arrows(&self) -> impl Iterator<Item = &'b AstNode<'b, 'a, ArrowFunctionExpression<'a>>> {
        use std::iter::once;
        once(self.head).chain(self.middle.iter().copied()).chain(once(self.tail))
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for ArrowChain<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let ArrowChain { tail, expand_signatures, .. } = *self;

        let tail_body = tail.body();
        let is_grouped_call_arg_layout = self.options.call_argument_layout.is_some();

        // If this chain is the callee in a parent call expression, then we
        // want it to break onto a new line to clearly show that the arrow
        // chain is distinct and the _result_ is what's being called.
        // Example:
        //      (() => () => a)()
        // becomes
        //      (
        //        () => () =>
        //          a
        //      )();
        // The block of its own parens indents it already (`write_in_kept_parens`)
        let is_callee =
            self.head.is_call_like_callee() && !f.comments().is_in_paren_block(self.head.span);

        // With arrays, objects, sequence expressions, and block function bodies,
        // the opening brace gives a convenient boundary to insert a line break,
        // allowing that token to live immediately after the last arrow token
        // and save a line from being printed with just the punctuation.
        //
        // (foo) => (bar) => [a, b]
        //
        // (foo) => (bar) => [
        //   a,
        //   b
        // ]
        //
        // If the body is _not_ one of those kinds, then we'll want to insert a
        // soft line break before the body so that it prints on a separate line
        // in its entirety.
        // A cast-wrapped body has no kind (see `is_cast_target`).
        // Prettier also keeps a parens-adding conditional on the same line (its hug layout) unless the chain breaks;
        // we don't, see DIVERGENCES.md#arrow-exact-fill-signature.
        let body_on_separate_line = !tail.get_expression().is_none_or(|expression| {
            matches!(
                expression,
                Expression::ObjectExpression(_)
                    | Expression::ArrayExpression(_)
                    | Expression::SequenceExpression(_)
                    | Expression::JSXElement(_)
                    | Expression::JSXFragment(_)
            ) && !is_cast_target(expression.span(), f)
        });

        // An own-line comment before the tail body forces the body onto its own line even for the kinds above,
        // matching Prettier's `shouldPutBodyOnSameLine`.
        // Sequence expressions are excluded:
        // their body formatting already places the leading comment (see `format_sequence_with_leading_comment`).
        let tail_body_has_leading_own_line_comment =
            !matches!(tail.get_expression(), Some(Expression::SequenceExpression(_)))
                && has_own_line_comment_before_body(tail, f);
        let body_on_separate_line = body_on_separate_line || tail_body_has_leading_own_line_comment;

        // Each non-tail arrow's "body" is the next arrow in the chain,
        // so this covers own-line comments before any chain link as well as before the tail body.
        let should_expand_grouped_tail = is_grouped_call_arg_layout
            && (tail_body_has_leading_own_line_comment
                || std::iter::once(self.head)
                    .chain(self.middle.iter().copied())
                    .any(|arrow| has_own_line_comment_before_body(arrow, f)));

        // If the arrow chain will break onto multiple lines, either because
        // it's a callee or because the body is printed on its own line, then
        // the signatures should be expanded first.
        let break_signatures = (is_callee && body_on_separate_line)
            || matches!(
                self.options.assignment_layout,
                Some(AssignmentLikeLayout::ChainTailArrowFunction)
            );

        // Arrow chains as callees or as the right side of an assignment
        // indent the entire signature chain a single level and do _not_
        // indent a second level for additional signatures after the first:
        //   const foo =
        //     (a) =>
        //     (b) =>
        //     (c) =>
        //       0;
        // This tracks that state and is used to prevent the insertion of
        // additional indents under `format_arrow_signatures`, then also to
        // add the outer indent under `format_inner`.
        let has_initial_indent = is_callee
            || self
                .options
                .assignment_layout
                .is_some_and(|layout| layout != AssignmentLikeLayout::BreakAfterOperator);

        let format_arrow_signatures = format_with(|f| {
            let join_signatures = format_with(|f| {
                let mut is_first_in_chain = true;
                for arrow in self.arrows() {
                    // The first comment in the chain gets formatted by the
                    // parent (the FormatJsArrowFunctionExpression), but the
                    // rest of the arrows in the chain need to format their
                    // comments manually, since they won't have their own
                    // Format node to handle it.
                    let should_format_comments = !is_first_in_chain
                        && f.context().comments().has_comment_before(arrow.span.start);
                    let is_first = is_first_in_chain;

                    let formatted_signature = format_with(|f| {
                        let format_leading_comments = format_with(|f| {
                            if should_format_comments {
                                // A grouped layout implies that the arrow chain is trying to be rendered
                                // in a condensed, single-line format (at least the signatures, not
                                // necessarily the body). In that case, we _need_ to prevent the leading
                                // comments from inserting line breaks. But if it's _not_ a grouped layout,
                                // then we want to _force_ the line break so that the leading comments
                                // don't inadvertently end up on the previous line after the fat arrow.
                                if is_grouped_call_arg_layout {
                                    write!(f, [space(), format_leading_comments(arrow.span())]);
                                } else {
                                    write!(
                                        f,
                                        [
                                            soft_line_break_or_space(),
                                            format_leading_comments(arrow.span())
                                        ]
                                    );
                                }
                            }
                        });

                        let start = arrow.span().start;
                        write!(
                            f,
                            [
                                FormatContentWithCacheMode::new(
                                    Span::new(start, start),
                                    format_leading_comments,
                                    self.options.cache_mode,
                                ),
                                format_signature(
                                    arrow,
                                    is_grouped_call_arg_layout,
                                    is_first,
                                    self.options.cache_mode
                                )
                            ]
                        );
                    });

                    // Arrow chains indent a second level for every item other than the first:
                    //   (a) =>
                    //     (b) =>
                    //     (c) =>
                    //       0
                    // Because the chain is printed as a flat list, each entry needs to set
                    // its own indention. This ensures that the first item keeps the same
                    // level as the surrounding content, and then each subsequent item has
                    // one additional level, as shown above.
                    if is_first_in_chain || has_initial_indent {
                        is_first_in_chain = false;
                        write!(f, [formatted_signature]);
                    } else {
                        write!(f, [indent(&formatted_signature)]);
                    }

                    // The arrow of the tail is formatted outside of the group to ensure it never
                    // breaks from the body
                    if !std::ptr::eq(arrow, tail) {
                        write!(f, [space(), "=>"]);
                    }
                }
            });

            group(&join_signatures).should_expand(expand_signatures).fmt(f);
        });

        let format_tail_body_inner = format_with(|f| {
            let format_tail_body =
                format_with(|f| write_body(tail, &tail_body, self.options.cache_mode, f));

            // Ensure that the parens of sequence expressions end up on their own line if the
            // body breaks
            if let Some(AstNodeKind::SequenceExpression(sequence)) =
                tail.body().as_expression().map(|body| body.as_kind())
            {
                if let Some(format_sequence) =
                    format_sequence_with_leading_comment(&sequence, &format_tail_body, f)
                {
                    write!(f, format_sequence);
                } else {
                    write!(f, [token("("), format_tail_body, token(")")]);
                }
            } else {
                let should_add_parens = tail_body.as_expression().is_some_and(should_add_parens);
                write!(
                    f,
                    [
                        should_add_parens.then_some(if_group_fits_on_line(&token("("))),
                        format_tail_body,
                        should_add_parens.then_some(if_group_fits_on_line(&token(")")))
                    ]
                );
            }
        });

        let format_tail_body = format_with(|f| {
            // if it's inside a JSXExpression (e.g. an attribute; or an embedded expression's root laid out as one) we should align the expression's closing } with the line with the opening {.
            let should_add_soft_line =
                f.context().reads_as_jsx_container(self.head.parent()).is_some();

            if body_on_separate_line {
                write!(
                    f,
                    [
                        soft_line_indent_or_space(&format_tail_body_inner),
                        should_add_soft_line.then_some(soft_line_break())
                    ]
                );
            } else {
                write!(f, [space(), format_tail_body_inner]);
            }
        });

        let group_id = f.group_id("arrow-chain");

        let format_inner = format_with(|f| {
            if has_initial_indent {
                write!(
                    f,
                    [group(&indent(&format_args!(soft_line_break(), format_arrow_signatures)))
                        .with_group_id(Some(group_id))
                        .should_expand(break_signatures)]
                );
            } else {
                write!(
                    f,
                    group(&format_arrow_signatures)
                        .with_group_id(Some(group_id))
                        .should_expand(break_signatures)
                );
            }

            write!(f, [space(), "=>"]);

            if is_grouped_call_arg_layout {
                // Prettier does not print curried arrows as a chain when expanding the last call argument (prettier#14633);
                // an own-line comment then forces the non-hug arrow layout,
                // which appends the trailing comma and puts the closing `)` on its own line.
                // Emulate that outcome on the chain.
                if should_expand_grouped_tail {
                    write!(
                        f,
                        [group(&format_args!(
                            indent_if_group_breaks(&format_tail_body, group_id),
                            FormatTrailingCommas::All,
                            soft_line_break()
                        ))
                        .should_expand(true)]
                    );
                } else {
                    write!(f, [group(&format_tail_body)]);
                }
            } else {
                write!(f, [indent_if_group_breaks(&format_tail_body, group_id)]);
            }

            if is_callee {
                write_comments_inside_source_parens(self.head.span(), self.head.parent(), f);
                write!(f, [if_group_breaks(&soft_line_break()).with_group_id(Some(group_id))]);
            }
        });

        write!(f, [group(&format_inner)]);
    }
}

/// Writes an arrow's `body`, leaving the comments in the dropped parens at its right edge (`() => (x // c` + break + `)`)
/// to the outermost trailing pass (`write_right_edge`), unless the body keeps them inside re-added parens.
fn write_body<'a>(
    arrow: &AstNode<'_, 'a, ArrowFunctionExpression<'a>>,
    body: &AstNode<'_, 'a, ArrowFunctionBody<'a>>,
    cache_mode: FunctionCacheMode,
    f: &mut JsFormatter<'_, 'a>,
) {
    let content = FormatContentWithCacheMode::new(body.span(), body, cache_mode);
    if let Some(expression) = arrow_right_edge_body(arrow, f) {
        let parens = |f: &JsFormatter<'_, 'a>| arrow.needs_parentheses(f);
        write_right_edge(&expression, arrow.span, parens, &content, &content, f);
    } else {
        write!(f, content);
    }
}

/// Whether an own-line comment sits between the arrow's `=>` and its body.
///
/// Queried by position (see `Comments::has_own_line_comment_in_range`) because
/// as a grouped call argument this decision runs again in the re-format pass.
/// An own-line comment cannot appear before the `=>` (no line terminator is allowed there),
/// so any hit in this range belongs to the body.
fn has_own_line_comment_before_body<'a>(
    arrow: &AstNode<'_, 'a, ArrowFunctionExpression<'a>>,
    f: &JsFormatter<'_, 'a>,
) -> bool {
    let signature_end =
        arrow.return_type().map_or_else(|| arrow.params().span().end, |rt| rt.span().end);
    f.comments().has_own_line_comment_in_range(signature_end, arrow.body().span().start)
}

fn should_add_parens(expression: AstNode<'_, '_, Expression<'_>>) -> bool {
    // Add parentheses to avoid confusion between `a => b ? c : d` and `a <= b ? c : d`,
    // unless the body starts with an object, which always brings one (its own or an ancestor's).
    matches!(&*expression, Expression::ConditionalExpression(_))
        && !matches!(ExpressionLeftSide::leftmost(&expression), Expression::ObjectExpression(_))
}

fn has_rest_object_or_array_parameter(params: &FormalParameters) -> bool {
    params.rest.is_some()
        || params.items.iter().any(|param| param.pattern.is_destructuring_pattern())
}

/// Writes the arrow function type parameters, parameters, and return type annotation.
///
/// Formats the parameters and return type annotation without any soft line breaks if `is_grouped_call_argument` is `true`
/// so that the parameters and return type are kept on the same line.
fn format_signature<'a, 'b>(
    arrow: &'b AstNode<'b, 'a, ArrowFunctionExpression<'a>>,
    is_grouped_call_argument: bool,
    is_first_in_chain: bool,
    cache_mode: FunctionCacheMode,
) -> impl Format<'a, JsFormatContext<'a>> + 'b {
    format_with(move |f| {
        let content = format_with(|f| {
            group(&format_args!(
                arrow.r#async().then_some("async "),
                arrow.type_parameters().as_ref().map(FormatNodeWithoutTrailingComments),
                arrow.params(),
                arrow.return_type().as_ref().map(FormatNodeWithoutTrailingComments),
            ))
            .fmt(f);
        });
        let format_head = FormatContentWithCacheMode::new(arrow.params.span, content, cache_mode);

        if is_grouped_call_argument {
            // The first arrow's soft lines have already been removed in the CallArguments.
            if is_first_in_chain {
                write!(f, format_head);
            } else {
                write!(f, [space()]);
                f.remove_soft_lines(|f| write!(f, format_head));
            }
        } else {
            write!(
                f,
                [
                    // This soft break is placed outside of the group to ensure
                    // that the parameter group only tries to write on a single
                    // line and can't break pre-emptively without also causing
                    // the parent (i.e., this ArrowChain) to break first.
                    (!is_first_in_chain).then_some(soft_line_break_or_space()),
                    format_head
                ]
            );
        }

        // Print comments before the fat arrow (`=>`)
        let comments_before_fat_arrow =
            f.context().comments().comments_before_character(arrow.params.span().end, b'=');
        let content = FormatTrailingComments::Comments(comments_before_fat_arrow);
        write!(f, [FormatContentWithCacheMode::new(arrow.span, content, cache_mode)]);
    })
}

/// Format a sequence expression in an arrow function body that has a leading comment.
///
/// When an arrow function body is a sequence expression (e.g., `() => (a, b, c)`) and has
/// a leading comment, special formatting is needed to place the comment correctly:
///
/// ```js
/// const f = () =>
///   // comment
///   (a, b, c);
/// ```
///
/// Returns `Some(formatter)` if the sequence has a leading comment, `None` otherwise.
/// When `None`, the caller should use normal formatting with `soft_block_indent`.
///
/// Handles `oxfmt-ignore` by preserving original source text when suppressed.
fn format_sequence_with_leading_comment<'a, 'b>(
    sequence: &'b AstNode<'b, 'a, SequenceExpression<'a>>,
    format_body: &'b impl Format<'a, JsFormatContext<'a>>,
    f: &JsFormatter<'_, 'a>,
) -> Option<impl Format<'a, JsFormatContext<'a>> + 'b> {
    let sequence_span = sequence.span;
    // Comments inside the first element's dropped source parentheses lead the sequence
    // (see `left_edge_comments_start`), so they take this path too.
    let sequence_node = AstNodes::SequenceExpression(sequence);
    let leading_comments_start = left_edge_comments_start(&sequence_node, f);
    // (one binding to the first element included, which prints inside the parens)
    if !f.comments().has_comment_before(left_edge_leaf_start(&sequence_node, f)) {
        return None;
    }
    let is_suppressed = f.comments().is_suppressed(sequence_span.start);

    let format_sequence = format_with(move |f| {
        if is_suppressed {
            // The single owner keeps a cast target's source parens (`() => /** @type {A} */ (a, b)`),
            // which double as the sequence-body parens this site otherwise forces.
            write_suppressed_expression(sequence_span, true, BindingComment::Inside, f);
        } else {
            // From the one binding to the first element on, they are inside the parens, in a block when one needs a line of its own
            let comments = f.context().comments();
            let leading = comments.comments_before(leading_comments_start);
            let outside_len = leading
                .iter()
                .position(|comment| comments.is_binding_comment(comment))
                .unwrap_or(leading.len());
            let (outside, inside) = leading.split_at(outside_len);
            let is_block =
                inside.iter().any(|comment| comments.is_line_or_own_line_comment(comment));
            write!(f, [FormatLeadingComments::Comments(outside), "("]);
            if is_block {
                write!(f, block_indent(&format_body));
            } else {
                write!(f, format_body);
            }
            write!(f, [")"]);
        }
    });

    Some(format_with(move |f| {
        write!(f, group(&indent(&format_args!(hard_line_break(), format_sequence))));
    }))
}
