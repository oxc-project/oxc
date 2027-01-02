use oxc_allocator::ArenaVec;
use oxc_ast::ast::*;
use oxc_formatter_core::{FormatElement, GroupMode, Tag, format_element};
use oxc_span::GetSpan;

use crate::{
    Format, FormatTrailingCommas, TrailingSeparator,
    ast_nodes::{AstNode, AstNodeKind, AstNodes},
    format_args,
    formatter::{
        Comments, JoinBuilderJsExt as _, JsFormatContext, JsFormatter, JsFormatterExt as _,
        prelude::{
            FormatElements, best_fitting_variant, empty_line, expand_parent, format_once,
            format_with, group, soft_block_indent, soft_line_break_or_space, space,
        },
        trivia::{format_dangling_comments, write_comments_behind_comma},
    },
    print::{
        FormatJsArrowFunctionExpression, FormatJsArrowFunctionExpressionOptions,
        array_element_list::can_concisely_print_array_list,
        arrow_function_expression::{
            FunctionCacheMode, GroupedCallArgumentLayout,
            is_multiline_template_starting_on_same_line,
        },
        embed_hug,
        function::FormatFunction,
        parameters::has_only_simple_parameters,
    },
    source_text::{SourceTextExt, line_breaks},
    utils::{
        call_expression::{has_comment_around_arguments, is_test_call_expression},
        expression::{
            as_call_expression_without_chain_wrappers, expression_comments_start,
            outer_comments_end,
        },
        is_long_curried_call,
        member_chain::simple_argument::SimpleArgument,
        tailwindcss::tailwind_context_for_callee,
        typecast::is_cast_target,
    },
    write,
};

impl<'a> Format<'a, JsFormatContext<'a>> for AstNode<'_, 'a, ArenaVec<'a, Argument<'a>>> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        // Pushed here, so this call's context covers only its arguments, not its callee (e.g. `cn.foo["a  b"](...)`),
        // for both a call and the calls a `MemberChain` prints
        // (an outer context still covers the callee, as the plugin does)
        let tailwind_ctx = match self.parent() {
            AstNodes::CallExpression(call) => tailwind_context_for_callee(&call.callee, f),
            _ => None,
        };
        if let Some(ctx) = tailwind_ctx {
            f.context_mut().push_tailwind_context(ctx);
        }
        self.write_arguments(f);
        if tailwind_ctx.is_some() {
            f.context_mut().pop_tailwind_context();
        }
    }
}

impl<'a> AstNode<'_, 'a, ArenaVec<'a, Argument<'a>>> {
    fn write_arguments(&self, f: &mut JsFormatter<'_, 'a>) {
        let l_paren_token = "(";
        let r_paren_token = ")";

        let arguments = self.as_ref();

        if self.is_empty() {
            return write!(
                f,
                [
                    l_paren_token,
                    // `call/* comment1 */(/* comment2 */)` Both comments are dangling comments.
                    format_dangling_comments(self.parent().span()).with_soft_block_indent(),
                    r_paren_token
                ]
            );
        }

        let is_simple_module_import = is_simple_module_import(self, f.comments());

        let call_expression =
            if !is_simple_module_import && let AstNodes::CallExpression(call) = self.parent() {
                Some(call)
            } else {
                None
            };

        let call = call_expression.map(AsRef::as_ref);

        if is_simple_module_import
            || call_expression.is_some_and(|call| {
                is_commonjs_or_amd_call(self.inner(), call, f)
                    || ((self.len() != 2
                        || matches!(
                            arguments.first(),
                            Some(
                                Argument::StringLiteral(_)
                                    | Argument::TemplateLiteral(_)
                                    | Argument::TaggedTemplateExpression(_)
                            )
                        ))
                        && is_test_call_expression(call, f.comments()))
            })
            || is_verbatim_multiline_template_sole_arg(arguments, call, f)
            || is_react_hook_with_deps_array(self, f.comments())
        {
            return write!(
                f,
                [
                    l_paren_token,
                    format_with(|f| {
                        f.join_with(space()).entries_with_trailing_separator(
                            self.iter(),
                            ",",
                            TrailingSeparator::Omit,
                        );
                    }),
                    r_paren_token
                ]
            );
        }

        // Preserve the blank lines behind the `,` between arguments, only the ones printed again:
        // a line break in dropped parens is gone on the next pass (`a, /** @type {T} */ (` + break + `b)`).
        // An own-line comment between them needs the expanded layout too.
        let needs_expanded_layout = self.inner().windows(2).any(|window| {
            let (start, next) = (window[0].span().end, window[1].span());
            let source = f.source_text();
            if line_breaks(source.slice_range(start, next.start)).nth(1).is_none() {
                return false;
            }
            // Not the ones inside the parens of the next
            let end = window[1].as_expression().map_or(next.start, |expression| {
                outer_comments_end(&AstNode::new(expression, *self.parent()), f).min(next.start)
            });
            (source.get_lines_before(Span::new(end, next.end), None) > 1
                && f.comments().inline_block_run_start(end).is_none())
                || f.comments().all_comments_in_range(start, end).any(|comment| {
                    comment.preceded_by_newline()
                        && (comment.followed_by_newline()
                            || source.get_lines_before(comment.span, None) > 1)
                })
        });

        if needs_expanded_layout
            || (!matches!(self.grand_parent(), AstNodes::Decorator(_))
                && is_function_composition_args(self))
        {
            return format_all_args_broken_out(self, true, f);
        }

        // A sole embedded template expands like a last argument (unlike a verbatim one)
        let group_layout = match arguments.as_slice() {
            [argument]
                if argument.as_expression().and_then(|expr| embed_hug(expr, call, f))
                    == Some(true) =>
            {
                Some(GroupedCallArgumentLayout::GroupedLastArgument)
            }
            _ => arguments_grouped_layout(self.inner(), self.parent(), f),
        };
        if let Some(group_layout) = group_layout {
            write_grouped_arguments(self, group_layout, f);
        } else if call_expression.is_some_and(|call| is_long_curried_call(call)) {
            let trailing_operator = FormatTrailingCommas::All.trailing_separator(f.options());
            write!(
                f,
                [
                    l_paren_token,
                    soft_block_indent(&format_with(|f| {
                        f.join_with(soft_line_break_or_space()).entries_with_trailing_separator(
                            self.iter(),
                            ",",
                            trailing_operator,
                        );
                    })),
                    r_paren_token,
                ]
            );
        } else {
            // The group's mode depends on its content: written flat, it expands when the content will break
            let start = f.elements().len();
            write!(
                f,
                group(&format_args!(
                    "(",
                    soft_block_indent(&format_with(move |f| {
                        for (index, argument) in self.iter().enumerate() {
                            if index > 0 {
                                write!(f, soft_line_break_or_space());
                            }
                            write!(f, argument);
                            write_comma(self, index, f);
                        }
                    })),
                    ")",
                ))
            );
            if let [FormatElement::Tag(Tag::StartGroup(group)), content @ ..] =
                &f.elements()[start..]
                && content.will_break()
            {
                group.expand();
            }
        }
    }
}

