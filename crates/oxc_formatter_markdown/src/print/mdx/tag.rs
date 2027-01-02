//! An opening tag, laid out as `oxc_formatter`'s JSX printer does (`print/jsx/opening_element.rs`).
//! MDX has its own grammar for tags (`<a.b-c />`), so they cannot go through it.

use cow_utils::CowUtils;

use oxc_allocator::{ArenaVec, StringBuilder};
use oxc_formatter_core::{
    FormatElement,
    builders::{
        FormatOnce, group, hard_line_break, soft_line_break, soft_line_break_or_space,
        soft_line_indent_or_space, text, token,
    },
    spec::preferred_quote,
    write,
};
use oxc_markdown_parser::{
    Span,
    ast::{MdxExpression, MdxJsxAttribute, MdxJsxAttributeValue, MdxJsxString, MdxJsxTag},
};

use super::{
    super::MarkdownFormatter,
    js::{self, JsInMdx},
    raw::{RawLines, tag_lines, write_raw_lines},
};

/// Something in it goes over lines, so the tag stays as it is.
pub fn prints_as_written(tag: &MdxJsxTag<'_>) -> bool {
    has_multi_line_string(tag)
        || tag.attributes.iter().filter_map(expression).any(|(it, _)| it.pieces.len() > 1)
}

fn has_multi_line_string(tag: &MdxJsxTag<'_>) -> bool {
    tag.attributes.iter().any(|attribute| {
        matches!(attribute, MdxJsxAttribute::Named(attribute)
            if matches!(&attribute.value, Some(MdxJsxAttributeValue::String(string)) if string.pieces.len() > 1))
    })
}

/// A name without the whitespace that can be around its `.` and `:`.
pub fn name<'a>(parts: &[Span], f: &MarkdownFormatter<'_, 'a>) -> &'a str {
    if let [part] = parts {
        return f.context().slice(*part);
    }
    let mut out = StringBuilder::new_in(f.allocator());
    for part in parts {
        out.push_str(f.context().slice(*part));
    }
    out.into_str()
}

/// The expression of an attribute, if it has one.
fn expression<'t, 'a>(
    attribute: &'t MdxJsxAttribute<'a>,
) -> Option<(&'t MdxExpression<'a>, JsInMdx)> {
    match attribute {
        MdxJsxAttribute::Spread(expression) => Some((expression, JsInMdx::Spread)),
        MdxJsxAttribute::Named(attribute) => match &attribute.value {
            Some(MdxJsxAttributeValue::Expression(expression)) => {
                Some((expression, JsInMdx::Attribute))
            }
            _ => None,
        },
    }
}

/// A tag that prints as written: what is in it still has to be JavaScript.
pub fn raw_lines<'a>(
    tag: &MdxJsxTag<'_>,
    anchor: u32,
    f: &MarkdownFormatter<'_, 'a>,
) -> RawLines<'a> {
    for (expression, part) in tag.attributes.iter().filter_map(expression) {
        js::check(expression, part, f);
    }
    tag_lines(tag, anchor, f)
}

/// What is before an attribute's expression: `a=`, nothing for a spread.
fn head<'a>(attribute: &MdxJsxAttribute<'_>, f: &MarkdownFormatter<'_, 'a>) -> &'a str {
    match attribute {
        MdxJsxAttribute::Spread(_) => "",
        MdxJsxAttribute::Named(it) => {
            f.allocator().alloc_concat_strs_array([name(&it.name, f), "="])
        }
    }
}

fn attribute<'a>(attribute: &MdxJsxAttribute<'_>, f: &MarkdownFormatter<'_, 'a>) -> &'a str {
    let value = match attribute {
        MdxJsxAttribute::Spread(it) => return js::one_line(it, JsInMdx::Spread, f),
        MdxJsxAttribute::Named(it) => match &it.value {
            None => return name(&it.name, f),
            Some(MdxJsxAttributeValue::Expression(it)) => js::one_line(it, JsInMdx::Attribute, f),
            Some(MdxJsxAttributeValue::String(it)) => string(it, f),
        },
    };
    f.allocator().alloc_concat_strs_array([head(attribute, f), value])
}

