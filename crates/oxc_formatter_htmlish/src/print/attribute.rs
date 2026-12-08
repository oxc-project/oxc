//! Attributes: the list in the start tag (line breaks, `prettier-ignore-attribute`),
//! each one's name as written, then the value, which a few attributes get re-printed by their own grammar.

use std::{any::Any, borrow::Cow};

use cow_utils::CowUtils;
use rustc_hash::FxHashSet;

use oxc_allocator::{Allocator, StringBuilder};
use oxc_formatter_core::{
    FormatElement, arena_cow_str,
    builders::{
        expand_parent, hard_line_break, if_group_breaks, if_group_fits_on_line, indent,
        soft_block_indent, soft_line_break, soft_line_break_or_space, space, text,
    },
    spec::is_suppression_marker,
    write,
};
use oxc_htmlish_parser::{
    Span,
    ast::{AngularAttribute, Attribute, AttributeKind, NodeId, NodeKind, Quote, StartTagComment},
};

use super::{
    HtmlishFormatter, angular,
    embed::{
        CssInHtmlStyleAttribute, JsInHtmlEventHandler, is_event_handler, write_attribute_value,
        write_quoted,
    },
    format_with,
    tag::opening_end_borrowed,
    vue,
};
use crate::{
    rules::TemplateExpressions,
    tree::{Tree, collapse_whitespace},
};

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

    let force_not_to_break = t.tag(id) == "script"
        && matches!(el.attributes.as_slice(), [only] if t.attribute_is(only.name.slice(t.source()), "src"))
        && item.first_child.is_none();
    // Not on a Vue block's own lines
    let per_line = single_attribute_per_line && el.attributes.len() > 1 && !t.is_sfc_block(id);
    let ignored = ignored_attributes(t, id);
    let is_ignored = |name: &str| {
        ignored.is_some_and(|names| {
            names.is_empty() || names.split_ascii_whitespace().any(|n| t.attribute_is(name, n))
        })
    };

    let sorted = f
        .options()
        .sort_attributes
        .as_ref()
        .filter(|_| {
            el.attributes.len() > 1
                && ignored.is_none()
                && t.rules().template_expressions != TemplateExpressions::Angular
        })
        .and_then(|options| {
            let mut names = FxHashSet::default();
            let mut attributes = Vec::with_capacity(el.attributes.len());
            for attribute in &el.attributes {
                let name = t.attribute_name(id, attribute.name.slice(t.source()));
                let mut key = if t.rules().vue_sfc {
                    // Distinct source names can resolve to the same declared component prop.
                    vue::prop_name(name)
                } else {
                    Cow::Borrowed(name)
                };
                if t.rules().names_ignore_case && key.bytes().any(|byte| byte.is_ascii_uppercase())
                {
                    key.to_mut().make_ascii_lowercase();
                }
                if !names.insert(key) {
                    return None;
                }
                let name = if t.rules().names_ignore_case {
                    name.cow_to_ascii_lowercase()
                } else {
                    Cow::Borrowed(name)
                };
                attributes.push((options.group_index(&name), name, attribute));
            }
            for chunk in attributes.split_mut(|(_, _, attribute)| {
                // A directive can evaluate JS, generate props also written by another
                // attribute, or run lifecycle hooks. Keep it in place, and never move
                // another attribute across it: even a simple binding can read a getter.
                (t.rules().vue_sfc && matches!(attribute.kind, AttributeKind::Vue(_)))
                    || f.context().embedded_in().is_some_and(|embedded| {
                        // Match against the source: sort keys may have folded the marker's case.
                        embedded.has_placeholder(attribute.name.slice(t.source()))
                            || attribute.value.is_some_and(|value| {
                                embedded.has_placeholder(value.span.slice(t.source()))
                            })
                    })
            }) {
                chunk.sort_by(|(a_group, a_name, _), (b_group, b_name, _)| {
                    a_group.cmp(b_group).then_with(|| {
                        let order = a_name.cmp(b_name);
                        if options.descending { order.reverse() } else { order }
                    })
                });
            }
            Some(attributes)
        });

    write!(
        f,
        indent(&format_with(|f| {
            if force_not_to_break {
                write!(f, space());
            } else {
                write!(f, soft_line_break_or_space());
            }
            let mut prev_end = None;
            for (i, attribute) in el.attributes.iter().enumerate() {
                let attribute = sorted.as_ref().map_or(attribute, |attributes| attributes[i].2);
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

/// A start-tag comment `//` (Angular), which runs to the line's end.
fn is_line_comment(attribute: &Attribute<'_>) -> bool {
    matches!(attribute.kind, AttributeKind::StartTagComment(StartTagComment::Line))
}

fn write_attribute<'a>(
    t: &'a Tree<'a>,
    element: NodeId,
    attribute: &'a Attribute<'a>,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    let source = t.source();
    let name = attribute.name.slice(source);
    let is = |known| t.attribute_is(name, known);
    let printed_name = t.attribute_name(element, name);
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
    // A Vue attribute whose value is JS prints as written where it does not format (as Prettier does)
    if t.rules().template_expressions == TemplateExpressions::Vue
        && let Some(kind) = vue::value_kind(t, element, attribute)
    {
        if !vue::write_attribute_value(t, kind, raw, f) {
            write_quoted_value(raw, written(raw), f);
        }
        return;
    }
    // An Angular binding's or action's value prints as written where it does not format (as Prettier does)
    let formatted = match &attribute.kind {
        // No code, which a binding reads alike however much whitespace (an action reports it)
        AttributeKind::Angular(AngularAttribute::Property(..) | AngularAttribute::TwoWay(..))
            if raw.trim_ascii().is_empty() =>
        {
            write!(f, "\"\"");
            Some(true)
        }
        AttributeKind::Angular(kind @ AngularAttribute::Property(expression, _)) => {
            let tailwind = t
                .tailwind()
                .is_some_and(|tailwind| tailwind.binds(kind.target(attribute.name).slice(source)));
            Some(angular::write_binding(expression.as_deref(), raw, tailwind, f))
        }
        // A two-way binding's value reads as a property binding's
        AttributeKind::Angular(AngularAttribute::TwoWay(expression, _)) => {
            Some(angular::write_binding(expression.as_deref(), raw, false, f))
        }
        AttributeKind::Angular(AngularAttribute::Event(action, _)) => {
            Some(angular::write_action(action.as_deref(), f))
        }
        AttributeKind::Angular(AngularAttribute::Template(bindings)) => Some(
            angular::write_template_bindings(bindings.as_deref().map(|b| b.as_slice()), raw, f),
        ),
        AttributeKind::Angular(AngularAttribute::Interpolation(interpolations)) => Some(
            !t.keeps_angular_value(element, attribute)
                && angular::write_value_interpolations(attribute, interpolations, f),
        ),
        _ => None,
    };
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
    if tailwind && write_tailwind_classes(raw, class && embedded_in.is_none(), f) {
        return;
    }
    // `{{` may be a template's interpolation: those values print as written.
    // Prettier formats the values below only in a document of its own.
    let reformat = embedded_in.is_none() && !value.contains("{{");
    let embedded = if !reformat {
        None
    } else if is("style") {
        Some(("css", &CssInHtmlStyleAttribute as &dyn Any))
    } else if is_event_handler(name) {
        Some(("js", &JsInHtmlEventHandler as &dyn Any))
    } else {
        None
    };
    if let Some((language, parent_context)) = embedded
        && write_attribute_value(language, parent_context, raw, f)
    {
        return;
    }
    let tag = t.tag(element);
    // A class list that collapses to nothing prints as written;
    // the names are split at ASCII whitespace only (DIVERGENCES.md#class-ascii-whitespace).
    if class && reformat && !value.trim_ascii().is_empty() {
        let names = collapse_whitespace(f.allocator(), raw);
        if let Some(written) = written(names) {
            write!(f, text(written));
        } else {
            write!(f, ["\"", text(quoted_piece(names, f)), "\""]);
        }
    } else if is("srcset")
        && matches!(tag, "img" | "source")
        && let Some(candidates) = parse_srcset(raw, f.allocator())
    {
        write_srcset(&candidates, f);
    } else if is("allow") && tag == "iframe" && reformat {
        write_permissions_policy(raw, f);
    } else {
        write_quoted_value(raw, written(raw), f);
    }
}

/// A class list (unescaped) for the session's Tailwind sorter, which collapses its whitespace unless told to preserve it;
/// `class` collapses it anyway when printed on its own (`collapse`).
/// Returns `false` for a value the sorter leaves alone (`{{`, whitespace only),
/// or holding a `"`, whose quote is chosen by content.
fn write_tailwind_classes<'a>(
    value: &'a str,
    collapse: bool,
    f: &mut HtmlishFormatter<'_, 'a>,
) -> bool {
    if value.contains('"') || value.contains("{{") || value.trim_ascii().is_empty() {
        return false;
    }
    let classes = if collapse { collapse_whitespace(f.allocator(), value) } else { value };
    let index = f.session().add_tailwind_class(classes.to_string());
    write!(f, "\"");
    f.write_element(FormatElement::TailwindClass(index));
    write!(f, "\"");
    true
}

/// A quoted attribute value, its quote entities read back (`raw`), so the choice does not depend on how the source quoted:
/// `"` unless the value holds more `"` than `'`, the chosen quote escaped;
/// `written`, the value with its quotes as written, when it prints so.
fn write_quoted_value<'a>(
    raw: &'a str,
    written: Option<&'a str>,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    if let Some(written) = written {
        write!(f, text(written));
        return;
    }
    let doubles = raw.bytes().filter(|&b| b == b'"').count();
    let singles = raw.bytes().filter(|&b| b == b'\'').count();
    // A `char` pattern: a 1-char `&str` would build a substring searcher per call
    let (quote, pattern, escaped) =
        if doubles > singles { ("'", '\'', "&apos;") } else { ("\"", '"', "&quot;") };
    // The chosen quote is the rarer one, so most values have none to escape
    let printed = if doubles.min(singles) == 0 {
        raw
    } else {
        arena_cow_str(&raw.cow_replace(pattern, escaped), f)
    };
    write!(f, [text(quote), text(printed), text(quote)]);
}

/// `&apos;` and `&quot;` read back.
pub(super) fn unescaped<'a>(value: &'a str, f: &HtmlishFormatter<'_, 'a>) -> &'a str {
    if !value.contains('&') {
        return value;
    }
    let apos = value.cow_replace("&apos;", "'");
    match apos.cow_replace("&quot;", "\"") {
        Cow::Borrowed(_) => arena_cow_str(&apos, f),
        Cow::Owned(both) => f.allocator().alloc_str(&both),
    }
}