/// Tests if a call has multiple anonymous function like (arrow or function expression) arguments.
///
/// ## Examples
///
/// ```javascript
/// compose(sortBy(x => x), flatten, map(x => [x, x*2]));
/// ```
pub fn is_function_composition_args(args: &[Argument<'_>]) -> bool {
    if args.len() <= 1 {
        return false;
    }

    let mut has_seen_function_like = false;
    let is_call_expression_with_arrow_or_function = |call: &CallExpression| {
        call.arguments.iter().any(|arg| {
            matches!(arg, Argument::FunctionExpression(_) | Argument::ArrowFunctionExpression(_))
        })
    };

    for arg in args {
        match arg {
            Argument::FunctionExpression(_) | Argument::ArrowFunctionExpression(_) => {
                if has_seen_function_like {
                    return true;
                }
                has_seen_function_like = true;
            }
            _ => {
                if arg
                    .as_expression()
                    .and_then(as_call_expression_without_chain_wrappers)
                    .is_some_and(is_call_expression_with_arrow_or_function)
                {
                    return true;
                }
            }
        }
    }

    false
}

fn format_all_elements_broken_out<'a>(
    node: &AstNode<'_, 'a, ArenaVec<'a, Argument<'a>>>,
    elements: impl Iterator<Item = (Option<FormatElement<'a>>, usize)>,
    expand: bool,
    f: &mut JsFormatter<'_, 'a>,
) {
    write!(
        f,
        [group(&format_args!(
            "(",
            soft_block_indent(&format_once(move |f| {
                for (index, (element, lines_before)) in elements.into_iter().enumerate() {
                    if let Some(element) = element {
                        if index > 0 {
                            match lines_before {
                                0 | 1 => write!(f, [soft_line_break_or_space()]),
                                _ => write!(f, [empty_line()]),
                            }
                        }

                        f.write_element(element);
                    }
                }

                write!(
                    f,
                    [(!matches!(node.parent(), AstNodes::ImportExpression(_)))
                        .then_some(FormatTrailingCommas::All)]
                );
            })),
            ")",
        ))
        .should_expand(expand)]
    );
}

/// Writes the `,` behind the argument at `index`, and the comments that stay behind it.
fn write_comma<'a>(
    arguments: &AstNode<'_, 'a, ArenaVec<'a, Argument<'a>>>,
    index: usize,
    f: &mut JsFormatter<'_, 'a>,
) {
    let is_last = index + 1 == arguments.len();
    if !is_last {
        write!(f, ",");
    } else if !matches!(arguments.parent(), AstNodes::ImportExpression(_)) {
        write!(f, FormatTrailingCommas::All);
    }
    write_comments_behind_comma(arguments[index].span().end, is_last, f);
}

fn format_all_args_broken_out<'a>(
    node: &AstNode<'_, 'a, ArenaVec<'a, Argument<'a>>>,
    expand: bool,
    f: &mut JsFormatter<'_, 'a>,
) {
    write!(
        f,
        [group(&format_args!(
            "(",
            soft_block_indent(&format_with(move |f| {
                for (index, argument) in node.iter().enumerate() {
                    if index > 0 {
                        match f.lines_before(argument.span()) {
                            0 | 1 => write!(f, [soft_line_break_or_space()]),
                            _ => write!(f, [empty_line()]),
                        }
                    }

                    write!(f, argument);
                    write_comma(node, index, f);
                }
            })),
            ")",
        ))
        .should_expand(expand)]
    );
}

