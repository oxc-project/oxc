//! Astro's own syntax: the frontmatter, and `{expr}` in text and attribute values,
//! whose JS goes to the session's dispatcher with its markup formatted first (`JsInAstroExpression`).

use oxc_allocator::{ArenaVec, StringBuilder};
use oxc_formatter_core::{
    DispatchRequest, DispatchResponse, EmbeddedIr, FormatElement, FormatOptions, InputKind,
    Placeholder, PlaceholderPiece,
    builders::{group, hard_line_break, host_frame, host_part, space, text},
    map_text_in_ir, write,
};
use oxc_htmlish_parser::Span;
use oxc_htmlish_parser::ast::{
    AstroElement, AstroExpression, AstroExpressionKind, AstroFrontmatter, Attribute, AttributeKind,
    NodeId, NodeKind, Quote,
};

use super::{
    HtmlishFormatter, attribute::write_tailwind_classes, children::write_children, format_ir,
    format_with,
};
use crate::tree::Tree;

/// Parent→child context for the JS of an Astro expression (`{expr}`, `a={expr}`), dispatched as TSX.
///
/// Its markup is a hole in the code ([`Self::MARKUP_HOLE`]), the `i`th of the request's `preformatted`, formatted first.
///
/// The host translates it into JS's `JsRoot` and `JsEmbeddedIn`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JsInAstroExpression {
    pub position: AstroExpressionPosition,
    /// Its markup hugs the code around it, in no parens (`DialectRules::expression_markup_hugs`).
    pub markup_hugs: bool,
    /// Its strings are Tailwind classes (`class={…}`, `class:list={…}`; `TailwindAttributes::binds`).
    pub tailwind_classes: bool,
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
    /// The template, its markup written as JSX (Astro's `jsx`, `print/astro_jsx.rs`).
    Markup,
    /// No code, only whitespace and comments (`{}`, `{/* c */}`), in text or an attribute's value: JS reads it as no expression.
    Empty,
}

impl JsInAstroExpression {
    /// The name of the `i`th markup hole, `oxfmt_js_{i}_` (as the other placeholders, `oxfmt_` and the language it is in),
    /// a JSX element JS writes the markup at (`print/embedded/host_markup.rs` in `oxc_formatter`),
    /// which the host hands JS as `JsEmbeddedIn::markup`.
    pub const MARKUP_HOLE: Placeholder<'static> =
        Placeholder { prefix: HOLE.prefix.split_at(1).1, suffix: HOLE.suffix };

    /// The elements whose direct text Astro's compiler passes to them as written in `jsx`, by name: components
    /// (withastro/compiler-rs#216), which the host hands JS as `JsEmbeddedIn::reads_raw_text`.
    pub const READS_RAW_TEXT: fn(&str) -> bool = AstroElement::is_component_name;

    /// The element that is the host's markup children in `jsx` (the template, an expression's roots),
    /// which the host hands JS as `JsEmbeddedIn::markup_children`.
    pub const MARKUP_CHILDREN: &'static str = "oxfmt_js_children";

    /// The attribute whose expression holds Tailwind classes besides JSX's (`class:list={…}`),
    /// which the host hands JS as `JsEmbeddedIn::tailwind_bound_attribute`.
    pub const TAILWIND_BOUND_ATTRIBUTE: &'static str = crate::tree::ASTRO_CLASS_LIST;
}

/// The start of the `i`th markup hole, `<oxfmt_js_{i}_`.
///
/// The rest is `⏎* />`: the element [`JsInAstroExpression::MARKUP_HOLE`] names.
/// No code of the user's holds one: every `<` where an operand goes starts a chunk.
const HOLE: Placeholder<'static> = Placeholder { prefix: "<oxfmt_js_", suffix: "_" };

/// A markup hole's end, after [`HOLE`] and its line breaks.
const HOLE_END: &str = " />";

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
        write!(f, "{...");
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
            (Some(_), Some(true), Some(identifier)) if name == identifier => {
                write!(f, ["{", text(identifier), "}"]);
            }
            // Laid out by JS, its markup by this
            (Some(_), ..) => {
                let position = if t.astro_element(element) == AstroElement::Component {
                    AstroExpressionPosition::Prop
                } else {
                    AstroExpressionPosition::Attribute
                };
                let tailwind = t.tailwind().is_some_and(|tailwind| tailwind.binds(name));
                write!(f, [text(name), "={"]);
                write_expression(t, expression, position, tailwind, f);
                write!(f, "}");
            }
            // A shorthand, a template literal
            _ => write!(f, text(attribute.span().slice(source))),
        }
        return true;
    }
    // A string its compiler reads as JS's, its escapes but no character reference: the value as written, in the quote HTML's rule picks
    if t.rules().component_props_as_written && t.astro_element(element) == AstroElement::Component {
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
        if !(prop_sorts_classes(t, name, value) && write_tailwind_classes(value, false, quote, f)) {
            write!(f, [text(quote), text(value), text(quote)]);
        }
        return true;
    }
    false
}

