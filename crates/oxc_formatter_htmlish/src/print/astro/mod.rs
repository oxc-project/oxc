//! Astro's own syntax: the frontmatter, and `{expr}` in text and attribute values,
//! whose JS goes to the session's dispatcher with its markup formatted first (`JsInAstroExpression`).

use oxc_allocator::{ArenaVec, StringBuilder};
use oxc_diagnostics::OxcDiagnostic;
use oxc_formatter_core::{
    DispatchRequest, DispatchResponse, EmbeddedIr, FormatElement, InputKind, Preformatted,
    SourceRun,
    builders::{
        empty_line, group, hard_line_break, host_frame, host_part, indent, line_suffix_boundary,
        soft_block_indent, soft_line_break, space, text,
    },
    format_args, write,
};
use oxc_htmlish_parser::Span;
use oxc_htmlish_parser::ast::{
    AstroExpressionKind, AstroFrontmatter, Attribute, AttributeKind, ElementKind, NodeId, NodeKind,
    Quote,
};

pub(super) mod jsx;

use super::{
    HtmlishFormatter, attribute::write_tailwind_classes, children::write_children, format_ir,
    format_with, write_child,
};
use crate::tree::Tree;

/// Parent→child context for the JS of an Astro expression (`{expr}`, `a={expr}`), dispatched as TSX.
///
/// Its markup is a hole in the code, formatted first (`JsText`).
///
/// The host translates it into JS's `JsRoot` and `JsEmbeddedIn`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JsInAstroExpression {
    pub position: AstroExpressionPosition,
    /// Its markup prints as HTML, not as JSX (`DialectRules::expression_markup_as_html`).
    pub markup_as_html: bool,
    /// Its strings are Tailwind classes (`class={…}`, `class:list={…}`; `TailwindAttributes::binds`).
    pub tailwind_classes: bool,
    /// A child its element hugs (`<b>{a}</b>`; `Tree::hugged_child`): its code laid out by this host, which breaks it at its braces first, as Vue's `{{ }}` there.
    pub hugs_tags: bool,
}

/// Where an Astro expression's code is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AstroExpressionPosition {
    /// In text, among the children (`<p>{a}</p>`), which its compiler puts in a template literal's `${}`: a sequence reads as one value there.
    Child,
    /// An HTML element's attribute value (`<p a={b}>`), which its compiler puts in a call's arguments (`$$addAttribute(b, "a")`).
    Attribute,
    /// A component's prop value (`<C a={b} />`), which its compiler puts in an object: a sequence reads as one value there.
    Prop,
    /// A spread attribute's argument, after its `...` (`{...a}`).
    Spread,
    /// The template, its markup written as JSX (Astro's `jsx`, `print/astro/jsx.rs`).
    Markup,
    /// No code, only whitespace and comments (`{}`, `{/* c */}`), in text or an attribute's value: JS reads it as no expression.
    Empty,
}

impl AstroExpressionPosition {
    /// Its compiler reads the code as one value, a sequence too (`${a, b}`, `{ "x": (a, b) }`);
    /// not an attribute's and a spread's, its call's arguments (`$$addAttribute(a, b, "x")`), nor the template's.
    pub fn reads_as_one_value(self) -> bool {
        matches!(self, Self::Child | Self::Prop)
    }
}

impl JsInAstroExpression {
    /// The elements whose direct text Astro's compiler passes to them as written in `jsx`, by name: components
    /// (withastro/compiler-rs#216), which the host hands JS as `JsxMarkup::reads_raw_text`.
    pub const READS_RAW_TEXT: fn(&str) -> bool = ElementKind::is_astro_component_name;

    /// The elements whose attribute strings Astro's compiler reads as JS strings (their escapes, no character reference), by name:
    /// components, whose props it puts in an object, which the host hands JS as `JsxMarkup::js_string_attributes`.
    pub const JS_STRING_ATTRIBUTES: fn(&str) -> bool = ElementKind::is_astro_component_name;

