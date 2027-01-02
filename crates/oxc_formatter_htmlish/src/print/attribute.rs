//! Attributes: the list in the start tag (line breaks, `prettier-ignore-attribute`),
//! each one's name as written, then the value, which a few attributes get re-printed by their own grammar.

use std::any::Any;

use oxc_allocator::Allocator;
use oxc_formatter_core::{
    FormatElement,
    builders::{
        expand_parent, hard_line_break, indent, soft_line_break, soft_line_break_or_space, space,
        text,
    },
    spec::is_suppression_marker,
    write,
};
use oxc_htmlish_parser::{
    Span,
    ast::{Attribute, AttributeKind, ElementKind, NodeId, NodeKind, Quote, StartTagComment},
};

use super::{
    HtmlishFormatter, angular, astro,
    embed::{
        CssInHtmlStyleAttribute, JsInHtmlEventHandler, is_event_handler, write_attribute_value,
    },
    format_with,
    quote::{
        escape_quote, laid_out_quote, plain_quote, prefers_single_quote, quote_str, unescaped,
        write_quoted_value,
    },
    svelte,
    tag::opening_end_borrowed,
    value_lists::{parse_srcset, write_permissions_policy, write_srcset},
    vue,
};
use crate::tree::{Tree, collapse_whitespace};

/// `<!-- prettier-ignore-attribute -->` right before the element: the attribute names it lists (all when none),
/// which print as written.
fn ignored_attributes<'a>(t: &Tree<'a>, id: NodeId) -> Option<&'a str> {
    let NodeKind::Comment(comment) = t.kind(t[id].prev?) else { return None };
    if comment.bogus {
        return None;
    }
    let content = comment.content.slice(t.source()).trim_ascii();
    let (marker, names) =
        content.split_once(|c: char| c.is_ascii_whitespace()).unwrap_or((content, ""));
    marker.strip_suffix("-attribute").is_some_and(is_suppression_marker).then_some(names)
}

/// Whether element `id`'s attribute of a name prints as written ([`ignored_attributes`]).
pub fn ignored_attribute<'a>(t: &'a Tree<'a>, id: NodeId) -> impl Fn(&str) -> bool + 'a {
    let ignored = ignored_attributes(t, id);
    move |name| {
        ignored.is_some_and(|names| {
            names.is_empty() || names.split_ascii_whitespace().any(|n| t.attribute_is(name, n))
        })
    }
}

pub fn write_attributes<'a>(t: &'a Tree<'a>, id: NodeId, f: &mut HtmlishFormatter<'_, 'a>) {
    let item = &t[id];
    let Some(el) = t.element(id) else { return };
    // `<br />`
    let slash = el.self_closing || el.void;
    if el.attributes.is_empty() {
        if slash {
            write!(f, space());
        }
        return;
    }
    let (single_attribute_per_line, bracket_same_line) =
        (f.options().single_attribute_per_line, f.options().bracket_same_line);

    let force_not_to_break = match el.attributes.as_slice() {
        [only] => {
            (t.tag(id) == "script"
                && t.attribute_is(only.name.slice(t.source()), "src")
                && item.first_child.is_none())
                // Astro's `jsx`: a tag JS cannot lay out (a hole's, `<pre class="…">`) breaks as JSX's,
                // not with one string attribute of one line
                || (t.rules().jsx_template
                    && only.value.is_some_and(|value| {
                        matches!(value.quote, Quote::Double | Quote::Single)
                            && t.line_breaks(value.span.start, value.span.end) == 0
                    }))
        }
        _ => false,
    };
    // Not on a Vue block's own lines
    let per_line = single_attribute_per_line && el.attributes.len() > 1 && !t.is_sfc_block(id);
    let is_ignored = ignored_attribute(t, id);

    write!(
        f,
        indent(&format_with(|f| {
            if force_not_to_break {
                write!(f, space());
            } else {
                write!(f, soft_line_break_or_space());
            }
            let mut prev_end = None;
            for attribute in &el.attributes {
                if let Some(prev_end) = prev_end {
                    // A `//` comment stays on the line of the attribute it follows
                    // (DIVERGENCES.md#angular-start-tag-line-comment-placement)
                    if is_line_comment(attribute)
                        && t.line_breaks(prev_end, attribute.name.start) == 0
                    {
                        write!(f, space());
                    } else if per_line {
                        write!(f, hard_line_break());
                    } else {
                        write!(f, soft_line_break_or_space());
                    }
                }
                let name = attribute.name.slice(t.source());
                if is_ignored(name) {
                    write!(f, text(attribute.span().slice(t.source())));
                } else {
                    write_attribute(t, id, attribute, f);
                }
                if is_line_comment(attribute) {
                    write!(f, expand_parent());
                }
                prev_end = Some(attribute.span().end);
            }
        }))
    );

    // Nothing follows a `//` comment on its line, the tag's end neither (DIVERGENCES.md#angular-start-tag-line-comment-end)
    let hug_end = (opening_end_borrowed(t, id)
        || (item.self_closing && t[t.parent(id)].borrows.last_child_closing_end)
        || force_not_to_break
        || bracket_same_line)
        && !el.attributes.last().is_some_and(|last| is_line_comment(last));
    if hug_end {
        if slash {
            write!(f, space());
        }
    } else if slash {
        write!(f, soft_line_break_or_space());
    } else {
        write!(f, soft_line_break());
    }
}

