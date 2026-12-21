//! `schemars` as seen by `oxc_linter`.
//!
//! Re-exports all of `schemars`. Unless the `ruledocs` feature is enabled, the
//! `JsonSchema` *derive macro* is replaced by a no-op, so rule config schemas are only
//! compiled for documentation and schema generation. The `JsonSchema` *trait* and
//! everything else are always the real `schemars` items: an explicit import only
//! shadows the glob import in the macro namespace.

pub use schemars::*;

#[cfg(not(feature = "ruledocs"))]
pub use oxc_macros::JsonSchemaNoop as JsonSchema;
