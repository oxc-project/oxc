use std::path::PathBuf;

use napi::Either;
use napi_derive::napi;

use oxc::diagnostics::OxcDiagnostic;
use oxc_relay::{RelayLanguage, RelayOptions};

/// Options for the Relay transform.
///
/// `lang`, `sourceType`, and `sourcemap` configure the surrounding Oxc
/// parse/codegen pipeline; the remaining fields mirror the options of
/// `babel-plugin-relay` / `@swc/plugin-relay`.
#[napi(object)]
#[derive(Default, Debug)]
pub struct TransformOptions {
    /// Treat the source as `js`, `jsx`, `ts`, `tsx`, or `dts`.
    #[napi(ts_type = "'js' | 'jsx' | 'ts' | 'tsx' | 'dts'")]
    pub lang: Option<String>,

    /// Treat the source as script, module, CommonJS, or infer it from syntax.
    #[napi(ts_type = "'script' | 'module' | 'commonjs' | 'unambiguous'")]
    pub source_type: Option<String>,

    /// Generate a source map. Pass `{ scopes: true }` to also add scope information.
    ///
    /// @default false
    #[napi(ts_type = "boolean | SourcemapOptions")]
    pub sourcemap: Option<Either<bool, SourcemapOptions>>,

    /// Directory `relay-compiler` emits all artifacts to (its
    /// `artifactDirectory` setting). When set, artifacts are imported via a
    /// relative path from the file being transformed to this directory; the
    /// path is computed lexically, so both must either be absolute or relative
    /// to the same base directory. When unset, artifacts are imported from the
    /// `__generated__` directory next to the file being transformed.
    pub artifact_directory: Option<String>,

    /// Artifact language, determining the imported file extension:
    /// `Name.graphql.ts` for `typescript`, `Name.graphql.js` otherwise.
    ///
    /// @default 'javascript'
    #[napi(ts_type = "'typescript' | 'javascript' | 'flow'")]
    pub language: Option<String>,

    /// Emit a hoisted default import per `graphql` tag instead of an inline
    /// `require()` call.
    ///
    /// Defaults to `true`, matching `babel-plugin-relay` since Relay v17.
    /// `@swc/plugin-relay` and Next.js default to `false`.
    ///
    /// @default true
    pub eager_es_modules: Option<bool>,
}

impl TransformOptions {
    pub(crate) fn resolve(self) -> Result<RelayOptions, OxcDiagnostic> {
        let language = match self.language.as_deref() {
            None => RelayLanguage::default(),
            Some("typescript") => RelayLanguage::Typescript,
            Some("javascript") => RelayLanguage::Javascript,
            Some("flow") => RelayLanguage::Flow,
            Some(value) => {
                return Err(OxcDiagnostic::error(format!("Invalid `language` option: `{value}`.")));
            }
        };
        Ok(RelayOptions {
            artifact_directory: self.artifact_directory.map(PathBuf::from),
            language,
            eager_es_modules: self.eager_es_modules.unwrap_or(true),
        })
    }
}

/// Source map options.
#[napi(object)]
#[derive(Debug, Default, Clone, Copy)]
pub struct SourcemapOptions {
    /// Add scope information to the source map: the `scopes` and `ranges` fields of the
    /// ECMA-426 Scopes proposal, which let debuggers show original function and variable names.
    ///
    /// @default false
    ///
    /// @see {@link https://github.com/tc39/ecma426/blob/main/proposals/scopes.md}
    pub scopes: Option<bool>,
}

impl SourcemapOptions {
    /// Resolve a `sourcemap: boolean | SourcemapOptions` option into whether to generate a source
    /// map, and whether to add scope information to it. An object enables source maps.
    pub fn resolve(option: Option<&Either<bool, Self>>) -> (bool, bool) {
        match option {
            None | Some(Either::A(false)) => (false, false),
            Some(Either::A(true)) => (true, false),
            Some(Either::B(options)) => (true, options.scopes.unwrap_or(false)),
        }
    }
}
