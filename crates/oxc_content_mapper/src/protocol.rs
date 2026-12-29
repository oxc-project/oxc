use bitflags::bitflags;

use oxc_span::Span;

/// Unit of every offset in a [`TransformResult`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize, serde::Deserialize))]
pub enum PositionEncoding {
    #[cfg_attr(feature = "serialize", serde(rename = "utf-8"))]
    Utf8,
    /// The encoding of mappers written in JavaScript.
    #[cfg_attr(feature = "serialize", serde(rename = "utf-16"))]
    Utf16,
}

/// How positions in a virtual span relate to its original span.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SpanKind {
    /// Both texts are identical, so positions map one-to-one.
    Verbatim = 0,
    /// The spans correspond only as a whole.
    Atom = 1,
    /// An [`SpanKind::Atom`] whose two texts name the same entity.
    Alias = 2,
}

bitflags! {
    /// Language service features a mapping takes part in. Diagnostics are always mapped.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct SpanFeatures: u32 {
        const HOVER = 1 << 0;
        const SIGNATURE_HELP = 1 << 1;
        const COMPLETION = 1 << 2;
        const DEFINITION = 1 << 3;
        const TYPE_DEFINITION = 1 << 4;
        const IMPLEMENTATION = 1 << 5;
        const REFERENCES = 1 << 6;
        const DOCUMENT_HIGHLIGHTS = 1 << 7;
        const RENAME = 1 << 8;
        const CALL_HIERARCHY = 1 << 9;
        const CODE_ACTIONS = 1 << 10;
        const FORMATTING = 1 << 11;
        const INLAY_HINTS = 1 << 12;
        const SEMANTIC_TOKENS = 1 << 13;
        const FOLDING_RANGES = 1 << 14;
        const SELECTION_RANGES = 1 << 15;
        const LINKED_EDITING = 1 << 16;
        const AUTO_INSERT = 1 << 17;
        const DOCUMENT_SYMBOLS = 1 << 18;
        const CODE_LENS = 1 << 19;
    }
}

/// Links a span of the virtual text to a span of the original text.
///
/// Virtual text that no mapping covers is synthesized: it has no original location.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpanMapping {
    pub virtual_span: Span,
    pub original_span: Span,
    pub kind: SpanKind,
    pub features: SpanFeatures,
}

/// What a [`MappedDirective`] does with the type checker's diagnostics in its virtual span.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum DirectivePolicy {
    Ignore = 0,
    /// Like [`DirectivePolicy::Ignore`], but having nothing to suppress is an error.
    Expect = 1,
}

/// A language's own `@ts-ignore` or `@ts-expect-error`, applied by the type checker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MappedDirective {
    /// Location of the directive. Meaningless for [`DirectivePolicy::Ignore`].
    pub original_span: Span,
    pub virtual_span: Span,
    pub policy: DirectivePolicy,
    /// Index into [`MapperDirectives::unused_expect_directive_diagnostics`].
    pub unused_index: Option<u32>,
}

/// Reported when a [`DirectivePolicy::Expect`] directive suppresses nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "camelCase")
)]
pub struct UnusedExpectDirective {
    pub code: u32,
    pub message_text: String,
}

/// The diagnostic directives of a [`MappedOutput`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "camelCase")
)]
pub struct MapperDirectives {
    pub unused_expect_directive_diagnostics: Vec<UnusedExpectDirective>,
    pub directives: Vec<MappedDirective>,
}

/// Virtual text and its mappings to the original text.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "camelCase")
)]
pub struct MappedOutput {
    pub text: String,
    /// Syntax of [`MappedOutput::text`] as a file extension with its dot, such as `.ts`.
    pub extension: String,
    #[cfg_attr(
        feature = "serialize",
        serde(default, deserialize_with = "crate::serialize::null_as_default")
    )]
    pub mappings: Vec<SpanMapping>,
    #[cfg_attr(
        feature = "serialize",
        serde(default, deserialize_with = "crate::serialize::null_as_default")
    )]
    pub diagnostic_directives: MapperDirectives,
}

/// A syntax error the mapper found in the original text.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "camelCase")
)]
pub struct MapperDiagnostic {
    pub message_text: String,
    pub start: u32,
    pub length: u32,
    pub code: u32,
}

/// Everything a content mapper returns for one file.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "serialize",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "camelCase")
)]
pub struct TransformResult {
    #[cfg_attr(feature = "serialize", serde(flatten))]
    pub output: MappedOutput,
    #[cfg_attr(
        feature = "serialize",
        serde(default, deserialize_with = "crate::serialize::null_as_default")
    )]
    pub diagnostics: Vec<MapperDiagnostic>,
    /// Further virtual files that belong to the same original file.
    #[cfg_attr(
        feature = "serialize",
        serde(default, deserialize_with = "crate::serialize::null_as_default")
    )]
    pub supplemental: Vec<MappedOutput>,
}
