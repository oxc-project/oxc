use napi::Either;
use napi_derive::napi;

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

/// What a `sourcemap: boolean | SourcemapOptions` option asks for.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Sourcemap {
    /// Generate a source map.
    pub enabled: bool,
    /// Add scope information to it.
    pub scopes: bool,
}

impl Sourcemap {
    /// Resolve a `sourcemap` option. An object enables source maps.
    pub fn resolve(option: Option<&Either<bool, SourcemapOptions>>) -> Self {
        match option {
            None | Some(Either::A(false)) => Self::default(),
            Some(Either::A(true)) => Self { enabled: true, scopes: false },
            Some(Either::B(options)) => {
                Self { enabled: true, scopes: options.scopes.unwrap_or(false) }
            }
        }
    }
}