/// `"` re-escaped for a value printed in `"`.
pub(super) fn quoted_piece<'a>(piece: &'a str, f: &HtmlishFormatter<'_, 'a>) -> &'a str {
    arena_cow_str(&piece.cow_replace('"', "&quot;"), f)
}

struct Candidate<'a> {
    url: &'a str,
    /// The descriptor's number as printed, and its unit (`w` / `h` / `x`).
    descriptor: Option<(&'a str, &'a str)>,
}

/// One candidate per line when long, descriptors aligned on their decimal point.
fn write_srcset<'a>(candidates: &[Candidate<'a>], f: &mut HtmlishFormatter<'_, 'a>) {
    let max_url = candidates.iter().map(|c| c.url.len()).max().unwrap_or(0);
    let left = |number: &str| number.find('.').unwrap_or(number.len());
    let max_left = candidates.iter().filter_map(|c| c.descriptor.map(|d| left(d.0))).max();
    let max_left = max_left.unwrap_or(0);
    let mut padding = StringBuilder::new_in(f.allocator());
    padding.push_ascii_byte_repeat(b' ', max_url + 1 + max_left);
    let padding = padding.into_str();
    write_quoted(
        &soft_block_indent(&format_with(|f| {
            for (i, c) in candidates.iter().enumerate() {
                if i > 0 {
                    write!(f, [",", soft_line_break_or_space()]);
                }
                let url = quoted_piece(c.url, f);
                write!(f, text(url));
                if let Some((number, unit)) = c.descriptor {
                    let padding = &padding[..max_url - c.url.len() + 1 + max_left - left(number)];
                    write!(
                        f,
                        [
                            if_group_breaks(&text(padding)),
                            if_group_fits_on_line(&space()),
                            text(number),
                            text(unit)
                        ]
                    );
                }
            }
        })),
        f,
    );
}

