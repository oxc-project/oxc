use crate::{AstroCompressHtml, HtmlishVariant, SvelteSortOrder, options::SvelteSection};

/// Which language `{{ }}` and code in attribute values are in (Vue's prints by `print/vue.rs`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TemplateExpressions {
    None,
    Vue,
    Angular,
    /// `{expr}` in text and in attributes, read by the parser (`NodeKind::AstroExpression`).
    Astro,
    /// Svelte's tags and blocks (`NodeKind::SvelteTag`, `NodeKind::SvelteBlock` and its `NodeKind::SvelteBranch`es) and the `{}` in its attributes.
    Svelte,
}

/// What the variant changes in the shared rules, resolved once per document.
#[derive(Clone, Copy)]
pub struct DialectRules {
    // Whitespace: what the dialect's reader keeps of it
    /// Vue's compiler drops whitespace with a line break between two elements and keeps a same-line one as a space.
    pub keeps_element_gap_kind: bool,
    /// Astro's `jsx` (its default `compressHTML`) reads whitespace as JSX does, so JS lays out the template as JSX (`print/astro/jsx.rs`):
    /// whitespace with a line break between two nodes and at an element's edge renders nothing, a same-line one is content.
    /// What follows from it, each read where it applies:
    /// a tag lends no marker but in an element this crate writes whole (`Builder::borrows`),
    /// `{" "}` is whitespace (`Builder::children`), a tag of one one-line string attribute does not break, as JSX's (`print/attribute.rs`),
    /// and the values this crate writes take `jsxSingleQuote`'s quote (`embed::prefers_single_quote`).
    pub jsx_template: bool,
    /// Which elements' only child, a whitespace-only text, the dialect's compiler drops, which prints as none.
    pub lone_whitespace: LoneWhitespace,
    /// Astro's `html` and `none`: an empty `<slot />` renders nothing as a comment does,
    /// so an element of those and no whitespace keeps its edges glued (DIVERGENCES.md#comment-only-element-edges);
    /// `jsx` drops the line breaks printed there.
    pub empty_slot_counts_as_comment: bool,
    /// What the compiler leaves out of the markup where it is written.
    pub left_out: LeftOut,

    // Names: how they match and print
    /// Known attribute names match case-insensitively (Prettier's HTML parser lowercases them;
    /// a Vue file read as HTML too, Angular never).
    pub names_ignore_case: bool,
    /// `<!DOCTYPE html>` prints `<!doctype html>` in a standalone HTML document, whose reader is an HTML parser
    /// (a Vue file read as HTML too), an Angular template (a `.html` file to Prettier), and an Astro file, which compiles to HTML;
    /// as written where embedded, in XHTML and a Vue single-file component
    /// (DIVERGENCES.md#doctype-case).
    pub lowercase_doctype: bool,
    /// A known HTML element's name and its known attributes print lowercase, as Prettier's HTML parser reads them:
    /// in a `.html` file and a Vue file read as HTML, whose reader is an HTML parser;
    /// as written where embedded, in XHTML, a Vue SFC and Angular (DIVERGENCES.md#tag-name-case).
    pub lowercase_known_names: bool,

    // Code: the parts in another language, and the values the compiler reads as code
    /// The language of `{{ }}` and the attribute values that are code.
    pub template_expressions: TemplateExpressions,
    /// HTML's `style` and `on*` values format as CSS and JS; not Svelte's, which reads them its own way
    /// (`style:` and `on:` beside them).
    pub formats_style_and_handler_values: bool,
    /// The language a JS `<script>` body is read in: TSX in Astro (`is:inline` too), as its compiler reads it.
    pub js_script_language: &'static str,
    /// Astro: a JS `<script src>` body is code, which its compiler reads as TSX (a syntax error fails the build), though nothing runs it;
    /// elsewhere no one reads it, and it prints as written.
    pub reads_script_src_body: bool,

    // Structure: the dialect's own constructs
    /// Angular's and Svelte's control flow blocks can occur (checked before looking at a node's kind).
    pub has_blocks: bool,
    /// Svelte: its parser ends a `<script>` / `<style>` only at a whole `</script>` / `</style>`, where HTML's takes `</script⏎>` too,
    /// so neither lends its end tag's `>` (`Tree::lends_no_closing_end`): split, the rest of the template would be the element's text.
    pub whole_raw_text_end_tags: bool,
    /// Svelte: a block's content edge is its fragment's, read as an element's content edge (`fragment_edges_trimmed`),
    /// where Angular drops a whitespace-only text there, so that whitespace there is in the run only in a text next to it (DIVERGENCES.md#angular-glued-block-markers).
    pub block_edges_are_fragment_edges: bool,
    /// Svelte: the document is a component's root fragment, which renders wherever the component goes,
    /// so its edges are a fragment's (`fragment_edges_trimmed`), not a document's, whose whitespace renders nothing.
    pub root_is_fragment: bool,
    /// Svelte: no whitespace at a fragment's edges renders (an element's content, a component's, a block's), as its compiler trims it
    /// (`clean_nodes`), but inside `pre` / `textarea` (`Facts::keeps_fragment_edges`), under `<svelte:options preserveWhitespace />`,
    /// and under `htmlWhitespaceSensitivity: "strict"`.
    pub fragment_edges_trimmed: bool,
    /// Svelte: a block in an inline run (`a {#if b}b{/if} c`) separates from its neighbors by a line that may stay a space,
    /// where Angular's always goes on lines of its own.
    pub inline_blocks: bool,
    /// Svelte: a `<template lang="pug">` (`type="text/pug"`) is Pug a preprocessor turns into markup before the compiler reads it,
    /// its content as written (`Tree::is_pug_template`).
    pub pug_templates: bool,
    /// Svelte: the order the root's sections print in (`svelteSortOrder`), `None` for the order written.
    pub svelte_sort_order: Option<[SvelteSection; 4]>,
    /// Angular: the content of an element with `i18n`, and an attribute's value marked by `i18n-x`, print as written (`Tree::keeps_angular_content`, `Tree::keeps_angular_value`).
    pub keeps_angular_content: bool,
    /// Vue: the root's elements but `html` are single-file component blocks (`<template>`, `<script>`, `<i18n>`),
    /// in a file read as HTML too, as Prettier reads them.
    pub vue_sfc: bool,
}

