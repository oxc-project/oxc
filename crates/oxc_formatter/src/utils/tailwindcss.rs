//! Class string utilities for Tailwind CSS class sorting (`sort_tailwindcss`)
//! and class string wrapping (`wrap_class_names`).
//!
//! Both features share one class context and collect class strings within:
//! - JSX attributes (`className`, `class`, or custom attributes)
//! - Function calls (`clsx()`, `cn()`, `tw()`, or custom functions)
//! - Template literals with expressions
//!
//! Sorting is based on [prettier-plugin-tailwindcss](https://github.com/tailwindlabs/prettier-plugin-tailwindcss),
//! wrapping on [prettier-plugin-classnames](https://github.com/ony3000/prettier-plugin-classnames).

use unicode_width::UnicodeWidthStr;

use oxc_ast::ast::*;
use oxc_formatter_core::FormatElement;
use oxc_span::GetSpan;

use crate::{
    ast_nodes::{AstNode, AstNodes},
    best_fitting,
    formatter::{ClassContext, prelude::*},
    options::JsFormatOptions,
    write,
};

use super::string::{FormatLiteralStringToken, StringLiteralParentKind};

// ============================================================================
// Detection Functions
// ============================================================================

/// Returns the class context if the given string literal or template element holds classes to sort or wrap.
///
/// Returns `Some(ctx)` when:
/// - We're inside an active class context (see [`JsFormatContext::class_context`])
/// - The source contains whitespace (no whitespace means only one class, so nothing to sort or wrap)
///
/// A template element reads the context its template pushed, already narrowed (see [`narrow_class_context`]);
/// a string literal narrows it with [`class_context_for_string_literal`].
pub fn class_context_for_class_list(
    node: &impl GetSpan,
    f: &JsFormatter<'_, '_>,
) -> Option<ClassContext> {
    f.context().class_context().copied().filter(|ctx| {
        ctx.is_active() && f.source_text().text_for(node).bytes().any(|b| b.is_ascii_whitespace())
    })
}

/// Returns the class context if the given string literal holds classes to sort or wrap,
/// with wrapping turned off outside a class position (see [`narrow_class_context`]).
pub fn class_context_for_string_literal<'a>(
    string: &AstNode<'_, 'a, StringLiteral<'a>>,
    f: &JsFormatter<'_, 'a>,
) -> Option<ClassContext> {
    let ctx =
        f.context().class_context().copied().filter(|_| {
            f.source_text().text_for(string).bytes().any(|b| b.is_ascii_whitespace())
        })?;
    Some(narrow_class_context(ctx, string.span, string.ancestors(), f))
        .filter(|ctx| ctx.is_active())
}

/// Returns `ctx` for a string or template at `span`, with wrapping turned off
/// unless it sits in a class position.
///
/// In a class position, every node from the string up to the class
/// attribute, call or tag passes the value through unchanged (call argument,
/// conditional branch, logical or `+` operand, array element, object value,
/// `${}` of a template), like prettier-plugin-classnames. Anywhere else
/// (a comparison, `in`, a computed key, a `new` argument, a type, ...)
/// the string is not a class list, and adding newlines would change it.
pub fn narrow_class_context<'a, 'b>(
    ctx: ClassContext,
    mut span: Span,
    ancestors: impl Iterator<Item = &'b AstNodes<'b, 'a>>,
    f: &JsFormatter<'_, '_>,
) -> ClassContext
where
    'a: 'b,
{
    if !ctx.wrap {
        return ctx;
    }
    let options = f.options();
    for ancestor in ancestors {
        let passes_through = match ancestor {
            // The enclosing attribute or tag must be a class one itself: an element
            // or tagged template nested in a class call (`clsx(<div id="..." />)`)
            // holds no class list, and wrapping would change its value.
            AstNodes::JSXAttribute(attribute) => {
                return if attribute_wraps_classes(attribute, f) {
                    ctx
                } else {
                    ctx.without_wrap()
                };
            }
            AstNodes::TaggedTemplateExpression(tagged) => {
                return if class_function_context(&tagged.tag, options).is_some_and(|c| c.wrap) {
                    ctx
                } else {
                    ctx.without_wrap()
                };
            }
            // Only an argument of a class call is a class position: in
            // `clsx(lookup(`a b`))` the template belongs to `lookup`.
            AstNodes::CallExpression(call) => {
                return if !call.callee.span().contains_inclusive(span)
                    && class_function_context(&call.callee, options).is_some_and(|c| c.wrap)
                {
                    ctx
                } else {
                    ctx.without_wrap()
                };
            }
            AstNodes::ConditionalExpression(conditional) => {
                !conditional.test.span().contains_inclusive(span)
            }
            AstNodes::BinaryExpression(binary) => binary.operator == BinaryOperator::Addition,
            AstNodes::ObjectProperty(property) => {
                !property.key.is_computed() && !property.key.span().contains_inclusive(span)
            }
            AstNodes::JSXExpressionContainer(_)
            | AstNodes::ParenthesizedExpression(_)
            | AstNodes::LogicalExpression(_)
            | AstNodes::ArrayExpression(_)
            | AstNodes::ObjectExpression(_)
            | AstNodes::TemplateLiteral(_) => true,
            _ => false,
        };
        if !passes_through {
            return ctx.without_wrap();
        }
        span = ancestor.span();
    }
    ctx.without_wrap()
}

