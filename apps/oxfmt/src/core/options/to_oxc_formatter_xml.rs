use oxc_formatter_core::{CoreFormatOptions, FormatOptions};
use oxc_formatter_xml::{QuoteAttributes, WhitespaceSensitivity, XmlFormatOptions};

use super::super::oxfmtrc::{
    FormatConfig, XmlQuoteAttributesConfig, XmlWhitespaceSensitivityConfig,
};

/// Convert `FormatConfig` into `XmlFormatOptions` for `oxc_formatter_xml`.
///
/// Prettier's `xml` languages consume the shared layout options plus
/// `xmlQuoteAttributes`, `xmlSelfClosingSpace`, `xmlSortAttributesByKey`,
/// `xmlWhitespaceSensitivity`, `bracketSameLine`, `singleAttributePerLine`.
///
/// NOTE: Pure field translation: `core` comes pre-validated from the
/// config-resolution gate (`validate()`), so this cannot fail.
pub fn to_oxc_formatter_xml(
    config: &FormatConfig,
    core_options: CoreFormatOptions,
) -> XmlFormatOptions {
    let mut options = XmlFormatOptions::default();
    options.apply_core(core_options);

    // [Prettier] bracketSameLine: boolean
    if let Some(bracket_same_line) = config.bracket_same_line {
        options.bracket_same_line = bracket_same_line;
    }
    // [Prettier] singleAttributePerLine: boolean
    if let Some(single_attribute_per_line) = config.single_attribute_per_line {
        options.single_attribute_per_line = single_attribute_per_line;
    }
    // [Prettier] xmlQuoteAttributes: "preserve" | "single" | "double"
    if let Some(quote_attributes) = config.xml_quote_attributes {
        options.quote_attributes = match quote_attributes {
            XmlQuoteAttributesConfig::Preserve => QuoteAttributes::Preserve,
            XmlQuoteAttributesConfig::Single => QuoteAttributes::Single,
            XmlQuoteAttributesConfig::Double => QuoteAttributes::Double,
        };
    }
    // [Prettier] xmlSelfClosingSpace: boolean
    if let Some(self_closing_space) = config.xml_self_closing_space {
        options.self_closing_space = self_closing_space;
    }
    // [Prettier] xmlSortAttributesByKey: boolean
    if let Some(sort_attributes_by_key) = config.xml_sort_attributes_by_key {
        options.sort_attributes_by_key = sort_attributes_by_key;
    }
    // [Prettier] xmlWhitespaceSensitivity: | "strict" | "preserve" | "ignore"
    if let Some(sensitivity) = config.xml_whitespace_sensitivity {
        options.whitespace_sensitivity = match sensitivity {
            XmlWhitespaceSensitivityConfig::Strict => WhitespaceSensitivity::Strict,
            XmlWhitespaceSensitivityConfig::Preserve => WhitespaceSensitivity::Preserve,
            XmlWhitespaceSensitivityConfig::Ignore => WhitespaceSensitivity::Ignore,
        };
    }

    options
}
