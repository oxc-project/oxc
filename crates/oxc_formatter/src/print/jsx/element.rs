use oxc_allocator::ArenaVec;
use oxc_ast::ast::{JSXChild, JSXElement, JSXExpression, JSXExpressionContainer, JSXFragment};
use oxc_span::{GetSpan, Span};

use crate::{
    ast_nodes::{AstNode, AstNodeKind, AstNodes},
    best_fitting, format_args,
    formatter::{comments::gap_segments, prelude::*, trivia::FormatTrailingComments},
    parentheses::NeedsParentheses,
    print::{
        host_markup, host_raw_text,
        jsx::{FormatChildrenResult, FormatOpeningElement},
        semicolon::{block_comments_inside_source_parens, write_group_fit_comments},
    },
    utils::{
        jsx::{WrapState, is_meaningful_jsx_text},
        suppressed::FormatSuppressedNode,
    },
    write,
};

use super::{FormatJsxChildList, JsxChildListLayout};

/// Union type for JSX elements and fragments that have children
#[derive(Debug, Clone)]
pub enum AnyJsxTagWithChildren<'a, 'b> {
    Element(&'b AstNode<'b, 'a, JSXElement<'a>>),
    Fragment(&'b AstNode<'b, 'a, JSXFragment<'a>>),
}

impl<'a> AnyJsxTagWithChildren<'a, '_> {
    /// The end of the statement this element hands its comments to as a group-fit pair (`WrapOnBreak` parens of its own),
    /// see [`group_fit_statement_end`]; the right edge walk asks it too, to leave those comments to the element.
    pub fn group_fit_statement_end(&self, f: &JsFormatter<'_, 'a>) -> Option<u32> {
        (matches!(self.get_wrap_state(f), WrapState::WrapOnBreak) && !self.needs_parentheses(f))
            .then(|| group_fit_statement_end(self.span(), self.parent(), f))
            .flatten()
    }

    fn span(&self) -> Span {
        match self {
            Self::Element(element) => element.span(),
            Self::Fragment(fragment) => fragment.span(),
        }
    }

    fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        match self {
            Self::Element(element) => element.format_leading_comments(f),
            Self::Fragment(fragment) => fragment.format_leading_comments(f),
        }
    }

    fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        let trailing_comments = if let AstNodes::ArrowFunctionExpression(arrow) = self.parent()
            && arrow.is_expression()
        {
            f.context().comments().comments_before(arrow.span.end)
        } else if let AstNodes::ConditionalExpression(conditional) = self.parent() {
            if self.span() == conditional.alternate.span() {
                // Since `preserveParens` is disabled, `conditional.alternate.span` only covers
                // `<Success />`, not the surrounding parentheses or comments within them:
                // ```jsx
                // false ? (
                //   <Error />
                // ) : (
                //   <Success />
                //   /* comment */
                // )
                // ```
                // To capture comments like the one above, we get all comments before the
                // conditional expression's end (which includes the closing paren).
                f.context().comments().comments_before(conditional.span.end)
            } else {
                f.context().comments().end_of_line_comments_after(self.span().end)
            }
        } else if matches!(
            self.parent(),
            AstNodes::TemplateLiteral(_) | AstNodes::TSTemplateLiteralType(_)
        ) {
            // For a JSX element inside `${...}`,
            // the trailing comments must stop at the closing `}` of the interpolation.
            // The default `get_trailing_comments` logic uses the next sibling's `span.start` as boundary,
            // which can incorrectly pull in the next interpolation's leading comment
            // when consecutive `${...}` chunks are present.
            f.context().comments().comments_before_character(self.span().end, b'}')
        } else {
            // Fall back to default trailing comments behavior
            return match self {
                Self::Element(element) => element.format_trailing_comments(f),
                Self::Fragment(fragment) => fragment.format_trailing_comments(f),
            };
        };
        FormatTrailingComments::Comments(trailing_comments).fmt(f);
    }

    /// Checks if a JSX Element should be wrapped in parentheses. Returns a [WrapState] which
    /// indicates when the element should be wrapped in parentheses.
    pub fn get_wrap_state(&self, f: &JsFormatter<'_, 'a>) -> WrapState {
        let parent = self.parent();
        // Call site has ensures that only non-nested JSX elements are passed.
        debug_assert!(!matches!(parent, AstNodes::JSXElement(_) | AstNodes::JSXFragment(_)));

        match parent {
            AstNodes::ArrayExpression(_)
            | AstNodes::JSXAttribute(_)
            | AstNodes::JSXExpressionContainer(_)
            | AstNodes::ConditionalExpression(_)
            | AstNodes::ExpressionStatement(_) => WrapState::NoWrap,
            // An embedded expression's root
            parent if f.context().is_embedded_root(parent) => WrapState::NoWrap,
            // It is a argument of a call expression
            AstNodes::CallExpression(call) if call.is_argument_span(self.span()) => {
                WrapState::NoWrap
            }
            AstNodes::NewExpression(new) if new.is_argument_span(self.span()) => WrapState::NoWrap,
            // Concise arrow body: `() => <div></div>`
            #[expect(clippy::match_same_arms)]
            AstNodes::ArrowFunctionExpression(_) => WrapState::WrapOnBreak,
            _ => WrapState::WrapOnBreak,
        }
    }
}