/// Whether the value of the JSX attribute `attribute` (of an opening element) is a class list `wrap_class_names` wraps.
fn attribute_wraps_classes(
    attribute: &AstNode<'_, '_, JSXAttribute<'_>>,
    f: &JsFormatter<'_, '_>,
) -> bool {
    let AstNodes::JSXOpeningElement(element) = attribute.parent() else {
        return false;
    };
    class_attribute_context(attribute, &element.name, f).is_some_and(|ctx| ctx.wrap)
}

/// A JSX attribute's name as written (a namespaced one by its whole, `a:b`).
fn attribute_name<'s>(attr: &'s JSXAttribute<'_>, f: &'s JsFormatter<'_, '_>) -> &'s str {
    match &attr.name {
        JSXAttributeName::Identifier(ident) => ident.name.as_str(),
        JSXAttributeName::NamespacedName(name) => f.source_text().text_for(name.as_ref()),
    }
}

/// Checks if a JSX attribute name is a class attribute's:
/// `class` and `className`, or one in the feature's `attributes` option.
fn is_class_attribute(name: &str, extra_attributes: &[String]) -> bool {
    name == "class" || name == "className" || extra_attributes.iter().any(|a| a == name)
}

/// Returns the class context to push while printing the value of the JSX attribute `attr` of element `element`,
/// targeted by `sort_tailwindcss` and/or `wrap_class_names`.
/// - Sorting also targets the host's attribute when the value is an expression ([`crate::JsEmbeddedIn::tailwind_bound_attribute`]),
///   and never a string the host reads as JS's holding an escape (`host_js_string::keeps_classes`)
/// - Wrapping only targets the listed attributes; a host whose markup is the code's JSX (Astro) formats it with wrapping off
///
/// Also read by the opening element layout, which must agree with the print on whether the value is collapsed.
pub fn class_attribute_context(
    attr: &JSXAttribute<'_>,
    element: &JSXElementName<'_>,
    f: &JsFormatter<'_, '_>,
) -> Option<ClassContext> {
    let options = f.options();
    let name = attribute_name(attr, f);
    let sort = options.sort_tailwindcss.as_ref().filter(|opts| {
        (is_class_attribute(name, &opts.attributes)
            || (matches!(attr.value, Some(JSXAttributeValue::ExpressionContainer(_)))
                && f.context().tailwind_bound_attribute() == Some(name)))
            && !crate::print::host_js_string::keeps_classes(attr, element, f)
    });
    let wrap = options
        .wrap_class_names
        .as_ref()
        .is_some_and(|opts| is_class_attribute(name, &opts.attributes));
    ClassContext::new(sort, wrap)
}

/// Whether a template literal printed as an arrow's body (under `tag` when tagged) has its line breaks collapsed.
/// - Reads what `TemplateElement` reads: the context a class `tag` pushes, or else the current class context,
///   narrowed: an arrow's body is no class position ([`narrow_class_context`]), so an enclosing context only sorts it
pub fn class_context_collapses_template_line_breaks(
    tag: Option<&Expression<'_>>,
    f: &JsFormatter<'_, '_>,
) -> bool {
    tag.and_then(|tag| class_function_context(tag, f.options()))
        .or_else(|| f.context().class_context().copied().map(ClassContext::without_wrap))
        .is_some_and(|ctx| ctx.is_active() && !ctx.preserve_whitespace)
}

