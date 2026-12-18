//! Astro's `jsx` (its default `compressHTML`): the template laid out by JS as JSX, as `prettier-plugin-astro` prints it (Prettier's JSX printer).
//!
//! The template is written as one TSX element of the host's children (`JsInAstroExpression::MARKUP_CHILDREN`) and dispatched once,
//! its expressions' code and its start-tag comments in it as written; what JSX cannot hold is a markup hole this formats first ([`JsText::hole`]):
//! - a suppressed node, as in every mode
//! - an element: one whose content is no markup (`<script>`, `<style>`, `<pre>`, `<textarea>`, `is:raw`),
//!   one whose name JSX cannot read (as written), a doctype, a comment of its own line
//! - an attribute: one `prettier-ignore-attribute` names (as written), one `astro.allowShorthand` prints as a shorthand, as in every mode,
//!   one whose name JSX cannot read (`@click`), a shorthand (`{a}`), a template literal value, a value holding both quotes,
//!   a value HTML's printer formats (`style`, `on*`, `srcset`, `allow`) but a component's prop, as in every mode,
//!   and a sequence in an HTML element's value or a spread (`x={a, b}`), as written: parens would make it one of its call's arguments
//!
//! What JSX reads otherwise in a text is masked so that JS lays it out as the word it is, and prints as written ([`JsText::mask`]):
//! `{`, `}`, `<`, `>` as `_`, a comment in a line of text as one word of `_`.

use oxc_formatter_core::{
    builders::{group, host_frame, text},
    write,
};
use oxc_htmlish_parser::{
    Span,
    ast::{AstroExpressionKind, Attribute, AttributeKind, NodeId, NodeKind, Quote},
    js,
};

use super::{
    AstroExpressionPosition, JsInAstroExpression, JsText, becomes_shorthand, markup_ir, spread_head,
};
use crate::print::{HtmlishFormatter, attribute, end_with_content, format_ir, write_child};
use crate::tree::Tree;

/// Writes the host's children element around what `content` writes.
fn children<'a>(s: &mut JsText<'a>, content: impl FnOnce(&mut JsText<'a>)) {
    s.push("<");
    s.push(JsInAstroExpression::MARKUP_CHILDREN);
    s.push(">");
    content(s);
    s.push("</");
    s.push(JsInAstroExpression::MARKUP_CHILDREN);
    s.push(">");
}

/// Writes the template, the document's children after the first `skip` (the frontmatter, which `print::write_root` writes), laid out by JS as JSX;
/// as written with no dispatcher.
///
/// Code JS cannot parse fails the format (htmlish's AGENTS.md "Embedded languages", rule 2).
pub fn write_template<'a>(t: &'a Tree<'a>, skip: usize, f: &mut HtmlishFormatter<'_, 'a>) {
    let source = t.source();
    let kids = || t.children(NodeId::DOCUMENT).skip(skip);
    let (Some(first), Some(last)) = (kids().next(), t[NodeId::DOCUMENT].last_child) else { return };
    let from = t[first].prev.map_or(0, |id| t[id].span.end);
    #[expect(clippy::cast_possible_truncation, reason = "the source's offsets are `u32`")]
    let to = source.len() as u32;
    let part = JsInAstroExpression {
        position: AstroExpressionPosition::Markup,
        markup_as_html: false,
        tailwind_classes: false,
        hugs_tags: false,
    };
    let mut s = JsText::new(source, f.allocator());
    children(&mut s, |s| list(t, None, kids(), from, to, s, f));
    match s.dispatch(part, f) {
        // The JS holds this host's markup at its holes (`host_part`)
        Ok(Some(ir)) => write!(f, group(&host_frame(&format_ir(ir)))),
        Ok(None) => write!(f, text(Span::new(t[first].span.start, t[last].span.end).slice(source))),
        Err(err) => f.context_mut().set_syntax_error(err),
    }
}

/// Writes node `id` as written, a hole: an element whose name JSX cannot read.
fn as_written<'a>(
    t: &'a Tree<'a>,
    id: NodeId,
    s: &mut JsText<'a>,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    let span = written(t, id);
    let ir = markup_ir(f, |f| write!(f, text(span.slice(t.source()))));
    s.hole(ir, span, has_end_tag(t, id));
}

/// Writes node `id` as a markup hole, formatted by this.
fn hole<'a>(t: &'a Tree<'a>, id: NodeId, s: &mut JsText<'a>, f: &mut HtmlishFormatter<'_, 'a>) {
    let ir = markup_ir(f, |f| write_child(t, id, f));
    s.hole(ir, written(t, id), has_end_tag(t, id));
}

