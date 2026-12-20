use crate::{AstroCompressHtml, HtmlishVariant};

/// Which language `{{ }}` and code in attribute values are in (Vue's prints by `print/vue.rs`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TemplateExpressions {
    None,
    Vue,
    Angular,
    /// `{expr}` in text and in attributes, read by the parser (`NodeKind::AstroExpression`).
    Astro,
}

/// What the variant changes in the shared rules, resolved once per document.
#[derive(Clone, Copy)]
pub struct DialectRules {
    // Whitespace: what the dialect's reader keeps of it
    /// Vue's compiler drops whitespace with a line break between two elements and keeps a same-line one as a space.
    pub keeps_element_gap_kind: bool,
    /// Astro's `jsx` (its default `compressHTML`) reads whitespace as JSX does, so JS lays out the template as JSX (`print/astro/jsx.rs`):
    /// whitespace with a line break between two nodes and at an element's edge renders nothing, a same-line one is content.
    pub jsx_template: bool,
    /// Which elements' only child, a whitespace-only text, the dialect's compiler drops, which prints as none.
    pub lone_whitespace: LoneWhitespace,
    /// Astro's `html` and `none`: an empty `<slot />` renders nothing as a comment does,
    /// so an element of those and no whitespace keeps its edges glued (DIVERGENCES.md#comment-only-element-edges);
    /// `jsx` drops the line breaks printed there.
    pub empty_slot_counts_as_comment: bool,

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
    /// The language a JS `<script>` body is read in: TSX in Astro (`is:inline` too), as its compiler reads it.
    pub js_script_language: &'static str,
    /// Astro: a JS `<script src>` body is code, which its compiler reads as TSX (a syntax error fails the build), though nothing runs it;
    /// elsewhere no one reads it, and it prints as written.
    pub reads_script_src_body: bool,
    /// Astro: a `<script>` with no attribute but `src`, outside `<svg>`, `<noscript>` and `<template>`, is processed, bundled as an ES module;
    /// any other attribute makes it inline, as written for the browser.
    pub processes_scripts: bool,
    /// Astro's `html` and `none`: markup in an expression prints as HTML, as `prettier-plugin-astro` prints it there,
    /// hugging the code around it in no parens when it breaks (`=> <li>…</li>`); `jsx` prints it as JSX's, in parens (`=> (⏎  <li>…</li>⏎)`).
    pub expression_markup_as_html: bool,
    /// Astro: a component's prop value prints as written, a string its compiler reads as JS's (its escapes, no character reference).
    pub component_props_as_written: bool,

    // Structure: the dialect's own constructs
    /// Angular: control flow blocks can occur (checked before looking at a node's kind).
    pub has_blocks: bool,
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

impl DialectRules {
    /// `sfc`: a Vue file read as a single-file component, not as HTML.
    /// `standalone`: a file of its own, not a part embedded in another language.
    pub fn new(
        variant: HtmlishVariant,
        sfc: bool,
        standalone: bool,
        compress_html: AstroCompressHtml,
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
            expression_markup_as_html: variant == HtmlishVariant::Astro
                && compress_html != AstroCompressHtml::Jsx,
            component_props_as_written: variant == HtmlishVariant::Astro,
            js_script_language: if variant == HtmlishVariant::Astro { "tsx" } else { "js" },
            reads_script_src_body: variant == HtmlishVariant::Astro,
            processes_scripts: variant == HtmlishVariant::Astro,
            has_blocks: variant == HtmlishVariant::Angular,
            keeps_angular_content: variant == HtmlishVariant::Angular,
            vue_sfc: variant == HtmlishVariant::Vue,
            template_expressions: match variant {
                HtmlishVariant::Html | HtmlishVariant::Xhtml => TemplateExpressions::None,
                HtmlishVariant::Vue => TemplateExpressions::Vue,
                HtmlishVariant::Angular => TemplateExpressions::Angular,
                HtmlishVariant::Astro => TemplateExpressions::Astro,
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
