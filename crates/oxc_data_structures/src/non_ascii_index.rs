//! Index of the non-ASCII characters in a source text, for converting offsets between UTF-8 and UTF-16.
//!
//! [`NonAsciiIndex`] stores the end offsets of the counted continuation bytes (`terminator_marks`)
//! in an [`EliasFano`]. This takes approximately `2 + log2(u / n)` bits per mark, where `n` is the
//! number of marks and `u` is the last mark + 1, plus the [`EliasFano`]'s skip and forward pointers.
//!
//! - UTF-8 to UTF-16: `utf16 = utf8 - prefix - terminator_marks.rank(utf8)`.
//! - UTF-16 to UTF-8: binary search over `terminator_marks.select`.

use crate::elias_fano::EliasFano;

/// Size in bytes of block; used for skipping ASCII-only stretches.
const BLOCK_SIZE: usize = 512;
/// Size in bytes of the chunks which a non-ASCII block is processed in.
const CHUNK_SIZE: usize = 32;

/// Index of the non-ASCII characters of a string for UTF-8, UTF-16 offset conversions.
#[derive(Debug, Clone, Default)]
pub struct NonAsciiIndex {
    /// Number of bytes trimmed off the start of the source text (e.g. BOM). Offsets are relative to
    /// untrimmed source.
    trimmed_prefix: u32,
    /// Offset of the end of each counted continuation byte, including `trimmed_prefix`.
    terminator_marks: EliasFano,
}

impl NonAsciiIndex {
    /// Build index from source text.
    ///
    /// `trimmed_prefix` is the number of bytes trimmed off the start of `source_text` (e.g. BOM).
    /// They have no UTF-16 length, but offsets are still relative to the untrimmed source.
    ///
    /// # Panics
    /// Panics if `trimmed_prefix + source_text.len() + 2` does not fit in a `u32`.
    pub fn build(source_text: &str, trimmed_prefix: u32) -> Self {
        let bytes = source_text.as_bytes();
        // The scan computes marks for every byte, not only lead bytes, so the largest value
        // it computes is `trimmed_prefix + len + 2`.
        assert!(
            u32::try_from(bytes.len() as u64 + u64::from(trimmed_prefix) + 2).is_ok(),
            "source text too long"
        );

        let mut terminator_marks: Vec<u32> = Vec::new();
        let mut buffer = [0u32; 2 * CHUNK_SIZE + 1];

        for (block_index, block) in bytes.chunks(BLOCK_SIZE).enumerate() {
            if block.is_ascii() {
                continue;
            }
            let block_start = block_index * BLOCK_SIZE;

            let mut process_chunk = |slice: &[u8], start: usize| {
                debug_assert!(slice.len() <= CHUNK_SIZE);
                // Write marks for every byte into `buffer`, but only advance `count` for lead
                // bytes. Each byte writes up to 2 marks, plus 1 spare for the second write.
                let mut count = 0;
                for (group_index, group) in slice.chunks(8).enumerate() {
                    if group.is_ascii() {
                        continue;
                    }
                    for (byte_index, &byte) in group.iter().enumerate() {
                        let index = group_index * 8 + byte_index;
                        // Lead bytes are `>= 0xC0`, continuation bytes are `0x80..=0xBF`. Mark the
                        // first continuation byte, and the second if the char is 3 or 4 bytes.
                        // Cannot truncate or overflow: see assertion above.
                        #[expect(clippy::cast_possible_truncation)]
                        let first_end = (start + index + 2) as u32 + trimmed_prefix;
                        buffer[count] = first_end;
                        buffer[count + 1] = first_end + 1;
                        count += usize::from(byte >= 0xC0) + usize::from(byte >= 0xE0);
                    }
                }
                terminator_marks.extend_from_slice(&buffer[..count]);
            };

            for (chunk_index, chunk) in block.chunks(CHUNK_SIZE).enumerate() {
                process_chunk(chunk, block_start + chunk_index * CHUNK_SIZE);
            }
        }

        Self { trimmed_prefix, terminator_marks: EliasFano::from_sorted(&terminator_marks) }
    }

