//! The facts the printer needs besides the AST, as a table keyed by the parser's [`NodeId`].
//!
//! The AST is not rewritten; names, kinds and the tag table's verdict are read from it.
//! What the table adds:
//! - the nodes that print, linked by `parent` / `prev` / `next` / `first_child` / `last_child`:
//!   a whitespace-only text of a whitespace-insensitive parent is skipped (it becomes `has_*_spaces` of its neighbors),
//!   and the content of an element that reads as self-closing (`<my-el />`) follows it as siblings;
//! - CSS display and whitespace sensitivity, which depend on the options;
//! - facts the printer asks repeatedly (self-closing, `ends_in_text_like`, `prettier-ignore`).

mod build;
mod display;
mod names;
mod tailwind;

use oxc_allocator::{Allocator, ArenaVec, StringBuilder};
use oxc_htmlish_parser::{
    Span,
    ast::{
        AngularAttribute, AngularBlock, Attribute, AttributeKind, Element, ElementKind, Namespace,
        NodeId, NodeKind, Root, SvelteTagKind,
    },
};

pub use tailwind::{ASTRO_CLASS_LIST, TailwindAttributes};

use crate::{
    options::SvelteSection,
    rules::{DialectRules, LoneWhitespace},
};

pub use display::Display;

#[derive(Clone, Copy, Default)]
pub struct Facts {
    /// The span the node prints: a text in a whitespace-insensitive parent is trimmed.
    pub span: Span,
    /// The parent, siblings and children that print.
    pub parent: Option<NodeId>,
    pub prev: Option<NodeId>,
    pub next: Option<NodeId>,
    pub first_child: Option<NodeId>,
    pub last_child: Option<NodeId>,
    pub display: Display,
    /// Text, comments and an omitted element's end tag: printed without tags whose markers could be borrowed.
    pub text_like: bool,
    /// No children and no end tag: the start tag closes the node.
    /// Text-like nodes count too.
    pub self_closing: bool,
    /// CSS `white-space: pre*`: `pre`, `textarea`, `listing`, `plaintext`, `xmp`, outside SVG;
    /// an SVG `<text>`, or an element in one, under `xml:space="preserve"` (DIVERGENCES.md#svg-xml-space-preserve).
    /// Children keep their whitespace and indentation.
    pub pre_like: bool,
    /// `script` / `style`: children keep their whitespace.
    pub script_like: bool,
    /// A `pre` / `textarea` or a node inside one, whose fragments' edges Svelte keeps the whitespace of
    /// ([`DialectRules::fragment_edges_trimmed`]).
    pub keeps_fragment_edges: bool,
    /// Another element whose content the parser reads as no markup (Astro's `is:raw`, a Vue block that is no markup):
    /// it prints as written.
    pub raw: bool,
    /// The deepest last descendant is text-like, or the node itself is
    /// (an interpolation ends in its text).
    pub ends_in_text_like: bool,
    /// The node is pre-like without an end tag, or ends in one through its last children without end tags:
    /// what follows it up to the end tag that closes them is `pre` content.
    pub ends_in_pre: bool,
    /// The previous sibling is a suppression comment (`<!-- prettier-ignore -->`, `<!-- oxfmt-ignore -->`): the node prints as written.
    pub suppressed: bool,
    /// An SVG / MathML element, or one under it (`DialectRules::lowercase_known_names` only).
    pub foreign: bool,
    /// The tag name prints lowercase, written otherwise in the start or end tag (`Tree::printed_name`).
    pub lowercase_name: bool,
    /// An element of comments only and no whitespace, whose display leaves its edges free:
    /// they stay glued to keep it matching `:empty` (DIVERGENCES.md#comment-only-element-edges).
    pub glued_comments: bool,
    pub has_leading_spaces: bool,
    pub has_trailing_spaces: bool,
    pub leading_sensitive: bool,
    pub trailing_sensitive: bool,
    /// An element without children had only whitespace inside.
    pub has_dangling_spaces: bool,
    pub dangling_sensitive: bool,
    /// An element whose start tag absorbs `<!--[if X]><!-->` right before it and `<!--<![endif]-->` right after it
    /// (`<!--[if X]><!--><html><!--<![endif]-->`): those two comments, which do not print on their own.
    /// The start comment; the end comment is the element's first child.
    pub condition: Option<NodeId>,
    pub borrows: Borrows,
}