    /// The element that is the host's markup children in `jsx` (the template, an expression's roots),
    /// which the host hands JS as `JsxMarkup::children`.
    pub const MARKUP_CHILDREN: &'static str = "oxfmt_js_children";

    /// The attribute whose expression holds Tailwind classes besides JSX's (`class:list={…}`),
    /// which the host hands JS as `JsEmbeddedIn::tailwind_bound_attribute`.
    pub const TAILWIND_BOUND_ATTRIBUTE: &'static str = crate::tree::ASTRO_CLASS_LIST;
}

/// Writes an Astro attribute: an expression's (`a={b}`, `{a}`, `{...a}`, `` a=`b` ``), or a component's prop
/// where `DialectRules::component_props_as_written`; `false` for another, which prints as HTML's.
pub fn write_attribute<'a>(
    t: &'a Tree<'a>,
    element: NodeId,
    attribute: &'a Attribute<'a>,
    f: &mut HtmlishFormatter<'_, 'a>,
) -> bool {
    let source = t.source();
    // `{...a}`, `a` laid out as a value's
    if let AttributeKind::AstroSpread(expression) = attribute.kind {
        write!(f, "{");
        write_expression(t, expression, AstroExpressionPosition::Spread, false, f);
        write!(f, "}");
        return true;
    }
    if let AttributeKind::AstroExpression(expression) = attribute.kind {
        let name = attribute.name.slice(source);
        let brace = attribute.value.filter(|value| value.quote == Quote::Brace);
        match (brace, f.options().astro_allow_shorthand, identifier(t, expression)) {
            // The shorthand `{a}` reads as `a={a}`
            (None, Some(false), Some(identifier)) if attribute.value.is_none() => {
                write!(f, [text(identifier), "={", text(identifier), "}"]);
            }
            (Some(_), Some(true), Some(identifier)) if becomes_shorthand(t, attribute) => {
                write!(f, ["{", text(identifier), "}"]);
            }
            // Laid out by JS, its markup by this
            (Some(_), ..) => {
                let position = if t.element_kind(element).renders_component() {
                    AstroExpressionPosition::Prop
                } else {
                    AstroExpressionPosition::Attribute
                };
                let tailwind = t.tailwind().is_some_and(|tailwind| tailwind.binds(name));
                write!(f, [text(name), "={"]);
                write_expression(t, expression, position, tailwind, f);
                write!(f, "}");
            }
            // A shorthand, a template literal: as written (a shorthand's source is the attribute's name)
            _ => write!(f, text(attribute.span().slice(source))),
        }
        return true;
    }
    // A string its compiler reads as JS's, its escapes but no character reference: the value as written, in the quote HTML's rule picks
    if t.rules().component_props_as_written && t.element_kind(element).renders_component() {
        let name = attribute.name.slice(source);
        let Some((value, double)) = attribute
            .value
            .map(|value| value.span.slice(source))
            .map(|value| (value, value.contains('"')))
            .filter(|&(value, double)| !(double && value.contains('\'')))
        else {
            write!(f, text(attribute.span().slice(source)));
            return true;
        };
        let quote = if double { "'" } else { "\"" };
        write!(f, [text(name), "="]);
        if !(prop_sorts_classes(t, name, value) && write_tailwind_classes(value, quote, f)) {
            write!(f, [text(quote), text(value), text(quote)]);
        }
        return true;
    }
    false
}

/// Component prop `name`'s value sorts its Tailwind classes: not one holding a `\\`, an escape the sort could move
/// (as JS does for the props it prints in `jsx`, `JsxMarkup::js_string_attributes`).
fn prop_sorts_classes(t: &Tree<'_>, name: &str, value: &str) -> bool {
    t.tailwind().is_some_and(|tailwind| tailwind.holds(name)) && !value.contains('\\')
}