pub fn arguments_grouped_layout<'a>(
    args: &'a [Argument<'a>],
    parent: &AstNodes<'_, 'a>,
    f: &JsFormatter<'_, 'a>,
) -> Option<GroupedCallArgumentLayout> {
    // For exactly 2 arguments, we need to check both grouping strategies.
    // To avoid redundant `can_group_expression_argument` calls, we handle this case specially.
    if args.len() == 2 {
        let [first, second] = args else { unreachable!("args.len() == 2 guarantees two elements") };
        let second = second.as_expression()?;

        // `as_expression()` returns `None` for SpreadElement, which is fine since SpreadElement
        // can never match the last arg's type (used for same-type checking in `should_group_last_argument_impl`).
        let first_expr = first.as_expression();

        if can_group_expression_argument(second, f) {
            // Check if we should group the last argument (second)
            return should_group_last_argument_impl(2, first_expr, second, parent, f)
                .then_some(GroupedCallArgumentLayout::GroupedLastArgument);
        }

        // Only check first argument grouping if first is an expression (not SpreadElement)
        should_group_first_argument(first_expr?, second, parent, f)
            .then_some(GroupedCallArgumentLayout::GroupedFirstArgument)
    } else {
        // For other cases (not exactly 2 arguments), only check last argument grouping
        should_group_last_argument(args, parent, f)
            .then_some(GroupedCallArgumentLayout::GroupedLastArgument)
    }
}

/// Checks if the first argument requires grouping
fn should_group_first_argument<'a>(
    first: &'a Expression<'a>,
    second: &Expression,
    parent: &AstNodes<'_, 'a>,
    f: &JsFormatter<'_, 'a>,
) -> bool {
    match first {
        Expression::FunctionExpression(_) => {}
        // Arrow expressions that are a plain expression or are a chain
        // don't get grouped as the first argument, since they'll either
        // fit entirely on the line or break fully. Only a single arrow
        // with a block body can be grouped to collapse the braces.
        Expression::ArrowFunctionExpression(arrow) => {
            if arrow.is_expression() {
                return false;
            }
        }
        _ => return false,
    }

    if matches!(
        second,
        Expression::ArrowFunctionExpression(_)
            | Expression::FunctionExpression(_)
            | Expression::ConditionalExpression(_)
    ) {
        return false;
    }

    let first_span = first.span();

    // Don't group if there are comments around the first argument:
    // - Before the first argument
    // - After the first argument, before the comma (its dropped parens may follow)
    // - End-of-line comments between the first and second argument, or behind the second one's comma
    if f.comments().has_comment_before(expression_comments_start(&AstNode::new(first, *parent), f))
        || !f.comments().comments_before_character(first_span.end, b',').is_empty()
        || f.comments()
            .comments_in_range(first_span.end, second.span().start)
            .iter()
            .any(Comment::followed_by_newline)
        || !f.comments().comments_behind_comma(second.span().end, true).is_empty()
    {
        return false;
    }

    is_relatively_short_argument(second)
}

/// Core logic for checking if the last argument should be grouped.
/// Takes the penultimate argument as an Expression for the 2-argument case,
/// or extracts it from the arguments array for other cases.
fn should_group_last_argument_impl<'a>(
    args_len: usize,
    penultimate: Option<&Expression>,
    last: &'a Expression<'a>,
    parent: &AstNodes<'_, 'a>,
    f: &JsFormatter<'_, 'a>,
) -> bool {
    // Check if penultimate and last are the same type (both Object or both Array)
    if let Some(penultimate) = penultimate
        && matches!(
            (penultimate, last),
            (Expression::ObjectExpression(_), Expression::ObjectExpression(_))
                | (Expression::ArrayExpression(_), Expression::ArrayExpression(_))
                | (Expression::TSAsExpression(_), Expression::TSAsExpression(_))
                | (Expression::TSSatisfiesExpression(_), Expression::TSSatisfiesExpression(_))
                | (Expression::ArrowFunctionExpression(_), Expression::ArrowFunctionExpression(_))
                | (Expression::FunctionExpression(_), Expression::FunctionExpression(_))
        )
    {
        return false;
    }

    let last_span = last.span();
    let last_start = expression_comments_start(&AstNode::new(last, *parent), f);

    // Don't group if there are comments around the last argument
    let has_comment_before_last = if let Some(penultimate) = penultimate {
        // Check for comments between the penultimate and last argument
        let comments = f.comments();
        let between = comments.comments_in_range(penultimate.span().end, last_start);
        between.last().is_some_and(|c| {
            // Exclude line comments (treated as previous node's comment)
            // and comments before the comma (the penultimate argument's, possibly inside its dropped parens)
            c.is_block() && !f.source_text().bytes_contain(c.span.end, last_start, b',')
        }) || between.iter().any(|c| comments.is_bound_to_following(c, last_start))
    } else {
        f.comments().has_comment_before(last_start)
    };

    if has_comment_before_last
        // Check for comments after the last argument
        || f.comments().comments_after(last_span.end).first().is_some_and(|c|
        !f.source_text().bytes_contain(last_span.end, c.span.start, b')'))
    {
        return false;
    }

    match last {
        Expression::ArrayExpression(array) if penultimate.is_some() => {
            // Not for `useEffect`
            if args_len == 2 && matches!(penultimate, Some(Expression::ArrowFunctionExpression(_)))
            {
                return false;
            }

            !can_concisely_print_array_list(array.span, &array.elements, f)
        }
        _ => true,
    }
}

/// Checks if the last argument should be grouped.
fn should_group_last_argument<'a>(
    args: &'a [Argument<'a>],
    parent: &AstNodes<'_, 'a>,
    f: &JsFormatter<'_, 'a>,
) -> bool {
    let mut iter = args.iter();
    let Some(last) = iter.next_back().unwrap().as_expression() else {
        return false;
    };

    let penultimate = iter.next_back().and_then(|arg| arg.as_expression());

    can_group_expression_argument(last, f)
        && should_group_last_argument_impl(args.len(), penultimate, last, parent, f)
}

