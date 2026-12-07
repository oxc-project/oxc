//! Astro's `jsx` (its default `compressHTML`): the template laid out by JS as JSX, as `prettier-plugin-astro` prints it (Prettier's JSX printer).
//!
//! The template is written as one TSX element of the host's children (`JsInAstroExpression::MARKUP_CHILDREN`) and dispatched once,
//! its expressions' code in it as written; what JSX cannot hold is a markup hole this formats first (`JsEmbeddedIn::markup`):
//! - an element: a suppressed one, one whose content is no markup (`<script>`, `<style>`, `<pre>`, `<textarea>`, `is:raw`),
//!   one whose name JSX cannot read (as written), a doctype, a comment of its own line
//! - an attribute: one whose name JSX cannot read (`@click`), a shorthand (`{a}`), a template literal value, a value holding both quotes,
//!   a prop's value JS would rewrite (`&quot;`, Tailwind classes holding a `\`),
//!   a value HTML's printer formats (`style`, `on*`, `srcset`, `allow`) but a component's prop, as in every mode,
//!   and a sequence in an HTML element's value or a spread (`x={a, b}`), as written: parens would make it one of its call's arguments
//!
//! What JSX reads otherwise in a text is written so that JS lays it out as the word it is, and back in the output:
//! `{`, `}`, `<`, `>` as private-use characters ([`ESCAPES`]), a comment in a line of text as a word of its width ([`WORD`]).

use std::fmt::Write as _;

use oxc_allocator::{ArenaVec, StringBuilder};
use oxc_formatter_core::{
    FormatElement, FormatOptions,
    builders::{group, host_frame, host_part, text},
    map_text_in_ir, write,
};
use oxc_htmlish_parser::{
    Span,
    ast::{AstroElement, AstroExpressionKind, Attribute, AttributeKind, NodeId, NodeKind, Quote},
};

use super::{
    AstroExpressionPosition, HtmlishFormatter, JsInAstroExpression,
    astro::{self, SourceRuns, dispatch_js, is_ascii_identifier},
    attribute, end_with_content, format_ir, format_with, write_child,
};
use crate::tree::Tree;

struct State<'a> {
    code: StringBuilder<'a>,
    /// Where the expressions' code in [`Self::code`] is in the source.
    runs: SourceRuns<'a>,
    markup: Vec<&'a [FormatElement<'a>]>,
    /// Comments in a text, each written as one word of its width ([`WORD`]).
    words: Vec<&'a str>,
    /// A private-use character is written for a text's ([`escape`], [`WORD`]), which the output turns back.
    escaped: bool,
}

impl<'a> State<'a> {
    fn new(f: &HtmlishFormatter<'_, 'a>) -> Self {
        Self {
            code: StringBuilder::new_in(f.allocator()),
            runs: SourceRuns::new_in(f.allocator()),
            markup: Vec::new(),
            words: Vec::new(),
            escaped: false,
        }
    }

    /// Writes `span` of `source`, the user's code.
    fn copy(&mut self, source: &str, span: Span) {
        self.runs.copy(&mut self.code, source, span);
    }

    /// Writes the name of markup hole `ir` (`oxfmt_js_{i}_`), and takes `ir`.
    fn markup(&mut self, ir: ArenaVec<'a, FormatElement<'a>>) -> usize {
        let index = self.markup.len();
        JsInAstroExpression::MARKUP_HOLE.write(&mut self.code, index);
        self.markup.push(ir.into_arena_slice());
        index
    }

    /// Writes markup hole `ir` as an element, with an end tag where `closed`,
    /// as JSX lays out an element of one next to a word (self-closing, it would break from a word of more than one character).
    fn hole(&mut self, ir: ArenaVec<'a, FormatElement<'a>>, closed: bool) {
        self.code.push_str("<");
        let index = self.markup(ir);
        if closed {
            self.code.push_str("></");
            JsInAstroExpression::MARKUP_HOLE.write(&mut self.code, index);
            self.code.push_str(">");
        } else {
            self.code.push_str(" />");
        }
    }

