//! Language-agnostic core for TypeScript content mappers.
//!
//! A content mapper is a pure function from one file of another language (Vue, Svelte, Astro, ...)
//! to TypeScript text plus mappings back to that file. It is owned by the language's maintainers.
//! This crate has no knowledge of any language: it validates a mapper's output, gives its text to
//! any Oxc tool, and maps the tool's spans and diagnostics back to the original file.
//!
//! ```text
//! original source ── content mapper ──> TransformResult ── MappedFile::new ──> Oxc tools
//!        ^                                                                          │
//!        └────────────────────────── spans and diagnostics ─────────────────────────┘
//! ```
//!
//! References:
//! * <https://github.com/microsoft/TypeScript/blob/main/docs/content_mappers/impl_content_mappers.md>

mod builder;
mod error;
mod mapped_file;
mod protocol;
#[cfg(feature = "serialize")]
mod serialize;
mod span_map;
mod utf16;

pub use builder::MappedTextBuilder;
pub use error::MappingError;
pub use mapped_file::{MappedFile, MappedSource};
pub use protocol::{
    DirectivePolicy, MappedDirective, MappedOutput, MapperDiagnostic, MapperDirectives,
    PositionEncoding, SpanFeatures, SpanKind, SpanMapping, TransformResult, UnusedExpectDirective,
};
pub use span_map::{Fidelity, SpanMap};