/// Check if `ty` is a relatively simple type annotation, allowing a few
/// additional cases through. The simplicity is determined as
/// either being a keyword type or any reference type with no additional type
/// parameters. For example:
/// ```text
///     number          => true
///     unknown         => true
///     HTMLElement     => true
///     string | object => false
///     Foo<string>     => false
/// ```
/// This function also introspects into array and generic types to extract the
/// core type, but only to a limited extent:
/// ```text
///     string[]        => string
///     string[][]      => string
///     string[][][]    => string
///     Foo<string>[][] => string
///     Foo<string[]>[] => string[]
///     Foo<string[][]> => string[][]
/// ```
fn is_simple_ts_type(ty: &TSType<'_>) -> bool {
    // Reach up to two-levels deep into array types:
    //     string[]     => string
    //     string[][]   => string
    //     string[][][] => string[]
    let extracted_array_type = match ty {
        TSType::TSArrayType(array) => match &array.element_type {
            TSType::TSArrayType(inner_array) => &inner_array.element_type,
            element_type => element_type,
        },
        _ => ty,
    };

    // Then, extract the first type parameter of a Generic as long as it's the
    // only parameter:
    //     Foo<number> => number
    //     Foo<number, string> => Foo<number, string>
    let extracted_generic_type = match &extracted_array_type {
        TSType::TSTypeReference(generic) => {
            if let Some(type_arguments) = &generic.type_arguments {
                let argument_list = &type_arguments.params;
                if argument_list.len() == 1 { &argument_list[0] } else { extracted_array_type }
            } else {
                extracted_array_type
            }
        }
        _ => extracted_array_type,
    };

    match extracted_generic_type {
        // Any keyword or literal types
        TSType::TSLiteralType(_)
        | TSType::TSTemplateLiteralType(_)
        | TSType::TSThisType(_)
        | TSType::TSBigIntKeyword(_)
        | TSType::TSBooleanKeyword(_)
        | TSType::TSObjectKeyword(_)
        | TSType::TSAnyKeyword(_)
        | TSType::TSNeverKeyword(_)
        | TSType::TSNullKeyword(_)
        | TSType::TSNumberKeyword(_)
        | TSType::TSStringKeyword(_)
        | TSType::TSSymbolKeyword(_)
        | TSType::TSUndefinedKeyword(_)
        | TSType::TSUnknownKeyword(_)
        | TSType::TSVoidKeyword(_) => true,

        // Any reference with no generic type arguments
        TSType::TSTypeReference(reference) => reference.type_arguments.is_none(),

        _ => false,
    }
}

/// Checks if `argument` is "short" enough to be groupable. This aims to be
/// logically similar to Prettier's [`isHopefullyShortCallArgument`](https://github.com/prettier/prettier/blob/093745f0ec429d3db47c1edd823357e0ef24e226/src/language-js/print/call-arguments.js#L279),
fn is_relatively_short_argument(argument: &Expression<'_>) -> bool {
    match argument {
        Expression::BinaryExpression(binary) => {
            SimpleArgument::from(&binary.left).is_simple_with_depth(1)
                && SimpleArgument::from(&binary.right).is_simple_with_depth(1)
        }
        Expression::LogicalExpression(logical) => {
            SimpleArgument::from(&logical.left).is_simple_with_depth(1)
                && SimpleArgument::from(&logical.right).is_simple_with_depth(1)
        }
        Expression::TSAsExpression(expr) => {
            is_simple_ts_type(&expr.type_annotation)
                && SimpleArgument::from(&expr.expression).is_simple_with_depth(1)
        }
        Expression::TSSatisfiesExpression(expr) => {
            is_simple_ts_type(&expr.type_annotation)
                && SimpleArgument::from(&expr.expression).is_simple_with_depth(1)
        }
        Expression::RegExpLiteral(_) => true,
        Expression::CallExpression(call) => {
            call.arguments.len() <= 1 && SimpleArgument::from(argument).is_simple()
        }
        Expression::NewExpression(new_expr) => {
            new_expr.arguments.len() <= 1 && SimpleArgument::from(argument).is_simple()
        }
        _ => SimpleArgument::from(argument).is_simple(),
    }
}

/// Checks if `argument` benefits from grouping in call arguments.
fn can_group_expression_argument(argument: &Expression<'_>, f: &JsFormatter<'_, '_>) -> bool {
    match argument {
        Expression::ObjectExpression(object_expression) => {
            !object_expression.properties.is_empty()
                || f.comments().has_comment_in_span(object_expression.span)
        }
        Expression::ArrayExpression(array_expression) => {
            !array_expression.elements.is_empty()
                || f.comments().has_comment_in_span(array_expression.span)
        }
        Expression::TSTypeAssertion(assertion_expression) => {
            can_group_expression_argument(&assertion_expression.expression, f)
        }
        Expression::TSAsExpression(as_expression) => {
            can_group_expression_argument(&as_expression.expression, f)
        }
        Expression::TSSatisfiesExpression(satisfies_expression) => {
            can_group_expression_argument(&satisfies_expression.expression, f)
        }
        Expression::ArrowFunctionExpression(arrow_function) => {
            can_group_arrow_function_expression_argument(arrow_function, false, f)
        }
        Expression::FunctionExpression(_) => true,
        _ => false,
    }
}

