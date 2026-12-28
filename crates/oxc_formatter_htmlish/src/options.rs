use oxc_formatter_core::{
    CoreFormatOptions, FormatOptions, IndentStyle, IndentWidth, LineEnding, LineWidth,
};
use oxc_htmlish_parser::Dialect;

/// HTML-based template language variant.
#[derive(Debug, Default, Clone, Copy, Eq, PartialEq)]
pub enum HtmlishVariant {
    /// Prettier's `parser: html` equivalent.
    #[default]
    Html,
    /// Prettier's `parser: vue` equivalent.
    Vue,
    /// Prettier's `parser: angular` equivalent.
    Angular,
    /// Prettier's `parser: html` on an XHTML file (`.xhtml`, `.xht`), which an XML parser may read:
    /// read and printed as HTML, but `/>` closes every element and the doctype keeps its case.
    Xhtml,
    /// An Astro component (`prettier-plugin-astro`'s `parser: astro`), read as its compiler reads it.
    Astro,
    /// A Svelte component (`prettier-plugin-svelte`'s `parser: svelte`), read as its compiler reads it.
    Svelte,
}

impl HtmlishVariant {
    pub(crate) fn to_dialect(self) -> Dialect {
        match self {
            Self::Html => Dialect::Html,
            Self::Xhtml => Dialect::Xhtml,
            Self::Vue => Dialect::Vue,
            Self::Angular => Dialect::Angular,
            Self::Astro => Dialect::Astro,
            Self::Svelte => Dialect::Svelte,
        }
    }
}

/// Format options for htmlish (HTML and the template languages built on it).
#[derive(Debug, Default, Clone, Eq, PartialEq)]
pub struct HtmlishFormatOptions {
    pub indent_style: IndentStyle,
    pub indent_width: IndentWidth,
    pub line_width: LineWidth,
    pub line_ending: LineEnding,
    pub variant: HtmlishVariant,
    /// Mirrors Prettier's `htmlWhitespaceSensitivity`.
    pub whitespace_sensitivity: WhitespaceSensitivity,
    /// Put the `>` of a multi-line start tag at the end of the last line. Mirrors Prettier's `bracketSameLine`.
    pub bracket_same_line: bool,
    /// Mirrors Prettier's `singleAttributePerLine`.
    pub single_attribute_per_line: bool,
    /// Indent the content of a Vue file's `<script>` and `<style>` blocks. Mirrors Prettier's `vueIndentScriptAndStyle`.
    pub vue_indent_script_and_style: bool,
    /// Astro: which whitespace its compiler drops, mirroring its `compressHTML` (`prettier-plugin-astro`'s `astroCompressHTML`).
    pub astro_compress_html: AstroCompressHtml,
    /// Astro: `a={a}` prints `{a}` (`Some(true)`), `{a}` prints `a={a}` (`Some(false)`), as written when `None`;
    /// only for an identifier named as the attribute. Mirrors `prettier-plugin-astro`'s `astroAllowShorthand`.
    pub astro_allow_shorthand: Option<bool>,
    /// Svelte: `a={a}` prints `{a}`, and `bind:a={a}` / `class:a={a}` print `bind:a` / `class:a` (`true`, the default when `None`),
    /// or each the other way (`false`); only for a name an identifier can be and code that is it, with no comment.
    /// Mirrors `prettier-plugin-svelte`'s `svelteAllowShorthand`.
    pub svelte_allow_shorthand: Option<bool>,
    /// Svelte: indent the content of a root `<script>` and `<style>` (`true`, the default when `None`).
    /// Mirrors `prettier-plugin-svelte`'s `svelteIndentScriptAndStyle`.
    pub svelte_indent_script_and_style: Option<bool>,
    /// Svelte: the order a component's sections print in, a blank line between them, or the order written.
    /// Mirrors `prettier-plugin-svelte`'s `svelteSortOrder`, whose default it defaults to.
    pub svelte_sort_order: SvelteSortOrder,
    /// Astro: the frontmatter prints as written. Mirrors `prettier-plugin-astro`'s `astroSkipFrontmatter`.
    pub astro_skip_frontmatter: bool,
    /// Astro under `compressHTML: jsx`: an attribute this crate writes (a `<pre>`'s, an attribute JSX cannot read) prefers `'`,
    /// as JS writes the rest of the template's. Mirrors Prettier's `jsxSingleQuote`.
    pub jsx_single_quote: bool,
    /// Sort Tailwind CSS classes (by the session's sorter, as prettier-plugin-tailwindcss does); `None` leaves them as they are.
    pub sort_tailwindcss: Option<SortTailwindcss>,
}