impl<'a> Format<'a, JsFormatContext<'a>> for AnyJsxTagWithChildren<'a, '_> {
    fn fmt(&self, f: &mut JsFormatter<'_, 'a>) {
        let is_suppressed = f.comments().is_span_suppressed(self.span());

        let format_tag = format_with(|f| {
            if is_suppressed {
                return FormatSuppressedNode(self.span()).fmt(f);
            }
            if let Self::Element(element) = self
                && host_markup::write_hole(element.span.start, f)
            {
                return;
            }
            // A host's markup children: laid out as an element's, with no tags
            if let Self::Element(element) = self
                && host_markup::is_children(element, f)
            {
                let children = self.children();
                FormatJsxChildList::default()
                    .with_options(JsxChildListLayout::Multiline)
                    .fmt_children(&children, f)
                    .fmt_unindented(f);
                return;
            }

            let format_opening = format_with(|f| self.fmt_opening(f));
            let format_closing = format_with(|f| self.fmt_closing(f));

            let layout = self.layout();
            // A host reading a component's text as written lays out its edges
            if matches!(layout, ElementLayout::Default)
                && let Self::Element(element) = self
                && host_raw_text::write(
                    element,
                    &self.children(),
                    &format_opening,
                    &format_closing,
                    f,
                )
            {
                return;
            }

            match layout {
                ElementLayout::NoChildren => {
                    write!(f, [format_opening, format_closing]);
                }
                ElementLayout::Template(expression) => {
                    write!(f, [format_opening, expression, format_closing]);
                }
                ElementLayout::Default => {
                    let format_opening = format_opening.memoized();
                    let opening_breaks = format_opening.inspect(f).will_break();

                    let multiple_attributes = match self {
                        Self::Element(element) => element.opening_element.attributes.len() > 1,
                        Self::Fragment(_) => false,
                    };

                    let list_layout = if multiple_attributes || opening_breaks {
                        JsxChildListLayout::Multiline
                    } else {
                        JsxChildListLayout::BestFitting
                    };

                    let children = self.children();
                    let format_children = FormatJsxChildList::default()
                        .with_options(list_layout)
                        .fmt_children(&children, f);

                    match format_children {
                        FormatChildrenResult::SingleChild(child) => {
                            write!(f, group(&format_args!(format_opening, child, format_closing)));
                        }
                        FormatChildrenResult::ForceMultiline(multiline) => {
                            write!(f, [format_opening, multiline, format_closing]);
                        }
                        FormatChildrenResult::BestFitting { flat_children, expanded_children } => {
                            let format_closing = format_closing.memoized();
                            write!(
                                f,
                                [best_fitting![
                                    format_args!(format_opening, flat_children, format_closing),
                                    format_args!(format_opening, expanded_children, format_closing)
                                ]]
                            );
                        }
                    }
                }
            }
        });

        // It's a nested JSX element or fragment, no need for parenthesis or wrapping.
        if matches!(self.parent(), AstNodes::JSXElement(_) | AstNodes::JSXFragment(_)) {
            return write!(f, [format_tag]);
        }

        let wrap = self.get_wrap_state(f);
        match wrap {
            WrapState::NoWrap => {
                write!(
                    f,
                    [
                        &format_with(|f| { self.format_leading_comments(f) }),
                        format_tag,
                        &format_with(|f| { self.format_trailing_comments(f) }),
                    ]
                );
            }
            WrapState::WrapOnBreak => {
                let should_expand = should_expand(self.parent(), f);
                let needs_parentheses = self.needs_parentheses(f);
                // The statement this group-fit pair ends, see `group_fit_statement_end`
                let group_fit = self
                    .group_fit_statement_end(f)
                    .map(|statement_end| (statement_end, f.group_id("jsx-wrap")));

                let format_trailing_comments = format_with(|f| match group_fit {
                    Some((statement_end, group_id)) => {
                        let comments = format_with(|f| self.format_trailing_comments(f));
                        write_group_fit_comments(f, statement_end, group_id, &comments);
                    }
                    None => self.format_trailing_comments(f),
                });

                let format_inner = format_with(|f| {
                    if !needs_parentheses {
                        write!(f, [if_group_breaks(&token("("))]);
                    }

                    write!(
                        f,
                        [soft_block_indent(&format_args!(
                            &format_with(|f| { self.format_leading_comments(f) }),
                            format_tag, format_trailing_comments,
                        ))]
                    );

                    if !needs_parentheses {
                        write!(f, [if_group_breaks(&token(")"))]);
                    }
                });

                write!(
                    f,
                    [group(&format_inner)
                        .with_group_id(group_fit.map(|(_, group_id)| group_id))
                        .should_expand(should_expand)]
                );
            }
        }
    }
}