/// Node `id` as written: an unclosed element up to its content's end, trailing whitespace aside, as a suppressed node prints (`write_child`).
fn written(t: &Tree<'_>, id: NodeId) -> Span {
    let start = t[id].span.start;
    let raw = Span::new(start, end_with_content(t, id)).slice(t.source()).trim_ascii_end();
    #[expect(clippy::cast_possible_truncation, reason = "the source's offsets are `u32`")]
    Span::new(start, start + raw.len() as u32)
}

fn has_end_tag(t: &Tree<'_>, id: NodeId) -> bool {
    t.element(id).is_some_and(|el| el.end_tag.is_some())
}

fn node<'a>(t: &'a Tree<'a>, id: NodeId, s: &mut JsText<'a>, f: &mut HtmlishFormatter<'_, 'a>) {
    let source = t.source();
    // A suppressed node, as written (`<!-- prettier-ignore -->`, as in every mode)
    if t[id].suppressed {
        hole(t, id, s, f);
        return;
    }
    match t.kind(id) {
        NodeKind::Element(el) => {
            if t[id].whitespace_sensitive() {
                hole(t, id, s, f);
                return;
            }
            let name = el.name.slice(source);
            // A name JSX cannot read, or with type arguments (`C<T>`): as written;
            // the host's children element's name too, which JS would print without its tags.
            // Not laid out then (the plugin formats it): JS telling the children element by its offset would lay it out
            if name != el.key
                || !js::is_astro_jsx_element_name(name)
                || name == JsInAstroExpression::MARKUP_CHILDREN
            {
                as_written(t, id, s, f);
                return;
            }
            let written = written(t, id);
            s.anchor(written.start);
            s.push("<");
            s.push(name);
            let is_ignored = attribute::ignored_attribute(t, id);
            let shorthand = f.options().astro_allow_shorthand == Some(true);
            for attribute in &el.attributes {
                s.push(" ");
                // A start-tag comment is JS's (`//`, `/* */`), which JS places as it places any comment in a tag;
                // a line comment's line break, which its span ends before, ends it there too
                if matches!(attribute.kind, AttributeKind::StartTagComment(_)) {
                    s.copy(attribute.span());
                    if attribute::is_line_comment(attribute) {
                        s.push("\n");
                    }
                    continue;
                }
                // One JSX cannot read is a hole this writes (`@click="a"`, `{a}`, `` a=`b` ``),
                // and so is one this decides as in every mode: as written (`prettier-ignore-attribute`),
                // a shorthand (`astro.allowShorthand`)
                let ignored = is_ignored(attribute.name.slice(source));
                if ignored
                    || !attribute_reads_as_jsx(t, id, attribute)
                    || (shorthand && becomes_shorthand(t, attribute))
                {
                    let ir = markup_ir(f, |f| {
                        if ignored {
                            write!(f, text(attribute.span().slice(source)));
                        } else {
                            attribute::write_attribute(t, id, attribute, f);
                        }
                    });
                    s.attribute_hole(ir, attribute.span());
                    continue;
                }
                let attribute_name = attribute.name.slice(source);
                s.anchor(attribute.span().start);
                match (&attribute.kind, attribute.value) {
                    (AttributeKind::AstroExpression(expression), Some(_)) => {
                        s.push(attribute_name);
                        s.push("={");
                        code(t, *expression, s, f);
                        s.push("}");
                    }
                    (AttributeKind::AstroSpread(expression), _) => {
                        s.push("{");
                        code(t, *expression, s, f);
                        s.push("}");
                    }
                    (_, None) => s.push(attribute_name),
                    (_, Some(value)) => {
                        let value = value.span.slice(source);
                        // A class list as HTML's, a prop as `attribute::prop_value` prints it,
                        // and one JS's Tailwind sorter collapses (but under `preserveWhitespace`)
                        let js_sorts = attribute_name == "class"
                            && t.tailwind().is_some()
                            && attribute::sorts_classes(value);
                        let value = if js_sorts {
                            value
                        } else if t.element_kind(id).renders_component() {
                            attribute::prop_value(t, id, attribute_name, value, f.allocator())
                        } else if attribute_name == "class" {
                            attribute::class_names(f.allocator(), value).unwrap_or(value)
                        } else {
                            value
                        };
                        let quote = if value.contains('"') { "'" } else { "\"" };
                        s.push(attribute_name);
                        s.push("=");
                        s.push(quote);
                        s.push(value);
                        s.push(quote);
                    }
                }
                s.anchor(attribute.span().end);
            }
            // A tag's form as written, as in every dialect, but a void element's `/>`
            if t[id].first_child.is_none() && !t[id].has_dangling_spaces && el.end_tag.is_none() {
                s.push(" />");
                s.anchor(written.end);
                return;
            }
            s.push(">");
            let to = t.end_tag_start(id).unwrap_or(t[id].span.end);
            if t[id].first_child.is_none() {
                gap(t, t.content_start(id), to, t[id].dangling_sensitive, s);
            } else {
                list(t, Some(id), t.children(id), t.content_start(id), to, s, f);
            }
            s.push("</");
            s.push(el.key);
            s.push(">");
            s.anchor(written.end);
        }
        // `{`, `}`, `<`, `>`, which JSX reads as syntax, masked
        NodeKind::Text(_) => {
            s.anchor(t[id].span.start);
            s.mask(t.text(id).trim_ascii(), &['{', '}', '<', '>']);
            s.anchor(t[id].span.end);
        }
        // A comment of one line reads as a word in a text, as JSX's printer lays out one in `prettier-plugin-astro`
        NodeKind::Comment(_) if in_text(t, id) => s.mask_all(t[id].span),
        // Markup up to the `}` too (`{<a/> && b}`, which Astro reads as children): its chunk JSX's children, in no tags
        NodeKind::AstroExpression(_) => {
            s.anchor(t[id].span.start);
            s.push("{");
            code(t, id, s, f);
            s.push("}");
            s.anchor(t[id].span.end);
        }
        _ => hole(t, id, s, f),
    }
}