/// Returns the class context to push while printing the arguments of a call to `callee`,
/// or the quasi of a template tagged with it, targeted by `sort_tailwindcss` and/or `wrap_class_names`.
///
/// Also read by layout decisions, which must agree with the print on whether the classes are collapsed.
pub fn class_function_context(
    callee: &Expression<'_>,
    options: &JsFormatOptions,
) -> Option<ClassContext> {
    ClassContext::new(
        options
            .sort_tailwindcss
            .as_ref()
            .filter(|opts| is_class_function_call(callee, &opts.functions, true)),
        options
            .wrap_class_names
            .as_ref()
            .is_some_and(|opts| is_class_function_call(callee, &opts.functions, false)),
    )
}

/// Checks if a callee expression is a class function.
///
/// Traverses through `CallExpression` and `MemberExpression` nodes to find the
/// root identifier, then checks if it matches any function in `functions`.
///
/// This matches patterns like:
/// - `clsx(...)` - direct call
/// - `clsx.foo(...)` - member expression
/// - `obj.clsx(...)` - object member
/// - `foo().clsx(...)` - chained calls, only `through_calls`
///
/// Wrapping passes `through_calls: false`: a call on what a class function returns (`clsx(a).join(" ")`)
/// takes no class list, and a newline would change its argument.
/// Sorting keeps the plugin's rule, which only reorders.
///
/// Based on [prettier-plugin-tailwindcss's `isSortableExpression`](https://github.com/tailwindlabs/prettier-plugin-tailwindcss/blob/28beb4e008b913414562addec4abb8ab261f3828/src/index.ts#L584-L605).
fn is_class_function_call(
    callee: &Expression<'_>,
    functions: &[String],
    through_calls: bool,
) -> bool {
    if functions.is_empty() {
        return false;
    }

    // Traverse property accesses and function calls to find the leading identifier
    let mut node = callee;

    loop {
        match node {
            Expression::CallExpression(call) if through_calls => {
                node = &call.callee;
            }
            Expression::StaticMemberExpression(member) => {
                node = &member.object;
            }
            Expression::ComputedMemberExpression(member) => {
                node = &member.object;
            }
            Expression::Identifier(ident) => {
                return functions.iter().any(|f| f == ident.name.as_str());
            }
            _ => return false,
        }
    }
}

/// Printed width of a class list with collapsed whitespace:
/// trimmed, then split on ASCII whitespace and joined with single spaces, as the sorter does.
/// - Whitespace-only content is printed as a single space
/// - An upper bound: the sorter also drops duplicates of known classes
pub fn collapsed_class_list_width(content: &str) -> usize {
    let trimmed = content.trim_ascii();
    if trimmed.is_empty() {
        return usize::from(!content.is_empty());
    }
    // Each class plus its separator, minus the last separator
    trimmed.split_ascii_whitespace().map(|class| class.width() + 1).sum::<usize>() - 1
}

// ============================================================================
// Whitespace Collapse Logic
// ============================================================================

/// Controls whether whitespace can be trimmed at string boundaries.
///
/// When `start` or `end` is `false`, a single space must be preserved
/// at that boundary to maintain proper class separation.
///
/// Based on [prettier-plugin-tailwindcss's `canCollapseWhitespaceIn`](https://github.com/tailwindlabs/prettier-plugin-tailwindcss/blob/28beb4e008b913414562addec4abb8ab261f3828/src/index.ts#L607-L648).
#[derive(Debug, Clone, Copy, Default)]
pub struct CollapseWhitespace {
    /// `true` = can trim leading whitespace, `false` = preserve one space
    pub start: bool,
    /// `true` = can trim trailing whitespace, `false` = preserve one space
    pub end: bool,
}

impl CollapseWhitespace {
    fn new() -> Self {
        Self { start: true, end: true }
    }
}

