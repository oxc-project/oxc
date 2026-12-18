//! What an embedded part's host reads of it ([`crate::format_to_ir`]), for the context: a file sets none of it.

use oxc_formatter_core::{FormatElement, Preformatted, SourceRun};
use oxc_span::Span;

use crate::{ExpressionLayout, ExpressionRoot, JsEmbeddedIn, QuoteStyle, ast_nodes::AstNodes};

use super::JsFormatContext;

/// What an embedded part's host reads of it ([`crate::format_to_ir`]); a file sets none of it.
#[derive(Default)]
pub(super) struct Embedding<'ast> {
    /// How its top-level statements end.
    top_level_semicolons: TopLevelSemicolons,
    /// The end of the top-level statement whose `;` [`TopLevelSemicolons::Separated`] writes, until a statement ending there prints it
    /// (see [`JsFormatContext::take_separator_at`]).
    separator_end: Option<u32>,
    /// The part is an expression ([`crate::JsRoot::Expression`]).
    expression_root: Option<ExpressionRoot>,
    /// See [`HostText`].
    host_text: Option<HostText<'ast>>,
    /// What its host does with the code ([`crate::format_to_ir`]'s `embedded_in`).
    embedded_in: JsEmbeddedIn,
}

/// How an embedded program's top-level statements end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TopLevelSemicolons {
    /// As `semi` says.
    #[default]
    AsOptions,
    /// The expression statement or variable declaration (by its span) prints without its semicolon, and no ASI guard.
    Omitted(Span),
    /// A `;` the program writes ends each statement but the last, and a lone one, so none needs an ASI guard (`semi: false`).
    Separated,
}

/// The host's syntax in the code ([`crate::format_to_ir`]'s `preformatted`), whose offsets are the code's:
/// the program's less [`Self::shift`], where the wrapper JS parses the code in ends.
pub struct HostText<'a> {
    pub(crate) preformatted: Preformatted<'a>,
    shift: u32,
    /// Each of the parts is written, or printed as written: a part neither is the host's content lost.
    done: Vec<bool>,
    /// A node printed as written has an end that maps nowhere in the source: it would print masked.
    unmapped: bool,
}

impl<'a> HostText<'a> {
    pub fn new(preformatted: Preformatted<'a>, shift: u32) -> Self {
        let done = vec![false; preformatted.parts.len()];
        Self { preformatted, shift, done, unmapped: false }
    }

    /// The index of the part for the node starting at program offset `start`, if any.
    pub(crate) fn part_index(&self, start: u32) -> Option<usize> {
        let at = start.checked_sub(self.shift)?;
        self.preformatted.parts.binary_search_by_key(&at, |&(at, _)| at).ok()
    }

