//! Line and column utilities for source text.

/// Byte offsets of the start of each line of a source text.
///
/// Lines are counted using ECMAScript `LineTerminator` semantics: LF (`\n`), CR
/// (`\r`), CRLF (`\r\n`), LS (`\u{2028}`) and PS (`\u{2029}`). This matches Babel,
/// which does not treat other Unicode line breaks such as VT (`\u{000B}`), FF
/// (`\u{000C}`) and NEL (`\u{0085}`) as line terminators.
pub struct LineStarts {
    /// Byte offset of the start of each line. Always begins with `0`, and has one
    /// entry per line, including the (possibly empty) final line.
    line_starts: Vec<u32>,
}

impl LineStarts {
    /// Build the line starts table for the given source text.
    #[expect(clippy::cast_possible_truncation)]
    pub fn new(source_text: &str) -> Self {
        let bytes = source_text.as_bytes();
        let len = bytes.len();
        let mut line_starts = vec![0u32];
        let mut offset = 0;
        while offset < len {
            let next_line_start = match bytes[offset] {
                b'\n' => offset + 1,
                b'\r' => {
                    if bytes.get(offset + 1) == Some(&b'\n') {
                        offset + 2
                    } else {
                        offset + 1
                    }
                }
                // LS (U+2028) or PS (U+2029), encoded as `0xE2 0x80 0xA8` / `0xE2 0x80 0xA9`
                0xE2 if bytes.get(offset + 1) == Some(&0x80)
                    && matches!(bytes.get(offset + 2), Some(0xA8 | 0xA9)) =>
                {
                    offset + 3
                }
                _ => {
                    offset += 1;
                    continue;
                }
            };
            line_starts.push(next_line_start as u32);
            offset = next_line_start;
        }
        Self { line_starts }
    }

    /// Get zero-indexed UTF-16 line and column from a byte offset.
    ///
    /// Line numbers start at 1 in Babel's output; callers are responsible for
    /// incrementing. Column number is in UTF-16 code units and zero-indexed.
    #[expect(clippy::cast_possible_truncation)]
    pub fn get_line_column(&self, offset: u32, source_text: &str) -> (u32, u32) {
        let offset = offset as usize;
        // Find the last line start which is at or before `offset`.
        // `line_starts[0] == 0`, so the result is always in bounds.
        let line_index = self.line_starts.partition_point(|&start| start <= offset as u32) - 1;
        let line_offset = self.line_starts[line_index] as usize;
        // Get column number
        let column_index = source_text[line_offset..offset].encode_utf16().count();
        (line_index as u32, column_index as u32)
    }

    /// Get UTF-8 byte offset from zero-indexed UTF-16 line and column.
    #[expect(clippy::cast_possible_truncation)]
    pub fn get_offset_from_line_and_column(
        &self,
        line: u32,
        column: u32,
        source_text: &str,
    ) -> u32 {
        let line = line as usize;
        let column = column as usize;
        let line_offset = self.line_starts[line] as usize;
        let line_end = self
            .line_starts
            .get(line + 1)
            .map_or_else(|| source_text.len(), |&start| start as usize);

        let line_text = &source_text[line_offset..line_end];
        let mut utf16_count = 0;
        let mut byte_count = 0;
        for ch in line_text.chars() {
            utf16_count += ch.len_utf16();
            // If adding this character would exceed the target column, return current byte offset
            if utf16_count > column {
                break;
            }
            byte_count += ch.len_utf8();
        }
        // If column equals the line length, return end-of-line byte offset
        (line_offset + byte_count) as u32
    }
}

#[cfg(test)]
mod test {
    use super::LineStarts;

    fn test_line_column(offset: u32, source_text: &str) -> (u32, u32) {
        LineStarts::new(source_text).get_line_column(offset, source_text)
    }

    fn test_offset(line: u32, column: u32, source_text: &str) -> u32 {
        LineStarts::new(source_text).get_offset_from_line_and_column(line, column, source_text)
    }

    #[test]
    fn empty_file() {
        assert_eq!(test_line_column(0, ""), (0, 0));
        assert_eq!(test_offset(0, 0, ""), 0);
    }

    #[test]
    fn first_line_start() {
        assert_eq!(test_line_column(0, "foo\nbar\n"), (0, 0));
        assert_eq!(test_offset(0, 0, "foo\nbar\n"), 0);
    }

    #[test]
    fn first_line_middle() {
        assert_eq!(test_line_column(5, "blahblahblah\noops\n"), (0, 5));
        assert_eq!(test_offset(0, 5, "blahblahblah\noops\n"), 5);
    }