/// Comment `id` is on one line with a text next to it on that line (`a <!-- c --> b`),
/// and no line break to a text or a comment on either side: Astro renders none there, which a word's text would read as a space
/// (`a⏎<!-- c -->b` renders `a<!-- c -->b`), a hole's JSX as none.
fn in_text(t: &Tree<'_>, id: NodeId) -> bool {
    let span = t[id].span;
    // The line breaks to a text or a comment next to it, which a word would join in its text (`None`: no such neighbor)
    let breaks_to = |neighbor: Option<NodeId>, before: bool| {
        neighbor
            .filter(|&other| t.is_text(other) || matches!(t.kind(other), NodeKind::Comment(_)))
            .map(|other| {
                let (from, to) = if before {
                    (t[other].span.end, span.start)
                } else {
                    (span.end, t[other].span.start)
                };
                (t.is_text(other), if from <= to { t.line_breaks(from, to) } else { 0 })
            })
    };
    let sides = [breaks_to(t[id].prev, true), breaks_to(t[id].next, false)];
    t.line_breaks(span.start, span.end) == 0
        && sides.contains(&Some((true, 0)))
        && !sides.iter().flatten().any(|&(_, breaks)| breaks > 0)
}

/// An attribute of element `element` JSX reads as Astro does: a name JSX reads (`a`, `a-b`, `a:b`), and a string JSX can quote,
/// a `{}` value, or a spread; but a value HTML's printer formats, a prop's aside, as in every mode (`attribute::formats_value`).
fn attribute_reads_as_jsx(t: &Tree<'_>, element: NodeId, attribute: &Attribute<'_>) -> bool {
    let source = t.source();
    match &attribute.kind {
        // Not `a={/* c */}`, which JSX reads as no value, nor the shorthand `{a}`,
        // nor a sequence in an HTML element's call arguments (`$$addAttribute(a, b, "x")`), which parens would make one
        AttributeKind::AstroExpression(expression) => attribute.value.is_some_and(|value| {
            value.quote == Quote::Brace
                && js::is_astro_jsx_attribute_name(attribute.name.slice(source))
                && !matches!(
                    t.kind(*expression),
                    NodeKind::AstroExpression(e) if e.kind == AstroExpressionKind::Empty
                )
                && (t.element_kind(element).renders_component() || !top_level_comma(t, *expression))
        }),
        AttributeKind::AstroSpread(expression) => !top_level_comma(t, *expression),
        AttributeKind::Plain => {
            let name = attribute.name.slice(source);
            let component = t.element_kind(element).renders_component();
            let formatted = !component && attribute::formats_value(t, element, name);
            js::is_astro_jsx_attribute_name(name)
                && attribute.value.is_none_or(|value| {
                    let value = value.span.slice(source);
                    let both_quotes = value.contains('"') && value.contains('\'');
                    !formatted && !both_quotes
                })
        }
        _ => false,
    }
}

