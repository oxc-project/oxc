use std::{path::Path, sync::Arc};

use tracing::instrument;

use oxc_allocator::Allocator;
use oxc_diagnostics::{OxcCode, OxcDiagnostic};
use oxc_formatter::{FormatReturn, Source};
use oxc_formatter_core::{FormatContext, FormatSession, Formatted, InputKind, Printed};
use oxc_formatter_json::{JsonFormatOptions, JsonVariant};
use oxc_formatter_yaml::YamlFormatOptions;

#[cfg(feature = "napi")]
use super::embed::take_tailwind_sort_error;
#[cfg(feature = "napi")]
use super::options::{
    inject_filepath, inject_opt_in_plugin_payloads, inject_parser, inject_tailwind_plugin_payload,
    to_prettier,
};
#[cfg(feature = "napi")]
use super::support::PrettierLanguage;
use super::{
    embed::TailwindSortErrorSink,
    embed::dispatcher::ResolvedDispatchConfig,
    options::{
        ValidatedOptions, to_oxc_formatter_graphql, to_oxc_formatter_json, to_oxc_formatter_toml,
        to_oxc_formatter_yaml, to_sort_package_json,
    },
    oxfmtrc::FormatConfig,
    support::{FormatStrategy, NativeLanguage},
};

/// A file's path and [`FormatStrategy`] with its resolved config, ready to format once given the source text.
///
/// Built by [`super::ConfigResolver::resolve`] or `resolve_for_api`,
/// where every fallible conversion already ran (`options::validate`).
/// So the per-formatter options are mapped from `config` + `validated` at the format step.
#[derive(Debug)]
pub struct FormatPlan {
    pub(crate) path: Arc<Path>,
    pub(crate) strategy: FormatStrategy,
    pub(crate) config: Arc<FormatConfig>,
    pub(crate) validated: Arc<ValidatedOptions>,
}

// ---

/// Result of [`SourceFormatter::format`].
///
/// Both variants contain the source text which was formatted.
/// Formatting consumes the [`Source`], so this is how the caller gets the source text back.
pub enum FormatResult<'a> {
    Success {
        // Only the language server reads this, and it's only compiled with `napi` feature
        #[cfg_attr(not(feature = "napi"), expect(dead_code))]
        source_text: &'a str,
        is_changed: bool,
        code: String,
    },
    Error {
        /// This is an empty string if the source is not valid UTF-8, or is too long to be parsed.
        source_text: &'a str,
        /// A diagnostic without labels does not tell which file it is about,
        /// the caller reports it with the path.
        diagnostics: Vec<OxcDiagnostic>,
    },
}

impl<'a> FormatResult<'a> {
    /// Create a [`FormatResult`] from the source text, and the formatted code or an error.
    fn new(
        source_text: &'a str,
        result: Result<String, OxcDiagnostic>,
        config: &FormatConfig,
    ) -> Self {
        match result {
            Ok(mut code) => {
                // Every formatter always ends with a newline (no option to disable it),
                // so trimming is enough without allocating a new string.
                if !config.insert_final_newline.unwrap_or(true) {
                    code.truncate(code.trim_end().len());
                }
                Self::Success { source_text, is_changed: source_text != code, code }
            }
            Err(err) => Self::Error { source_text, diagnostics: vec![err] },
        }
    }
}

#[derive(Default)]
pub struct SourceFormatter {
    #[cfg(feature = "napi")]
    external_services: Option<super::ExternalServices>,
}