/// The end of the statement whose terminator directly follows the source pair around a JSX element at `span`
/// that holds only same-line block comments after it: the pair is re-printed only when the element breaks,
/// so those comments print inside it then, and behind the terminator when it fits
/// (`JsFormatContext::set_group_fit_trailing`), either output a fixpoint.
/// ```jsx
/// f = (x) => (<div /> /* c */);
/// // flat:   f = (x) => <div />; /* c */
/// // broken: f = (x) => (\n  <div ... /> /* c */\n);
/// ```
/// The statement is the innermost receiver printing now (`with_group_fit_receiver`);
/// `None` without one, or when anything but trivia and the `;` follows the pair before its end (the comment trails the element as before).
fn group_fit_statement_end<'a>(
    span: Span,
    parent: &AstNodes<'_, 'a>,
    f: &JsFormatter<'_, 'a>,
) -> Option<u32> {
    let statement_end = f.context().group_fit_receiver()?;
    block_comments_inside_source_parens(span, parent, f)?;
    let comments = f.context().comments();
    let close_end = comments.position_after_character(span.end, b')');
    let source_text = f.source_text();
    // Position-based: the right edge walk asks before the terminator hides the comments there
    gap_segments(comments.all_comments_in_range(close_end, statement_end), close_end, statement_end)
        .all(|(start, end)| {
            source_text
                .all_bytes_match(start, end, |byte| byte.is_ascii_whitespace() || byte == b';')
        })
        .then_some(statement_end)
}