/// In the preferred quote, unless the other one needs fewer escapes. An escape is a character reference.
fn string<'a>(string: &MdxJsxString<'_>, f: &MarkdownFormatter<'_, 'a>) -> &'a str {
    let raw = f.context().slice(string.span);
    let preferred = f.options().jsx_quote_style.as_byte();
    if raw.as_bytes()[0] == preferred && !raw[1..raw.len() - 1].contains(['"', '\'', '&']) {
        return raw;
    }
    let value = raw[1..raw.len() - 1].cow_replace("&apos;", "'");
    let value = value.cow_replace("&quot;", "\"");
    let (quote, escaped) = match preferred_quote(&value, preferred) {
        b'"' => ("\"", "&quot;"),
        _ => ("'", "&apos;"),
    };
    let value = value.cow_replace(quote, escaped);
    f.allocator().alloc_concat_strs_array([quote, &value, quote])
}

/// `<a b="c">`
pub fn one_line_tag<'a>(tag: &MdxJsxTag<'_>, f: &MarkdownFormatter<'_, 'a>) -> &'a str {
    let mut out = StringBuilder::new_in(f.allocator());
    out.push('<');
    out.push_str(name(&tag.name, f));
    for it in &tag.attributes {
        out.push(' ');
        out.push_str(attribute(it, f));
    }
    out.push_str(if tag.self_closing { " />" } else { ">" });
    out.into_str()
}

/// What is written for an attribute: this, then its value where that can go over lines.
type Attribute<'a> = (&'a str, Option<ArenaVec<'a, FormatElement<'a>>>);

/// The attributes of a tag whose values can go over lines.
/// `None`: one is over lines and stays as written, so the tag does.
fn attributes<'a>(
    tag: &MdxJsxTag<'_>,
    f: &MarkdownFormatter<'_, 'a>,
) -> Option<Vec<Attribute<'a>>> {
    if has_multi_line_string(tag) {
        return None;
    }
    let attributes = tag.attributes.iter().map(|it| {
        let Some((expression, part)) = expression(it) else {
            return Some((attribute(it, f), None));
        };
        let (head, value) = (head(it, f), js::format_lines(expression, part, f));
        if value.is_none() {
            let code = f.context().slice(expression.span);
            return (expression.pieces.len() == 1)
                .then(|| (f.allocator().alloc_concat_strs_array([head, code]) as _, None));
        }
        Some((head, value))
    });
    attributes.collect()
}

/// A tag between blocks, which starts at `anchor`.
/// `can_break`: it can go over lines.
pub fn write_opening(
    tag: &MdxJsxTag<'_>,
    anchor: u32,
    can_break: bool,
    f: &mut MarkdownFormatter<'_, '_>,
) {
    let never_breaks = match tag.attributes.as_slice() {
        [] => true,
        [it] => expression(it).is_none(),
        _ => false,
    };
    // One over lines that cannot break has a blank line before it (`double_gap`), so it can
    if !can_break || never_breaks && !prints_as_written(tag) {
        write!(f, text(one_line_tag(tag, f)));
    } else if let Some(attributes) = attributes(tag, f) {
        write_tag(tag, attributes, f);
    } else {
        write_raw_lines(raw_lines(tag, anchor, f), f);
    }
}

fn write_tag<'a>(
    tag: &MdxJsxTag<'_>,
    attributes: Vec<Attribute<'a>>,
    f: &mut MarkdownFormatter<'_, 'a>,
) {
    let attributes = FormatOnce::new(|f: &mut MarkdownFormatter<'_, 'a>| {
        for (i, (head, value)) in attributes.into_iter().enumerate() {
            if i > 0 {
                if f.options().single_attribute_per_line {
                    write!(f, hard_line_break());
                } else {
                    write!(f, soft_line_break_or_space());
                }
            }
            write!(f, text(head));
            if let Some(value) = value {
                f.write_elements(value);
            }
        }
    });
    write!(
        f,
        group(&FormatOnce::new(|f: &mut MarkdownFormatter<'_, 'a>| {
            write!(
                f,
                [token("<"), text(name(&tag.name, f)), soft_line_indent_or_space(&attributes)]
            );
            if tag.self_closing {
                write!(f, [soft_line_break_or_space(), token("/>")]);
            } else if f.options().bracket_same_line {
                write!(f, token(">"));
            } else {
                write!(f, [soft_line_break(), token(">")]);
            }
        }))
    );
}
