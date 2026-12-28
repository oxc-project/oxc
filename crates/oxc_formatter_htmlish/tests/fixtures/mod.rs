use std::path::Path;

use oxc_allocator::Allocator;
use oxc_formatter_htmlish::{
    AstroCompressHtml, HtmlishFormatOptions, HtmlishVariant, SvelteSortOrder,
    WhitespaceSensitivity, format, parse_for_format,
};
use oxc_formatter_tests::{FixtureFormatter, OptionValue, build_fixture_snapshot};

mod fingerprint;

/// `.vue` reads as Vue, `.xhtml` / `.xht` as XHTML, `.component.html` as Angular (as the example reads them).
fn variant_of(path: &Path) -> HtmlishVariant {
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("vue") => HtmlishVariant::Vue,
        Some("astro") => HtmlishVariant::Astro,
        Some("svelte") => HtmlishVariant::Svelte,
        Some("xhtml" | "xht") => HtmlishVariant::Xhtml,
        _ if path.to_string_lossy().ends_with(".component.html") => HtmlishVariant::Angular,
        _ => HtmlishVariant::Html,
    }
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
            "astroAllowShorthand" => {
                if let Some(b) = value.as_bool() {
                    options.astro_allow_shorthand = Some(b);
                }
            }
            "astroSkipFrontmatter" => {
                if let Some(b) = value.as_bool() {
                    options.astro_skip_frontmatter = b;
                }
            }
            "astroCompressHTML" => {
                options.astro_compress_html = match value.as_str() {
                    Some("html") => AstroCompressHtml::Html,
                    Some("none") => AstroCompressHtml::None,
                    // `jsx` lays out the template through JS, which this harness has no dispatcher for:
                    // it prints as written (`astro/jsx/without-dispatcher.astro`, by the default),
                    // and its layouts are tested in `apps/oxfmt/conformance/fixtures/astro`
                    _ => panic!(
                        "astroCompressHTML: expected \"html\" or \"none\", got {value} \
                         (jsx needs oxfmt's JS dispatcher: test it in apps/oxfmt)"
                    ),
                };
            }
            "svelteAllowShorthand" => {
                if let Some(b) = value.as_bool() {
                    options.svelte_allow_shorthand = Some(b);
                }
            }
            "svelteIndentScriptAndStyle" => {
                if let Some(b) = value.as_bool() {
                    options.svelte_indent_script_and_style = Some(b);
                }
            }
            "svelteSortOrder" => {
                let value = value.as_str().expect("svelteSortOrder: a string");
                options.svelte_sort_order = SvelteSortOrder::parse(value)
                    .unwrap_or_else(|e| panic!("svelteSortOrder: {e}"));
            }
            "vueIndentScriptAndStyle" => {
                if let Some(b) = value.as_bool() {
                    options.vue_indent_script_and_style = b;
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
        let options = HtmlishFormatOptions { variant: variant_of(path), ..options.clone() };
        Ok(format(&allocator, source, options)?.print()?.into_code())
    }

    fn fingerprint(source: &str, path: &Path, options: &Self::Options) -> String {
        let options = HtmlishFormatOptions { variant: variant_of(path), ..options.clone() };
        let allocator = Allocator::default();
        let parsed = parse_for_format(&allocator, source, &options).expect("source should parse");
        // As `DialectRules::lowercase_known_names`, for a file of its own
        let fold_names = options.variant == HtmlishVariant::Html
            || (options.variant == HtmlishVariant::Vue && !parsed.root.vue.sfc);
        fingerprint::fingerprint(
            parsed.source,
            parsed.root,
            fold_names,
            options.variant == HtmlishVariant::Svelte
                && options.svelte_sort_order != SvelteSortOrder::None,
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