/// Component prop `name`'s value sorts its Tailwind classes: not one holding a `\\`, an escape the sort could move.
pub(super) fn prop_sorts_classes(t: &Tree<'_>, name: &str, value: &str) -> bool {
    t.tailwind().is_some_and(|tailwind| tailwind.holds(name)) && !value.contains('\\')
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
        let mut runs = SourceRuns::new_in(f.allocator());
        runs.push(0, frontmatter.code);
        if let Some(ir) = dispatch_js(code, None, &[], &runs, f) {
            write!(f, ["---", hard_line_break(), format_ir(ir), hard_line_break(), "---"]);
            return;
        }
    }
    write!(f, text(t[id].span.slice(t.source())));
}

/// Where each run of a text dispatched to JS was copied from in the source,
/// so that a syntax error JS finds in it points into the file.
pub struct SourceRuns<'a>(ArenaVec<'a, (u32, Span)>);

impl<'a> SourceRuns<'a> {
    pub fn new_in(allocator: &'a oxc_allocator::Allocator) -> Self {
        Self(ArenaVec::new_in(&allocator))
    }

    /// `span` of the source is at `at` in the text.
    pub fn push(&mut self, at: usize, span: Span) {
        self.0.push((u32::try_from(at).unwrap_or(u32::MAX), span));
    }

    /// Writes `span` of `source` at the end of `text`.
    pub fn copy(&mut self, text: &mut StringBuilder<'_>, source: &str, span: Span) {
        self.push(text.len(), span);
        text.push_str(span.slice(source));
    }

    /// The source offset of the text's `offset`; past a run's end (text the host wrote, a hole), the run's end.
    fn to_source(&self, offset: u32) -> u32 {
        let i = self.0.partition_point(|&(at, _)| at <= offset);
        match i.checked_sub(1).map(|i| self.0[i]) {
            Some((at, span)) => span.start + (offset - at).min(span.end - span.start),
            None => self.0.first().map_or(0, |(_, span)| span.start),
        }
    }
}

/// Dispatches `text`, Astro's JS (the host's own language: formatted under `embeddedLanguageFormatting: off` too),
/// its markup holes filled by `preformatted`; `None` with no dispatcher, or where JS cannot parse it,
/// whose error the format fails with (`HtmlishFormatContext::set_syntax_error`), pointing into the file through `runs`.
pub fn dispatch_js<'a>(
    text: &'a str,
    part: Option<&JsInAstroExpression>,
    preformatted: &[&'a [FormatElement<'a>]],
    runs: &SourceRuns<'_>,
    f: &mut HtmlishFormatter<'_, 'a>,
) -> Option<ArenaVec<'a, FormatElement<'a>>> {
    let request = DispatchRequest {
        language: "tsx",
        text,
        input_kind: InputKind::Fragment,
        parent_context: part.map(|part| part as &dyn std::any::Any),
        preformatted,
        host_language: true,
    };
    match f.session().dispatch(request) {
        Ok(DispatchResponse::Formatted(EmbeddedIr { ir })) => Some(ir),
        Ok(DispatchResponse::SyntaxError(mut err)) => {
            for label in &mut err.labels {
                label.set_span_offset(runs.to_source(label.offset()));
            }
            f.context_mut().set_syntax_error(err);
            None
        }
        Ok(DispatchResponse::PreserveOriginal) | Err(_) => None,
    }
}