/// `@prettier/parse-srcset`: `None` for what it rejects (a bad descriptor, or no candidate),
/// and for mixed descriptor kinds, which Prettier does not print either.
fn parse_srcset<'a>(input: &'a str, allocator: &'a Allocator) -> Option<Vec<Candidate<'a>>> {
    let is_ws = |c: char| c.is_ascii_whitespace();
    let mut candidates = vec![];
    let mut kind = None;
    let mut rest = input;
    loop {
        rest = rest.trim_start_matches(|c| is_ws(c) || c == ',');
        if rest.is_empty() {
            break;
        }
        let url_end = rest.find(is_ws).unwrap_or(rest.len());
        let mut url = &rest[..url_end];
        rest = &rest[url_end..];
        let descriptors = if url.ends_with(',') {
            url = url.trim_end_matches(',');
            ""
        } else {
            // Descriptors up to the next `,` outside parentheses
            rest = rest.trim_ascii_start();
            let mut depth = 0;
            let mut end = rest.len();
            for (i, c) in rest.char_indices() {
                match c {
                    '(' => depth += 1,
                    ')' if depth > 0 => depth -= 1,
                    ',' if depth == 0 => {
                        end = i;
                        break;
                    }
                    _ => {}
                }
            }
            let descriptors = &rest[..end];
            rest = rest.get(end + 1..).unwrap_or("");
            descriptors
        };
        let mut descriptor = None;
        for d in descriptors.split_ascii_whitespace() {
            let unit = d.chars().last()?;
            let (value, unit_str) = d.split_at(d.len() - unit.len_utf8());
            let parsed = match unit {
                'w' | 'h' if value.bytes().all(|b| b.is_ascii_digit()) => {
                    value.parse::<f64>().ok().filter(|&v| v > 0.0)
                }
                // A zero density is kept (DIVERGENCES.md#srcset-zero-density)
                'x' if is_floating_point(value) => value.parse::<f64>().ok().filter(|&v| v >= 0.0),
                _ => None,
            }?;
            // One descriptor per candidate and one kind per list:
            // a second is an error to Prettier or a mix it rejects.
            if descriptor.is_some() || kind.is_some_and(|kind| kind != unit) {
                return None;
            }
            kind = Some(unit);
            descriptor =
                Some((allocator.alloc_str(zmij_ecma::Buffer::new().format(parsed)), unit_str));
        }
        candidates.push(Candidate { url, descriptor });
    }
    (!candidates.is_empty()).then_some(candidates)
}

