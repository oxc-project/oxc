use oxc_formatter_core::FormatOptions;
use oxc_formatter_htmlish::{
    AstroCompressHtml, HtmlishFormatOptions, SvelteSortOrder, WhitespaceSensitivity,
};

use super::{
    super::oxfmtrc::{
        AstroCompressHtmlConfig, AstroUserConfig, FormatConfig, HtmlWhitespaceSensitivityConfig,
        SvelteConfig, SvelteUserConfig,
    },
    ValidatedOptions,
};

/// Convert `FormatConfig` into `HtmlishFormatOptions` for `oxc_formatter_htmlish`.
///
/// Prettier's `html` and `vue` languages consume the shared layout options plus
/// `htmlWhitespaceSensitivity`, `bracketSameLine`, `singleAttributePerLine` and `vueIndentScriptAndStyle`.
///
/// NOTE: Pure field translation:
/// `validated` comes from the config-resolution gate (`validate()`), so this cannot fail.
pub fn to_oxc_formatter_htmlish(
    config: &FormatConfig,
    validated: &ValidatedOptions,
) -> HtmlishFormatOptions {
    let mut options = HtmlishFormatOptions::default();
    options.apply_core(validated.core);

    // [Prettier] htmlWhitespaceSensitivity: "css" | "strict" | "ignore"
    if let Some(sensitivity) = config.html_whitespace_sensitivity {
        options.whitespace_sensitivity = match sensitivity {
            HtmlWhitespaceSensitivityConfig::Css => WhitespaceSensitivity::Css,
            HtmlWhitespaceSensitivityConfig::Strict => WhitespaceSensitivity::Strict,
            HtmlWhitespaceSensitivityConfig::Ignore => WhitespaceSensitivity::Ignore,
        };
    }
    // [Prettier] bracketSameLine: boolean
    if let Some(bracket_same_line) = config.bracket_same_line {
        options.bracket_same_line = bracket_same_line;
    }
    // [Prettier] singleAttributePerLine: boolean
    if let Some(single_attribute_per_line) = config.single_attribute_per_line {
        options.single_attribute_per_line = single_attribute_per_line;
    }
    // [Prettier] vueIndentScriptAndStyle: boolean
    if let Some(vue_indent_script_and_style) = config.vue_indent_script_and_style {
        options.vue_indent_script_and_style = vue_indent_script_and_style;
    }

    // [Prettier] jsxSingleQuote: boolean, for the attributes htmlish writes in an Astro template JS lays out
    if let Some(jsx_single_quote) = config.jsx_single_quote {
        options.jsx_single_quote = jsx_single_quote;
    }

    if let Some(AstroUserConfig::Object(astro)) = &config.astro {
        // [Prettier] astroCompressHTML: "jsx" | "html" | "none" (`astro.compressHTML`)
        if let Some(compress_html) = astro.compress_html {
            options.astro_compress_html = match compress_html {
                AstroCompressHtmlConfig::Jsx => AstroCompressHtml::Jsx,
                AstroCompressHtmlConfig::Html => AstroCompressHtml::Html,
                AstroCompressHtmlConfig::None => AstroCompressHtml::None,
            };
        }
        // [Prettier] astroAllowShorthand: boolean (`astro.allowShorthand`), unset keeps the form written
        options.astro_allow_shorthand = astro.allow_shorthand;
        // [Prettier] astroSkipFrontmatter: boolean (`astro.skipFrontmatter`)
        options.astro_skip_frontmatter = astro.skip_frontmatter.unwrap_or(false);
    }

    options.svelte_sort_order = to_svelte_sort_order(config);
    if let Some(SvelteUserConfig::Object(svelte)) = &config.svelte {
        // [Prettier] svelteAllowShorthand: boolean (`svelte.allowShorthand`), unset is `true`
        options.svelte_allow_shorthand = svelte.allow_shorthand;
        // [Prettier] svelteIndentScriptAndStyle: boolean (`svelte.indentScriptAndStyle`), unset is `true`
        options.svelte_indent_script_and_style = svelte.indent_script_and_style;
    }

    // [Oxfmt] sortTailwindcss: collect `class` (and `attributes`) classes for batch sorting.
    // napi only, like the JS / CSS mappers: the sorter itself is JS-side.
    #[cfg(feature = "napi")]
    {
        options.sort_tailwindcss =
            config.tailwind_config().map(|tw| oxc_formatter_htmlish::SortTailwindcss {
                attributes: tw.attributes.unwrap_or_default(),
                preserve_whitespace: tw.preserve_whitespace.unwrap_or(false),
            });
    }

    options
}

/// Prettier's `svelteSortOrder`: one of its choices (`svelte.sortOrder`), unset is `options-scripts-markup-styles`.
fn to_svelte_sort_order(config: &FormatConfig) -> SvelteSortOrder {
    match &config.svelte {
        Some(SvelteUserConfig::Object(SvelteConfig { sort_order: Some(order), .. })) => {
            // The choice's name, which the crate parses: the config's deserialization took only one
            let name = serde_json::to_value(order).expect("a choice serializes");
            SvelteSortOrder::parse(name.as_str().expect("a choice is a string"))
                .expect("every choice parses")
        }
        _ => SvelteSortOrder::default(),
    }
}
