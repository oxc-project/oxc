//! In text: tags and expressions, glued so that no line has nothing but them
//! (it would be a block of its own), and what else a line can become in MDX.

use oxc_markdown_parser::{
    ast::{Inline, MdxExpression, MdxJsxElement, MdxJsxTag},
    unicode,
};

use crate::options::ProseWrap;

use super::{
    super::{
        HTML_WHITESPACE, Mark, MarkdownFormatter, escape,
        inline::{InlineParent, collect_inlines},
        parts::Parts,
        text::NextWord,
    },
    js::{self, JsInMdx},
    raw::{RawLine, RawLines},
    source::{line_content_start, line_start},
    tag::{self, name, one_line_tag, prints_as_written},
};

pub fn collect_element<'a>(
    element: &'a MdxJsxElement<'a, Inline<'a>>,
    parts: &mut Parts<'a>,
    f: &mut MarkdownFormatter<'_, 'a>,
) {
    push_tag(parts, |parts| {
        if prints_as_written(&element.opening) {
            let anchor = line_content_start(element.span.start, f);
            push_raw_lines(tag::raw_lines(&element.opening, anchor, f), parts);
        } else {
            parts.push_str(one_line_tag(&element.opening, f));
        }
    });
    if element.opening.self_closing {
        return;
    }
    let inner = InlineParent { element: true, ..InlineParent::default() };
    collect_inlines(&element.children, inner, parts, f);
    push_tag(parts, |parts| {
        parts.push_str("</");
        parts.push_str(name(&element.opening.name, f));
        parts.push_str(">");
    });
}

pub fn collect_expression<'a>(
    expression: &MdxExpression<'_>,
    parts: &mut Parts<'a>,
    f: &MarkdownFormatter<'_, 'a>,
) {
    push_tag(parts, |parts| {
        if expression.pieces.len() == 1 {
            parts.push_str(js::one_line(expression, JsInMdx::Child, f));
        } else {
            let anchor = line_content_start(expression.span.start, f);
            push_raw_lines(js::raw_lines(expression, anchor, f), parts);
        }
    });
}

/// A tag or an expression: opaque, and no word of its line.
fn push_tag<'a>(parts: &mut Parts<'a>, push: impl FnOnce(&mut Parts<'a>)) {
    let (start, line_has_word) = (parts.len(), parts.line_has_word);
    push(parts);
    parts.line_has_word = line_has_word;
    parts.mark(Mark::Opaque { start, end: parts.len() });
}

fn push_raw_lines<'a>((first, rest): RawLines<'a>, parts: &mut Parts<'a>) {
    parts.push_str(first);
    for RawLine { moves, indent, line } in rest {
        parts.push_line_break(moves);
        parts.push_str(indent);
        parts.push_str(line);
    }
}

/// Whether a tag or expression in `children` prints over several lines, as written.
/// The lines around it then have to stay as well:
/// one that starts with it lets its other lines look like a list item or a quote, joined to the line above it would not.
pub fn has_multi_line(children: &[Inline<'_>]) -> bool {
    children.iter().any(|child| match child {
        Inline::MdxExpression(expression) => expression.pieces.len() > 1,
        Inline::MdxDirectiveAttributes(attributes) => attributes.pieces.len() > 1,
        Inline::MdxJsx(element) => {
            prints_as_written(&element.opening) || has_multi_line(&element.children)
        }
        Inline::Emphasis(node) => has_multi_line(&node.children),
        Inline::Strong(node) => has_multi_line(&node.children),
        Inline::Strikethrough(node) => has_multi_line(&node.children),
        Inline::Link(node) => has_multi_line(&node.children),
        _ => false,
    })
}

/// Node `i` follows a tag or an expression that has no word before it on the line.
pub fn follows_tag(
    children: &[Inline<'_>],
    i: usize,
    parent: InlineParent,
    parts: &Parts<'_>,
) -> bool {
    !parts.line_has_word
        && match children.get(i.wrapping_sub(1)) {
            None => parent.element,
            Some(before) => matches!(before, Inline::MdxJsx(_) | Inline::MdxExpression(_)),
        }
}

/// A soft break between two elements stays one: `</li>\n<li>`.
pub fn is_between_elements(children: &[Inline<'_>], i: usize) -> bool {
    matches!(
        (children.get(i.wrapping_sub(1)), children.get(i + 1)),
        (Some(Inline::MdxJsx(_)), Some(Inline::MdxJsx(_)))
    )
}

const TAG_WORD: &str = "{}";

/// What stands for the first word of a tag or an expression when asking what a line that starts with it is.
/// It prints with other whitespace in it than the source, and is glued to what is before it either way.
pub fn first_word(node: &Inline<'_>) -> Option<&'static str> {
    matches!(node, Inline::MdxJsx(_) | Inline::MdxExpression(_)).then_some(TAG_WORD)
}

/// The same for a closing tag, after the last node of an element.
pub fn closing_tag_word<'a>(
    parent: InlineParent,
    f: &MarkdownFormatter<'_, '_>,
) -> Option<NextWord<'a>> {
    (parent.element && f.options().prose_wrap == ProseWrap::Always).then_some(NextWord {
        word: TAG_WORD,
        line: TAG_WORD,
        escaped: false,
        in_sentence: false,
        header: None,
    })
}

/// A tag over several lines in the source that prints on one: where the source line it ends on starts,
/// and the tag with its end in the source (`line_shape::line_from`).
pub fn joined_tag<'a>(
    tag: &MdxJsxTag<'_>,
    f: &MarkdownFormatter<'_, 'a>,
) -> Option<(u32, Option<(&'a str, u32)>)> {
    (tag.pieces.len() > 1 && !prints_as_written(tag)).then(|| {
        let end = tag.span.end;
        (line_start(f.context().source_text().as_str(), end), Some((one_line_tag(tag, f), end)))
    })
}

/// `::name`: a leaf directive to some pipelines, only alone on its line.
pub fn is_leaf_directive(line: &str) -> bool {
    line.strip_prefix("::").is_some_and(|rest| {
        rest.starts_with(|c: char| !unicode::is_whitespace(c) && !unicode::is_punctuation(c))
    })
}

/// The space a paragraph keeps at its end (`needs_space_after`).
pub fn push_space_after<'a>(
    children: &[Inline<'_>],
    parts: &mut Parts<'a>,
    f: &MarkdownFormatter<'_, 'a>,
) {
    if f.context().is_mdx()
        && let Some(Inline::Text(text)) = children.last()
        && needs_space_after(f.context().slice(text.span).trim_end_matches(HTML_WHITESPACE))
    {
        parts.push_str(" ");
    }
}

/// A `<` is only text before whitespace: a paragraph that ends with one keeps a space.
pub fn needs_space_after(raw: &str) -> bool {
    raw.strip_suffix('<').is_some_and(|before| !escape::ends_with_unescaped_backslash(before))
}