    /// Returns `true` if UTF-8 and UTF-16 offsets are identical, so no conversion is required. That
    /// is the case when the source text is all ASCII and nothing was trimmed from its start.
    pub fn is_ascii_only(&self) -> bool {
        self.trimmed_prefix == 0 && self.terminator_marks.is_empty()
    }

    /// Convert UTF-8 offset to UTF-16 offset.
    ///
    /// Offsets inside a character have no UTF-16 equivalent. The result for them never decreases as
    /// `utf8_offset` increases, and is at most the offset of the next character.
    pub fn utf16_offset(&self, utf8_offset: u32) -> u32 {
        if utf8_offset < self.trimmed_prefix {
            return utf8_offset;
        }
        #[expect(clippy::cast_possible_truncation)] // `rank <= terminator_marks.len() <= u32::MAX`
        let shift = self.terminator_marks.rank(utf8_offset) as u32;
        utf8_offset - self.trimmed_prefix - shift
    }

    /// Convert UTF-16 offset to UTF-8 offset.
    ///
    /// An offset between the two halves of a surrogate pair converts to the offset of the last byte
    /// of the 4-byte character.
    pub fn utf8_offset(&self, utf16_offset: u32) -> u32 {
        // Mark `j` is on the byte with UTF-16 offset `terminator_marks[j] - 1 - prefix - j`.
        // That never decreases as `j` increases, so count the marks for which it is `<= utf16_offset`.
        let (mut low, mut high) = (0, self.terminator_marks.len());
        while low < high {
            let mid = low + (high - low) / 2;
            #[expect(clippy::cast_possible_truncation)]
            // `mid < terminator_marks.len() <= u32::MAX`
            let utf16_at_mark =
                self.terminator_marks.select(mid) - 1 - self.trimmed_prefix - mid as u32;
            if utf16_at_mark <= utf16_offset {
                low = mid + 1;
            } else {
                high = mid;
            }
        }
        #[expect(clippy::cast_possible_truncation)] // `low <= terminator_marks.len() <= u32::MAX`
        // Use `saturating_add`, so offset past the end of the text won't overflow
        utf16_offset.saturating_add(self.trimmed_prefix).saturating_add(low as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::{BLOCK_SIZE, CHUNK_SIZE, NonAsciiIndex};

    #[expect(clippy::cast_possible_truncation)]
    fn assert_offsets(source: &str, trimmed_prefix: u32) {
        let non_ascii_index = NonAsciiIndex::build(source, trimmed_prefix);

        let mut utf8_offset = trimmed_prefix;
        let mut utf16_offset = 0;
        for (offset, ch) in source.char_indices() {
            let expected_utf8 = trimmed_prefix + offset as u32;
            assert_eq!(
                non_ascii_index.utf16_offset(expected_utf8),
                utf16_offset,
                "UTF-16 offset for {ch:?} at UTF-8 offset {expected_utf8}"
            );

            assert_eq!(
                non_ascii_index.utf8_offset(utf16_offset),
                expected_utf8,
                "UTF-8 offset for {ch:?} at UTF-16 offset {utf16_offset}"
            );
            utf8_offset = expected_utf8 + ch.len_utf8() as u32;
            utf16_offset += ch.len_utf16() as u32;
        }

        assert_eq!(non_ascii_index.utf16_offset(utf8_offset), utf16_offset);
        assert_eq!(non_ascii_index.utf8_offset(utf16_offset), utf8_offset);
    }

    #[test]
    fn empty() {
        let non_ascii_index = NonAsciiIndex::build("", 0);
        assert!(non_ascii_index.is_ascii_only());
        assert_eq!(non_ascii_index.utf16_offset(0), 0);
        assert_eq!(non_ascii_index.utf8_offset(0), 0);
    }

    #[test]
    fn ascii_only() {
        let source = "Hello, world!";
        let non_ascii_index = NonAsciiIndex::build(source, 0);
        assert!(non_ascii_index.is_ascii_only());
        #[expect(clippy::cast_possible_truncation)]
        for offset in 0..=source.len() as u32 {
            assert_eq!(non_ascii_index.utf16_offset(offset), offset);
            assert_eq!(non_ascii_index.utf8_offset(offset), offset);
        }
    }

    #[test]
    fn ascii_only_with_trimmed_prefix() {
        let non_ascii_index = NonAsciiIndex::build("Hello", 3);
        assert!(!non_ascii_index.is_ascii_only());
        assert_eq!(non_ascii_index.utf16_offset(0), 0);
        assert_eq!(non_ascii_index.utf16_offset(2), 2);
        assert_eq!(non_ascii_index.utf16_offset(3), 0);
        assert_eq!(non_ascii_index.utf16_offset(8), 5);
        assert_eq!(non_ascii_index.utf8_offset(0), 3);
        assert_eq!(non_ascii_index.utf8_offset(5), 8);
    }

    #[test]
    fn offsets_match_char_indices() {
        for (source, trimmed_prefix) in [
            ("aébé", 0),
            ("a€中日", 0),
            ("a🍄𠜎b", 0),
            ("Hello, 世界! 🌍 café €", 0),
            ("Hello, 世界! 🌍", 3),
            ("é€🍄é€🍄", 0),
            ("éhello🍄", 0),
            (
                &format!(
                    "{}é{}€{}😀{}",
                    "a".repeat(BLOCK_SIZE),
                    "b".repeat(BLOCK_SIZE),
                    "c".repeat(BLOCK_SIZE),
                    "d".repeat(BLOCK_SIZE),
                ),
                0,
            ),
            (
                &format!(
                    "{}é{}€{}🍄",
                    "a".repeat(BLOCK_SIZE - 1),
                    "b".repeat(BLOCK_SIZE - 1),
                    "c".repeat(BLOCK_SIZE - 1)
                ),
                0,
            ),
            (
                &format!(
                    "{}é{}é{}é",
                    "a".repeat(CHUNK_SIZE - 1),
                    "a".repeat(CHUNK_SIZE - 1),
                    "a".repeat(CHUNK_SIZE - 1)
                ),
                0,
            ),
            (&format!("{}é{}€{}🍄", "a".repeat(7), "b".repeat(7), "c".repeat(7)), 0),
            (
                &format!(
                    "{}é{}€{}🍄{}",
                    "a".repeat(4096),
                    "b".repeat(8192),
                    "c".repeat(16384),
                    "d".repeat(32768),
                ),
                0,
            ),
        ] {
            assert_offsets(source, trimmed_prefix);
        }
    }

    #[test]
    fn offsets_inside_characters() {
        for (source, utf16_offsets, utf8_offsets) in [
            ("é", &[0, 1, 1][..], &[0, 2][..]),
            ("€", &[0, 1, 1, 1], &[0, 3]),
            ("🍄", &[0, 1, 1, 1, 2], &[0, 3, 4]),
        ] {
            let index = NonAsciiIndex::build(source, 0);
            for (utf8_offset, &expected) in (0..).zip(utf16_offsets) {
                assert_eq!(index.utf16_offset(utf8_offset), expected, "{source} {utf8_offset}");
            }
            for (utf16_offset, &expected) in (0..).zip(utf8_offsets) {
                assert_eq!(index.utf8_offset(utf16_offset), expected, "{source} {utf16_offset}");
            }
        }
    }

    #[test]
    fn utf8_offset_saturates() {
        let index = NonAsciiIndex::build("é", 0);
        assert_eq!(index.utf8_offset(u32::MAX), u32::MAX);
    }

    #[test]
    fn utf8_offset_before_trimmed_prefix() {
        let non_ascii_index = NonAsciiIndex::build("🍄", 4);
        assert_eq!(non_ascii_index.utf16_offset(0), 0);
        assert_eq!(non_ascii_index.utf16_offset(1), 1);
        assert_eq!(non_ascii_index.utf16_offset(2), 2);
        assert_eq!(non_ascii_index.utf16_offset(3), 3);
    }
}