/// The tag markers a node prints for its neighbors (the borrow rules in `print/tag.rs`);
/// the owners omit them (`*_borrowed`).
#[derive(Clone, Copy, Default)]
pub struct Borrows {
    /// `<p\n  >123`: the first child prints its parent's opening `>`.
    pub parent_opening_end: bool,
    /// `<p></p\n>123`: the previous sibling's closing `>`.
    pub prev_closing_end: bool,
    /// `<p\n  ><a></a\n  ></p\n>`: the last child's closing `>`, before the node's own end tag.
    pub last_child_closing_end: bool,
    /// `123</p\n>`: the last text prints its parent's `</p`.
    pub parent_closing_start: bool,
    /// `123<p\n>`: the text prints its next sibling's `<p`.
    pub next_opening_start: bool,
}

impl Facts {
    /// Children keep their whitespace.
    pub fn whitespace_sensitive(&self) -> bool {
        self.pre_like || self.script_like || self.raw
    }

    /// Whitespace before the node is significant and there is none.
    pub fn glued_before(&self) -> bool {
        self.leading_sensitive && !self.has_leading_spaces
    }

    /// Whitespace after the node is significant and there is none.
    pub fn glued_after(&self) -> bool {
        self.trailing_sensitive && !self.has_trailing_spaces
    }

    /// Exactly one child prints.
    pub fn only_child(&self) -> Option<NodeId> {
        self.first_child.filter(|_| self.first_child == self.last_child)
    }
}

/// A Svelte component's root section taken out of the markup, printed in `svelteSortOrder` (`Tree::svelte_parts`):
/// the comments it moves with, then the `<svelte:options>`, root `<script>` or `<style>`.
pub struct SveltePart<'a> {
    pub section: SvelteSection,
    /// The comments it takes from the end of the markup, first in `nodes` (DIVERGENCES.md#svelte-sort-order-fixpoint).
    pub moved: usize,
    pub nodes: &'a [NodeId],
}

/// Where Svelte parts are taken out of the markup (`taken`, from the first's start to the last's end),
/// and the whitespace around them the markup reads as the gap there (`kept`).
struct Hole {
    taken: Span,
    kept: Span,
}

pub struct Tree<'a> {
    allocator: &'a Allocator,
    rules: DialectRules,
    root: &'a Root<'a>,
    source: &'a str,
    facts: ArenaVec<'a, Facts>,
    /// Texts whose merged value differs from their source
    /// (an element merged in had whitespace in a tag), sorted by `NodeId`.
    merged_texts: ArenaVec<'a, (NodeId, &'a str)>,
    /// See [`Self::vue_script_language`].
    vue_script_language: &'static str,
    /// See [`Self::tailwind`].
    tailwind: Option<TailwindAttributes<'a>>,
    /// See [`Self::svelte_parts`].
    svelte_parts: ArenaVec<'a, SveltePart<'a>>,
    /// In source order.
    holes: &'a [Hole],
}

impl std::ops::Index<NodeId> for Tree<'_> {
    type Output = Facts;

    fn index(&self, id: NodeId) -> &Facts {
        &self.facts[id.index()]
    }
}