impl SourceFormatter {
    /// Create a [`SourceFormatter`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Format a file following its plan.
    ///
    /// `source` holds the file's source text. Its `SourceType` is not used.
    /// The plan says what language the file is, and for JS/TS, the real `SourceType`.
    ///
    /// Formatting allocates in `source`'s allocator. The caller provides it,
    /// so that a caller which formats many files can reuse allocators.
    ///
    /// Formatting consumes `source`. The source text is returned in the [`FormatResult`].
    #[instrument(level = "debug", name = "oxfmt::format", skip_all, fields(path = %plan.path.display(), strategy = %plan.strategy.trace_label()))]
    pub fn format<'a>(&self, mut source: Source<'a>, plan: FormatPlan) -> FormatResult<'a> {
        // > Editors must not insert newlines in empty files when saving those files,
        // > even if insert_final_newline = true.
        // https://spec.editorconfig.org/#supported-pairs
        if source.is_all_whitespace() {
            // Blank source is always valid UTF-8, so `into_str` cannot fail
            let source_text = source.into_str().unwrap();
            return FormatResult::Success {
                source_text,
                is_changed: !source_text.is_empty(),
                code: String::new(),
            };
        }

        let allocator = source.allocator();
        let FormatPlan { path, strategy, config, validated } = plan;

        // JS/TS is parsed directly from the `Source`, without copying the source text.
        // The parser checks that the source is valid UTF-8.
        if let FormatStrategy::Native(NativeLanguage::Js(source_type)) = strategy {
            source.set_source_type(source_type);
            let tailwind_sort_error = TailwindSortErrorSink::default();
            let (source_text, result) =
                self.format_js(source, &path, &config, validated, &tailwind_sort_error);
            let result = attach_tailwind_sort_error(result, &tailwind_sort_error);
            return FormatResult::new(source_text, result, &config);
        }

        // All the other formatters take the source text as a `&str`
        let Ok(source_text) = source.into_str() else {
            // Same as the parser says for JS/TS
            let error = OxcDiagnostic::error("File appears to be binary");
            return FormatResult::Error { source_text: "", diagnostics: vec![error] };
        };

        let core = validated.core;
        // Roots with a session take options from their dispatch config,
        // others map them directly without building one.
        let tailwind_sort_error = TailwindSortErrorSink::default();
        let session_root = |dispatch_config: &Arc<ResolvedDispatchConfig>| {
            self.root_session(allocator, dispatch_config, &tailwind_sort_error)
        };
        let result = match strategy {
            FormatStrategy::Native(NativeLanguage::Js(_)) => {
                unreachable!("JS/TS is formatted above")
            }
            FormatStrategy::Native(NativeLanguage::Json(variant)) => {
                let options = to_oxc_formatter_json(&config, core, variant);
                Self::format_json(source_text, options, allocator)
            }
            FormatStrategy::PackageJson => {
                // `sort_package_json` only accepts strictly valid JSON,
                // but the `json-stringify` parser also accepts unquoted keys, trailing commas, etc.
                // So format without sorting rather than bailing out.
                let sorted = to_sort_package_json(&config).and_then(|options| {
                    sort_package_json::sort_package_json_with_options(source_text, &options).ok()
                });
                let options = to_oxc_formatter_json(&config, core, JsonVariant::JsonStringify);
                Self::format_json(sorted.as_deref().unwrap_or(source_text), options, allocator)
            }
            FormatStrategy::Native(NativeLanguage::Graphql) => {
                let options = to_oxc_formatter_graphql(&config, core);
                oxc_formatter_graphql::format(allocator, source_text, options).and_then(print)
            }
            FormatStrategy::Native(NativeLanguage::Css(variant)) => {
                let dispatch_config =
                    ResolvedDispatchConfig::for_root(Arc::clone(&config), validated, &path);
                let session = session_root(&dispatch_config);
                let options = dispatch_config.css_options(variant);
                oxc_formatter_css::format_with_session(&session, source_text, options)
                    .and_then(print)
            }
            FormatStrategy::Native(NativeLanguage::Yaml) => {
                let options = to_oxc_formatter_yaml(&config, core);
                Self::format_yaml(source_text, options, allocator)
            }
            // Mirroring Prettier's yaml embed: JSON if the whole text parses as JSON, YAML otherwise
            FormatStrategy::YamlRc => {
                let options = to_oxc_formatter_json(&config, core, JsonVariant::Json);
                Self::format_json(source_text, options, allocator).or_else(|_| {
                    let options = to_oxc_formatter_yaml(&config, core);
                    Self::format_yaml(source_text, options, allocator)
                })
            }
            FormatStrategy::Native(NativeLanguage::Markdown) => {
                let dispatch_config =
                    ResolvedDispatchConfig::for_root(Arc::clone(&config), validated, &path);
                let session = session_root(&dispatch_config);
                let options = dispatch_config.markdown_options();
                oxc_formatter_markdown::format_with_session(&session, source_text, options)
                    .and_then(print)
            }
            FormatStrategy::Native(NativeLanguage::Html(variant)) => {
                let dispatch_config =
                    ResolvedDispatchConfig::for_root(Arc::clone(&config), validated, &path);
                let session = session_root(&dispatch_config);
                let options = dispatch_config.htmlish_options(variant);
                oxc_formatter_htmlish::format_with_session(&session, source_text, options)
                    .and_then(print)
            }
            FormatStrategy::Native(NativeLanguage::Toml) => {
                let options = to_oxc_formatter_toml(&config, core);
                oxc_formatter_toml::format(allocator, source_text, options).and_then(print)
            }
            #[cfg(feature = "napi")]
            FormatStrategy::Prettier(language) => {
                self.format_by_prettier(source_text, &path, language, &config)
            }
        };
        let result = attach_tailwind_sort_error(result, &tailwind_sort_error);

        FormatResult::new(source_text, result, &config)
    }

    /// A `PhysicalFile` root session carrying the build's default services
    /// (`embed::services::for_root`).
    #[cfg_attr(not(feature = "napi"), expect(clippy::unused_self))]
    fn root_session<'a>(
        &self,
        allocator: &'a Allocator,
        dispatch_config: &Arc<ResolvedDispatchConfig>,
        tailwind_sort_error: &TailwindSortErrorSink,
    ) -> FormatSession<'a> {
        #[cfg(feature = "napi")]
        let services = super::embed::services::for_root(
            self.external_services(),
            dispatch_config,
            tailwind_sort_error,
        );
        #[cfg(not(feature = "napi"))]
        let services = super::embed::services::for_root(dispatch_config, tailwind_sort_error);
        FormatSession::with_services(allocator, InputKind::PhysicalFile, services)
    }

    /// Format JS/TS source.
    ///
    /// `source` is parsed in place. Returns the source text, and the formatted code or an error.
    fn format_js<'a>(
        &self,
        source: Source<'a>,
        path: &Path,
        config: &Arc<FormatConfig>,
        validated: Arc<ValidatedOptions>,
        tailwind_sort_error: &TailwindSortErrorSink,
    ) -> (&'a str, Result<String, OxcDiagnostic>) {
        #[cfg(feature = "detect_code_removal")]
        let source_type = source.source_type();

        let dispatch_config = ResolvedDispatchConfig::for_root(Arc::clone(config), validated, path);
        let session = self.root_session(source.allocator(), &dispatch_config, tailwind_sort_error);
        let options = dispatch_config.js_options();
        let FormatReturn { source_text, mut result } =
            oxc_formatter::format_with_session(&session, source, options);
        // The parser reports a source it could not parse at all (not valid UTF-8, or too long)
        // without labels, and only that.
        // Drop its code (TS1490), which means nothing to users, to read like other languages.
        if let Err(err) = &mut result
            && err.labels.is_empty()
        {
            err.code = OxcCode::default();
        }
        let result = result.and_then(print);

        #[cfg(feature = "detect_code_removal")]
        if let Ok(code) = &result
            && let Some(diff) = oxc_formatter::detect_code_removal(source_text, code, source_type)
        {
            unreachable!("Code removal detected in `{}`:\n{diff}", path.display());
        }

        (source_text, result)
    }

    /// Format `source_text` as JSON.
    fn format_json(
        source_text: &str,
        options: JsonFormatOptions,
        allocator: &Allocator,
    ) -> Result<String, OxcDiagnostic> {
        oxc_formatter_json::format(allocator, source_text, options).and_then(print)
    }

    /// Format `source_text` as YAML.
    fn format_yaml<'a>(
        source_text: &'a str,
        options: YamlFormatOptions,
        allocator: &'a Allocator,
    ) -> Result<String, OxcDiagnostic> {
        oxc_formatter_yaml::format(allocator, source_text, options).and_then(print)
    }
}