    /// The host's IR for the node starting at program offset `start`, if any, marked written.
    pub(crate) fn take_markup(&mut self, start: u32) -> Option<&'a [FormatElement<'a>]> {
        let i = self.part_index(start)?;
        self.done[i] = true;
        Some(self.preformatted.parts[i].1)
    }

    /// A part was neither written nor printed as written, or a node printed as written would print masked:
    /// the host's content would be lost or changed.
    pub fn lost(&self) -> bool {
        self.unmapped || self.done.contains(&false)
    }

    /// `span` of the program, as the code's offsets.
    fn local(&self, span: Span) -> Option<(u32, u32)> {
        Some((span.start.checked_sub(self.shift)?, span.end.checked_sub(self.shift)?))
    }

    /// `span` as the host wrote it, from its source between where the ends map, its parts in it printed so;
    /// `None` where an end maps nowhere, which fails the part ([`Self::lost`]).
    pub(crate) fn verbatim(&mut self, span: Span) -> Option<&'a str> {
        let source = self.local(span).and_then(|(start, end)| {
            let parts = self.preformatted.parts;
            let from = parts.partition_point(|&(at, _)| at < start);
            let to = parts.partition_point(|&(at, _)| at < end);
            self.done[from..to].fill(true);
            let range = SourceRun::map_range(self.preformatted.runs, start, end)?;
            self.preformatted.source.get(range.start as usize..range.end as usize)
        });
        self.unmapped |= source.is_none();
        source
    }

    /// `span` of the code as it prints, in pieces: the code (`code`, by the program's offsets), and the texts the host masks in it as written.
    pub(crate) fn printed_pieces(
        &self,
        span: Span,
        code: impl Fn(u32, u32) -> &'a str,
    ) -> Option<Vec<&'a str>> {
        let (start, end) = self.local(span)?;
        // The code's offsets back in the program's
        let code = |from: u32, to: u32| code(from + self.shift, to + self.shift);
        let masked = self.preformatted.masked;
        let first =
            masked.partition_point(|&(from, text)| from as usize + text.len() <= start as usize);
        let mut masks = masked[first..].iter().take_while(|&&(from, _)| from < end).peekable();
        // No mask in it: `None`, which prints as the code
        masks.peek()?;
        let mut pieces = Vec::new();
        let mut at = start;
        for &(from, text) in masks {
            #[expect(clippy::cast_possible_truncation, reason = "the source's offsets are `u32`")]
            let to = (from + text.len() as u32).min(end);
            let from_here = from.max(at);
            if at < from_here {
                pieces.push(code(at, from_here));
            }
            pieces.push(&text[(from_here - from) as usize..(to - from) as usize]);
            at = to;
        }
        if at < end {
            pieces.push(code(at, end));
        }
        Some(pieces)
    }
}

impl<'ast> JsFormatContext<'ast> {
    pub(crate) fn set_embedded_in(&mut self, embedded_in: JsEmbeddedIn) {
        self.embedding.embedded_in = embedded_in;
    }

    pub(crate) fn set_top_level_semicolons(&mut self, semicolons: TopLevelSemicolons) {
        self.embedding.top_level_semicolons = semicolons;
    }

    pub(crate) fn top_level_semicolons(&self) -> TopLevelSemicolons {
        self.embedding.top_level_semicolons
    }

    pub(crate) fn set_separator_end(&mut self, end: u32) {
        self.embedding.separator_end = Some(end);
    }

    /// A statement ending at `end` prints the `;` [`TopLevelSemicolons::Separated`] writes as its own,
    /// whatever `semi` says, so its comments move behind it as any terminator's do.
    /// `true` once, for the innermost statement ending there (`if (a) b()`'s `b()`).
    pub(crate) fn take_separator_at(&mut self, end: u32) -> bool {
        let taken = self.embedding.separator_end == Some(end);
        if taken {
            self.embedding.separator_end = None;
        }
        taken
    }

    /// The quote of the HTML attribute the part is the value of ([`crate::JsEmbeddedIn::html_attribute_quote`]):
    /// strings print in the other, whatever they hold.
    pub(crate) fn html_attribute_quote(&self) -> Option<QuoteStyle> {
        self.embedding.embedded_in.html_attribute_quote
    }

    /// The host reads a pipe the code holds as `(a) | new (~"name")((x))` ([`crate::JsEmbeddedIn::pipes`]). A file has none.
    #[inline]
    pub(crate) fn reads_pipes(&self) -> bool {
        self.embedding.embedded_in.pipes
    }

    pub(crate) fn set_host_text(&mut self, host_text: HostText<'ast>) {
        self.embedding.host_text = Some(host_text);
    }