/// Writes Astro's frontmatter where it starts the document, and the blank line after it where markup follows;
/// how many children that wrote, which the markup's group leaves out: no line break after the frontmatter opens it.
/// A text before its fence prints before it, as written: Astro's compiler renders nothing of it, but the formatter drops no text.
pub(super) fn write_leading_frontmatter<'a>(
    t: &'a Tree<'a>,
    f: &mut HtmlishFormatter<'_, 'a>,
) -> usize {
    let is_frontmatter = |id: NodeId| matches!(t.kind(id), NodeKind::AstroFrontmatter(_));
    let Some(first) = t[NodeId::DOCUMENT].first_child else { return 0 };
    let (before, frontmatter) = match t[first].next {
        _ if is_frontmatter(first) => (None, first),
        Some(next) if t.is_text(first) && is_frontmatter(next) => (Some(first), next),
        _ => return 0,
    };
    if let Some(before) = before {
        write!(f, [text(t.text(before).trim_ascii()), hard_line_break()]);
    }
    write_child(t, frontmatter, f);
    if t[frontmatter].next.is_some() {
        write!(f, empty_line());
    }
    usize::from(before.is_some()) + 1
}

/// The frontmatter, `---` through `---`, its code a TSX module (as Astro's compiler reads it);
/// as written where `skipFrontmatter` asks, or with no dispatcher.
pub fn write_frontmatter<'a>(
    t: &'a Tree<'a>,
    id: NodeId,
    frontmatter: AstroFrontmatter,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    let code = frontmatter.code.slice(t.source());
    if !f.options().astro_skip_frontmatter {
        if code.trim_ascii().is_empty() {
            write!(f, ["---", hard_line_break(), "---"]);
            return;
        }
        // As written where JS cannot parse it: its fences bound it
        if let Ok(Some(ir)) = dispatch_js(code, None, None, &[source_run(0, frontmatter.code)], f) {
            write!(f, ["---", hard_line_break(), format_ir(ir), hard_line_break(), "---"]);
            return;
        }
    }
    write!(f, text(t[id].span.slice(t.source())));
}

/// `span` of the source at `at` in a text dispatched to JS: a run copied from it, or a point where a node starts or ends in both (empty).
fn source_run(at: usize, span: Span) -> SourceRun {
    SourceRun {
        at: u32::try_from(at).unwrap_or(u32::MAX),
        src: span.start,
        len: span.end - span.start,
    }
}

/// A text dispatched to JS, built: its code, where it is in the source (`Preformatted::runs`), the texts it masks (`Preformatted::masked`),
/// and the markup this formats first, at holes JS writes it at (`Preformatted::parts`).
///
/// What JS cannot read is masked or rewritten in the code, and what JS prints as written prints as the user wrote it:
/// a suppressed node from the source between the points its ends map to (a node this writes otherwise anchored at its start and end),
/// a JSX text's words as their masked text prints.
pub struct JsText<'a> {
    source: &'a str,
    code: StringBuilder<'a>,
    /// Where [`Self::code`] is in the source: the user's code, and the nodes this writes otherwise.
    runs: ArenaVec<'a, SourceRun>,
    /// Each text the code masks, as it prints, by its offset in [`Self::code`].
    masked: ArenaVec<'a, (u32, &'a str)>,
    /// The markup's IR, by the offset of its hole in [`Self::code`].
    parts: ArenaVec<'a, (u32, &'a [FormatElement<'a>])>,
}

impl<'a> JsText<'a> {
    pub fn new(source: &'a str, allocator: &'a oxc_allocator::Allocator) -> Self {
        Self {
            source,
            code: StringBuilder::new_in(allocator),
            runs: ArenaVec::new_in(&allocator),
            masked: ArenaVec::new_in(&allocator),
            parts: ArenaVec::new_in(&allocator),
        }
    }

    /// Writes `text`, which JS reads as it is.
    pub fn push(&mut self, text: &str) {
        self.code.push_str(text);
    }

    /// Writes `span` of the source, the user's code.
    pub fn copy(&mut self, span: Span) {
        self.runs.push(source_run(self.code.len(), span));
        self.push(span.slice(self.source));
    }