    /// Writes the host's children element around what `content` writes.
    fn children(&mut self, content: impl FnOnce(&mut Self)) {
        self.code.push_str("<");
        self.code.push_str(JsInAstroExpression::MARKUP_CHILDREN);
        self.code.push_str(">");
        content(self);
        self.code.push_str("</");
        self.code.push_str(JsInAstroExpression::MARKUP_CHILDREN);
        self.code.push_str(">");
    }
}

/// Text characters JSX reads as syntax, each written as a private-use character of the same width, and back in the output.
const ESCAPES: [(char, char); 4] =
    [('{', '\u{E000}'), ('}', '\u{E001}'), ('<', '\u{E002}'), ('>', '\u{E003}')];

/// The start of a word standing for the `i`th comment in a text: `\u{E004}{i}`, padded with `\u{E005}` to the comment's width.
const WORD: char = '\u{E004}';
const WORD_PAD: char = '\u{E005}';

/// Writes text `text` as JSX text.
fn escape(text: &str, s: &mut State<'_>) {
    let mut rest = text;
    while let Some(at) = rest.find(['{', '}', '<', '>']) {
        s.code.push_str(&rest[..at]);
        let c = rest.as_bytes()[at] as char;
        let &(_, to) = ESCAPES.iter().find(|&&(from, _)| from == c).expect("an escaped character");
        s.code.push(to);
        s.escaped = true;
        rest = &rest[at + 1..];
    }
    s.code.push_str(rest);
}

/// The output's text as the template holds it: escaped characters and comment words back.
fn unescape<'a>(
    ir: ArenaVec<'a, FormatElement<'a>>,
    words: &[&'a str],
    f: &HtmlishFormatter<'_, 'a>,
) -> ArenaVec<'a, FormatElement<'a>> {
    let allocator = f.allocator();
    let indent_width = f.options().indent_width();
    map_text_in_ir(ir, allocator, &mut |text, out| {
        // The lead byte of U+E000..U+E005 (and any other U+E000..U+EFFF, which goes back as it is)
        if !text.as_bytes().contains(&0xEE) {
            return false;
        }
        let mut restored = StringBuilder::with_capacity_in(text.len(), allocator);
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            if c == WORD {
                let mut index = 0;
                while let Some(digit) = chars.peek().and_then(|c| c.to_digit(10)) {
                    index = index * 10 + digit as usize;
                    chars.next();
                }
                while chars.next_if_eq(&WORD_PAD).is_some() {}
                restored.push_str(words[index]);
            } else if let Some(&(from, _)) = ESCAPES.iter().find(|(_, to)| *to == c) {
                restored.push(from);
            } else {
                restored.push(c);
            }
        }
        out.push(FormatElement::text(restored.into_str(), indent_width));
        true
    })
}

/// Writes the template, the document's children after the first `skip` (the frontmatter, which `print::write_root` writes), laid out by JS as JSX;
/// as written with no dispatcher, and where JS cannot parse its code, whose error the format fails with.
pub fn write_template<'a>(t: &'a Tree<'a>, skip: usize, f: &mut HtmlishFormatter<'_, 'a>) {
    let source = t.source();
    let mut kids = t.children(NodeId::DOCUMENT).skip(skip).peekable();
    let (Some(&first), Some(last)) = (kids.peek(), t[NodeId::DOCUMENT].last_child) else { return };
    let from = t[first].prev.map_or(0, |id| t[id].span.end);
    #[expect(clippy::cast_possible_truncation, reason = "the source's offsets are `u32`")]
    let to = source.len() as u32;
    let mut s = State::new(f);
    s.children(|s| list(t, None, kids, from, to, s, f));
    let State { code, runs, markup, words, escaped } = s;
    let part = JsInAstroExpression {
        position: AstroExpressionPosition::Markup,
        markup_hugs: false,
        tailwind_classes: false,
    };
    if let Some(ir) = dispatch_js(code.into_str(), Some(&part), &markup, &runs, f) {
        let ir = if escaped { unescape(ir, &words, f) } else { ir };
        // The JS holds this host's markup at its holes (`markup_ir`)
        write!(f, group(&host_frame(&format_ir(ir))));
    } else {
        write!(f, text(Span::new(start(t, first), end(t, last)).slice(source)));
    }
}