fn print<C: FormatContext>(formatted: Formatted<'_, C>) -> Result<String, OxcDiagnostic> {
    formatted
        .print()
        .map(Printed::into_code)
        .map_err(|err| OxcDiagnostic::error(format!("Failed to print formatted code\n{err}")))
}

/// Attach a Tailwind class sorting failure recorded during formatting to the format result.
///
/// The formatted code keeps the unsorted classes, but the run must not pretend the sort
/// succeeded: prettier-plugin-tailwindcss fails the file when its stylesheet cannot load,
/// so a misconfigured `sortTailwindcss.stylesheet` reports an error instead of passing
/// `--check` silently.
#[cfg(feature = "napi")]
fn attach_tailwind_sort_error(
    result: Result<String, OxcDiagnostic>,
    sort_error_sink: &TailwindSortErrorSink,
) -> Result<String, OxcDiagnostic> {
    match (result, take_tailwind_sort_error(sort_error_sink)) {
        // The formatting error wins: its parse failure means the sort never ran
        (result @ Err(_), _) | (result, None) => result,
        (Ok(_), Some(err)) => Err(OxcDiagnostic::error(format!(
            "Tailwind CSS class sorting failed; classes were left unsorted\n{err}"
        ))),
    }
}

/// The pure Rust build installs no Tailwind sorter, so no sort failure can be recorded.
#[cfg(not(feature = "napi"))]
fn attach_tailwind_sort_error(
    result: Result<String, OxcDiagnostic>,
    _sort_error_sink: &TailwindSortErrorSink,
) -> Result<String, OxcDiagnostic> {
    result
}