    /// Marks where source offset `at` is in the code: a node this writes otherwise starts or ends there.
    pub fn anchor(&mut self, at: u32) {
        self.runs.push(source_run(self.code.len(), Span::empty(at)));
    }

    /// Writes `text`, which JS reads with each of `masked` (ASCII characters) as `_`.
    pub fn mask(&mut self, text: &'a str, masked: &[char]) {
        let start = self.offset();
        let mut rest = text;
        while let Some(at) = rest.find(masked) {
            self.code.push_str(&rest[..at]);
            self.code.push_ascii_byte(b'_');
            rest = &rest[at + 1..];
        }
        self.code.push_str(rest);
        if rest.len() < text.len() {
            self.masked.push((start, text));
        }
    }

    /// Writes `span` of the source, which JS reads as one word of `_`s of its length.
    pub fn mask_all(&mut self, span: Span) {
        let text = span.slice(self.source);
        self.runs.push(source_run(self.code.len(), span));
        let at = self.offset();
        self.masked.push((at, text));
        self.code.push_ascii_byte_repeat(b'_', text.len());
    }

    /// Writes markup hole `ir` (`host_part`), `span` of the source, as an element of its line breaks
    /// (`<x⏎/>`; a template literal's `${}` reads them), with an end tag where `closed`, as the element it stands for has one (`<x></x>`).
    pub fn hole(&mut self, ir: ArenaVec<'a, FormatElement<'a>>, span: Span, closed: bool) {
        self.anchor(span.start);
        self.part(ir);
        self.code.push_str("<x");
        let breaks = span.slice(self.source).bytes().filter(|&b| b == b'\n').count();
        self.code.push_ascii_byte_repeat(b'\n', breaks);
        self.code.push_str(if closed { "></x>" } else { "/>" });
        self.anchor(span.end);
    }

    /// Writes attribute hole `ir` (`host_part`), `span` of the source, as a valueless attribute (`x`).
    pub fn attribute_hole(&mut self, ir: ArenaVec<'a, FormatElement<'a>>, span: Span) {
        self.anchor(span.start);
        self.part(ir);
        self.code.push_ascii_byte(b'x');
        self.anchor(span.end);
    }

    fn offset(&self) -> u32 {
        u32::try_from(self.code.len()).unwrap_or(u32::MAX)
    }

    fn part(&mut self, ir: ArenaVec<'a, FormatElement<'a>>) {
        let at = self.offset();
        self.parts.push((at, ir.into_arena_slice()));
    }

    /// Dispatches the text to JS ([`dispatch_js`]).
    pub fn dispatch(
        self,
        part: JsInAstroExpression,
        f: &HtmlishFormatter<'_, 'a>,
    ) -> Result<Option<ArenaVec<'a, FormatElement<'a>>>, OxcDiagnostic> {
        let Self { source, code, runs, masked, parts } = self;
        let runs = runs.into_arena_slice();
        let preformatted = Preformatted {
            source,
            runs,
            masked: masked.into_arena_slice(),
            parts: parts.into_arena_slice(),
        };
        dispatch_js(code.into_str(), Some(&part), Some(preformatted), runs, f)
    }
}

/// Dispatches `text`, Astro's JS (the host's own language: formatted under `embeddedLanguageFormatting: off` too),
/// its markup in `preformatted` ([`JsText`]); `Ok(None)` with no dispatcher.
/// `Err` where JS cannot parse it, its labels mapped to the file through `runs` (htmlish's AGENTS.md "Embedded languages", rule 2).
pub fn dispatch_js<'a>(
    text: &'a str,
    part: Option<&JsInAstroExpression>,
    preformatted: Option<Preformatted<'a>>,
    runs: &[SourceRun],
    f: &HtmlishFormatter<'_, 'a>,
) -> Result<Option<ArenaVec<'a, FormatElement<'a>>>, OxcDiagnostic> {
    let request = DispatchRequest {
        language: "tsx",
        text,
        input_kind: InputKind::Fragment,
        parent_context: part.map(|part| part as &dyn std::any::Any),
        preformatted,
        host_language: true,
    };
    match f.session().dispatch(request) {
        Ok(DispatchResponse::Formatted(EmbeddedIr { ir })) => Ok(Some(ir)),
        Ok(DispatchResponse::SyntaxError(mut err)) => {
            for label in &mut err.labels {
                label.set_span_offset(SourceRun::nearest_source(runs, label.offset()));
            }
            Err(err)
        }
        Ok(DispatchResponse::PreserveOriginal) | Err(_) => Ok(None),
    }
}