/// Writes node `id` as a markup hole, formatted by this.
fn hole<'a>(t: &'a Tree<'a>, id: NodeId, s: &mut State<'a>, f: &mut HtmlishFormatter<'_, 'a>) {
    let ir = markup_ir(f, |f| write_child(t, id, f));
    s.hole(ir, has_end_tag(t, id));
}

/// The IR of a markup hole: this host's, which JS writes at the hole (`host_part`)
fn markup_ir<'a>(
    f: &mut HtmlishFormatter<'_, 'a>,
    write: impl Fn(&mut HtmlishFormatter<'_, 'a>),
) -> ArenaVec<'a, FormatElement<'a>> {
    f.format_to_vec(|f| write!(f, host_part(&format_with(|f| write(f)))))
}

fn has_end_tag(t: &Tree<'_>, id: NodeId) -> bool {
    t.element(id).is_some_and(|el| el.end_tag.is_some())
}

fn node<'a>(t: &'a Tree<'a>, id: NodeId, s: &mut State<'a>, f: &mut HtmlishFormatter<'_, 'a>) {
    let source = t.source();
    match t.kind(id) {
        NodeKind::Element(el) => {
            if t[id].suppressed || t[id].whitespace_sensitive() {
                hole(t, id, s, f);
                return;
            }
            let name = el.name.slice(source);
            // A name JSX cannot read, or with type arguments (`C<T>`): as written
            if name != el.key || !jsx_element_name(name) {
                let end = end_with_content(t, id);
                let ir = markup_ir(f, |f| {
                    write!(
                        f,
                        text(Span::new(t[id].span.start, end).slice(source).trim_ascii_end())
                    );
                });
                s.hole(ir, has_end_tag(t, id));
                return;
            }
            s.code.push_str("<");
            s.code.push_str(name);
            for attribute in &el.attributes {
                s.code.push_str(" ");
                // One JSX cannot read is a hole this writes (`@click="a"`, `{a}`, `` a=`b` ``, a comment)
                if !attribute_reads_as_jsx(t, id, attribute) {
                    let ir = markup_ir(f, |f| attribute::write_attribute(t, id, attribute, f));
                    s.markup(ir);
                    continue;
                }
                let attribute_name = attribute.name.slice(source);
                match (&attribute.kind, attribute.value) {
                    (AttributeKind::AstroExpression(expression), Some(_)) => {
                        s.code.push_str(attribute_name);
                        s.code.push_str("={");
                        code(t, *expression, s, f);
                        s.code.push_str("}");
                    }
                    (AttributeKind::AstroSpread(expression), _) => {
                        s.code.push_str("{...");
                        code(t, *expression, s, f);
                        s.code.push_str("}");
                    }
                    (_, None) => s.code.push_str(attribute_name),
                    (_, Some(value)) => {
                        let value = value.span.slice(source);
                        // A class list as HTML's, but a component's prop, as written
                        let value = if attribute_name == "class"
                            && t.astro_element(id) != AstroElement::Component
                            && let Some(names) = attribute::class_names(f.allocator(), value)
                        {
                            names
                        } else {
                            value
                        };
                        let quote = if value.contains('"') { "'" } else { "\"" };
                        s.code.push_str(attribute_name);
                        s.code.push_str("=");
                        s.code.push_str(quote);
                        s.code.push_str(value);
                        s.code.push_str(quote);
                    }
                }
            }
            // A tag's form as written, as in every dialect, but a void element's `/>`
            if t[id].first_child.is_none() && !t[id].has_dangling_spaces && el.end_tag.is_none() {
                s.code.push_str(" />");
                return;
            }
            s.code.push_str(">");
            let to = t.end_tag_start(id).unwrap_or(t[id].span.end);
            if t[id].first_child.is_none() {
                gap(t, t.content_start(id), to, t[id].dangling_sensitive, s);
            } else {
                list(t, Some(id), t.children(id), t.content_start(id), to, s, f);
            }
            s.code.push_str("</");
            s.code.push_str(el.key);
            s.code.push_str(">");
        }
        NodeKind::Text(_) => escape(t.text(id).trim_ascii(), s),
        // A comment of one line reads as a word in a text, as JSX's printer lays out one in `prettier-plugin-astro`
        NodeKind::Comment(_) if in_text(t, id) => {
            let comment = t[id].span.slice(source);
            let start = s.code.len();
            s.code.push(WORD);
            s.code.write_fmt(format_args!("{}", s.words.len())).expect("a string takes it");
            let written = s.code.as_str()[start..].chars().count();
            for _ in written..comment.chars().count() {
                s.code.push(WORD_PAD);
            }
            s.words.push(comment);
            s.escaped = true;
        }
        // Markup up to the `}` too (`{<a/> && b}`, which Astro reads as children): its chunk JSX's children, in no tags
        NodeKind::AstroExpression(_) => {
            s.code.push_str("{");
            code(t, id, s, f);
            s.code.push_str("}");
        }
        _ => hole(t, id, s, f),
    }
}

