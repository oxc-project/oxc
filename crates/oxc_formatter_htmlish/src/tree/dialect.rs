//! What a dialect's reader makes of a node, asked where it applies:
//! Vue's single-file component blocks, Angular's ICU expressions and translated content,
//! Astro's expression chunks, Svelte's root sections and tags.

use oxc_htmlish_parser::ast::{Attribute, ElementKind, NodeId, NodeKind, SvelteTagKind};

use super::{SveltePart, Tree};

impl<'a> Tree<'a> {
    // Vue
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

    /// The reader runs `<script>` element `id`'s body as an ES module: one of `type="module"`, a Vue SFC's (`@vue/compiler-sfc` parses it so),
    /// a Svelte component's root one, and one Astro's compiler hoists; not a classic `<script>`, which a browser runs as a script,
    /// nor one whose `type` is an expression (Astro's `type={module}`), which the format cannot read.
    pub fn is_module_script(&self, id: NodeId) -> bool {
        self.tag(id) == "script"
            && (self.element(id).is_some_and(|el| {
                el.attributes.iter().any(|attribute| {
                    self.attribute_is(attribute.name.slice(self.source), "type")
                        && self.static_value(attribute) == Some("module")
                })
            }) || self.is_sfc_block(id)
                || self.is_svelte_root_block(id)
                || (self.rules.template_expressions == crate::rules::TemplateExpressions::Astro
                    && self.is_hoisted_script(id)))
    }

    // Angular
    /// An Angular ICU expression: printed as written (DIVERGENCES.md#angular-i18n-content-as-written),
    /// nothing breaks in it, and it lends only its `{` (to text glued before it).
    pub fn is_icu(&self, id: NodeId) -> bool {
        matches!(self.kind(id), NodeKind::AngularIcu(_))
    }

    /// `next` is a block that continues `prev` (`@if` … `@else`), printed after its `}`: one Angular connects to the primary block
    /// `prev` is or is connected to (`AngularBlock::connected`).
    pub fn continues_block(&self, prev: NodeId, next: NodeId) -> bool {
        matches!(self.kind(prev), NodeKind::AngularBlock(_))
            && matches!(self.kind(next), NodeKind::AngularBlock(next) if next.connected)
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

    // Astro
    /// The markup chunks of Astro expression `id`, in order.
    pub fn chunks(&self, id: NodeId) -> impl Iterator<Item = NodeId> + 'a {
        self.root.children(id).map(|(chunk, _)| chunk)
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

    // Svelte
    /// A Svelte tag that renders nothing where it is (`{@const}`, `{@debug}`, a declaration):
    /// the whitespace on both its sides is one run, as around a hidden element.
    pub fn is_svelte_hidden_tag(&self, id: NodeId) -> bool {
        matches!(self.kind(id), NodeKind::SvelteTag(tag)
            if matches!(tag.kind, SvelteTagKind::Const { .. } | SvelteTagKind::Debug | SvelteTagKind::Declaration))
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
}