/// Writes what is between Astro expression `id`'s braces (a spread's after its `...`), its JS laid out by JS, as written with no dispatcher;
/// markup up to the `}` (`{<a/> && b}`, which Astro reads as children) as that markup.
pub fn write_expression<'a>(
    t: &'a Tree<'a>,
    id: NodeId,
    position: AstroExpressionPosition,
    tailwind_classes: bool,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    let NodeKind::AstroExpression(expression) = t.kind(id) else { return };
    // A hug breaks at its braces around code or markup; not around a spread, whose `...` is this host's text,
    // nor around no code, which JS lays out as JSX does an empty container (its line comment on lines of its own)
    let hugs_tags = position == AstroExpressionPosition::Child
        && !expression.spread
        && expression.kind != AstroExpressionKind::Empty
        && t.hugged_child(t.parent(id)) == Some(id);
    // Markup up to the `}` (`{<a/> && b}`), which Astro reads as children, its chunk's;
    // after a comment, laid out by JS as a container's, the chunk a hole (`format_expression`), as a line comment needs its line
    if expression.kind == AstroExpressionKind::Markup
        && let Some(chunk) = t.chunks(id).next()
        && Span::new(expression.code.start, t[chunk].span.start)
            .slice(t.source())
            .trim_ascii()
            .is_empty()
    {
        let markup = format_with(|f| write_chunk(t, chunk, f));
        if hugs_tags {
            // A text the markup ends in runs to the `}`, which Astro reads as that text's:
            // a line break before it would render, so it stays glued to a text ending in no whitespace (`{<a/>text}`)
            let ends_in_text = t[chunk].last_child.is_some_and(|last| t.is_text(last))
                && !t.source()[..expression.code.end as usize]
                    .ends_with(|c: char| c.is_ascii_whitespace());
            write!(
                f,
                group(&format_args!(
                    indent(&format_args!(soft_line_break(), markup)),
                    (!ends_in_text).then_some(soft_line_break())
                ))
            );
        } else {
            write!(f, markup);
        }
        return;
    }
    let position = if expression.kind == AstroExpressionKind::Empty {
        // No code (`{}`, `{/* c */}`): laid out by JS as JSX lays out an empty container
        AstroExpressionPosition::Empty
    } else if expression.spread {
        // A spread's, an attribute's or a child's (`{...items}`, which Astro renders as its value):
        // the comments and `...` before its argument the host's, as written
        write!(f, text(spread_head(t, id).slice(t.source()).trim_ascii_start()));
        AstroExpressionPosition::Spread
    } else {
        position
    };
    let code = expression.code;
    let part = JsInAstroExpression {
        position,
        markup_as_html: t.rules().expression_markup_as_html,
        tailwind_classes,
        hugs_tags,
    };
    match format_expression(t, id, code, part, f) {
        // The JS holds this host's markup at its holes (`host_part`);
        // a line comment it defers to the end of its line ends before the `}`, as in a JSX container
        Ok(Some(ir)) => {
            let ir = format_ir(ir);
            let framed = host_frame(&ir);
            if part.hugs_tags {
                write!(f, [group(&soft_block_indent(&framed)), line_suffix_boundary()]);
            } else {
                write!(f, [group(&framed), line_suffix_boundary()]);
            }
        }
        Ok(None) => write!(f, text(code.slice(t.source()))),
        // Code JS cannot parse fails the format (htmlish's AGENTS.md "Embedded languages", rule 2)
        Err(err) => f.context_mut().set_syntax_error(err),
    }
}