/// Determines whitespace collapse rules for a string/template literal based on context.
///
/// # Rules
///
/// 1. **Template expression context** (`${...}`):
///    - If quasi before doesn't end with whitespace → preserve leading space
///    - If quasi after doesn't start with whitespace → preserve trailing space
///
/// 2. **Binary concat context** (`a + "..." + b`):
///    - On left side of `+` → preserve trailing space (need separation from `+ right`)
///    - On right side of `+` → preserve leading space (need separation from `left +`)
///
/// # Examples
///
/// ```text
/// // Template expression - quasi "header" has no trailing whitespace
/// `header${x ? " active" : ""}`
/// //           ^ preserve leading space
///
/// // Binary concat - string in middle needs both spaces preserved
/// className={a + " p-4 " + b}
/// //             ^     ^ preserve both
///
/// // Binary concat - template on right side only
/// a + ` flex p-4`     // leading space preserved (from `a +`)
///     ^
///
/// // Binary concat - template on left side only
/// `flex p-4 ` + b     // trailing space preserved (for `+ b`)
///          ^
/// ```
pub fn can_collapse_whitespace<'a, 'b>(
    span: Span,
    ancestors: impl Iterator<Item = &'b AstNodes<'b, 'a>>,
    f: &JsFormatter<'_, 'a>,
) -> CollapseWhitespace
where
    'a: 'b,
{
    let mut collapse = CollapseWhitespace::new();

    // 1. Check template expression context (O(1) via context stack)
    if let Some(ctx) = f.context().class_context()
        && ctx.in_template_expression
    {
        if !ctx.quasi_before_has_trailing_ws {
            collapse.start = false;
        }
        if !ctx.quasi_after_has_leading_ws {
            collapse.end = false;
        }
    }

    // 2. Check binary concat context (walk parent chain)
    for ancestor in ancestors {
        match ancestor {
            AstNodes::BinaryExpression(binary) if binary.operator() == BinaryOperator::Addition => {
                let left = binary.left().span();
                let right = binary.right().span();

                // Left operand needs trailing space for separation from `+ right`
                if left.contains_inclusive(span) {
                    collapse.end = false;
                }
                // Right operand needs leading space for separation from `left +`
                if right.contains_inclusive(span) {
                    collapse.start = false;
                }

                // Both flags are one-way latches; no need to continue once both are set.
                if !collapse.start && !collapse.end {
                    break;
                }
            }
            // Transparent nodes: skip through to find outer BinaryExpression(+).
            // The plugin looks through every node, but only up to the attribute or argument it sorts;
            // `ancestors` goes on to the `Program`, so this stops at any other node.
            // One missing here drops a space that separates two classes.
            AstNodes::ConditionalExpression(_)
            | AstNodes::LogicalExpression(_)
            | AstNodes::ParenthesizedExpression(_)
            | AstNodes::TSAsExpression(_)
            | AstNodes::TSSatisfiesExpression(_)
            | AstNodes::TSNonNullExpression(_)
            | AstNodes::TSTypeAssertion(_) => {}
            _ => break,
        }
    }

    collapse
}

// ============================================================================
// Write Functions
// ============================================================================

/// A class string's content as [`add_class_content`] collected it.
#[derive(Clone, Copy)]
enum ClassContent<'a> {
    /// Registered with the session, sorted when the root finalizes: printed by index.
    Sorted(usize),
    /// Targeted only by wrapping, never sorted: printed as text,
    /// or registered with the session (unsorted) where it wraps, so the printer wraps it.
    Unsorted(&'a str),
}

/// Writes a class string's content; a wrapping one is printed by the printer as a fill of its classes
/// (see [`FormatElement::TailwindClass`]'s `wrap`), whose last line must also fit what follows it
/// up to the next line break (a boundary space, the delimiter, a `,`).
/// Its continuation lines sit one level deeper than the current indentation.
fn write_class_marker<'a>(f: &mut JsFormatter<'_, 'a>, content: ClassContent<'a>, wrap: bool) {
    let element = match (content, wrap) {
        (ClassContent::Sorted(index), false) => FormatElement::tailwind_class(index),
        (ClassContent::Unsorted(classes), false) => {
            write!(f, text(classes));
            return;
        }
        (ClassContent::Sorted(index), true) => FormatElement::wrapped_tailwind_class(index),
        (ClassContent::Unsorted(classes), true) => FormatElement::wrapped_tailwind_class(
            f.session().add_unsorted_class(classes.to_string()),
        ),
    };
    if wrap {
        let marker = format_once(|f| f.write_element(element));
        write!(f, [crate::formatter::prelude::indent(&marker)]);
    } else {
        f.write_element(element);
    }
}

