use oxc_span::Span;

use crate::{MappedOutput, MapperDirectives, SpanFeatures, SpanKind, SpanMapping};

/// Writes virtual text and its mappings, for content mappers written in Rust.
///
/// Offsets of the output are [`PositionEncoding::Utf8`](crate::PositionEncoding::Utf8).
#[derive(Debug)]
pub struct MappedTextBuilder<'s> {
    original_text: &'s str,
    text: String,
    mappings: Vec<SpanMapping>,
}

impl<'s> MappedTextBuilder<'s> {
    pub fn new(original_text: &'s str) -> Self {
        Self { original_text, text: String::new(), mappings: Vec::new() }
    }

    /// Append text that has no original location.
    pub fn synthesize(&mut self, text: &str) -> &mut Self {
        self.text.push_str(text);
        self
    }

    /// Copy `original_span` from the original text.
    pub fn verbatim(&mut self, original_span: Span) -> &mut Self {
        let text = original_span.source_text(self.original_text);
        self.map(text, original_span, SpanKind::Verbatim, SpanFeatures::all())
    }

    /// Append `text`, which stands for `original_span` as a whole.
    pub fn atom(&mut self, text: &str, original_span: Span) -> &mut Self {
        self.map(text, original_span, SpanKind::Atom, SpanFeatures::all())
    }

    /// Append `text` with an explicit mapping.
    #[expect(clippy::cast_possible_truncation, reason = "spans limit source texts to `u32`")]
    pub fn map(
        &mut self,
        text: &str,
        original_span: Span,
        kind: SpanKind,
        features: SpanFeatures,
    ) -> &mut Self {
        let start = self.text.len() as u32;
        self.text.push_str(text);
        let virtual_span = Span::new(start, self.text.len() as u32);
        self.mappings.push(SpanMapping { virtual_span, original_span, kind, features });
        self
    }

    /// `extension` is the syntax of the text, with its dot, such as `.ts`.
    pub fn finish(self, extension: &str) -> MappedOutput {
        MappedOutput {
            text: self.text,
            extension: extension.to_string(),
            mappings: self.mappings,
            diagnostic_directives: MapperDirectives::default(),
        }
    }
}