/// A start-tag comment `//` (Angular's, Astro's, Svelte's), which runs to the line's end.
pub(super) fn is_line_comment(attribute: &Attribute<'_>) -> bool {
    matches!(attribute.kind, AttributeKind::StartTagComment(StartTagComment::Line))
}

/// How [`write_attribute`] formats a value: in its language or by a rule of its own
/// (not `class`, whose names it only collapses: [`class_names`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum ValueRule {
    Style,
    Handler,
    Srcset,
    Allow,
}

/// The rule for attribute `name` of `element`, `None` for a value printed as written.
fn value_rule(t: &Tree<'_>, element: NodeId, name: &str) -> Option<ValueRule> {
    let is = |known| t.attribute_is(name, known);
    if is("style") {
        Some(ValueRule::Style)
    } else if is_event_handler(name) {
        Some(ValueRule::Handler)
    } else if is("srcset") && matches!(t.tag(element), "img" | "source") {
        Some(ValueRule::Srcset)
    } else if is("allow") && t.tag(element) == "iframe" {
        Some(ValueRule::Allow)
    } else {
        None
    }
}

/// An attribute of `element`, named `name`, whose value [`write_attribute`] formats ([`ValueRule`]).
pub(super) fn formats_value(t: &Tree<'_>, element: NodeId, name: &str) -> bool {
    value_rule(t, element, name).is_some()
}

/// A class list's names one space apart, split at ASCII whitespace only (DIVERGENCES.md#class-ascii-whitespace);
/// `None` for one that collapses to nothing, which prints as written.
pub(super) fn class_names<'a>(allocator: &'a Allocator, value: &'a str) -> Option<&'a str> {
    (!value.trim_ascii().is_empty()).then(|| collapse_whitespace(allocator, value))
}

pub(super) fn write_attribute<'a>(
    t: &'a Tree<'a>,
    element: NodeId,
    attribute: &'a Attribute<'a>,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    let source = t.source();
    let name = attribute.name.slice(source);
    let is = |known| t.attribute_is(name, known);
    let printed_name = t.attribute_name(element, name);
    if astro::write_attribute(t, element, attribute, f)
        || svelte::write_attribute(t, element, attribute, f)
    {
        return;
    }
    // A component's prop (Astro's and Svelte's, an Astro custom element's), a string its compiler passes on (`prop_value`)
    // (Astro's reads its escapes, no character reference), in the preferred quote but one it holds (`write_quoted_value`'s rule, unescaped);
    // its Tailwind classes sorted as an element's
    if t.element_kind(element).renders_component() {
        let Some(value) = attribute
            .value
            .map(|value| prop_value(t, element, name, value.span.slice(source), f.allocator()))
            .filter(|value| !(value.contains('"') && value.contains('\'')))
        else {
            write!(f, text(attribute.span().slice(source)));
            return;
        };
        let quote = quote_str(plain_quote(value, f));
        write!(f, [text(name), "="]);
        if !(prop_sorts_classes(t, name, value) && write_tailwind_classes(value, quote, f)) {
            write!(f, [text(quote), text(value), text(quote)]);
        }
        return;
    }
    let Some(value) = attribute.value else {
        write!(f, text(printed_name));
        return;
    };
    let embedded_in = f.context().embedded_in();
    // `name=` as written is one text: the name and `=` print alike whatever prints the value
    if embedded_in.is_none()
        && printed_name == name
        && source.as_bytes().get(attribute.name.end as usize) == Some(&b'=')
    {
        write!(f, text(Span::new(attribute.name.start, attribute.name.end + 1).slice(source)));
    } else {
        write!(f, [text(printed_name), "="]);
    }
    let quoted = value.quote != Quote::None;
    // A `"`-quoted value with its quotes, one text where what prints is the value as written
    let as_written = (value.quote == Quote::Double && embedded_in.is_none())
        .then(|| Span::new(value.span.start - 1, value.span.end + 1).slice(source));
    let value = value.span.slice(source);
    let written = |printed: &str| as_written.filter(|_| printed == value);

    if !quoted && embedded_in.is_some_and(|e| e.is_placeholder(value)) {
        write!(f, text(value));
        return;
    }
    let raw = unescaped(value, f);
    // A dialect's value of code prints as written where it does not format (as Prettier prints Vue's and Angular's)
    let formatted = vue::write_value(t, element, attribute, raw, f)
        .or_else(|| svelte::write_value(t, element, name, raw, f))
        .or_else(|| angular::write_value(t, element, attribute, raw, f));
    if let Some(formatted) = formatted {
        if !formatted {
            write_quoted_value(raw, written(raw), f);
        }
        return;
    }
    let class = is("class");
    // A placeholder would hide in the sorted class list, out of the parent's reach
    let tailwind = t.tailwind().is_some_and(|tailwind| class || tailwind.holds(name))
        && !embedded_in.is_some_and(|e| e.has_placeholder(value));
    if tailwind && write_tailwind_classes(raw, quote_str(laid_out_quote(raw, f)), f) {
        return;
    }
    // `{{` may be a template's interpolation: those values print as written.
    // Prettier formats the values below only in a document of its own.
    let reformat = embedded_in.is_none() && !value.contains("{{");
    // Out here to outlive the `&dyn Any` below
    let handler = JsInHtmlEventHandler { single_quoted: prefers_single_quote(f) };
    let rule = value_rule(t, element, name);
    let embedded = match rule {
        _ if !reformat || !t.rules().formats_style_and_handler_values => None,
        Some(ValueRule::Style) => Some(("css", &CssInHtmlStyleAttribute as &dyn Any)),
        Some(ValueRule::Handler) => Some(("js", &handler as &dyn Any)),
        _ => None,
    };
    if let Some((language, parent_context)) = embedded
        && write_attribute_value(language, parent_context, raw, f)
    {
        return;
    }
    // A class list that collapses to nothing prints as written;
    // the names are split at ASCII whitespace only (DIVERGENCES.md#class-ascii-whitespace).
    if class
        && reformat
        && let Some(names) = class_names(f.allocator(), raw)
    {
        let quote = laid_out_quote(names, f);
        if let Some(written) = written(names).filter(|_| quote == b'"') {
            write!(f, text(written));
        } else {
            let quoted = quote_str(quote);
            write!(f, [text(quoted), text(escape_quote(names, quote, f)), text(quoted)]);
        }
    } else if rule == Some(ValueRule::Srcset)
        && let Some(candidates) = parse_srcset(raw, f.allocator())
    {
        write_srcset(&candidates, laid_out_quote(raw, f), f);
    } else if rule == Some(ValueRule::Allow) && reformat {
        write_permissions_policy(raw, f);
    } else {
        write_quoted_value(raw, written(raw), f);
    }
}

