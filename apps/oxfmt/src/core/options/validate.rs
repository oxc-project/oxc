use oxc_formatter::SortImportsOptions;
use oxc_formatter_core::CoreFormatOptions;

use super::{
    super::oxfmtrc::{EmbeddedLanguageTagConfig, FormatConfig},
    to_core_options::to_core_options,
    to_oxc_formatter::to_sort_imports,
};

/// The artifacts of the validation gate:
/// every value whose derivation can fail, derived exactly once.
///
/// Downstream mapping (the format step and the option mappers) consumes these
/// instead of re-deriving, so it stays infallible.
#[derive(Debug)]
pub struct ValidatedOptions {
    pub core: CoreFormatOptions,
    pub sort_imports: Option<SortImportsOptions>,
}

/// The eager validation gate during config resolution.
/// For the `Prettier` strategy, it is the only safety net before values reach Prettier.
///
/// This runs every fallible conversion and returns the derived artifacts
/// (enumerated options are already rejected at deserialize time,
/// everything else is pure field translation).
///
/// # Errors
/// Returns an error if any option value is invalid.
pub fn validate(config: &FormatConfig) -> Result<ValidatedOptions, String> {
    validate_embedded_language_tags(config)?;
    Ok(ValidatedOptions { core: to_core_options(config)?, sort_imports: to_sort_imports(config)? })
}

/// `embeddedLanguageTags` accepts a supported language name or `false` per tag.
fn validate_embedded_language_tags(config: &FormatConfig) -> Result<(), String> {
    let Some(tags) = &config.embedded_language_tags else { return Ok(()) };
    for (tag, value) in tags {
        if tag.is_empty() {
            return Err("`embeddedLanguageTags` keys must be non-empty tag names".to_string());
        }
        if matches!(value, EmbeddedLanguageTagConfig::Disabled(true)) {
            return Err(format!(
                "Invalid `embeddedLanguageTags` value for tag `{tag}`: \
                 expected a supported language (\"css\", \"graphql\", \"html\", \"markdown\") or `false`"
            ));
        }
    }
    Ok(())
}