// ---

/// NAPI-only methods for `SourceFormatter`, handling Prettier delegation.
#[cfg(feature = "napi")]
impl SourceFormatter {
    #[must_use]
    pub fn with_external_services(
        mut self,
        external_services: Option<super::ExternalServices>,
    ) -> Self {
        self.external_services = external_services;
        self
    }

    /// The napi transport, installed by [`Self::with_external_services`] before any format run.
    fn external_services(&self) -> &super::ExternalServices {
        self.external_services
            .as_ref()
            .expect("`external_services` must exist when `napi` feature is enabled")
    }

    /// Format a file by delegating to Prettier,
    /// with plugin payloads injected when the parser can use them.
    #[instrument(level = "debug", name = "oxfmt::external::format_file", skip_all, fields(parser = %language.parser()))]
    fn format_by_prettier(
        &self,
        source_text: &str,
        path: &Path,
        language: PrettierLanguage,
        config: &FormatConfig,
    ) -> Result<String, OxcDiagnostic> {
        let mut prettier_options = to_prettier(config);
        inject_parser(&mut prettier_options, language.parser());
        inject_filepath(&mut prettier_options, path);

        // CSS/SCSS/Less also benefit, but they are formatted by `oxc_formatter_css`
        if matches!(language, PrettierLanguage::Glimmer) {
            inject_tailwind_plugin_payload(&mut prettier_options, config);
        }
        inject_opt_in_plugin_payloads(&mut prettier_options, language, config);

        self.external_services()
            .format_file(prettier_options, source_text)
            .map_err(OxcDiagnostic::error)
    }
}