/// Comment `id` is on one line with a text next to it on that line (`a <!-- c --> b`).
fn in_text(t: &Tree<'_>, id: NodeId) -> bool {
    let span = t[id].span;
    let text_on_line = |neighbor: Option<NodeId>, before: bool| {
        neighbor.is_some_and(|other| {
            t.is_text(other) && {
                let (from, to) =
                    if before { (end(t, other), span.start) } else { (span.end, start(t, other)) };
                from <= to && t.line_breaks(from, to) == 0
            }
        })
    };
    t.line_breaks(span.start, span.end) == 0
        && (text_on_line(t[id].prev, true) || text_on_line(t[id].next, false))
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
                && jsx_name(attribute.name.slice(source))
                && !matches!(
                    t.kind(*expression),
                    NodeKind::AstroExpression(e) if e.kind == AstroExpressionKind::Empty
                )
                && (t.astro_element(element) == AstroElement::Component
                    || !top_level_comma(t, *expression))
        }),
        AttributeKind::AstroSpread(expression) => !top_level_comma(t, *expression),
        AttributeKind::Plain => {
            let name = attribute.name.slice(source);
            let component = t.astro_element(element) == AstroElement::Component;
            let formatted = !component && attribute::formats_value(t, element, name);
            jsx_name(name)
                && attribute.value.is_none_or(|value| {
                    let value = value.span.slice(source);
                    let both_quotes = value.contains('"') && value.contains('\'');
                    // A prop's value JS would rewrite: the references JSX reads as quotes (`normalize_jsx_string` in `oxc_formatter`),
                    // Tailwind classes JS sorts and this does not
                    let rewritten = component
                        && (value.contains("&quot;")
                            || value.contains("&apos;")
                            || (t.tailwind().is_some_and(|tailwind| tailwind.holds(name))
                                && !astro::prop_sorts_classes(t, name, value)));
                    !formatted && !both_quotes && !rewritten
                })
        }
        _ => false,
    }
}

/// An element's name JSX reads: `a`, `a-b`, `a:b`, `a.b.c` (of identifiers), a fragment's (empty).
fn jsx_element_name(name: &str) -> bool {
    if name.contains('.') {
        name.split('.').all(|part| is_ascii_identifier(part, false))
    } else {
        name.is_empty() || jsx_name(name)
    }
}

