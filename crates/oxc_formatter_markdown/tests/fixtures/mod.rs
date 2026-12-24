use std::path::Path;

use oxc_allocator::Allocator;
use oxc_formatter_markdown::{
    MarkdownFormatOptions, MarkdownVariant, ProseWrap, QuoteStyle, format, parse_for_format,
};
use oxc_formatter_tests::{FixtureFormatter, OptionValue, build_fixture_snapshot};

mod fingerprint;

struct MarkdownHarness;

impl FixtureFormatter for MarkdownHarness {
    type Options = MarkdownFormatOptions;
    /// The semantic fingerprint (see `fingerprint.rs`): `parse(format(x)) ≅ parse(x)`.
    type Fingerprint = String;

    fn apply_option(options: &mut Self::Options, key: &str, value: &OptionValue) -> bool {
        match key {
            "proseWrap" => {
                if let Some(s) = value.as_str() {
                    options.prose_wrap = match s {
                        "always" => ProseWrap::Always,
                        "never" => ProseWrap::Never,
                        _ => ProseWrap::Preserve,
                    };
                }
            }
            "singleQuote" => {
                if let Some(b) = value.as_bool() {
                    options.quote_style = if b { QuoteStyle::Single } else { QuoteStyle::Double };
                }
            }
            "jsxSingleQuote" => {
                if let Some(b) = value.as_bool() {
                    options.jsx_quote_style =
                        if b { QuoteStyle::Single } else { QuoteStyle::Double };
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
        path: &Path,
        options: &Self::Options,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let allocator = Allocator::default();
        let options = MarkdownFormatOptions { variant: variant_of(path), ..*options };
        Ok(format(&allocator, source, options)?.print()?.into_code())
    }

    fn fingerprint(source: &str, path: &Path, _options: &Self::Options) -> String {
        let allocator = Allocator::default();
        let parsed =
            parse_for_format(&allocator, source, variant_of(path)).expect("source should parse");
        fingerprint::fingerprint(parsed.source, parsed.root)
    }
}

fn variant_of(path: &Path) -> MarkdownVariant {
    if path.extension().is_some_and(|extension| extension == "mdx") {
        MarkdownVariant::Mdx
    } else {
        MarkdownVariant::Markdown
    }
}

fn test_file(path: &Path) {
    // `insta::assert_snapshot!` is invoked from this file so the snapshot's
    // `source:` header records this consumer crate, not the shared harness.
    let snap = build_fixture_snapshot::<MarkdownHarness>(path);
    insta::with_settings!({
        snapshot_path => snap.path,
        prepend_module_to_snapshot => false,
        snapshot_suffix => "",
        omit_expression => true,
    }, {
        insta::assert_snapshot!(snap.name, snap.body);
    });
}

// Include auto-generated test functions from build.rs
include!(concat!(env!("OUT_DIR"), "/generated_tests.rs"));

// ---

/// Prettier prints an empty document as the empty string.
#[test]
fn empty_document() {
    let allocator = Allocator::default();
    for source in ["", "\n", "\n\n  \n"] {
        let formatted = format(&allocator, source, MarkdownFormatOptions::default())
            .expect("empty input should parse")
            .print()
            .expect("print should succeed")
            .into_code();
        assert_eq!(formatted, "", "{source:?}");
    }
}

/// A leading BOM is preserved (Prettier does the same).
#[test]
fn bom_is_preserved() {
    let allocator = Allocator::default();
    let formatted = format(&allocator, "\u{feff}# Title", MarkdownFormatOptions::default())
        .expect("BOM input should parse")
        .print()
        .expect("print should succeed")
        .into_code();
    assert_eq!(formatted, "\u{feff}# Title\n");
}