    /// The host's syntax in the code ([`crate::format_to_ir`]'s `preformatted`), if any.
    pub(crate) fn host_text(&self) -> Option<&HostText<'ast>> {
        self.embedding.host_text.as_ref()
    }

    pub(crate) fn host_text_mut(&mut self) -> Option<&mut HostText<'ast>> {
        self.embedding.host_text.as_mut()
    }

    /// The host prints its markup as HTML ([`crate::JsEmbeddedIn::markup_as_html`]).
    #[inline]
    pub(crate) fn markup_as_html(&self) -> bool {
        self.embedding.embedded_in.markup_as_html
    }

    /// The host's markup children element ([`crate::JsxMarkup::children`]).
    pub(crate) fn markup_children(&self) -> Option<&'static str> {
        self.embedding.embedded_in.jsx_markup.map(|markup| markup.children)
    }

    /// The host reads element `name`'s direct text as written ([`crate::JsxMarkup::reads_raw_text`]).
    pub(crate) fn reads_raw_text(&self, name: &oxc_ast::ast::JSXElementName<'_>) -> bool {
        self.embedding
            .embedded_in
            .jsx_markup
            .is_some_and(|markup| self.names(name, markup.reads_raw_text))
    }

    /// The host reads element `name`'s attribute strings as JS strings ([`crate::JsxMarkup::js_string_attributes`]).
    pub(crate) fn reads_js_string_attributes(
        &self,
        name: &oxc_ast::ast::JSXElementName<'_>,
    ) -> bool {
        self.embedding
            .embedded_in
            .jsx_markup
            .is_some_and(|markup| self.names(name, markup.js_string_attributes))
    }

    /// Element `name`, as written, is one `names` picks.
    fn names(&self, name: &oxc_ast::ast::JSXElementName<'_>, names: fn(&str) -> bool) -> bool {
        use oxc_ast::ast::JSXElementName;
        match name {
            JSXElementName::Identifier(name) => names(&name.name),
            JSXElementName::IdentifierReference(name) => names(&name.name),
            // A name of parts (`a.b`, `a:b`), as written
            _ => {
                let span = oxc_span::GetSpan::span(name);
                names(self.source_text.slice_range(span.start, span.end))
            }
        }
    }

    /// See [`crate::JsEmbeddedIn::tailwind_bound_attribute`].
    pub(crate) fn tailwind_bound_attribute(&self) -> Option<&'static str> {
        self.embedding.embedded_in.tailwind_bound_attribute
    }

    pub(crate) fn set_expression_root(&mut self, root: ExpressionRoot) {
        self.embedding.expression_root = Some(root);
    }

    /// `node` is the parent of an embedded expression's root ([`crate::JsRoot::Expression`]): the `Program` it prints under,
    /// whose wrapping statement is not printed. A file has none.
    ///
    /// Not an `AstNodes` variant of its own: one costs every node, as `AstNodes::span` no longer inlines.
    #[inline]
    pub(crate) fn is_embedded_root(&self, node: &AstNodes<'_, '_>) -> bool {
        matches!(node, AstNodes::Program(_)) && self.embedding.expression_root.is_some()
    }

    /// `node` reads as a JSX expression container, `Some(child)` (a child's, not an attribute's):
    /// one, or an embedded root laid out as its content ([`ExpressionLayout::JsxContainer`], Astro's `{a}`).
    #[inline]
    pub(crate) fn reads_as_jsx_container(&self, node: &AstNodes<'_, '_>) -> Option<bool> {
        match node {
            AstNodes::JSXExpressionContainer(container) => {
                Some(!matches!(container.parent(), AstNodes::JSXAttribute(_)))
            }
            node if self.is_embedded_root(node) => match self.expression_root()?.layout {
                ExpressionLayout::JsxContainer { child } => Some(child),
                _ => None,
            },
            _ => None,
        }
    }

    /// `node` is an embedded root laid out as a JSX spread attribute's argument ([`ExpressionLayout::JsxSpread`]):
    /// what JSX parens there it parens.
    #[inline]
    pub(crate) fn is_jsx_spread_root(&self, node: &AstNodes<'_, '_>) -> bool {
        self.is_embedded_root(node)
            && self
                .expression_root()
                .is_some_and(|root| matches!(root.layout, ExpressionLayout::JsxSpread))
    }

    pub(crate) fn expression_root(&self) -> Option<ExpressionRoot> {
        self.embedding.expression_root
    }
}