/// An attribute's name JSX reads: `a`, `a-b`, `a:b`.
fn jsx_name(name: &str) -> bool {
    let mut parts = name.split(':');
    let ok = |part: &str| is_ascii_identifier(part, true);
    parts.next().is_some_and(ok) && parts.next().is_none_or(ok) && parts.next().is_none()
}

/// The code of Astro expression `id`, its markup chunks written as JSX;
/// a sequence in parens, which JSX reads in none: only where it reads as one value (a child's, a prop's), a hole elsewhere (`attribute_reads_as_jsx`).
fn code<'a>(t: &'a Tree<'a>, id: NodeId, s: &mut State<'a>, f: &mut HtmlishFormatter<'_, 'a>) {
    let NodeKind::AstroExpression(expression) = t.kind(id) else { return };
    let source = t.source();
    let sequence = top_level_comma(t, id);
    if sequence {
        s.code.push_str("(");
    }
    let mut at = expression.code.start;
    for chunk in t.chunks(id) {
        let span = t[chunk].span;
        s.copy(source, Span::new(at, span.start));
        if let Some(only) = t[chunk].first_child.filter(|&only| t[only].next.is_none()) {
            node(t, only, s, f);
        } else {
            // Its roots in the host's children element, which prints no tags (no `<>`, which Astro reads as a `Fragment`)
            s.children(|s| list(t, None, t.children(chunk), span.start, span.end, s, f));
        }
        at = span.end;
    }
    s.copy(source, Span::new(at, expression.code.end));
    if sequence {
        s.code.push_str(")");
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
    s: &mut State<'a>,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    // A component's direct text reaches it as written (withastro/compiler-rs#216):
    // the whitespace around it, a line break or none included, as written
    let raw = parent.is_some_and(|parent| t.astro_element(parent) == AstroElement::Component);
    let is_text = |id: Option<NodeId>| id.is_some_and(|id| t.is_text(id));
    let mut prev: Option<NodeId> = None;
    for child in kids {
        let at = prev.map_or(from, |prev| end(t, prev));
        if raw && (is_text(prev) || is_text(Some(child))) {
            raw_gap(t, at, start(t, child), prev.is_none(), s);
        } else {
            gap(t, at, start(t, child), t[child].leading_sensitive, s);
        }
        node(t, child, s, f);
        prev = Some(child);
    }
    if let Some(last) = prev {
        if raw && is_text(Some(last)) {
            raw_gap(t, end(t, last), to, true, s);
        } else {
            gap(t, end(t, last), to, t[last].trailing_sensitive, s);
        }
    }
}

/// Whitespace a component reads as written: between a text and another child as written,
/// at an edge (`edge`) a line break where there is any (JS keeps a component's edges, `JsEmbeddedIn::reads_raw_text`).
fn raw_gap(t: &Tree<'_>, from: u32, to: u32, edge: bool, s: &mut State<'_>) {
    let run = &t.source()[from as usize..to as usize];
    // At an edge, whitespace or none is all JS reads (a spaced edge breaks there)
    s.code.push_str(if edge && !run.is_empty() { "\n" } else { run });
}

/// The whitespace in `from..to`, if any: a space where it renders one (`sensitive`, on one line), a line break where it renders nothing.
fn gap(t: &Tree<'_>, from: u32, to: u32, sensitive: bool, s: &mut State<'_>) {
    if from >= to
        || !t.source()[from as usize..to as usize].bytes().any(|b| b.is_ascii_whitespace())
    {
        return;
    }
    // A blank line is kept, as JSX keeps one
    s.code.push_str(match t.line_breaks(from, to) {
        0 if sensitive => " ",
        0 | 1 => "\n",
        _ => "\n\n",
    });
}

fn start(t: &Tree<'_>, id: NodeId) -> u32 {
    match t.kind(id) {
        NodeKind::Text(text) => text.content.start,
        _ => t[id].span.start,
    }
}

fn end(t: &Tree<'_>, id: NodeId) -> u32 {
    match t.kind(id) {
        NodeKind::Text(text) => text.content.end,
        _ => t[id].span.end,
    }
}
