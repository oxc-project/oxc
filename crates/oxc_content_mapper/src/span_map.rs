use oxc_span::Span;

use crate::{SpanKind, SpanMapping};

/// How precisely a mapped span locates its virtual span.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fidelity {
    /// Inside one verbatim mapping. Only these spans can take a text edit.
    Exact,
    /// Inside one mapping that corresponds only as a whole.
    Atom,
    /// Crosses mappings, so the span covers everything between its mapped ends.
    Approximate,
    /// Synthesized. The span is the empty one at the original position the synthesized text follows.
    None,
}

/// Validated mappings from virtual to original text, in UTF-8 offsets.
#[derive(Debug, Clone)]
pub struct SpanMap {
    mappings: Vec<SpanMapping>,
}

enum Location<'m> {
    Inside(&'m SpanMapping),
    /// After this mapping and before the next.
    Gap(Option<&'m SpanMapping>),
}

impl SpanMap {
    pub(crate) fn new(mappings: Vec<SpanMapping>) -> Self {
        Self { mappings }
    }

    /// The mappings, ordered by virtual span.
    pub fn mappings(&self) -> &[SpanMapping] {
        &self.mappings
    }

    /// Map a span of the virtual text to the original text, as TypeScript maps its diagnostics.
    pub fn to_original(&self, virtual_span: Span) -> (Span, Fidelity) {
        let start = self.locate(virtual_span.start);
        // The end is exclusive, so the last character decides which mapping it belongs to.
        let last = virtual_span.start.max(virtual_span.end.saturating_sub(1));
        let end = self.locate(last);
        let original =
            Span::new(start.original_start(virtual_span.start), end.original_end(virtual_span.end));
        match (start, end) {
            (Location::Inside(a), Location::Inside(b)) if std::ptr::eq(a, b) => match a.kind {
                SpanKind::Verbatim => (original, Fidelity::Exact),
                SpanKind::Atom | SpanKind::Alias => (a.original_span, Fidelity::Atom),
            },
            (Location::Gap(a), Location::Gap(b))
                if a.map(|a| a.virtual_span) == b.map(|b| b.virtual_span) =>
            {
                (original, Fidelity::None)
            }
            _ => {
                (Span::new(original.start, original.end.max(original.start)), Fidelity::Approximate)
            }
        }
    }

    fn locate(&self, position: u32) -> Location<'_> {
        let index = self.mappings.partition_point(|m| m.virtual_span.start < position);
        if let Some(mapping) = self.mappings.get(index)
            && mapping.virtual_span.start == position
        {
            return Location::Inside(mapping);
        }
        let previous = index.checked_sub(1).map(|previous| &self.mappings[previous]);
        match previous {
            Some(mapping)
                if position < mapping.virtual_span.end
                    // The end of the last mapping has no following text to belong to.
                    || index == self.mappings.len() && position == mapping.virtual_span.end =>
            {
                Location::Inside(mapping)
            }
            _ => Location::Gap(previous),
        }
    }
}

impl Location<'_> {
    fn original_start(&self, position: u32) -> u32 {
        match self {
            Self::Inside(m) if m.kind == SpanKind::Verbatim => {
                m.original_span.start + (position - m.virtual_span.start)
            }
            Self::Inside(m) => m.original_span.start,
            Self::Gap(previous) => previous.map_or(0, |m| m.original_span.end),
        }
    }

    fn original_end(&self, position: u32) -> u32 {
        match self {
            Self::Inside(m) if m.kind == SpanKind::Verbatim => {
                m.original_span.start + (position - m.virtual_span.start)
            }
            Self::Inside(m) => m.original_span.end,
            Self::Gap(previous) => previous.map_or(0, |m| m.original_span.end),
        }
    }
}
