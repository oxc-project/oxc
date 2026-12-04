//! The printer: dispatch by node kind; elements, text and blocks get their own module,
//! besides the separators between siblings (`children`), the tag markers (`tag`) and attributes (`attribute`).

use oxc_allocator::ArenaVec;
use oxc_formatter_core::{
    Format, FormatElement, Formatter,
    builders::{FormatOnce, FormatWith, empty_line, group, hard_line_break, space, text, token},
    write,
};
use oxc_htmlish_parser::{
    Dialect,
    ast::{Interpolation, NodeId, NodeKind},
};

use crate::{context::HtmlishFormatContext, rules::TemplateExpressions, tree::Tree};

mod angular;
mod astro;
mod astro_jsx;
mod attribute;
mod block;
mod children;
mod element;
mod embed;
mod tag;
mod text;
mod vue;

pub use angular::JsInAngularTemplate;
pub use astro::{AstroExpressionPosition, JsInAstroExpression};
pub use embed::{CssInHtmlStyleAttribute, JsInHtmlEventHandler};
pub use vue::JsInVueTemplate;

use block::write_block;
use children::write_siblings;
use element::write_element;
use tag::{
    after_html_word, closing_end_borrowed, closing_end_marker, closing_tag_suffix,
    opening_start_borrowed, opening_start_marker, opening_tag_prefix, write_closing_tag_end,
    write_opening_tag_start,
};
use text::write_text;

pub type HtmlishFormatter<'buf, 'a> = Formatter<'buf, 'a, HtmlishFormatContext<'a>>;

/// `Format` impl for `&'static str` specialized to `HtmlishFormatContext`.
impl<'a> Format<'a, HtmlishFormatContext<'a>> for &'static str {
    #[inline]
    fn fmt(&self, f: &mut HtmlishFormatter<'_, 'a>) {
        write!(f, token(self));
    }
}

/// Wraps a re-entrant closure in a [`FormatWith`], its context pinned to [`HtmlishFormatContext`].
#[inline]
pub const fn format_with<'a, T>(formatter: T) -> FormatWith<T>
where
    T: Fn(&mut HtmlishFormatter<'_, 'a>),
{
    FormatWith::new(formatter)
}

/// Wraps a closure run once in a [`FormatOnce`], its context pinned to [`HtmlishFormatContext`].
#[inline]
pub const fn format_once<'a, T>(formatter: T) -> FormatOnce<T>
where
    T: FnOnce(&mut HtmlishFormatter<'_, 'a>),
{
    FormatOnce::new(formatter)
}

/// Writes a child's IR (a dispatched part), once.
pub fn format_ir<'a>(
    ir: ArenaVec<'a, FormatElement<'a>>,
) -> FormatOnce<impl FnOnce(&mut HtmlishFormatter<'_, 'a>)> {
    FormatOnce::new(move |f: &mut HtmlishFormatter<'_, 'a>| f.write_elements(ir))
}

pub fn write_root(f: &mut HtmlishFormatter<'_, '_>) {
    let t = f.context().tree();
    let skip = write_leading_frontmatter(t, f);
    if t.rules().jsx_template {
        astro_jsx::write_template(t, skip, f);
        return;
    }
    write!(
        f,
        group(&format_with(|f| {
            write_siblings(t, t.children(NodeId::DOCUMENT).skip(skip), false, f);
        }))
    );
}

/// Writes Astro's frontmatter where it starts the document, and the blank line after it where markup follows;
/// how many children that wrote, which the markup's group leaves out: no line break after the frontmatter opens it.
/// A text before its fence prints before it, as written: Astro's compiler renders nothing of it, but the formatter drops no text.
fn write_leading_frontmatter<'a>(t: &'a Tree<'a>, f: &mut HtmlishFormatter<'_, 'a>) -> usize {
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

fn write_child<'a>(t: &'a Tree<'a>, id: NodeId, f: &mut HtmlishFormatter<'_, 'a>) {
    if !t[id].suppressed {
        write_node(t, id, f);
        return;
    }
    let mut start = t[id].span.start as usize;
    if opening_start_borrowed(t, id) {
        start += opening_start_marker(t, id).len();
    }
    let mut end = end_with_content(t, id) as usize;
    // Whoever borrows the closing `>` prints it,
    // the parent included (DIVERGENCES.md#ignored-closing-end-once)
    if closing_end_borrowed(t, id) {
        end -= closing_end_marker(t, id).len();
    }
    let raw = t.source()[start..end].trim_ascii_end();
    write!(f, [opening_tag_prefix(t, id), text(raw), closing_tag_suffix(t, id)]);
}