/// Collects a class string's content for [`write_class_marker`].
///
/// In wrapping contexts, whitespace runs (runs of spaces, and newlines left by a
/// previous wrap) collapse to single spaces, so the unwrapped form is always
/// a legal single-line string. Only sorting contexts register it with the session here,
/// for the sorter; a wrap-only one is registered (unsorted) by [`write_class_marker`] only where it wraps.
fn add_class_content<'a>(
    f: &JsFormatter<'_, 'a>,
    trimmed: &str,
    ctx: ClassContext,
) -> ClassContent<'a> {
    // Any whitespace but single spaces: a run of spaces too, or the printed classes
    // (always single-spaced, `print_wrapped_class_list`) would not be what was measured
    let bytes = trimmed.as_bytes();
    let collapse = ctx.wrap
        && bytes.iter().enumerate().any(|(i, b)| {
            b.is_ascii_whitespace()
                && (*b != b' ' || bytes.get(i + 1).is_some_and(u8::is_ascii_whitespace))
        });
    let collapsed = collapse.then(|| {
        let mut out = String::with_capacity(trimmed.len());
        for class in trimmed.split_ascii_whitespace() {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(class);
        }
        out
    });
    if ctx.sort {
        let content = collapsed.unwrap_or_else(|| trimmed.to_string());
        ClassContent::Sorted(f.session().add_tailwind_class(content))
    } else {
        let content = collapsed.as_deref().unwrap_or(trimmed);
        ClassContent::Unsorted(f.allocator().alloc_str(content))
    }
}

/// Whether a class string's content can safely swap delimiters
/// (quote <-> backtick) without any re-escaping analysis.
///
/// Backslashes rule out escape sequences, backticks and `${` rule out
/// template collisions. Real-world class lists contain none of these.
fn is_convertible_class_content(content: &str) -> bool {
    !content.contains(['`', '\\']) && !content.contains("${")
}

/// Whether a JSX attribute string may hold an HTML character reference
/// (`&amp;`, `&#38;`, `&#x26;`). JSX decodes those in an attribute string but
/// not in a template literal, so converting such a string would change its value.
///
/// Conservative: any `&` followed by `;` before the next whitespace counts.
/// Tailwind's arbitrary variants (`[&_svg]:size-4`) have no `;` and still convert.
fn has_html_character_reference(content: &str) -> bool {
    content.match_indices('&').any(|(index, _)| {
        content[index + 1..]
            .bytes()
            .take_while(|byte| !byte.is_ascii_whitespace() && *byte != b'&')
            .any(|byte| byte == b';')
    })
}

/// Writes a class string outside a JSX attribute value, where a quoted string
/// cannot contain a newline: a `best_fitting` pair of the quoted string and a
/// backtick template whose classes wrap to the print width.
///
/// The printer picks the quoted form whenever it fits, so `` `a b` ``
/// normalizes to `"a b"` and a long `"..."` becomes a wrapped template,
/// like prettier-plugin-classnames' delimiter conversion.
///
/// Both forms print the same class entry; only the wrapped form's marker wraps.
fn write_convertible_class_string(
    delimiters: ConvertibleDelimiters,
    trimmed: &str,
    ctx: ClassContext,
    spaces: (bool, bool),
    f: &mut JsFormatter<'_, '_>,
) {
    let ConvertibleDelimiters { quote, wrapped_open, wrapped_close } = delimiters;
    let (leading_space, trailing_space) = spaces;
    let content = add_class_content(f, trimmed, ctx);
    let flat = format_with(move |f| {
        write!(f, quote);
        if leading_space {
            write!(f, text(" "));
        }
        write_class_marker(f, content, false);
        if trailing_space {
            write!(f, text(" "));
        }
        write!(f, quote);
    });
    let wrapped = format_with(move |f| {
        write!(f, wrapped_open);
        if leading_space {
            write!(f, text(" "));
        }
        write_class_marker(f, content, true);
        if trailing_space {
            write!(f, text(" "));
        }
        write!(f, wrapped_close);
    });
    write!(f, [best_fitting!(flat, wrapped)]);
}

/// The delimiters of [`write_convertible_class_string`]'s two forms.
#[derive(Clone, Copy)]
struct ConvertibleDelimiters {
    /// The quote of the form that fits on one line.
    quote: &'static str,
    /// Opens the wrapped form: a template, or a JSX expression container
    /// holding one (`syntax_transformation`).
    wrapped_open: &'static str,
    /// Closes the wrapped form. The expansion glues it onto the last class,
    /// so its width counts toward that line.
    wrapped_close: &'static str,
}

impl ConvertibleDelimiters {
    /// `"a b"` <-> `` `a b` ``
    fn template(quote: &'static str) -> Self {
        Self { quote, wrapped_open: "`", wrapped_close: "`" }
    }

    /// `class="a b"` <-> `` class={`a b`} `` (`syntax_transformation`)
    fn jsx_expression(quote: &'static str) -> Self {
        Self { quote, wrapped_open: "{`", wrapped_close: "`}" }
    }
}