/// `/^-?(?:[0-9]+|[0-9]*\.[0-9]+)(?:[eE][+-]?[0-9]+)?$/`
fn is_floating_point(value: &str) -> bool {
    let value = value.strip_prefix('-').unwrap_or(value);
    let (mantissa, exponent) = match value.find(['e', 'E']) {
        Some(i) => (&value[..i], Some(&value[i + 1..])),
        None => (value, None),
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let mantissa_ok = match mantissa.split_once('.') {
        Some((int, frac)) => (int.is_empty() || digits(int)) && digits(frac),
        None => digits(mantissa),
    };
    let exponent_ok = exponent.is_none_or(|e| digits(e.strip_prefix(['+', '-']).unwrap_or(e)));
    mantissa_ok && exponent_ok
}

/// `allow` (permissions policy): one directive per line when long, `;` between them.
fn write_permissions_policy<'a>(value: &'a str, f: &mut HtmlishFormatter<'_, 'a>) {
    let directives: Vec<&'a str> = value
        .split(';')
        .map(|token| collapse_whitespace(f.allocator(), token))
        .filter(|directive| !directive.is_empty())
        .map(|directive| quoted_piece(directive, f))
        .collect();
    if directives.is_empty() {
        write!(f, "\"\"");
        return;
    }
    write_quoted(
        &soft_block_indent(&format_with(|f| {
            for (i, directive) in directives.iter().enumerate() {
                write!(f, text(directive));
                if i + 1 == directives.len() {
                    write!(f, if_group_breaks(&text(";")));
                } else {
                    write!(f, [";", soft_line_break_or_space()]);
                }
            }
        })),
        f,
    );
}