/// `prettier-plugin-svelte`'s `svelteSortOrder`: the order a component's sections print in, or the order written (`none`).
/// The default is the plugin's, `options-scripts-markup-styles`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvelteSortOrder {
    /// `none`: the sections stay in the order written.
    None,
    /// The sections in this order, a blank line between them.
    Sections([SvelteSection; 4]),
}

impl Default for SvelteSortOrder {
    fn default() -> Self {
        Self::Sections([
            SvelteSection::Options,
            SvelteSection::Scripts,
            SvelteSection::Markup,
            SvelteSection::Styles,
        ])
    }
}

/// A section of a Svelte component, as `svelteSortOrder` names it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvelteSection {
    /// `<svelte:options>`, and the comment right before it.
    Options,
    /// The root `<script>`s, `module` first, each with the comments right before it.
    Scripts,
    /// Everything else, in the order written.
    Markup,
    /// The root `<style>`, and the comments right before it.
    Styles,
}

impl SvelteSortOrder {
    /// Parses a `svelteSortOrder` value: `none`,
    /// or `options`, `scripts`, `markup` and `styles` joined with `-`, each once.
    ///
    /// # Errors
    /// Returns the expected form when `value` is neither.
    pub fn parse(value: &str) -> Result<Self, String> {
        if value == "none" {
            return Ok(Self::None);
        }
        let error = || {
            format!(
                "expected `none` or `options`, `scripts`, `markup` and `styles` joined with `-`, got `{value}`"
            )
        };
        let mut order = Vec::with_capacity(4);
        for name in value.split('-') {
            let section = match name {
                "options" => SvelteSection::Options,
                "scripts" => SvelteSection::Scripts,
                "markup" => SvelteSection::Markup,
                "styles" => SvelteSection::Styles,
                _ => return Err(error()),
            };
            if order.contains(&section) {
                return Err(error());
            }
            order.push(section);
        }
        order.try_into().map(Self::Sections).map_err(|_| error())
    }
}

/// `sortTailwindcss` as the session's sorter is configured.
#[derive(Debug, Default, Clone, Eq, PartialEq)]
pub struct SortTailwindcss {
    /// The attributes whose classes sort besides `class`.
    pub attributes: Vec<String>,
    /// The sorter keeps the classes' whitespace (`preserveWhitespace`).
    pub preserve_whitespace: bool,
}

/// Which whitespace Astro's compiler drops (its `compressHTML`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum AstroCompressHtml {
    /// Whitespace with a line break between two nodes or at an element's edge; a same-line one is content (Astro's default).
    #[default]
    Jsx,
    /// As HTML collapses it (`compressHTML: true`).
    Html,
    /// None (`compressHTML: false`).
    None,
}

/// Which whitespace between elements is significant.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum WhitespaceSensitivity {
    /// As the element's default CSS `display` says.
    #[default]
    Css,
    /// Every element is inline: all whitespace is significant.
    Strict,
    /// Every element is a block: no whitespace is significant.
    Ignore,
}

impl FormatOptions for HtmlishFormatOptions {
    fn indent_style(&self) -> IndentStyle {
        self.indent_style
    }

    fn indent_width(&self) -> IndentWidth {
        self.indent_width
    }

    fn line_width(&self) -> LineWidth {
        self.line_width
    }

    fn line_ending(&self) -> LineEnding {
        self.line_ending
    }

    fn apply_core(&mut self, core: CoreFormatOptions) {
        self.indent_style = core.indent_style;
        self.indent_width = core.indent_width;
        self.line_width = core.line_width;
        self.line_ending = core.line_ending;
    }
}