/// The code of Astro expression `id`, its markup chunks written as JSX;
/// a sequence in parens, which JSX reads in none: only where it reads as one value (a child's, a prop's), a hole elsewhere (`attribute_reads_as_jsx`).
fn code<'a>(t: &'a Tree<'a>, id: NodeId, s: &mut JsText<'a>, f: &mut HtmlishFormatter<'_, 'a>) {
    let NodeKind::AstroExpression(expression) = t.kind(id) else { return };
    // A spread's `...`, and comments before it, as written
    if expression.spread {
        s.copy(spread_head(t, id));
    }
    let sequence = top_level_comma(t, id);
    if sequence {
        s.push("(");
    }
    let mut at = expression.code.start;
    for chunk in t.chunks(id) {
        let span = t[chunk].span;
        s.copy(Span::new(at, span.start));
        if let Some(only) = t[chunk].first_child.filter(|&only| t[only].next.is_none()) {
            node(t, only, s, f);
        } else {
            // Its roots in the host's children element, which prints no tags (no `<>`, which Astro reads as a `Fragment`)
            s.anchor(span.start);
            children(s, |s| list(t, None, t.children(chunk), span.start, span.end, s, f));
            s.anchor(span.end);
        }
        at = span.end;
    }
    s.copy(Span::new(at, expression.code.end));
    if sequence {
        s.push(")");
    }
}

/// Astro expression `id`'s code holds a `,` in no bracket, a sequence's (`a, b`).
fn top_level_comma(t: &Tree<'_>, id: NodeId) -> bool {
    matches!(
        t.kind(id),
        NodeKind::AstroExpression(e) if e.kind == AstroExpressionKind::Code { top_level_comma: true }
    )
}

/// `kids` of `parent` (none: the template's or an expression's roots), between `from` and `to`,
/// the whitespace between them as Astro's `jsx` reads it: a line break where it renders nothing, a space where it renders one.
fn list<'a>(
    t: &'a Tree<'a>,
    parent: Option<NodeId>,
    kids: impl Iterator<Item = NodeId>,
    from: u32,
    to: u32,
    s: &mut JsText<'a>,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    // A component's direct text reaches it as written (withastro/compiler-rs#216):
    // the whitespace around it, a line break or none included, as written
    let raw = parent.is_some_and(|parent| t.element_kind(parent).renders_component());
    let is_text = |id: Option<NodeId>| id.is_some_and(|id| t.is_text(id));
    let mut prev: Option<NodeId> = None;
    for child in kids {
        let at = prev.map_or(from, |prev| t[prev].span.end);
        if raw && (is_text(prev) || is_text(Some(child))) {
            raw_gap(t, at, t[child].span.start, s);
        } else {
            gap(t, at, t[child].span.start, t[child].leading_sensitive, s);
        }
        node(t, child, s, f);
        prev = Some(child);
    }
    if let Some(last) = prev {
        let at = t[last].span.end;
        if raw && is_text(Some(last)) {
            raw_gap(t, at, to, s);
        } else if t.renders_trailing_space(last) && t.line_breaks(at, to) == 0 {
            // A space a chunk's text ends in, which JSX would write `{" "}`, no markup to Astro there: masked, part of the last word
            s.mask(Span::new(at, to).slice(t.source()), &[' ', '\t']);
        } else {
            gap(t, at, to, t[last].trailing_sensitive, s);
        }
    }
}

/// Whitespace a component reads as written (`JsxMarkup::reads_raw_text`), as written.
fn raw_gap(t: &Tree<'_>, from: u32, to: u32, s: &mut JsText<'_>) {
    s.push(&t.source()[from as usize..to as usize]);
}

/// The whitespace in `from..to`, if any: a space where it renders one (`sensitive`, on one line), a line break where it renders nothing.
fn gap(t: &Tree<'_>, from: u32, to: u32, sensitive: bool, s: &mut JsText<'_>) {
    if from >= to
        || !t.source()[from as usize..to as usize].bytes().any(|b| b.is_ascii_whitespace())
    {
        return;
    }
    // A blank line is kept, as JSX keeps one
    s.push(match t.line_breaks(from, to) {
        0 if sensitive => " ",
        0 | 1 => "\n",
        _ => "\n\n",
    });
}
