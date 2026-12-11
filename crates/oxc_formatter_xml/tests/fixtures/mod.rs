use std::path::Path;

use oxc_allocator::Allocator;
use oxc_formatter_tests::{FixtureFormatter, OptionValue, build_fixture_snapshot};
use oxc_formatter_xml::{
    QuoteAttributes, WhitespaceSensitivity, XmlFormatOptions, format, parse_for_format,
};

mod fingerprint;

struct XmlHarness;

impl FixtureFormatter for XmlHarness {
    type Options = XmlFormatOptions;
    type Fingerprint = String;

    fn apply_option(options: &mut Self::Options, key: &str, value: &OptionValue) -> bool {
        match key {
            "xmlWhitespaceSensitivity" => {
                if let Some(s) = value.as_str() {
                    options.whitespace_sensitivity = match s {
                        "ignore" => WhitespaceSensitivity::Ignore,
                        "preserve" => WhitespaceSensitivity::Preserve,
                        _ => WhitespaceSensitivity::Strict,
                    };
                }
            }
            "xmlQuoteAttributes" => {
                if let Some(s) = value.as_str() {
                    options.quote_attributes = match s {
                        "single" => QuoteAttributes::Single,
                        "double" => QuoteAttributes::Double,
                        _ => QuoteAttributes::Preserve,
                    };
                }
            }
            "xmlSelfClosingSpace" => {
                if let Some(b) = value.as_bool() {
                    options.self_closing_space = b;
                }
            }
            "xmlSortAttributesByKey" => {
                if let Some(b) = value.as_bool() {
                    options.sort_attributes_by_key = b;
                }
            }
            "bracketSameLine" => {
                if let Some(b) = value.as_bool() {
                    options.bracket_same_line = b;
                }
            }
            "singleAttributePerLine" => {
                if let Some(b) = value.as_bool() {
                    options.single_attribute_per_line = b;
                }
            }
            _ => return false,
        }
        true
    }

    fn format(
        source: &str,
        _path: &Path,
        options: &Self::Options,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let allocator = Allocator::default();
        Ok(format(&allocator, source, options.clone())?.print()?.into_code())
    }

    fn fingerprint(source: &str, _path: &Path, options: &Self::Options) -> String {
        let allocator = Allocator::default();
        let parsed = parse_for_format(&allocator, source, options).expect("source should parse");
        fingerprint::fingerprint(parsed.source, parsed.root)
    }
}

fn test_file(path: &Path) {
    let snap = build_fixture_snapshot::<XmlHarness>(path);
    insta::with_settings!({
        snapshot_path => snap.path,
        prepend_module_to_snapshot => false,
        snapshot_suffix => "",
        omit_expression => true,
    }, {
        insta::assert_snapshot!(snap.name, snap.body);
    });
}

include!(concat!(env!("OUT_DIR"), "/generated_tests.rs"));
