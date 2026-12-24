//! An opening tag, laid out as `oxc_formatter`'s JSX printer does (`print/jsx/opening_element.rs`).
//! MDX has its own grammar for tags (`<a.b-c />`), so they cannot go through it.

use cow_utils::CowUtils;

use oxc_allocator::StringBuilder;
use oxc_formatter_core::{
    builders::{
        group, hard_line_break, soft_line_break, soft_line_break_or_space,
        soft_line_indent_or_space, text, token,
    },
    spec::preferred_quote,
    write,
};
use oxc_markdown_parser::{
    Span,
    ast::{MdxJsxAttribute, MdxJsxAttributeValue, MdxJsxString, MdxJsxTag},
};

use super::super::{MarkdownFormatter, format_with};

/// Something in it goes over lines, so the tag stays as it is.
pub fn prints_as_written(tag: &MdxJsxTag<'_>) -> bool {
    tag.attributes.iter().any(|attribute| match attribute {
        MdxJsxAttribute::Spread(expression) => expression.pieces.len() > 1,
        MdxJsxAttribute::Named(attribute) => match &attribute.value {
            Some(MdxJsxAttributeValue::Expression(expression)) => expression.pieces.len() > 1,
            Some(MdxJsxAttributeValue::String(string)) => string.pieces.len() > 1,
            None => false,
        },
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

fn attribute<'a>(attribute: &MdxJsxAttribute<'_>, f: &MarkdownFormatter<'_, 'a>) -> &'a str {
    let attribute = match attribute {
        MdxJsxAttribute::Spread(expression) => return f.context().slice(expression.span),
        MdxJsxAttribute::Named(attribute) => attribute,
    };
    let name = name(&attribute.name, f);
    let value = match &attribute.value {
        None => return name,
        Some(MdxJsxAttributeValue::Expression(expression)) => f.context().slice(expression.span),
        Some(MdxJsxAttributeValue::String(value)) => string(value, f),
    };
    f.allocator().alloc_concat_strs_array([name, "=", value])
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

pub fn write_tag<'a>(tag: &MdxJsxTag<'a>, f: &mut MarkdownFormatter<'_, 'a>) {
    // Neither ever breaks
    let single_string = matches!(tag.attributes.as_slice(), [MdxJsxAttribute::Named(attribute)]
        if matches!(attribute.value, Some(MdxJsxAttributeValue::String(_))));
    if tag.attributes.is_empty() || single_string {
        write!(f, text(one_line_tag(tag, f)));
        return;
    }
    let attributes = format_with(|f| {
        for (i, it) in tag.attributes.iter().enumerate() {
            if i > 0 {
                if f.options().single_attribute_per_line {
                    write!(f, hard_line_break());
                } else {
                    write!(f, soft_line_break_or_space());
                }
            }
            write!(f, text(attribute(it, f)));
        }
    });
    write!(
        f,
        group(&format_with(|f| {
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