fn can_group_arrow_function_expression_argument(
    arrow_function: &ArrowFunctionExpression,
    is_arrow_recursion: bool,
    f: &JsFormatter<'_, '_>,
) -> bool {
    arrow_function.get_expression().is_none_or(|expr| {
        let shape_can_group = match expr {
            Expression::ObjectExpression(_)
            | Expression::ArrayExpression(_)
            | Expression::JSXElement(_)
            | Expression::JSXFragment(_) => true,
            Expression::ArrowFunctionExpression(inner_arrow_function) => {
                can_group_arrow_function_expression_argument(inner_arrow_function, true, f)
            }
            // https://github.com/prettier/prettier/blob/812a4d0071270f61a7aa549d625b618be7e09d71/src/language-js/print/call-arguments.js#L232-L234
            //
            // A call wrapped in `ChainExpression` / `TSNonNullExpression`
            // (e.g. `a?.b()`, `a.b()!`) counts as a call,
            // like Prettier's `isCallExpression(stripChainElementWrappers(body))`.
            //
            // NOTE: The conditional check is deliberately asymmetric:
            // Prettier matches a bare `ConditionalExpression` body only,
            // so a wrapped one (`(a ? b : c)!`) does not count.
            // Not derivable from a principle; follow Prettier if it changes.
            expr if matches!(expr, Expression::ConditionalExpression(_))
                || as_call_expression_without_chain_wrappers(expr).is_some() =>
            {
                !is_arrow_recursion
            }
            _ => false,
        };
        // A cast-wrapped body has no shape (see `is_cast_target`)
        shape_can_group && !is_cast_target(expr.span(), f)
    })
}

/// `call`, a printed call, as it prints once something in its arguments has a forced break.
/// `None` if it does not end with the arguments.
///
/// NOTE: Follows what the arguments print as: a group, or the variants of [`write_grouped_arguments`].
pub fn with_broken_arguments<'a>(
    call: &[FormatElement<'a>],
    f: &JsFormatter<'_, 'a>,
) -> Option<ArenaVec<'a, FormatElement<'a>>> {
    let (index, broken) = match call.last()? {
        // Without the variant having all of them on one line
        FormatElement::BestFitting(best_fitting)
            if let [_, middle, most_expanded] = best_fitting.variants() =>
        {
            let variants = ArenaVec::from_array_in([*middle, *most_expanded], f);
            // SAFETY: Two variants
            let best_fitting =
                unsafe { format_element::BestFittingElement::from_vec_unchecked(variants) };
            (call.len() - 1, FormatElement::BestFitting(best_fitting))
        }
        FormatElement::Tag(Tag::EndGroup) => {
            let mut depth = 0;
            let index = call.iter().rposition(|element| {
                match element {
                    FormatElement::Tag(Tag::EndGroup) => depth += 1,
                    FormatElement::Tag(Tag::StartGroup(_)) => depth -= 1,
                    _ => {}
                }
                depth == 0
            })?;
            let FormatElement::Tag(Tag::StartGroup(group)) = &call[index] else { return None };
            let group = group.clone().with_mode(GroupMode::Expand);
            (index, FormatElement::Tag(Tag::StartGroup(group)))
        }
        _ => return None,
    };

    let mut call = ArenaVec::from_iter_in(call.iter().cloned(), f);
    call[index] = broken;
    Some(call)
}