/// Which elements' only child, a whitespace-only text, a dialect's compiler drops ([`DialectRules::lone_whitespace`]).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LoneWhitespace {
    /// None's: it renders as the HTML parser reads it.
    Kept,
    /// A component's (Astro's, in every mode: `<Card> </Card>` passes no slot), but a custom element's (`<my-el>`, which keeps it as an HTML element does).
    DroppedInComponents,
    /// Every element's (Astro's `html`: `<span> </span>` is `<span></span>`, a slot's fallback too).
    Dropped,
}

/// What a dialect's compiler leaves out of the markup where it is written ([`DialectRules::left_out`]):
/// a whitespace with only that up to one edge of its parent, one at least, renders nothing
/// (`is_edge_whitespace` in `@astrojs/compiler-rs`: `<b><i>x</i> <style>…</style></b>` renders `<b><i>x</i></b>`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LeftOut {
    /// None (all but Astro).
    Nothing,
    /// An extracted `<style>` (Astro's `none`).
    Styles,
    /// An extracted `<style>`, a hoisted `<script>`, a comment (Astro's `jsx` and `html`).
    StylesScriptsComments,
}

impl DialectRules {
    /// `sfc`: a Vue file read as a single-file component, not as HTML.
    /// `standalone`: a file of its own, not a part embedded in another language.
    /// `keeps_svelte_edges`: Svelte's compiler keeps the whitespace at a fragment's edges, where the file says so (`SvelteRoot::preserve_whitespace`)
    /// or `"strict"` stands in for the build's `compilerOptions.preserveWhitespace`; whether it renders is then `htmlWhitespaceSensitivity`'s, as in HTML.
    pub fn new(
        variant: HtmlishVariant,
        sfc: bool,
        standalone: bool,
        compress_html: AstroCompressHtml,
        svelte_sort_order: SvelteSortOrder,
        keeps_svelte_edges: bool,
    ) -> Self {
        Self {
            keeps_element_gap_kind: variant == HtmlishVariant::Vue,
            jsx_template: variant == HtmlishVariant::Astro
                && compress_html == AstroCompressHtml::Jsx,
            lone_whitespace: match (variant, compress_html) {
                (HtmlishVariant::Astro, AstroCompressHtml::Html) => LoneWhitespace::Dropped,
                (HtmlishVariant::Astro, _) => LoneWhitespace::DroppedInComponents,
                _ => LoneWhitespace::Kept,
            },
            names_ignore_case: matches!(variant, HtmlishVariant::Html | HtmlishVariant::Xhtml)
                || (variant == HtmlishVariant::Vue && !sfc),
            empty_slot_counts_as_comment: variant == HtmlishVariant::Astro
                && compress_html != AstroCompressHtml::Jsx,
            left_out: match (variant, compress_html) {
                (HtmlishVariant::Astro, AstroCompressHtml::None) => LeftOut::Styles,
                (HtmlishVariant::Astro, _) => LeftOut::StylesScriptsComments,
                _ => LeftOut::Nothing,
            },
            js_script_language: if variant == HtmlishVariant::Astro { "tsx" } else { "js" },
            reads_script_src_body: variant == HtmlishVariant::Astro,
            formats_style_and_handler_values: variant != HtmlishVariant::Svelte,
            has_blocks: matches!(variant, HtmlishVariant::Angular | HtmlishVariant::Svelte),
            whole_raw_text_end_tags: variant == HtmlishVariant::Svelte,
            block_edges_are_fragment_edges: variant == HtmlishVariant::Svelte,
            root_is_fragment: variant == HtmlishVariant::Svelte,
            fragment_edges_trimmed: variant == HtmlishVariant::Svelte && !keeps_svelte_edges,
            pug_templates: variant == HtmlishVariant::Svelte,
            inline_blocks: variant == HtmlishVariant::Svelte,
            svelte_sort_order: match svelte_sort_order {
                SvelteSortOrder::Sections(order) if variant == HtmlishVariant::Svelte => {
                    Some(order)
                }
                _ => None,
            },
            keeps_angular_content: variant == HtmlishVariant::Angular,
            vue_sfc: variant == HtmlishVariant::Vue,
            template_expressions: match variant {
                HtmlishVariant::Html | HtmlishVariant::Xhtml => TemplateExpressions::None,
                HtmlishVariant::Vue => TemplateExpressions::Vue,
                HtmlishVariant::Angular => TemplateExpressions::Angular,
                HtmlishVariant::Astro => TemplateExpressions::Astro,
                HtmlishVariant::Svelte => TemplateExpressions::Svelte,
            },
            lowercase_doctype: standalone
                && (matches!(
                    variant,
                    HtmlishVariant::Html | HtmlishVariant::Angular | HtmlishVariant::Astro
                ) || (variant == HtmlishVariant::Vue && !sfc)),
            lowercase_known_names: standalone
                && (variant == HtmlishVariant::Html || (variant == HtmlishVariant::Vue && !sfc)),
        }
    }
}