    #[test]
    fn later_line_start() {
        assert_eq!(test_line_column(8, "foo\nbar\nblahblahblah"), (2, 0));
        assert_eq!(test_offset(2, 0, "foo\nbar\nblahblahblah"), 8);
    }

    #[test]
    fn later_line_middle() {
        assert_eq!(test_line_column(12, "foo\nbar\nblahblahblah"), (2, 4));
        assert_eq!(test_offset(2, 4, "foo\nbar\nblahblahblah"), 12);
    }

    #[test]
    fn after_2_byte_unicode() {
        assert_eq!("£".len(), 2);
        assert_eq!(utf16_len("£"), 1);
        assert_eq!(test_line_column(4, "£abc"), (0, 3));
        assert_eq!(test_offset(0, 3, "£abc"), 4);
    }

    #[test]
    fn after_3_byte_unicode() {
        assert_eq!("अ".len(), 3);
        assert_eq!(utf16_len("अ"), 1);
        assert_eq!(test_line_column(5, "अabc"), (0, 3));
        assert_eq!(test_offset(0, 3, "अabc"), 5);
    }

    #[test]
    fn after_4_byte_unicode() {
        assert_eq!("🍄".len(), 4);
        assert_eq!(utf16_len("🍄"), 2);
        assert_eq!(test_line_column(6, "🍄abc"), (0, 4));
        assert_eq!(test_offset(0, 4, "🍄abc"), 6);
    }

    #[test]
    fn after_2_byte_unicode_on_previous_line() {
        assert_eq!(test_line_column(4, "£\nabc"), (1, 1));
        assert_eq!(test_offset(1, 1, "£\nabc"), 4);
    }

    #[test]
    fn after_3_byte_unicode_on_previous_line() {
        assert_eq!(test_line_column(5, "अ\nabc"), (1, 1));
        assert_eq!(test_offset(1, 1, "अ\nabc"), 5);
    }

    #[test]
    fn after_4_byte_unicode_on_previous_line() {
        assert_eq!(test_line_column(6, "🍄\nabc"), (1, 1));
        assert_eq!(test_offset(1, 1, "🍄\nabc"), 6);
    }

    #[test]
    fn cr_is_a_line_terminator() {
        assert_eq!(test_line_column(2, "a\rb"), (1, 0));
        assert_eq!(test_line_column(3, "a\rb"), (1, 1));
    }

    #[test]
    fn crlf_is_a_single_line_terminator() {
        assert_eq!(test_line_column(3, "a\r\nb"), (1, 0));
        assert_eq!(test_line_column(4, "a\r\nb"), (1, 1));
        assert_eq!(test_line_column(5, "a\r\nb\rc"), (2, 0));
    }

    #[test]
    fn ls_is_a_line_terminator() {
        assert_eq!(test_line_column(4, "a\u{2028}b"), (1, 0));
        assert_eq!(test_line_column(5, "a\u{2028}b"), (1, 1));
    }

    #[test]
    fn ps_is_a_line_terminator() {
        assert_eq!(test_line_column(4, "a\u{2029}b"), (1, 0));
        assert_eq!(test_line_column(5, "a\u{2029}b"), (1, 1));
    }

    #[test]
    fn vertical_tab_is_not_a_line_terminator() {
        // Babel and ECMAScript treat VT as whitespace, not a line terminator
        assert_eq!(test_line_column(3, "a\u{000B}b"), (0, 3));
        assert_eq!(test_line_column(5, "a\u{000B}b\nc"), (1, 1));
        assert_eq!(test_offset(1, 1, "a\u{000B}b\nc"), 5);
    }

    #[test]
    fn form_feed_is_not_a_line_terminator() {
        assert_eq!(test_line_column(3, "a\u{000C}b"), (0, 3));
        assert_eq!(test_line_column(5, "a\u{000C}b\nc"), (1, 1));
    }

    #[test]
    fn nel_is_not_a_line_terminator() {
        // NEL (U+0085) is 2 bytes long, but only 1 UTF-16 code unit
        assert_eq!(test_line_column(4, "a\u{0085}b"), (0, 3));
        assert_eq!(test_line_column(6, "a\u{0085}b\nc"), (1, 1));
        assert_eq!(test_offset(1, 1, "a\u{0085}b\nc"), 6);
    }

    #[cfg(test)]
    fn utf16_len(s: &str) -> usize {
        s.encode_utf16().count()
    }
}