fn write_grouped_arguments<'a>(
    node: &AstNode<'_, 'a, ArenaVec<'a, Argument<'a>>>,
    group_layout: GroupedCallArgumentLayout,
    f: &mut JsFormatter<'_, 'a>,
) {
    let last_index = node.len() - 1;
    let only_one_argument = last_index == 0;
    let mut non_grouped_breaks = false;
    let mut grouped_breaks = false;
    let mut has_cached = false;

    // Pre-format the arguments to determine if they can be grouped.
    let elements = node
        .iter()
        .enumerate()
        .map(|(index, argument)| {
            let is_grouped_argument = (group_layout.is_grouped_first() && index == 0)
                || (group_layout.is_grouped_last() && index == last_index);

            // We have to get the lines before the argument has been formatted, because it relies on
            // the comments before the argument. After formatting, the comments might marked as printed,
            // which would lead to a wrong line count.
            let lines_before = f.lines_before(argument.span());
            let comma = format_with(|f| {
                if last_index != index {
                    write_comma(node, index, f);
                }
            });

            let interned = f.intern(&format_once(|f| {
                if is_grouped_argument {
                    match &argument.as_kind() {
                        AstNodeKind::Function(function)
                            if !group_layout.is_grouped_first()
                                && (!only_one_argument
                                    || function_has_only_simple_parameters(function)) =>
                        {
                            has_cached = true;
                            return write!(f, [FormatFunction::new_cached(function), comma]);
                        }
                        AstNodeKind::ArrowFunctionExpression(arrow) => {
                            has_cached = true;
                            return write!(
                                f,
                                [
                                    FormatJsArrowFunctionExpression::new_with_options(
                                        arrow,
                                        FormatJsArrowFunctionExpressionOptions {
                                            cache_mode: FunctionCacheMode::Cache,
                                            ..FormatJsArrowFunctionExpressionOptions::default()
                                        },
                                    ),
                                    comma
                                ]
                            );
                        }
                        _ => {}
                    }
                }
                write!(f, [argument, comma]);
            }));

            let break_type =
                if is_grouped_argument { &mut grouped_breaks } else { &mut non_grouped_breaks };

            *break_type = *break_type || interned.as_ref().is_some_and(FormatElement::will_break);

            (interned, lines_before)
        })
        .collect::<Vec<_>>();

    // If any of the not grouped elements break, then fall back to the variant where
    // all arguments are printed in expanded mode.
    if non_grouped_breaks {
        return format_all_elements_broken_out(node, elements.into_iter(), true, f);
    }

    // First write the most expanded variant because it needs `arguments`.
    let most_expanded = best_fitting_variant(f, |f| {
        format_all_elements_broken_out(node, elements.iter().cloned(), true, f);
    });

    // Now reformat the first or last argument if they happen to be a function or arrow function expression.
    // Function and arrow function expression apply a custom formatting that removes soft line breaks from the parameters,
    // type parameters, and return type annotation.
    //
    // This implementation caches the function body of the "normal" formatted function or arrow function expression
    // to avoid quadratic complexity if the functions' body contains another call expression with an arrow or function expression
    // as first or last argument.
    let mut grouped = elements;
    if has_cached {
        let (argument, grouped_element) = match group_layout {
            GroupedCallArgumentLayout::GroupedFirstArgument => {
                (node.first().unwrap(), &mut grouped.first_mut().unwrap().0)
            }
            GroupedCallArgumentLayout::GroupedLastArgument => {
                (node.last().unwrap(), &mut grouped.last_mut().unwrap().0)
            }
        };

        let function_params = match argument.as_ref() {
            Argument::ArrowFunctionExpression(arrow) => Some(&arrow.params),
            Argument::FunctionExpression(function) => Some(&function.params),
            _ => None,
        };

        // Turns out, using the grouped layout isn't a good fit because some parameters of the
        // grouped function or arrow expression break. In that case, fall back to the all args expanded
        // formatting.
        // This back tracking is required because testing if the grouped argument breaks would also return `true`
        // if any content of the function body breaks. But, as far as this is concerned, it's only interested if
        // any content in the signature breaks.
        //
        // <https://github.com/biomejs/biome/blob/98ca2ae9f3b9b25a14d63b243223583aba6e4907/crates/biome_js_formatter/src/js/expressions/call_arguments.rs#L466-L482>
        if let Some(params) = function_params {
            let Some(cached_element) = f.context().get_cached_element(params.as_ref()) else {
                unreachable!(
                    "The parameters should have already been formatted and cached in the `FormatFunction` or `FormatJsArrowFunctionExpression`"
                );
            };

            // For decorated function patterns like `decorator("name")((props: {...}) => {...})`,
            // the arrow function should be kept hugged even if its signature breaks.
            // <https://github.com/prettier/prettier/blob/0273e33fc691e28e4ab3f3c8ee86918b65cf823d/src/language-js/print/function-parameters.js#L241-L292>
            let is_decorated = is_decorated_function(&argument);

            // Remove soft lines from the cached parameters and check if they would break.
            // If they break even without soft lines, we need to use the expanded layout.
            // However, decorated functions are allowed to break while staying hugged.
            let interned = f.intern(&format_once(|f| {
                f.remove_soft_lines(|f| f.write_element(cached_element));
            }));

            if let Some(interned) = interned {
                if interned.will_break() && !is_decorated {
                    return format_all_elements_broken_out(node, grouped.into_iter(), true, f);
                }

                // No break; it should print the element without soft lines.
                // It would be used in the `FormatFunction` or `FormatJsArrowFunctionExpression`.
                // For decorated functions, we keep the original cached element (with soft lines)
                // so the parameters can break while staying hugged.
                if !is_decorated {
                    f.context_mut().cache_element(params.as_ref(), interned);
                }
            }
        }

        *grouped_element = if group_layout.is_grouped_first() {
            f.intern(&format_with(|f| {
                FormatGroupedFirstArgument { argument: &argument }.fmt(f);
                write!(f, (last_index != 0).then_some(","));
            }))
        } else {
            f.intern(&FormatGroupedLastArgument { argument: &argument, is_only: only_one_argument })
        }
    }

    // Write the second variant that forces the group of the first/last argument to expand.
    let middle_variant = best_fitting_variant(f, |buffer| {
        write!(
            buffer,
            [
                "(",
                format_with(|f| {
                    let mut joiner = f.join_with(soft_line_break_or_space());

                    for (i, (element, _)) in grouped.iter().enumerate() {
                        if (group_layout.is_grouped_first() && i == 0)
                            || (group_layout.is_grouped_last() && i == last_index)
                        {
                            joiner.entry(
                                &group(&format_with(|f| {
                                    if let Some(arg_element) = element.clone() {
                                        f.write_element(arg_element);
                                    }
                                }))
                                .should_expand(true),
                            );
                        } else {
                            joiner.entry(&format_with(|f| {
                                if let Some(arg_element) = element.clone() {
                                    f.write_element(arg_element);
                                }
                            }));
                        }
                    }
                }),
                ")"
            ]
        );
    });

    // If the grouped content breaks, then we can skip the most_flat variant,
    // since we already know that it won't be fitting on a single line.
    let variants = if grouped_breaks {
        write!(f, [expand_parent()]);
        ArenaVec::from_array_in([middle_variant, most_expanded], f)
    } else {
        // Write the most flat variant with the first or last argument grouped.
        let most_flat = best_fitting_variant(f, |buffer| {
            write!(
                buffer,
                [
                    "(",
                    format_once(|f| {
                        f.join_with(soft_line_break_or_space()).entries(grouped.into_iter().map(
                            |(element, _)| {
                                format_once(move |f| {
                                    if let Some(element) = element {
                                        f.write_element(element);
                                    }
                                })
                            },
                        ));
                    }),
                    ")",
                ]
            );
        });

        ArenaVec::from_array_in([most_flat, middle_variant, most_expanded], f)
    };

    // SAFETY: Safe because variants is guaranteed to contain exactly 3 entries:
    // * most flat
    // * middle
    // * most expanded
    // ... and best fitting only requires the most flat/and expanded.
    unsafe {
        f.write_element(FormatElement::BestFitting(
            format_element::BestFittingElement::from_vec_unchecked(variants),
        ));
    }
}