/// Writes a string literal holding class names (sorted and/or wrapped), and returns its printed width.
///
/// Handles whitespace based on context:
/// - Trims and normalizes whitespace by default
/// - Preserves boundary spaces when required by concat/template context
/// - With `preserve_whitespace`, outputs content unchanged
///
/// The width is an upper bound: the sorter also drops duplicates of known classes,
/// so a layout decided near a threshold can still change on the next pass.
/// A wrapped string is measured as printed on one line.
pub fn write_class_string_literal<'a>(
    string_literal: &AstNode<'_, 'a, StringLiteral<'a>>,
    ctx: ClassContext,
    f: &mut JsFormatter<'_, 'a>,
) -> usize {
    debug_assert!(
        !string_literal.value.is_empty(),
        "Empty string literals should be skipped for class handling"
    );

    let normalized_string = FormatLiteralStringToken::of_literal(string_literal, f).clean_text(f);

    let quote = normalized_string.as_bytes()[0];
    let quote = match quote {
        b'\'' => "\'",
        b'"' => "\"",
        _ => unreachable!("Unexpected quote character in string literal"),
    };

    // At least three characters: opening quote, content, closing quote
    let content = &normalized_string[1..normalized_string.len() - 1];

    // In an HTML attribute the host escapes its quote in the code's texts, never in the sorted classes it does not see:
    // a class list holding a quote stays the string it is
    if f.context().html_attribute_quote().is_some() && content.contains(['"', '\'']) {
        write!(f, normalized_string);
        return normalized_string.width();
    }

    if ctx.preserve_whitespace {
        write!(f, quote);
        let index = f.session().add_tailwind_class(content.to_string());
        f.write_element(FormatElement::tailwind_class(index));
        write!(f, quote);
        return normalized_string.width();
    }

    let trimmed = content.trim_ascii();

    // Whitespace-only → normalize to single space
    if trimmed.is_empty() {
        write!(f, quote);
        if !content.is_empty() {
            write!(f, text(" "));
        }
        write!(f, quote);
        // Quotes, and the single space the content is normalized to
        return 2 + collapsed_class_list_width(content);
    }

    let is_jsx_attribute = matches!(string_literal.parent(), AstNodes::JSXAttribute(_));

    // JSX attribute values always trim their boundary whitespace.
    let (leading_space, trailing_space) =
        kept_boundary_spaces(content, string_literal.span, string_literal.ancestors(), f);
    // Quotes, the kept boundary spaces, and the classes
    let width = 2
        + usize::from(leading_space)
        + collapsed_class_list_width(trimmed)
        + usize::from(trailing_space);

    // With `syntax_transformation`, a JSX attribute string that has to wrap
    // becomes an expression holding a template instead of wrapping in place.
    if ctx.wrap
        && is_jsx_attribute
        && f.options().wrap_class_names.as_ref().is_some_and(|opts| opts.syntax_transformation)
        && is_convertible_class_content(content)
        && !has_html_character_reference(content)
    {
        write_convertible_class_string(
            ConvertibleDelimiters::jsx_expression(quote),
            trimmed,
            ctx,
            (leading_space, trailing_space),
            f,
        );
        return width;
    }

    // A JSX attribute string may contain newlines and wraps in place;
    // elsewhere wrapping goes through the delimiter conversion.
    if ctx.wrap && !is_jsx_attribute && is_convertible_class_content(content) {
        write_convertible_class_string(
            ConvertibleDelimiters::template(quote),
            trimmed,
            ctx,
            (leading_space, trailing_space),
            f,
        );
        return width;
    }

    let content = add_class_content(f, trimmed, ctx);

    write!(f, quote);

    // Leading space
    if leading_space {
        write!(f, text(" "));
    }

    // Class content
    write_class_marker(f, content, ctx.wrap && is_jsx_attribute);

    // Trailing space
    if trailing_space {
        write!(f, text(" "));
    }
    write!(f, quote);

    width
}

/// Whether a class list keeps its leading and trailing whitespace, as one space each,
/// where it can't collapse against its surroundings (see [`can_collapse_whitespace`]).
///
/// Sorting and wrapping both trim them unless the surrounding concatenation needs the space
/// (prettier-plugin-tailwindcss).
fn kept_boundary_spaces<'a, 'b>(
    content: &str,
    span: Span,
    ancestors: impl Iterator<Item = &'b AstNodes<'b, 'a>>,
    f: &JsFormatter<'_, 'a>,
) -> (bool, bool)
where
    'a: 'b,
{
    let collapse = can_collapse_whitespace(span, ancestors, f);
    (
        content.starts_with(|c: char| c.is_ascii_whitespace()) && !collapse.start,
        content.ends_with(|c: char| c.is_ascii_whitespace()) && !collapse.end,
    )
}