/// This is a very special situation where we're returning a JsxElement
/// from an arrow function that's passed as an argument to a function,
/// which is itself inside a JSX expression container.
///
/// This matches Prettier's `shouldBreakJsxElement` behavior.
///
/// ```jsx
/// // As JSX child:
/// let bar = <div>
///   {foo(() => <div> the quick brown fox jumps over the lazy dog </div>)}
/// </div>;
///
/// // As JSX attribute:
/// <Tooltip title={[].map(name => (<Foo>{name}</Foo>))} />;
/// ```
pub fn should_expand(parent: &AstNodes<'_, '_>, f: &JsFormatter<'_, '_>) -> bool {
    let maybe_jsx_expression_container = match parent {
        AstNodes::ArrowFunctionExpression(arrow) if arrow.is_expression() => match arrow.parent() {
            AstNodes::CallExpression(call) => call.parent(),
            _ => return false,
        },
        _ => return false,
    };
    // A JSX container, or an embedded expression's root laid out as one
    f.context()
        .reads_as_jsx_container(maybe_jsx_expression_container.without_chain_expression())
        .is_some()
}

impl<'a, 'b> AnyJsxTagWithChildren<'a, 'b> {
    fn fmt_opening(&self, f: &mut JsFormatter<'_, 'a>) {
        match self {
            Self::Element(element) => {
                let is_self_closing = element.closing_element().is_none();
                write!(f, FormatOpeningElement::new(&element.opening_element(), is_self_closing));
            }
            Self::Fragment(fragment) => {
                write!(f, fragment.opening_fragment());
            }
        }
    }

    fn fmt_closing(&self, f: &mut JsFormatter<'_, 'a>) {
        match self {
            Self::Element(element) => {
                write!(f, element.closing_element());
            }
            Self::Fragment(fragment) => {
                write!(f, fragment.closing_fragment());
            }
        }
    }

    fn children(&self) -> AstNode<'b, 'a, ArenaVec<'a, JSXChild<'a>>> {
        match self {
            Self::Element(element) => element.children(),
            Self::Fragment(fragment) => fragment.children(),
        }
    }

    fn parent(&self) -> &'b AstNodes<'b, 'a> {
        match self {
            Self::Element(element) => element.parent(),
            Self::Fragment(fragment) => fragment.parent(),
        }
    }

    fn needs_parentheses(&self, f: &JsFormatter<'_, 'a>) -> bool {
        match self {
            Self::Element(element) => element.needs_parentheses(f),
            Self::Fragment(fragment) => fragment.needs_parentheses(f),
        }
    }

    fn layout(&self) -> ElementLayout<'a, 'b> {
        let children = self.children();

        match children.len() {
            0 => ElementLayout::NoChildren,
            1 => {
                // Safe because of length check above
                let child = children.first().unwrap();

                match child.as_kind() {
                    AstNodeKind::JSXText(text) => {
                        if is_meaningful_jsx_text(&text.value) {
                            ElementLayout::Default
                        } else {
                            ElementLayout::NoChildren
                        }
                    }
                    AstNodeKind::JSXExpressionContainer(expression) => match &expression.expression
                    {
                        JSXExpression::TemplateLiteral(_) => ElementLayout::Template(expression),
                        JSXExpression::TaggedTemplateExpression(_) => {
                            ElementLayout::Template(expression)
                        }
                        _ => ElementLayout::Default,
                    },
                    _ => ElementLayout::Default,
                }
            }
            _ => ElementLayout::Default,
        }
    }
}

#[derive(Debug, Clone)]
pub enum ElementLayout<'a, 'b> {
    /// Empty Tag with no children or contains no meaningful text.
    NoChildren,

    /// Prefer breaking the template if it is the only child of the element
    /// ```javascript
    /// <div>{`A Long Template String That uses ${
    ///   5 + 4
    /// } that will eventually break across multiple lines ${(40 / 3) * 45}`}</div>;
    /// ```
    ///
    /// instead of
    ///
    /// ```javascript
    /// <div>
    ///   {`A Long Template String That uses ${
    ///     5 + 4
    ///   } that will eventually break across multiple lines ${(40 / 3) * 45}`}
    /// </div>;
    /// ```
    Template(AstNode<'b, 'a, JSXExpressionContainer<'a>>),

    /// Default layout used for all elements that have children and [ElementLayout::Template] does not apply.
    ///
    /// ```javascript
    /// <Element2>
    ///   Some more content
    ///   <Sub />
    ///   <Sub />
    ///   <Sub />
    /// </Element2>;
    /// ```
    Default,
}