/// Helper for formatting the first grouped argument (see [should_group_first_argument]).
struct FormatGroupedFirstArgument<'a, 'b> {
    argument: &'b AstNode<'b, 'a, Argument<'a>>,
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatGroupedFirstArgument<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        match &self.argument.as_kind() {
            // Call the arrow function formatting but explicitly passes the call argument layout down
            // so that the arrow function formatting removes any soft line breaks between parameters and the return type.
            AstNodeKind::ArrowFunctionExpression(arrow) => {
                FormatJsArrowFunctionExpression::new_with_options(
                    arrow,
                    FormatJsArrowFunctionExpressionOptions {
                        cache_mode: FunctionCacheMode::Cache,
                        call_argument_layout: Some(GroupedCallArgumentLayout::GroupedFirstArgument),
                        ..FormatJsArrowFunctionExpressionOptions::default()
                    },
                )
                .fmt(f);
            }

            // For all other nodes, use the normal formatting (which already has been cached)
            _ => self.argument.fmt(f),
        }
    }
}

/// Helper for formatting the last grouped argument (see [should_group_last_argument]).
struct FormatGroupedLastArgument<'a, 'b> {
    /// The argument to format
    argument: &'b AstNode<'b, 'a, Argument<'a>>,
    /// Is this the only argument in the arguments list
    is_only: bool,
}

impl<'a> Format<'a, JsFormatContext<'a>> for FormatGroupedLastArgument<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        // For function and arrow expressions, re-format the node and pass the argument that it is the
        // last grouped argument. This changes the formatting of parameters, type parameters, and return types
        // to remove any soft line breaks.
        match &self.argument.as_kind() {
            AstNodeKind::Function(function)
                if !self.is_only || function_has_only_simple_parameters(function) =>
            {
                FormatFunction::new_cached(function).fmt(f);
            }
            AstNodeKind::ArrowFunctionExpression(arrow) => {
                FormatJsArrowFunctionExpression::new_with_options(
                    arrow,
                    FormatJsArrowFunctionExpressionOptions {
                        cache_mode: FunctionCacheMode::Cache,
                        call_argument_layout: Some(GroupedCallArgumentLayout::GroupedLastArgument),
                        ..FormatJsArrowFunctionExpressionOptions::default()
                    },
                )
                .fmt(f);
            }
            _ => self.argument.fmt(f),
        }
    }
}

fn function_has_only_simple_parameters(function: &Function<'_>) -> bool {
    has_only_simple_parameters(&function.params, function.this_param.as_deref(), false)
}

/// Tests if this a simple module import like `import("module-name")` or `require("module-name")`.
pub fn is_simple_module_import(
    arguments: &AstNode<'_, '_, ArenaVec<'_, Argument<'_>>>,
    comments: &Comments,
) -> bool {
    if arguments.len() != 1 {
        return false;
    }

    match arguments.parent() {
        AstNodes::ImportExpression(_) => {}
        AstNodes::CallExpression(call) => {
            match &call.callee {
                Expression::StaticMemberExpression(member) => match member.property.name.as_str() {
                    "resolve" => {
                        match &member.object {
                            Expression::Identifier(ident) if ident.name.as_str() == "require" => {
                                // `require.resolve("foo")`
                            }
                            Expression::ImportMeta(_) => {
                                // `import.meta.resolve("foo")`
                            }
                            _ => return false,
                        }
                    }
                    "paths" => {
                        if !matches!(
                        &member.object, Expression::StaticMemberExpression(member)
                        if matches!(&member.object, Expression::Identifier(ident)
                            if ident.name == "require") && member.property.name.as_str() == "resolve"
                        ) {
                            return false;
                        }
                    }
                    _ => return false,
                },
                _ => {
                    return false;
                }
            }
        }
        _ => return false,
    }

    matches!(arguments.as_ref()[0], Argument::StringLiteral(_))
        && !comments.has_comment_before(arguments.parent().span().end)
}

/// Tests if amd's [`define`](https://github.com/amdjs/amdjs-api/wiki/AMD#define-function-) function.
fn is_commonjs_or_amd_call<'a>(
    arguments: &'a [Argument<'a>],
    call: &AstNode<'_, 'a, CallExpression<'a>>,
    f: &JsFormatter<'_, 'a>,
) -> bool {
    let Expression::Identifier(ident) = &call.callee else {
        return false;
    };

    // Joins the arguments with spaces like a test call, no place for a comment,
    // nor for one in the dropped parens at an argument's left edge
    if !matches!(ident.name.as_str(), "require" | "define")
        || has_comment_around_arguments(call, f.comments())
        || arguments.iter().filter_map(Argument::as_expression).any(|argument| {
            f.comments().has_any_comment_in_range(
                argument.span().start,
                expression_comments_start(
                    &AstNode::new(argument, AstNodes::CallExpression(call)),
                    f,
                ),
            )
        })
    {
        return false;
    }

    match ident.name.as_str() {
        "require" => {
            let first_argument = &arguments[0];
            match arguments.len() {
                // `require` can be called with any expression that resolves to a
                // string. This check is only an escape hatch to allow a complex
                // expression to break rather than group onto the previous line.
                //
                // EX: `require(path.join(__dirname, 'relative/path'))`
                // Without condition:
                //   require(path.join(
                //     __dirname,
                //     'relative/path'));
                // With condition:
                //   require(
                //     path.join(__dirname, 'relative/path')
                //   );
                1 => {
                    matches!(first_argument, Argument::StringLiteral(_))
                }
                _ => true,
            }
        }
        "define" => {
            // The AMD layout only applies in statement position, matching Prettier's
            // `parent.type === "ExpressionStatement"` check. A concise arrow body is not statement
            // position: its parent is the `ArrowFunctionExpression`, so `() => define(...)` formats
            // as a normal call. (oxc used to accept it, because concise bodies were wrapped in a
            // synthetic `ExpressionStatement` before `ArrowFunctionBody` existed.)
            let in_statement = matches!(call.parent(), AstNodes::ExpressionStatement(_));
            in_statement
                && match arguments.len() {
                    1 => true,
                    2 => matches!(arguments.first(), Some(Argument::ArrayExpression(_))),
                    3 => {
                        let mut iter = arguments.iter();
                        let first = iter.next();
                        let second = iter.next();
                        matches!(
                            (first, second),
                            (Some(Argument::StringLiteral(_)), Some(Argument::ArrayExpression(_)))
                        )
                    }
                    _ => false,
                }
        }
        _ => false,
    }
}