/// Returns the class a string key is printed as when sorted in `ctx`,
/// if that is a single class with no boundary space kept, e.g. `p` for `" p "`.
/// - Its output is known without the sorter, so the key is printed as a plain key with it, not sent to the sorter,
///   and its quotes are decided as Prettier decides them on the plugin's output
/// - Duplicates of a known class (`"flex flex"`) also print one, but only the sorter knows them
pub fn tailwind_single_class_key<'a>(
    key: &StringLiteral<'_>,
    ctx: ClassContext,
    f: &JsFormatter<'_, 'a>,
) -> Option<&'a str> {
    if ctx.preserve_whitespace {
        return None;
    }
    let text = f.source_text().text_for(key);
    let content = &text[1..text.len() - 1];
    let mut classes = content.trim_ascii().split_ascii_whitespace();
    let class = classes.next().filter(|_| classes.next().is_none())?;
    // A key is never a `+` operand, so only a template expression context can keep a boundary space
    let (keeps_leading_space, keeps_trailing_space) =
        kept_boundary_spaces(content, key.span, std::iter::empty(), f);
    (!keeps_leading_space && !keeps_trailing_space).then_some(class)
}

/// Whether a JSX expression container holds a string literal that
/// `write_class_string_literal` writes with [`write_convertible_class_string`].
///
/// Such containers hug their braces like template literals do
/// (`` className={`...`} ``), since the wrapped form is a template.
pub fn is_wrap_convertible_string_container<'a>(
    container: &AstNode<'_, 'a, JSXExpressionContainer<'a>>,
    f: &JsFormatter<'_, 'a>,
) -> bool {
    let JSXExpression::StringLiteral(string) = &container.expression else {
        return false;
    };
    let Some(ctx) = f.context().class_context() else {
        return false;
    };
    if !ctx.wrap || ctx.preserve_whitespace {
        return false;
    }
    // The container must be a class attribute's own value: an attribute of an
    // element nested in a class call (`clsx(<div id={"a b"} />)`) never wraps.
    let AstNodes::JSXAttribute(attribute) = container.parent() else {
        return false;
    };
    if !attribute_wraps_classes(attribute, f) {
        return false;
    }
    // Decided on the string as `write_class_string_literal` prints it, quotes normalized:
    // the source's `'it\'s a b'` holds a `\`, the printed `"it's a b"` does not
    let normalized = FormatLiteralStringToken::new(
        f.source_text().text_for(string.as_ref()),
        false,
        StringLiteralParentKind::Expression,
    )
    .clean_text(f);
    let content = &normalized[1..normalized.len() - 1];
    content.bytes().any(|b| b.is_ascii_whitespace())
        && !content.trim_ascii().is_empty()
        && is_convertible_class_content(content)
}

