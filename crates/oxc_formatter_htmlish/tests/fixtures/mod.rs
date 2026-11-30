use std::path::Path;

use oxc_allocator::Allocator;
use oxc_formatter_htmlish::{
    AttributeSortOrder, HtmlishFormatOptions, HtmlishVariant, SortAttributesOptions,
    WhitespaceSensitivity, format, parse_for_format,
};
use oxc_formatter_tests::{FixtureFormatter, OptionValue, build_fixture_snapshot};

mod fingerprint;

/// `.vue` reads as Vue, `.xhtml` / `.xht` as XHTML, `.component.html` as Angular (as the example reads them).
fn variant_of(path: &Path) -> HtmlishVariant {
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("vue") => HtmlishVariant::Vue,
        Some("xhtml" | "xht") => HtmlishVariant::Xhtml,
        _ if path.to_string_lossy().ends_with(".component.html") => HtmlishVariant::Angular,
        _ => HtmlishVariant::Html,
    }
}

/// `true`, or `{ groups, order, ignoreCase }` as `.oxfmtrc.json` takes them.
fn sort_attributes(value: &OptionValue) -> Option<SortAttributesOptions> {
    if value.as_bool() == Some(false) {
        return None;
    }
    let groups: Vec<String> =
        value.get("groups").and_then(OptionValue::as_array).map_or_else(Vec::new, |groups| {
            groups.iter().filter_map(|g| g.as_str().map(String::from)).collect()
        });
    let order = match value.get("order").and_then(OptionValue::as_str) {
        Some("asc") => AttributeSortOrder::Asc,
        Some("desc") => AttributeSortOrder::Desc,
        _ => AttributeSortOrder::None,
    };
    let ignore_case = value.get("ignoreCase").and_then(OptionValue::as_bool).unwrap_or(true);
    Some(SortAttributesOptions::new(&groups, order, ignore_case).expect("valid groups"))
}

struct HtmlishHarness;

impl FixtureFormatter for HtmlishHarness {
    type Options = HtmlishFormatOptions;
    type Fingerprint = String;

    fn apply_option(options: &mut Self::Options, key: &str, value: &OptionValue) -> bool {
        match key {
            "htmlWhitespaceSensitivity" => {
                if let Some(s) = value.as_str() {
                    options.whitespace_sensitivity = match s {
                        "strict" => WhitespaceSensitivity::Strict,
                        "ignore" => WhitespaceSensitivity::Ignore,
                        _ => WhitespaceSensitivity::Css,
                    };
                }
            }
            "bracketSameLine" => {
                if let Some(b) = value.as_bool() {
                    options.bracket_same_line = b;
                }
            }
            "vueIndentScriptAndStyle" => {
                if let Some(b) = value.as_bool() {
                    options.vue_indent_script_and_style = b;
                }
            }
            "sortAttributes" => {
                options.sort_attributes = sort_attributes(value);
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
        let options = HtmlishFormatOptions { variant: variant_of(path), ..options.clone() };
        Ok(format(&allocator, source, options)?.print()?.into_code())
    }

    fn fingerprint(source: &str, path: &Path, options: &Self::Options) -> String {
        let options = HtmlishFormatOptions { variant: variant_of(path), ..options.clone() };
        let allocator = Allocator::default();
        let parsed = parse_for_format(&allocator, source, &options).expect("source should parse");
        // As `DialectRules::lowercase_known_names`, for a file of its own
        let fold_names = options.variant == HtmlishVariant::Html
            || (options.variant == HtmlishVariant::Vue && !parsed.root.sfc);
        fingerprint::fingerprint(
            parsed.source,
            parsed.root,
            fold_names,
            options.sort_attributes.is_some(),
        )
    }
}

fn test_file(path: &Path) {
    let snap = build_fixture_snapshot::<HtmlishHarness>(path);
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