/// Where a node's source ends, its content included: an unclosed element extends to its last child.
fn end_with_content(t: &Tree<'_>, id: NodeId) -> u32 {
    let end = t.source_end(id);
    match t.kind(id) {
        NodeKind::Element(el) if el.end_tag.is_none() => {
            t[id].last_child.map_or(end, |last| end.max(end_with_content(t, last)))
        }
        _ => end,
    }
}

fn write_node<'a>(t: &'a Tree<'a>, id: NodeId, f: &mut HtmlishFormatter<'_, 'a>) {
    let item = &t[id];
    match t.kind(id) {
        NodeKind::Element(_) | NodeKind::ConditionalComment(_) => write_element(t, id, f),
        NodeKind::ConditionalStart(_) | NodeKind::ConditionalEnd => {
            write_opening_tag_start(t, id, f);
            write_closing_tag_end(t, id, f);
        }
        NodeKind::Text(_) => write_text(t, id, f),
        NodeKind::Interpolation(interpolation) => {
            let expression = Interpolation::expression(item.span).slice(t.source());
            // Each its own type, borrowed as one
            let (vue, angular);
            // Vue and Angular decode a character reference before they read the code: one to a quote, in a string it re-quotes,
            // reads otherwise, so it prints as written (apps/oxfmt/DIVERGENCES.md#character-reference-in-code-as-written)
            let decodes_quote = |dialect| Interpolation::decodes_quote(expression, dialect);
            let formatted: Option<&dyn Format<'a, _>> = match t.rules().template_expressions {
                TemplateExpressions::Vue if !decodes_quote(Dialect::Vue) => {
                    vue = vue::dispatch_interpolation(t, expression, f).map(format_ir);
                    vue.as_ref().map(|ir| ir as _)
                }
                TemplateExpressions::Angular if !decodes_quote(Dialect::Angular) => {
                    angular = angular::format_interpolation(interpolation.angular.as_deref(), f);
                    angular.as_ref().map(|ir| ir as _)
                }
                // The parser reads `{{ }}` in Vue and Angular only
                _ => None,
            };
            write_opening_tag_start(t, id, f);
            embed::write_interpolation(t, id, expression, formatted, f);
            write_closing_tag_end(t, id, f);
        }
        NodeKind::DocType(doctype) => {
            let value = t.collapsed(doctype.value);
            write!(
                f,
                group(&format_with(|f| {
                    write_opening_tag_start(t, id, f);
                    write!(f, space());
                    // Its leading `html` lowercased (`<!DOCTYPE HTML PUBLIC …>`)
                    if let Some(rest) = after_html_word(value) {
                        write!(f, [text("html"), text(rest)]);
                    } else {
                        write!(f, text(value));
                    }
                }))
            );
            write_closing_tag_end(t, id, f);
        }
        NodeKind::AngularLetDeclaration(declaration) => {
            write!(f, opening_tag_prefix(t, id));
            if !angular::write_let(declaration, item.span.end, f) {
                write!(f, text(item.span.slice(t.source())));
            }
            write!(f, closing_tag_suffix(t, id));
        }
        // Comments and CDATA sections are printed as written,
        // a `</ div>` too (DIVERGENCES.md#end-tag-with-space-is-comment), and an omitted element's end tag (`</body>`).
        NodeKind::Comment(_)
        | NodeKind::Cdata
        | NodeKind::EndTag(_)
        | NodeKind::AngularIcuCase(_) => write!(
            f,
            [
                opening_tag_prefix(t, id),
                text(item.span.slice(t.source())),
                closing_tag_suffix(t, id)
            ]
        ),
        // An Angular ICU expression is printed as written too, as its message ID hashes it
        // (DIVERGENCES.md#angular-i18n-content-as-written); the text glued before it may print its `{`
        NodeKind::AngularIcu(_) => {
            let mut written = item.span.slice(t.source());
            if opening_start_borrowed(t, id) {
                written = &written[opening_start_marker(t, id).len()..];
            }
            write!(f, [opening_tag_prefix(t, id), text(written), closing_tag_suffix(t, id)]);
        }
        NodeKind::AngularBlock(block) => write_block(t, id, block, f),
        NodeKind::AstroFrontmatter(frontmatter) => {
            write!(f, opening_tag_prefix(t, id));
            astro::write_frontmatter(t, id, *frontmatter, f);
            write!(f, closing_tag_suffix(t, id));
        }
        NodeKind::AstroExpression(_) => {
            write_opening_tag_start(t, id, f);
            astro::write_expression(t, id, AstroExpressionPosition::Child, false, f);
            write_closing_tag_end(t, id, f);
        }
        NodeKind::AstroChunk => unreachable!("a chunk is written by its expression"),
        NodeKind::Document => unreachable!("the root is written by `write_root`"),
    }
}