/// Writes a template element (quasi) holding class names (sorted and/or wrapped).
///
/// Template elements need special handling because classes can "touch"
/// adjacent expressions without whitespace separation:
///
/// ```text
/// `${variant}items-center p-4`
/// //         ^^^^^^^^^^^^ "items-center" touches ${variant}, not sorted
/// //                      ^^^ "p-4" is separated by space, will be sorted
/// ```
///
/// # Content Structure
///
/// Content is split into three parts:
/// - **prefix**: Class touching previous expression (not sorted)
/// - **sortable**: Classes separated by whitespace (sorted)
/// - **suffix**: Class touching next expression (not sorted)
///
/// Based on [prettier-plugin-tailwindcss](https://github.com/tailwindlabs/prettier-plugin-tailwindcss/blob/28beb4e008b913414562addec4abb8ab261f3828/src/index.ts#L511-L566).
pub fn write_class_template_element<'a>(
    element: &AstNode<'_, 'a, TemplateElement<'a>>,
    ctx: ClassContext,
    f: &mut JsFormatter<'_, 'a>,
) {
    // Not the source text, `raw` has its line endings normalized to `\n`
    let content = element.value.raw.as_str();

    // Get quasi position from context (set when the quasi was written in template.rs)
    let is_first = ctx.is_first_quasi;
    let is_last = ctx.is_last_quasi;

    // Split into prefix/sortable/suffix.
    // Classes glued to an adjacent `${...}` expression must stay in place even when preserving whitespace;
    let (prefix, sortable, suffix) = split_template_content(content, is_first, is_last);

    // Write prefix (unsorted class touching previous expression)
    if !prefix.is_empty() {
        write!(f, text(prefix));
    }

    // Write sortable content
    if ctx.preserve_whitespace {
        // Whitespace (including whitespace-only content) round-trips through the sorter unchanged
        let index = f.session().add_tailwind_class(sortable.to_string());
        f.write_element(FormatElement::tailwind_class(index));
    } else if sortable.trim_ascii().is_empty() {
        // Whitespace-only → normalize to single space
        if !sortable.is_empty() {
            write!(f, text(" "));
        }
    } else {
        // Check if binary expression context requires preserving boundary whitespace
        let collapse = can_collapse_whitespace_template(element, is_first, is_last, f);
        let has_leading_ws = sortable.starts_with(|c: char| c.is_ascii_whitespace());
        let has_trailing_ws = sortable.ends_with(|c: char| c.is_ascii_whitespace());

        // Leading space: required if not at start of template, or if binary context requires it
        let need_leading = !is_first || !prefix.is_empty() || (has_leading_ws && !collapse.start);
        if need_leading {
            write!(f, text(" "));
        }

        // Template literals may contain literal newlines, so the sortable
        // middle section can wrap; the boundary prefix/suffix and the
        // separating spaces stay as literal text outside the marker.
        let content = add_class_content(f, sortable.trim_ascii(), ctx);
        // Trailing space: required if not at end of template, or if binary context requires it
        let need_trailing = !is_last || !suffix.is_empty() || (has_trailing_ws && !collapse.end);
        write_class_marker(f, content, ctx.wrap);

        if need_trailing {
            write!(f, text(" "));
        }
    }

    // Write suffix (unsorted class touching next expression)
    if !suffix.is_empty() {
        write!(f, text(suffix));
    }
}

/// Determines whitespace collapse rules for a template element based on binary expression context.
fn can_collapse_whitespace_template<'a>(
    element: &AstNode<'_, 'a, TemplateElement<'a>>,
    is_first: bool,
    is_last: bool,
    f: &JsFormatter<'_, 'a>,
) -> CollapseWhitespace {
    // Only first/last quasis can be affected by binary expression context
    if !is_first && !is_last {
        return CollapseWhitespace::new();
    }

    can_collapse_whitespace(element.span, element.ancestors().skip(1), f)
}

// ============================================================================
// Helper Functions
// ============================================================================

/// Splits template content into (prefix, sortable, suffix).
///
/// - **prefix**: First class if it touches previous expression (no leading whitespace)
/// - **suffix**: Last class if it touches next expression (no trailing whitespace)
/// - **sortable**: Everything in between
///
/// # Examples
///
/// ```text
/// // Input: "items-center p-4 m-2", is_first=false, is_last=true
/// // "items-center" touches prev expr → prefix
/// // "p-4 m-2" will be sorted → sortable
/// // No suffix (is_last=true)
/// Result: ("items-center", " p-4 m-2", "")
///
/// // Input: " flex p-4", is_first=true, is_last=true
/// // Leading space → no prefix
/// // Everything is sortable
/// Result: ("", " flex p-4", "")
/// ```
fn split_template_content(content: &str, is_first: bool, is_last: bool) -> (&str, &str, &str) {
    let has_leading_ws = content.starts_with(|c: char| c.is_ascii_whitespace());
    let has_trailing_ws = content.ends_with(|c: char| c.is_ascii_whitespace());

    // Determine what to ignore (not sort)
    let has_prefix = !is_first && !has_leading_ws;
    let has_suffix = !is_last && !has_trailing_ws;

    // Find split points
    let prefix_end =
        if has_prefix { content.find(|c: char| c.is_ascii_whitespace()) } else { None };
    let suffix_start = if has_suffix {
        content.rfind(|c: char| c.is_ascii_whitespace()).map(|i| i + 1)
    } else {
        None
    };

    match (prefix_end, suffix_start) {
        // Both prefix and suffix
        (Some(pe), Some(ss)) if pe < ss => (&content[..pe], &content[pe..ss], &content[ss..]),
        // Only prefix (suffix_start overlaps or doesn't exist)
        (Some(pe), _) => (&content[..pe], &content[pe..], ""),
        // Only suffix
        (None, Some(ss)) => ("", &content[..ss], &content[ss..]),
        // Neither
        (None, None) => ("", content, ""),
    }
}
