use oxc_formatter_core::{CoreFormatOptions, FormatOptions};
use oxc_formatter_htmlish::{
    AttributeSortOrder, HtmlishFormatOptions, SortAttributesOptions, WhitespaceSensitivity,
};

use super::super::oxfmtrc::{
    FormatConfig, HtmlWhitespaceSensitivityConfig, SortAttributesUserConfig, SortOrderConfig,
};

/// Convert `FormatConfig` into `HtmlishFormatOptions` for `oxc_formatter_htmlish`.
///
/// Prettier's `html` and `vue` languages consume the shared layout options plus
/// `htmlWhitespaceSensitivity`, `bracketSameLine`, `singleAttributePerLine` and `vueIndentScriptAndStyle`.
///
/// NOTE: Pure field translation:
/// `core` and `sort_attributes` come pre-validated from the config-resolution gate (`validate()`), so this cannot fail.
pub fn to_oxc_formatter_htmlish(
    config: &FormatConfig,
    core_options: CoreFormatOptions,
    sort_attributes: Option<SortAttributesOptions>,
) -> HtmlishFormatOptions {
    let mut options = HtmlishFormatOptions::default();
    options.apply_core(core_options);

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

    // [Oxfmt] sortAttributes: compiled by the gate
    options.sort_attributes = sort_attributes;

    // [Oxfmt] sortTailwindcss: collect `class` (and `attributes`) classes for batch sorting.
    // napi only, like the JS / CSS mappers: the sorter itself is JS-side.
    #[cfg(feature = "napi")]
    {
        options.sort_tailwindcss =
            config.tailwind_config().map(|tw_config| tw_config.attributes.unwrap_or_default());
    }

    options
}

/// Compile `sortAttributes`' groups, `None` when sorting is off.
///
/// # Errors
/// Returns an error if a group is no valid regular expression.
pub(super) fn to_sort_attributes(
    config: &FormatConfig,
) -> Result<Option<SortAttributesOptions>, String> {
    let Some(sort_attributes) =
        config.sort_attributes.clone().and_then(SortAttributesUserConfig::into_config)
    else {
        return Ok(None);
    };
    let order = match sort_attributes.order {
        None => AttributeSortOrder::None,
        Some(SortOrderConfig::Asc) => AttributeSortOrder::Asc,
        Some(SortOrderConfig::Desc) => AttributeSortOrder::Desc,
    };
    SortAttributesOptions::new(
        &sort_attributes.groups.unwrap_or_default(),
        order,
        sort_attributes.ignore_case.unwrap_or(true),
    )
    .map(Some)
}