impl<'a> Tree<'a> {
    pub fn source(&self) -> &'a str {
        self.source
    }

    /// The attributes whose Tailwind classes sort; `None` when none do.
    pub fn tailwind(&self) -> Option<&TailwindAttributes<'a>> {
        self.tailwind.as_ref()
    }

    pub fn kind(&self, id: NodeId) -> &'a NodeKind<'a> {
        &self.root[id].kind
    }

    pub fn rules(&self) -> DialectRules {
        self.rules
    }

    /// The dialect's compiler drops `parent`'s only child, a whitespace-only text ([`DialectRules::lone_whitespace`]),
    /// as Svelte drops one at a fragment's edges ([`DialectRules::fragment_edges_trimmed`]).
    pub fn drops_lone_whitespace(&self, parent: NodeId) -> bool {
        if self.rules.fragment_edges_trimmed && !self[parent].keeps_fragment_edges {
            return true;
        }
        match self.rules.lone_whitespace {
            LoneWhitespace::Kept => false,
            LoneWhitespace::Dropped => true,
            LoneWhitespace::DroppedInComponents => {
                self.element_kind(parent) == ElementKind::Component
            }
        }
    }

    /// What the dialect's compiler renders `id` as; [`ElementKind::Html`] for a node that is no element.
    pub fn element_kind(&self, id: NodeId) -> ElementKind {
        self.element(id).map_or(ElementKind::Html, |el| el.kind)
    }

    /// The document, or an Astro expression's markup chunk: what no tag contains, its edges no element's
    /// (whitespace there renders as at an inline element's edges in a chunk, `tree/build/sensitivity.rs`).
    pub fn is_flow_root(&self, id: NodeId) -> bool {
        id == NodeId::DOCUMENT || matches!(self.kind(id), NodeKind::AstroChunk)
    }

    /// A Vue single-file component block: an element of the root but `html`,
    /// in a file read as HTML too, as Prettier reads it (`DialectRules::vue_sfc`):
    /// the parser's `ElementKind::RootBlock`, which it marks in a file read as an SFC only, and the root's elements of one read as HTML.
    pub fn is_sfc_block(&self, id: NodeId) -> bool {
        self.rules.vue_sfc
            && self.root[id].parent == Some(NodeId::DOCUMENT)
            && self.element(id).is_some_and(|el| !el.key.eq_ignore_ascii_case("html"))
    }

    /// A Vue block whose content is no markup: a custom block (`<i18n>`), or a `<template lang="pug">`.
    /// By its name, not the parser's reading: a file read as HTML has its blocks too (`DialectRules::vue_sfc`), which the parser reads as markup.
    pub fn is_non_html_sfc_block(&self, id: NodeId) -> bool {
        self.is_sfc_block(id)
            && match self.tag(id) {
                "script" | "style" => false,
                "template" => self.lang(id).is_some_and(|lang| lang != "html"),
                _ => true,
            }
    }

    /// Element `id`'s `lang`; `lang=""` names none.
    pub fn lang(&self, id: NodeId) -> Option<&'a str> {
        self.attribute_value(id, "lang").filter(|lang| !lang.is_empty())
    }

    /// The value of element `id`'s attribute `name` (empty for one without a value).
    pub fn attribute_value(&self, id: NodeId, name: &str) -> Option<&'a str> {
        let attribute = self
            .element(id)?
            .attributes
            .iter()
            .find(|attribute| self.attribute_is(attribute.name.slice(self.source), name))?;
        Some(attribute.value.map_or("", |value| value.span.slice(self.source)))
    }

    /// The language a Vue file's template expressions are in: TS when one of its `<script>` blocks is,
    /// TSX for `lang="tsx"` (`apps/oxfmt/DIVERGENCES.md#tsx-in-vue-template-expressions`).
    pub fn vue_script_language(&self) -> &'static str {
        self.vue_script_language
    }

    /// A control flow block, Angular's, or a Svelte block or one of its branches: transparent, its markers print no box
    /// (`@if (a) {` … `}`, `{#if a}` … `{/if}`).
    pub fn is_block(&self, id: NodeId) -> bool {
        self.rules.has_blocks
            && matches!(
                self.kind(id),
                NodeKind::AngularBlock(_) | NodeKind::SvelteBlock(_) | NodeKind::SvelteBranch(_)
            )
    }

    /// A Svelte tag that renders nothing where it is (`{@const}`, `{@debug}`, a declaration):
    /// the whitespace on both its sides is one run, as around a hidden element.
    pub fn is_svelte_hidden_tag(&self, id: NodeId) -> bool {
        matches!(self.kind(id), NodeKind::SvelteTag(tag)
            if matches!(tag.kind, SvelteTagKind::Const { .. } | SvelteTagKind::Debug | SvelteTagKind::Declaration))
    }

    /// Node `id`'s markers lend nothing, no line break going between their characters:
    /// an Angular block's, which are no tags, an Astro fragment's `<>` / `</>`, which have no name to break after,
    /// and an Astro expression's markup chunk or an Angular `@let`, which have none.
    pub fn lends_no_marker(&self, id: NodeId) -> bool {
        self.is_block(id)
            || self.element(id).is_some_and(|el| el.key.is_empty())
            || matches!(self.kind(id), NodeKind::AstroChunk | NodeKind::AngularLetDeclaration(_))
    }

    /// A root `<script>` or `<style>` of a Svelte component, which its compiler reads apart from the markup.
    pub fn is_svelte_root_block(&self, id: NodeId) -> bool {
        self.rules.template_expressions == crate::rules::TemplateExpressions::Svelte
            && self.element_kind(id) == ElementKind::RootBlock
    }

    /// A `<template lang="pug">` (`type="text/pug"`) where a preprocessor reads it (`DialectRules::pug_templates`):
    /// its content prints as written, as `prettier-plugin-svelte` prints it with no Pug plugin.
    /// Pug only: a `lang` is HTML's language of the content too (`lang="en"`).
    pub fn is_pug_template(&self, id: NodeId) -> bool {
        self.rules.pug_templates
            && self.tag(id) == "template"
            && (self.lang(id) == Some("pug")
                || self.attribute_value(id, "type") == Some("text/pug"))
    }

    /// A Svelte component's root sections printed apart from the markup (`DialectRules::svelte_sort_order`),
    /// the `module` script first, each kind in the order written; the markup left is the document's children.
    pub fn svelte_parts(&self) -> &[SveltePart<'a>] {
        &self.svelte_parts
    }

    /// Whether the document prints a node.
    pub fn has_body(&self) -> bool {
        self[NodeId::DOCUMENT].first_child.is_some() || !self.svelte_parts.is_empty()
    }

    /// Whether more than one node prints at the document's root.
    pub fn has_many_roots(&self) -> bool {
        let markup = &self[NodeId::DOCUMENT];
        match self.svelte_parts.as_slice() {
            [] => markup.only_child().is_none(),
            [part] => markup.first_child.is_some() || part.nodes.len() > 1,
            _ => true,
        }
    }

    /// The language a Svelte component's code is in, every root script's (`SvelteRoot::typescript`).
    pub fn svelte_script_language(&self) -> &'static str {
        if self.root.svelte.typescript { "ts" } else { "js" }
    }

    /// An Angular ICU expression: printed as written (DIVERGENCES.md#angular-i18n-content-as-written),
    /// nothing breaks in it, and it lends only its `{` (to text glued before it).
    pub fn is_icu(&self, id: NodeId) -> bool {
        matches!(self.kind(id), NodeKind::AngularIcu(_))
    }

    /// Text `id` ends a markup chunk of an Astro expression in whitespace that renders (`{<b/> hello }world`):
    /// an Astro expression's code, which a chunk's edge is, renders it as the chunk's text.
    pub fn renders_trailing_space(&self, id: NodeId) -> bool {
        let item = &self[id];
        self.is_text(id)
            && item.next.is_none()
            && item.has_trailing_spaces
            && item.trailing_sensitive
            && matches!(self.kind(self.parent(id)), NodeKind::AstroChunk)
    }

    /// A node whose closing marker no neighbor prints, by its kind or its content's facts, so nothing breaks before it:
    /// an ICU expression's `}` ([`Self::is_icu`]), and an Astro expression's, which hugs its code as JSX's container does (`)}.`);
    /// and a Svelte element whose content's end is free ([`DialectRules::fragment_edges_trimmed`]):
    /// a line break goes there, before its end tag, which prints whole (`here⏎</a>.`).
    pub fn lends_no_closing_end(&self, id: NodeId) -> bool {
        matches!(
            self.kind(id),
            NodeKind::AngularIcu(_) | NodeKind::AstroExpression(_) | NodeKind::SvelteTag(_)
        ) || (self.rules.fragment_edges_trimmed
            && self.element(id).is_some()
            && self[id].last_child.is_some_and(|last| !self[last].trailing_sensitive))
    }

    /// `next` is a block that continues `prev` (`@if` … `@else`), printed after its `}`: one Angular connects to the primary block
    /// `prev` is or is connected to (`AngularBlock::connected`).
    pub fn continues_block(&self, prev: NodeId, next: NodeId) -> bool {
        matches!(self.kind(prev), NodeKind::AngularBlock(_))
            && matches!(self.kind(next), NodeKind::AngularBlock(next) if next.connected)
    }

    /// The block's name as Angular reads it ([`oxc_htmlish_parser::ast::AngularBlockKind::name`]);
    /// one it reports as written, whitespace collapsed unless it spans lines
    /// (`else\n if` is no `else if`, DIVERGENCES.md#angular-block-name-with-line-break).
    pub fn block_name(&self, block: &AngularBlock<'_>) -> &'a str {
        if let Some(name) = block.kind.name() {
            return name;
        }
        let name = block.name.slice(self.source);
        if name.contains('\n') { name } else { self.collapsed(block.name) }
    }

    /// A `display: none` element in a parent that renders: the whitespace on both its sides is one run
    /// (DIVERGENCES.md#script-display-none).
    #[inline]
    pub fn is_transparent(&self, id: NodeId) -> bool {
        self[id].display == Display::None
            && (self.element(id).is_some() || self.is_svelte_hidden_tag(id))
            && self[self.parent(id)].display != Display::None
    }

    /// An Angular element whose content prints as written: marked for translation (`i18n`),
    /// as its message ID hashes the content's source, whitespace included (DIVERGENCES.md#angular-i18n-content-as-written).
    pub fn keeps_angular_content(&self, id: NodeId) -> bool {
        self.marked_for_translation(id, "")
    }

    /// An attribute of an Angular element whose value prints as written:
    /// marked for translation by an `i18n-x` (`i18n-title` for `title`), its message ID hashing the value as written
    /// (DIVERGENCES.md#angular-i18n-content-as-written).
    pub fn keeps_angular_value(&self, id: NodeId, attribute: &Attribute<'_>) -> bool {
        self.marked_for_translation(id, attribute.name.slice(self.source))
    }

    /// Whether an Angular element has an `i18n` marker for `target`: `""` its content's, a name an attribute's (`i18n-x`).
    fn marked_for_translation(&self, id: NodeId, target: &str) -> bool {
        self.rules.keeps_angular_content
            && self.element(id).is_some_and(|el| {
                el.attributes.iter().any(|marker| {
                    matches!(&marker.kind, AttributeKind::Angular(i18n @ AngularAttribute::I18n)
                        if i18n.target(marker.name).slice(self.source) == target)
                })
            })
    }

    /// `{{ }}`, Astro's `{expr}`, or a Svelte tag that renders where it is (`{a}`, `{@html a}`, `{@render a()}`):
    /// text that holds its expression as an element holds its children.
    pub fn is_interpolation(&self, id: NodeId) -> bool {
        match self.kind(id) {
            NodeKind::Interpolation(_) | NodeKind::AstroExpression(_) => true,
            NodeKind::SvelteTag(_) => !self.is_svelte_hidden_tag(id),
            _ => false,
        }
    }

    /// `id`'s only child, an interpolation ([`Self::is_interpolation`]: a `{{ }}`, an Astro or Svelte `{}`) glued to both tags: it hugs them and breaks at its delimiters (`<b>{{⏎  x⏎}}</b>`).
    /// None for a block, whose children indent under its tag.
    pub fn hugged_child(&self, id: NodeId) -> Option<NodeId> {
        if self.is_block(id) {
            return None;
        }
        self[id].only_child().filter(|&only| {
            self.is_interpolation(only) && self[only].glued_before() && self[only].glued_after()
        })
    }

    /// A text or `{{ }}`: what renders as text, no markup.
    pub fn is_text_content(&self, id: NodeId) -> bool {
        self.is_text(id) || self.is_interpolation(id)
    }

    pub fn is_text(&self, id: NodeId) -> bool {
        matches!(self.kind(id), NodeKind::Text(_))
    }

    /// The markup chunks of Astro expression `id`, in order.
    pub fn chunks(&self, id: NodeId) -> impl Iterator<Item = NodeId> + 'a {
        self.root.children(id).map(|(chunk, _)| chunk)
    }

    pub fn element(&self, id: NodeId) -> Option<&'a Element<'a>> {
        match &self.root[id].kind {
            NodeKind::Element(el) => Some(el),
            _ => None,
        }
    }

    /// The tag name to print (DIVERGENCES.md#tag-name-case); empty for other nodes.
    #[inline]
    pub fn name(&self, id: NodeId) -> &'a str {
        self.element(id).map_or("", |el| self.printed_name(id, el, el.name.slice(self.source)))
    }

    /// A start or end tag's name `written`, or the element's lowercase name where it prints so (DIVERGENCES.md#tag-name-case).
    #[inline]
    pub fn printed_name(&self, id: NodeId, el: &Element<'a>, written: &'a str) -> &'a str {
        if self.name_prints_as_written(id, written) { written } else { el.key }
    }

    /// Whether a start or end tag's name `written` prints as written, not lowercase;
    /// htm's `<//>` closes as written.
    #[inline]
    pub fn name_prints_as_written(&self, id: NodeId, written: &str) -> bool {
        !self[id].lowercase_name || written == "/"
    }

    /// An attribute's name written `written` to print: as written, or Prettier's known name in lowercase
    /// (DIVERGENCES.md#tag-name-case).
    #[inline]
    pub fn attribute_name(&self, element: NodeId, written: &'a str) -> &'a str {
        if !self.rules.lowercase_known_names || !written.bytes().any(|b| b.is_ascii_uppercase()) {
            return written;
        }
        match self.element(element) {
            Some(el) if self.lowercases_names(element, el) => {
                names::known_attribute(el.key, written).unwrap_or(written)
            }
            _ => written,
        }
    }

    /// Whether the element's known names print lowercase: a known HTML element outside foreign content.
    /// `svg` / `math` themselves are known; under them Prettier keeps every name, `foreignObject`'s HTML too.
    pub fn lowercases_names(&self, id: NodeId, el: &Element<'a>) -> bool {
        !self[id].parent.is_some_and(|parent| self[parent].foreign)
            && (el.namespace == Namespace::Html || matches!(el.key, "svg" | "math"))
            && names::is_known_element(el.key)
    }

    /// Whether an attribute written `written` is the one named `name` (lowercase).
    /// Prettier lowercases only the attributes it knows for the element; any name here is close enough.
    pub fn attribute_is(&self, written: &str, name: &str) -> bool {
        if self.rules.names_ignore_case {
            written.eq_ignore_ascii_case(name)
        } else {
            written == name
        }
    }

    /// A text's value: its source, unless a merge rewrote it.
    pub fn text(&self, id: NodeId) -> &'a str {
        match self.merged_texts.binary_search_by_key(&id, |(text, _)| *text) {
            Ok(index) => self.merged_texts[index].1,
            Err(_) => self[id].span.slice(self.source),
        }
    }

    /// A conditional comment's condition or a doctype's value, whitespace collapsed.
    pub fn collapsed(&self, span: Span) -> &'a str {
        collapse_whitespace(self.allocator, span.slice(self.source))
    }

    /// The name the HTML tables are keyed by (the parser's, per dialect); empty for other nodes.
    pub fn tag(&self, id: NodeId) -> &'a str {
        self.element(id).map_or("", |el| el.key)
    }

    /// The HTML element a node lays out as: its tag, but `head` for a Svelte element rendering nothing where it is written
    /// (`ElementKind::SvelteRootMeta`: `<svelte:head>`'s content renders in the document's head, the others render nothing).
    pub fn ua_tag(&self, id: NodeId) -> &'a str {
        if self.element_kind(id) == ElementKind::SvelteRootMeta { "head" } else { self.tag(id) }
    }

    pub fn parent(&self, id: NodeId) -> NodeId {
        self[id].parent.expect("only the document has no parent")
    }

    /// The printed children, in order.
    pub fn children(&self, id: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        std::iter::successors(self[id].first_child, move |&child| self[child].next)
    }

    /// Where the content between the tags starts.
    pub fn content_start(&self, id: NodeId) -> u32 {
        if self[id].condition.is_some()
            && let Some(end) = self.root[id].first_child
        {
            return self.root[end].span.end;
        }
        match &self.root[id].kind {
            NodeKind::Element(el) => el.start_tag.end,
            NodeKind::ConditionalComment(comment) => comment.content.start,
            NodeKind::AngularBlock(block) => block.open.end,
            NodeKind::SvelteBranch(branch) => branch.open.end,
            _ => self[id].span.start,
        }
    }

    /// Where the end tag starts, when there is one.
    pub fn end_tag_start(&self, id: NodeId) -> Option<u32> {
        match &self.root[id].kind {
            NodeKind::Element(el) => el.end_tag.map(|tag| tag.span.start),
            NodeKind::ConditionalComment(comment) => Some(comment.content.end),
            NodeKind::AngularBlock(block) => block.close.map(|close| close.start),
            NodeKind::SvelteBlock(block) => Some(block.close.start),
            // A branch's content ends at the next branch's marker or the block's closing tag
            NodeKind::SvelteBranch(_) => Some(self.root[id].span.end),
            _ => None,
        }
    }

    /// An element without an end tag (closed by an ancestor's, a sibling's or the end of input)
    /// that does not read as self-closing.
    pub fn is_unclosed(&self, id: NodeId) -> bool {
        self.element(id).is_some_and(|el| el.end_tag.is_none()) && !self[id].self_closing
    }

    /// Where the node's own source ends:
    /// an element without an end tag ends at its start tag, children aside.
    pub fn source_end(&self, id: NodeId) -> u32 {
        match &self.root[id].kind {
            NodeKind::Element(el) if el.end_tag.is_none() => el.start_tag.end,
            _ => self[id].span.end,
        }
    }

    /// Line breaks in the gap `[from, to)` between two siblings, as [`Self::line_breaks`]:
    /// across Svelte parts taken out of the markup, those of the whitespace kept there ([`Hole`]).
    pub fn gap_line_breaks(&self, from: u32, to: u32) -> usize {
        match self.hole_between(from, to) {
            Some(hole) => self.line_breaks(hole.kept.start, hole.kept.end),
            None => self.line_breaks(from, to),
        }
    }

    /// The [`Hole`] in the gap `[from, to)` between two siblings: one at most, as one run of parts leaves one.
    fn hole_between(&self, from: u32, to: u32) -> Option<&Hole> {
        self.holes.iter().find(|hole| from <= hole.taken.start && hole.taken.end <= to)
    }

    /// Line breaks in `[from, to)`, counted up to 2:
    /// a gap is on the same line, the next line, or further.
    pub fn line_breaks(&self, from: u32, to: u32) -> usize {
        if from >= to {
            return 0;
        }
        memchr::memchr_iter(b'\n', &self.source.as_bytes()[from as usize..to as usize])
            .take(2)
            .count()
    }
}

/// `text` trimmed, with its whitespace runs collapsed to single spaces; borrowed when already so.
pub fn collapse_whitespace<'a>(allocator: &'a Allocator, text: &'a str) -> &'a str {
    let text = text.trim_ascii();
    let collapsed = text
        .as_bytes()
        .windows(2)
        .all(|pair| !pair[1].is_ascii_whitespace() || (pair[1] == b' ' && pair[0] != b' '));
    if collapsed {
        return text;
    }
    let mut out = StringBuilder::new_in(allocator);
    for (i, word) in text.split_ascii_whitespace().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(word);
    }
    out.into_str()
}