/// Returns `true` for a sole template argument printed verbatim (not embedded)
/// that [starts on the same line and spans lines](is_multiline_template_starting_on_same_line).
pub fn is_verbatim_multiline_template_sole_arg(
    arguments: &[Argument],
    call: Option<&CallExpression>,
    f: &JsFormatter<'_, '_>,
) -> bool {
    matches!(arguments, [argument] if argument.as_expression().is_some_and(|expr| {
        embed_hug(expr, call, f).is_none()
            && is_multiline_template_starting_on_same_line(expr, f)
    }))
}

/// This function is used to check if the code is a hook-like code:
///
/// ```js
/// useMemo(() => {}, [])
/// ```
fn is_react_hook_with_deps_array(
    arguments: &AstNode<'_, '_, ArenaVec<'_, Argument<'_>>>,
    comments: &Comments,
) -> bool {
    if arguments.len() > 3 || arguments.len() < 2 {
        return false;
    }

    let mut args = arguments.as_ref().iter();

    // ```js
    // useImperativeHandle(ref, () => {
    //   // do something
    // }, [dep1, dep2, dep2]);
    // ```
    // First argument must be an identifier (the ref)
    if arguments.len() == 3 && !matches!(args.next(), Some(Argument::Identifier(_))) {
        return false;
    }

    match (args.next(), args.next()) {
        (
            Some(Argument::ArrowFunctionExpression(callback)),
            Some(Argument::ArrayExpression(deps)),
        ) => {
            if callback.params.has_parameter() {
                return false;
            }

            if callback.is_expression() {
                return false;
            }

            // Is there a comment that isn't around the callback or deps?
            !comments.comments_before(arguments.parent().span().end).iter().any(|comment| {
                !callback.span.contains_inclusive(comment.span)
                    && !deps.span.contains_inclusive(comment.span)
            })
        }
        _ => false,
    }
}

/// The "decorated function" pattern.
/// The arrow function should be kept hugged even if its signature breaks.
///
/// ```js
/// const decoratedFn = decorator(param1, param2)((
///   ...
/// ) => {
///   ...
/// });
/// ```
///
/// <https://github.com/prettier/prettier/blob/0273e33fc691e28e4ab3f3c8ee86918b65cf823d/src/language-js/print/function-parameters.js#L240-L291>
fn is_decorated_function(argument: &AstNode<'_, '_, Argument<'_>>) -> bool {
    // Check if the argument is an arrow function with a block body
    let AstNodeKind::ArrowFunctionExpression(arrow) = argument.as_kind() else {
        return false;
    };

    if arrow.is_expression() {
        return false;
    }

    // Check if the parent is a call expression where:
    // - The arrow is the only argument
    // - The callee is also a CallExpression
    let AstNodes::CallExpression(parent_call) = argument.parent() else {
        return false;
    };

    if parent_call.arguments.len() != 1 {
        return false;
    }

    let Expression::CallExpression(callee_call) = &parent_call.callee else {
        return false;
    };

    // Check if the decorator (callee.callee) is a simple identifier or member expression
    let decorator = &callee_call.callee;
    let is_valid_decorator = match decorator {
        Expression::Identifier(_) => true,
        Expression::StaticMemberExpression(member) => {
            matches!(&member.object, Expression::Identifier(_))
        }
        Expression::PrivateFieldExpression(member) => {
            matches!(&member.object, Expression::Identifier(_))
        }
        _ => false,
    };

    if !is_valid_decorator {
        return false;
    }

    // Check grandparent context
    let grandparent = argument.grand_parent();
    match grandparent {
        AstNodes::VariableDeclarator(_) => {
            // Check if the great-grandparent is a const declaration with only one declarator
            let great_grandparent = grandparent.parent();
            !matches!(great_grandparent, AstNodes::VariableDeclaration(decl) if decl.kind != VariableDeclarationKind::Const || decl.declarations.len() != 1)
        }
        AstNodes::ExportDefaultDeclaration(_) | AstNodes::TSExportAssignment(_) => true,
        AstNodes::AssignmentExpression(assign) => {
            // Check if it's `module.exports = ...`
            matches!(
                &assign.left,
                AssignmentTarget::StaticMemberExpression(member)
                if matches!(&member.object, Expression::Identifier(ident) if ident.name == "module")
                    && member.property.name == "exports"
            )
        }
        _ => false,
    }
}