/// What is between spread `id`'s `{` and its argument: its `...`, and comments before it (`{/* c */ ...a}`).
pub(super) fn spread_head(t: &Tree<'_>, id: NodeId) -> Span {
    let NodeKind::AstroExpression(expression) = t.kind(id) else {
        unreachable!("a spread is an expression")
    };
    Span::new(t[id].span.start + 1, expression.code.start)
}

/// `a={a}`, which `astro.allowShorthand: true` prints `{a}`, in every mode.
pub(super) fn becomes_shorthand(t: &Tree<'_>, attribute: &Attribute<'_>) -> bool {
    let AttributeKind::AstroExpression(expression) = attribute.kind else { return false };
    attribute.value.is_some_and(|value| value.quote == Quote::Brace)
        && identifier(t, expression) == Some(attribute.name.slice(t.source()))
}

/// The code of Astro expression `id`, when it is an identifier only (ASCII, as an attribute's name can be).
fn identifier<'a>(t: &Tree<'a>, id: NodeId) -> Option<&'a str> {
    let NodeKind::AstroExpression(expression) = t.kind(id) else { return None };
    let code = expression.code.slice(t.source()).trim_ascii();
    is_ascii_identifier(code, false).then_some(code)
}

/// `name` is an ASCII JS identifier (`a`, `_a`, `$a1`), or a JSX one where `dash` (`a-b`).
pub(super) fn is_ascii_identifier(name: &str, dash: bool) -> bool {
    name.bytes().next().is_some_and(|b| b.is_ascii_alphabetic() || b == b'_' || b == b'$')
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'$' || (dash && b == b'-'))
}

/// The JS of Astro expression `id` (`code` of it), its markup chunks formatted first and given to JS at their holes:
/// every layout decision JS makes sees the markup it holds (a member chain reads whether it breaks).
/// The result is [`dispatch_js`]'s.
fn format_expression<'a>(
    t: &'a Tree<'a>,
    id: NodeId,
    code: Span,
    part: JsInAstroExpression,
    f: &mut HtmlishFormatter<'_, 'a>,
) -> Result<Option<ArenaVec<'a, FormatElement<'a>>>, OxcDiagnostic> {
    let source = t.source();
    let mut chunks = t.chunks(id).peekable();
    // No markup: the code as written, no copy
    if chunks.peek().is_none() {
        return dispatch_js(code.slice(source), Some(&part), None, &[source_run(0, code)], f);
    }
    let mut js = JsText::new(source, f.allocator());
    let mut at = code.start;
    for chunk in chunks {
        js.copy(Span::new(at, t[chunk].span.start));
        let ir = markup_ir(f, |f| write_chunk(t, chunk, f));
        js.hole(ir, t[chunk].span, false);
        at = t[chunk].span.end;
    }
    js.copy(Span::new(at, code.end));
    js.dispatch(part, f)
}

/// Writes markup chunk `chunk` of an Astro expression, and the space its text ends in where that renders (`{<b/> hello }world`):
/// the whitespace after the chunk is the expression's code, which Astro renders as the chunk's.
fn write_chunk<'a>(t: &'a Tree<'a>, chunk: NodeId, f: &mut HtmlishFormatter<'_, 'a>) {
    write!(f, group(&format_with(|f| write_children(t, chunk, false, f))));
    if t[chunk].last_child.is_some_and(|last| t.renders_trailing_space(last)) {
        write!(f, space());
    }
}

/// The IR of a markup hole: this host's, which JS writes at the hole (`host_part`).
pub(super) fn markup_ir<'a>(
    f: &mut HtmlishFormatter<'_, 'a>,
    write: impl Fn(&mut HtmlishFormatter<'_, 'a>),
) -> ArenaVec<'a, FormatElement<'a>> {
    f.format_to_vec(|f| write!(f, host_part(&format_with(|f| write(f)))))
}
