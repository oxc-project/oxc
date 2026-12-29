use std::borrow::Cow;

use oxc::{ast_visit::utf8_to_utf16::Utf8ToUtf16, span::Span};
use oxc_content_mapper::{Fidelity, SpanMap};
use oxc_sourcemap::{SourceMap, Token};

/// Moves the original positions of a source map from generated text to the file that the text was
/// generated from.
pub struct SourceMapRemapper {
    filename: String,
    original_text: String,
    original_lines: LineStarts,
    generated_offsets: Utf8ToUtf16,
    generated_lines: LineStarts,
    span_map: SpanMap,
}

impl SourceMapRemapper {
    pub fn new(
        filename: &str,
        original_text: &str,
        generated_text: &str,
        span_map: SpanMap,
    ) -> Self {
        Self {
            filename: filename.to_string(),
            original_text: original_text.to_string(),
            original_lines: LineStarts::new(original_text),
            generated_offsets: Utf8ToUtf16::new(generated_text),
            generated_lines: LineStarts::new(generated_text),
            span_map,
        }
    }

    pub fn remap(&self, map: &SourceMap<'_>) -> SourceMap<'static> {
        let original_offsets = Utf8ToUtf16::new(&self.original_text);
        let mut converter = original_offsets.converter();
        let mut tokens = Vec::with_capacity(map.get_tokens().len());
        let mut is_mapped = false;

        for token in map.get_tokens() {
            let original = token.get_source_id().and_then(|_| {
                let mut offset =
                    self.generated_lines.offset(token.get_src_line(), token.get_src_col())?;
                self.generated_offsets.convert_offset_back(&mut offset);
                let (span, fidelity) = self.span_map.to_original(Span::empty(offset));
                (fidelity != Fidelity::None).then_some(span.start)
            });
            if let Some(mut offset) = original {
                if let Some(converter) = converter.as_mut() {
                    converter.convert_offset(&mut offset);
                }
                let (line, column) = self.original_lines.position(offset);
                tokens.push(Token::new(
                    token.get_dst_line(),
                    token.get_dst_col(),
                    line,
                    column,
                    Some(0),
                    token.get_name_id(),
                ));
            } else if is_mapped {
                // Ends the previous mapping, which would otherwise cover this code too.
                tokens.push(Token::unmapped(token.get_dst_line(), token.get_dst_col()));
            }
            is_mapped = original.is_some();
        }

        SourceMap::new(
            None,
            map.get_names().map(|name| Cow::Owned(name.to_string())).collect(),
            None,
            vec![Some(Cow::Owned(self.filename.clone()))],
            vec![Some(Cow::Owned(self.original_text.clone()))],
            tokens.into_boxed_slice(),
            None,
        )
    }
}

/// UTF-16 offsets at which lines start.
struct LineStarts(Vec<u32>);

impl LineStarts {
    #[expect(clippy::cast_possible_truncation)]
    fn new(text: &str) -> Self {
        let mut starts = vec![0];
        let mut offset = 0;
        let mut chars = text.chars().peekable();
        while let Some(char) = chars.next() {
            offset += char.len_utf16() as u32;
            let is_line_end = match char {
                '\r' => chars.peek() != Some(&'\n'),
                '\n' | '\u{2028}' | '\u{2029}' => true,
                _ => false,
            };
            if is_line_end {
                starts.push(offset);
            }
        }
        Self(starts)
    }

    fn offset(&self, line: u32, column: u32) -> Option<u32> {
        self.0.get(line as usize)?.checked_add(column)
    }

    #[expect(clippy::cast_possible_truncation)]
    fn position(&self, offset: u32) -> (u32, u32) {
        let line = self.0.partition_point(|&start| start <= offset) - 1;
        (line as u32, offset - self.0[line])
    }
}