/// Prop `name`'s value `value` as it prints: as written, but an Astro custom element's `class` collapsed as an element's
/// (DIVERGENCES.md#astro-component-prop-as-written); not one holding a `\\`, a JS escape the collapse could break (`a\\⏎b`).
pub(super) fn prop_value<'a>(
    t: &Tree<'_>,
    element: NodeId,
    name: &str,
    value: &'a str,
    allocator: &'a Allocator,
) -> &'a str {
    if name == "class"
        && t.element_kind(element) == ElementKind::AstroCustomElement
        && !value.contains('\\')
    {
        class_names(allocator, value).unwrap_or(value)
    } else {
        value
    }
}

/// Component prop `name`'s value sorts its Tailwind classes: not one holding a `\\`, an escape the sort could move
/// (as JS does for the props it prints in Astro's `jsx`, `JsxMarkup::js_string_attributes`).
fn prop_sorts_classes(t: &Tree<'_>, name: &str, value: &str) -> bool {
    t.tailwind().is_some_and(|tailwind| tailwind.holds(name)) && !value.contains('\\')
}

/// A class list for the session's Tailwind sorter, in `quote`, which collapses its whitespace but under `preserveWhitespace`
/// (apps/oxfmt/DIVERGENCES.md#tailwind-preserve-whitespace-class).
/// Writes nothing and returns `false` for a value the sorter leaves alone (`{{`, whitespace only),
/// or one holding `quote`.
fn write_tailwind_classes<'a>(
    value: &'a str,
    quote: &'static str,
    f: &mut HtmlishFormatter<'_, 'a>,
) -> bool {
    if value.contains(quote) || !sorts_classes(value) {
        return false;
    }
    let index = f.session().add_tailwind_class(value.to_string());
    write!(f, text(quote));
    f.write_element(FormatElement::tailwind_class(index));
    write!(f, text(quote));
    // The sorted classes are no text here: a line break the sorter keeps breaks the tag as one in a value does
    if f.options().sort_tailwindcss.as_ref().is_some_and(|tw| tw.preserve_whitespace)
        && value.contains('\n')
    {
        write!(f, expand_parent());
    }
    true
}

/// The session's Tailwind sorter sorts `value`, as prettier-plugin-tailwindcss's `sortClasses` does: not one holding `{{` or whitespace only.
pub(super) fn sorts_classes(value: &str) -> bool {
    !value.contains("{{") && !value.trim_ascii().is_empty()
}