/// Writes what is between Astro expression `id`'s braces (a spread's after its `...`), its JS laid out by JS, as written where it does not format;
/// markup up to the `}` (`{<a/> && b}`, which Astro reads as children) as that markup.
pub fn write_expression<'a>(
    t: &'a Tree<'a>,
    id: NodeId,
    position: AstroExpressionPosition,
    tailwind_classes: bool,
    f: &mut HtmlishFormatter<'_, 'a>,
) {
    let NodeKind::AstroExpression(expression) = t.kind(id) else { return };
    // Markup up to the `}` (`{<a/> && b}`), which Astro reads as children: the chunk's, the code around it (whitespace, comments) trimmed
    if expression.kind == AstroExpressionKind::Markup
        && let Some(chunk) = t.chunks(id).next()
    {
        let source = t.source();
        let before =
            Span::new(expression.code.start, t[chunk].span.start).slice(source).trim_ascii();
        let after = Span::new(t[chunk].span.end, expression.code.end).slice(source).trim_ascii();
        if !before.is_empty() {
            write!(f, [text(before), space()]);
        }
        write!(f, group(&format_with(|f| write_children(t, chunk, false, f))));
        if !after.is_empty() {
            write!(f, [space(), text(after)]);
        }
        return;
    }
    // No code (`{}`, `{/* c */}`): laid out by JS as JSX lays out an empty container
    let position = if expression.kind == AstroExpressionKind::Empty {
        AstroExpressionPosition::Empty
    } else {
        position
    };
    let part = JsInAstroExpression {
        position,
        markup_hugs: t.rules().expression_markup_hugs,
        tailwind_classes,
    };
    if let Some(ir) = format_expression(t, id, expression, part, f) {
        // The JS holds this host's markup at its holes (`host_part`)
        write!(f, group(&host_frame(&format_ir(ir))));
    } else {
        write!(f, text(expression.code.slice(t.source())));
    }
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

/// The JS of Astro expression `id`, its markup chunks formatted first and given to JS at their holes:
/// every layout decision JS makes sees the markup it holds (a member chain reads whether it breaks).
/// A hole has the chunk's line breaks, which a template literal's `${}` reads (`<oxfmt_js_0_⏎ />`).
fn format_expression<'a>(
    t: &'a Tree<'a>,
    id: NodeId,
    expression: &AstroExpression,
    part: JsInAstroExpression,
    f: &mut HtmlishFormatter<'_, 'a>,
) -> Option<ArenaVec<'a, FormatElement<'a>>> {
    let code = expression.code;
    let source = t.source();
    let allocator = f.allocator();
    let mut built = StringBuilder::new_in(allocator);
    let mut runs = SourceRuns::new_in(allocator);
    let mut markup = Vec::new();
    let mut written = Vec::new();
    let mut at = code.start;
    for chunk in t.chunks(id) {
        let span = t[chunk].span;
        runs.copy(&mut built, source, Span::new(at, span.start));
        HOLE.write(&mut built, markup.len());
        let chunk_source = span.slice(source);
        for _ in 0..chunk_source.matches('\n').count() {
            built.push('\n');
        }
        built.push_str(HOLE_END);
        written.push(chunk_source);
        // This host's IR, which JS writes at the hole (`host_part`)
        let ir = f.format_to_vec(|f| {
            write!(f, host_part(&group(&format_with(|f| write_children(t, chunk, false, f)))));
        });
        markup.push(ir.into_arena_slice());
        at = span.end;
    }
    // No markup: the code as written, no copy
    let code = if written.is_empty() {
        runs.push(0, code);
        code.slice(source)
    } else {
        runs.copy(&mut built, source, Span::new(at, code.end));
        built.into_str()
    };
    let ir = dispatch_js(code, Some(&part), &markup, &runs, f)?;
    if written.is_empty() {
        return Some(ir);
    }
    // A hole printed as written (a suppressed node, `// prettier-ignore`) goes back to its chunk as written
    let indent_width = f.options().indent_width();
    Some(map_text_in_ir(ir, allocator, &mut |text, out| {
        if !HOLE.is_in(text) {
            return false;
        }
        let mut restored = StringBuilder::new_in(allocator);
        let mut after_hole = false;
        for piece in HOLE.pieces(text) {
            match piece {
                PlaceholderPiece::Index(index) => match written.get(index) {
                    Some(chunk_source) => {
                        restored.push_str(chunk_source);
                        after_hole = true;
                    }
                    None => HOLE.write(&mut restored, index),
                },
                // A hole's tail, `⏎* />`, starts the run after it
                PlaceholderPiece::Text(run) => {
                    let tail = run.trim_start_matches('\n').strip_prefix(HOLE_END);
                    restored.push_str(tail.filter(|_| after_hole).unwrap_or(run));
                    after_hole = false;
                }
            }
        }
        out.push(FormatElement::text(restored.into_str(), indent_width));
        true
    }))
}
