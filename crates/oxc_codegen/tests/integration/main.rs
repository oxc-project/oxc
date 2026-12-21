#![expect(clippy::missing_panics_doc, clippy::literal_string_with_formatting_args)]
pub mod ascii_only;
pub mod clone_in;
pub mod comments;
pub mod esbuild;
pub mod js;
#[cfg(feature = "sourcemap")]
pub mod sourcemap;
#[cfg(feature = "sourcemap")]
pub mod sourcemap_scopes;
pub mod ts;

mod tester;

pub use tester::*;
