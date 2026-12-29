use oxc_span::Span;

use crate::MappingError;

struct NonAsciiChar {
    utf16_end: u32,
    utf8_end: u32,
    is_surrogate_pair: bool,
}

/// Converts UTF-16 offsets of a text to UTF-8 offsets.
pub struct Utf16Offsets {
    non_ascii: Vec<NonAsciiChar>,
    utf16_len: u32,
}

impl Utf16Offsets {
    #[expect(clippy::cast_possible_truncation, reason = "spans limit source texts to `u32`")]
    pub fn new(text: &str) -> Self {
        let mut non_ascii = Vec::new();
        // UTF-8 length minus UTF-16 length of the text so far
        let mut difference = 0;
        for (start, c) in text.char_indices().filter(|(_, c)| !c.is_ascii()) {
            difference += c.len_utf8() - c.len_utf16();
            let utf8_end = start + c.len_utf8();
            non_ascii.push(NonAsciiChar {
                utf16_end: (utf8_end - difference) as u32,
                utf8_end: utf8_end as u32,
                is_surrogate_pair: c.len_utf16() == 2,
            });
        }
        Self { non_ascii, utf16_len: (text.len() - difference) as u32 }
    }

    /// Returns `None` if `span` is outside the text.
    pub fn convert(&self, span: Span) -> Result<Option<Span>, MappingError> {
        if span.end > self.utf16_len {
            return Ok(None);
        }
        Ok(Some(Span::new(self.offset(span.start)?, self.offset(span.end)?)))
    }

    fn offset(&self, offset: u32) -> Result<u32, MappingError> {
        let index = self.non_ascii.partition_point(|c| c.utf16_end <= offset);
        if let Some(next) = self.non_ascii.get(index)
            && next.is_surrogate_pair
            && next.utf16_end - offset == 1
        {
            return Err(MappingError::InvalidOffset { offset });
        }
        let (utf16_end, utf8_end) = index.checked_sub(1).map_or((0, 0), |previous| {
            let previous = &self.non_ascii[previous];
            (previous.utf16_end, previous.utf8_end)
        });
        Ok(utf8_end + (offset - utf16_end))
    }
}
