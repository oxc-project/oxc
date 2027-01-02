//! Index of the non-ASCII characters in a source text, for converting offsets between UTF-8 and
//! UTF-16.
//!
//! [`NonAsciiIndex`] stores the end offsets of the counted continuation bytes
//! (`utf8_to_utf16_deltas`) in an [`EliasFano`]. This takes approximately `2 + log2(u / n)` bits
//! per delta, where `n` is the number of offset deltas and `u` is the last delta + 1, plus the
//! [`EliasFano`]'s skip and forward pointers.
//!
//! - UTF-8 to UTF-16: `utf16 = utf8 - prefix - utf8_to_utf16_deltas.rank(utf8)`.
//! - UTF-16 to UTF-8: `utf8 = utf16 + prefix + shift` where shift is the delta's index.

use crate::elias_fano::{Cursor, EliasFano, EliasFanoBuilder};

/// Size in bytes of block; used for skipping ASCII-only stretches.
const BLOCK_SIZE: usize = 128;

/// Index of the non-ASCII characters of a string for UTF-8, UTF-16 offset conversions.
#[derive(Debug, Clone, Default)]
pub struct NonAsciiIndex {
    /// Number of bytes trimmed off the start of the source text (e.g. BOM). Offsets are relative to
    /// untrimmed source.
    trimmed_prefix: u32,
    /// Offset of the end of each counted continuation byte, including `trimmed_prefix`. For more
    /// information, see [`push_deltas`].
    utf8_to_utf16_deltas: EliasFano,
    /// Offset of the first non-ASCII byte, or the length of the source text if there isn't one.
    /// Relative to the start of the source text, not including `trimmed_prefix`.
    first_non_ascii_start: u32,
    /// Offset of the end of the last non-ASCII character, or 0 if there isn't one.
    /// Relative to the start of the source text, not including `trimmed_prefix`.
    last_non_ascii_end: u32,
}

/// Number of deltas in a block: 1 for each lead byte `>= 0xC0` (starts with 0b11, non-ASCII
/// character), plus 1 more if it's `>= 0xE0` (starts with 0b111, 3- or 4-byte character).
#[inline]
fn count_deltas(block: &[u8]) -> usize {
    const {
        // Since `block` is at most 256 bytes of UTF-8, a `u8` can't overflow here. The worst case
        // is 3-byte UTF-8 character, which has a delta of two. Hence, the max total is 84 3-byte
        // characters and 1 4-byte character, or 169 deltas, which is under `u8::MAX`.
        assert!(BLOCK_SIZE <= 256);
    }
    debug_assert!(block.len() <= BLOCK_SIZE);
    block.iter().map(|&b| u8::from(b >= 0xC0) + u8::from(b >= 0xE0)).sum::<u8>().into()
}

/// Push the UTF-8 to UTF-16 deltas for the lead bytes in `word`, which is 8 bytes of the source
/// text starting at `word_start`. The first byte is in the lowest 8 bits of `word` (little-endian).
///
/// A delta is the end offset of a counted continuation byte; there is one delta for the shift from
/// a character's length in UTF-8 to UTF-16. 1 for 2-byte characters, and 2 for 3- or 4-byte
/// characters (4-byte characters are 2 UTF-16 code units). For more information, see [this
/// proof](https://gist.github.com/jeremy-code/5c5346e4854bf8be8f129e408bf084a8).
#[expect(clippy::inline_always)] // Always, as a call per word keeps the builder's state in memory
#[inline(always)]
fn push_deltas(utf8_to_utf16_deltas_builder: &mut EliasFanoBuilder, word: u64, word_start: u32) {
    // Lead non-ASCII UTF-8 bytes start with 0b11. Ignore the continuation bytes.
    let mut leads = word & (word << 1) & 0x8080_8080_8080_8080;
    // If lead UTF-8 byte starts with 0b111, the character is 3 or 4 bytes.
    let third_bits = word << 2;

    while leads != 0 {
        let bit = leads.trailing_zeros();
        let first_end = word_start + bit / 8 + 2; // Position after first continuation byte
        utf8_to_utf16_deltas_builder.push(first_end);
        if third_bits & (1 << bit) != 0 {
            // Position after second continuation byte
            utf8_to_utf16_deltas_builder.push(first_end + 1);
        }
        leads &= leads - 1; // Clear lowest set bit
    }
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
        // For valid UTF-8, the largest computed delta is at most `trimmed_prefix + len`. Requiring
        // `trimmed_prefix + len + 2` to fit in `u32` keeps all deltas strictly below `u32::MAX`
        // (with 1 byte of headroom) so `u32::MAX` can serve as the sentinel value in `RangeState`.
        assert!(
            u32::try_from(bytes.len() as u64 + u64::from(trimmed_prefix) + 2).is_ok(),
            "source text too long"
        );

        let mut non_ascii_blocks: Vec<u32> = Vec::new();
        let mut delta_count = 0usize;
        for (block_index, block) in bytes.chunks(BLOCK_SIZE).enumerate() {
            // `is_ascii` is SIMD accelerated; hence, splitting into blocks
            if block.is_ascii() {
                continue;
            }
            let deltas_in_block = count_deltas(block);
            if deltas_in_block > 0 {
                delta_count += deltas_in_block;
                #[expect(clippy::cast_possible_truncation)] // Checked by assertion above
                non_ascii_blocks.push(block_index as u32);
            }
        }

        let Some(&last_block_index) = non_ascii_blocks.last() else {
            return Self {
                trimmed_prefix,
                utf8_to_utf16_deltas: EliasFano::default(),
                #[expect(clippy::cast_possible_truncation)]
                first_non_ascii_start: bytes.len() as u32,
                last_non_ascii_end: 0,
            };
        };

        let last_block_start = last_block_index as usize * BLOCK_SIZE;
        let last_block_end = (last_block_start + BLOCK_SIZE).min(bytes.len());
        let last_lead = last_block_start
            + bytes[last_block_start..last_block_end].iter().rposition(|&b| b >= 0xC0).unwrap();

        #[expect(clippy::cast_possible_truncation)] // Checked by assertion above
        let last_delta =
            last_lead as u32 + 2 + u32::from(bytes[last_lead] >= 0xE0) + trimmed_prefix;
        let mut utf8_to_utf16_deltas_builder = EliasFanoBuilder::new(delta_count, last_delta);

        for &block_index in &non_ascii_blocks {
            let byte_start = block_index as usize * BLOCK_SIZE;
            let block = &bytes[byte_start..(byte_start + BLOCK_SIZE).min(bytes.len())];

            #[expect(clippy::cast_possible_truncation)] // Checked by assertion above
            let block_start = byte_start as u32 + trimmed_prefix;

            let (words, tail) = block.as_chunks::<8>();

            for (i, &word) in words.iter().enumerate() {
                #[expect(clippy::cast_possible_truncation)]
                let word_start = block_start + (i as u32) * 8;
                push_deltas(
                    &mut utf8_to_utf16_deltas_builder,
                    u64::from_le_bytes(word),
                    word_start,
                );
            }

            // Pad the last block of the file with zeros (NUL is ASCII) if it exists
            if !tail.is_empty() {
                let mut last_word = [0u8; 8];
                last_word[..tail.len()].copy_from_slice(tail);
                #[expect(clippy::cast_possible_truncation)]
                let word_start = block_start + (words.len() as u32) * 8;
                push_deltas(
                    &mut utf8_to_utf16_deltas_builder,
                    u64::from_le_bytes(last_word),
                    word_start,
                );
            }
        }

        // `non_ascii_blocks` no longer needed and `EliasFanoBuilder::finish` creates skip/forward
        // pointers; drop to reduce peak memory usage.
        drop(non_ascii_blocks);
        let utf8_to_utf16_deltas = utf8_to_utf16_deltas_builder.finish();

        #[expect(clippy::cast_possible_truncation)] // Checked by assertion above
        let (first_non_ascii_start, last_non_ascii_end) = (
            // First entry is always indexed in forward_pointers
            utf8_to_utf16_deltas.select(0) - 2 - trimmed_prefix,
            source_text.ceil_char_boundary(last_lead + 1) as u32,
        );

        Self { trimmed_prefix, utf8_to_utf16_deltas, first_non_ascii_start, last_non_ascii_end }
    }

    /// Get the offset of the first non-ASCII byte, and of the end of the last non-ASCII character.
    /// If the source text is all ASCII, returns `(source_text.len(), 0)`.
    ///
    /// Offsets are relative to the start of the `source_text` passed to [`build`](Self::build), so
    /// `trimmed_prefix` is not added.
    #[inline]
    pub fn non_ascii_offsets(&self) -> (u32, u32) {
        (self.first_non_ascii_start, self.last_non_ascii_end)
    }

    /// Returns `true` if UTF-8 and UTF-16 offsets are identical, so no conversion is required. That
    /// is the case when the source text is all ASCII and nothing was trimmed from its start.
    #[inline]
    pub fn is_ascii_only(&self) -> bool {
        self.trimmed_prefix == 0 && self.utf8_to_utf16_deltas.is_empty()
    }

    /// Convert UTF-8 offset to UTF-16 offset.
    ///
    /// Offsets inside a character have no UTF-16 equivalent. The result for them never decreases as
    /// `utf8_offset` increases, and is at most the offset of the next character.
    #[inline]
    pub fn utf16_offset(&self, utf8_offset: u32) -> u32 {
        if utf8_offset < self.trimmed_prefix {
            return utf8_offset;
        }
        // ASCII-only or in ASCII prefix block, no shift needed
        if self.utf8_to_utf16_deltas.is_empty()
            || utf8_offset - self.trimmed_prefix <= self.first_non_ascii_start
        {
            return utf8_offset - self.trimmed_prefix;
        }

        #[expect(clippy::cast_possible_truncation)]
        // `rank <= utf8_to_utf16_deltas.len() <= u32::MAX`
        let shift = self.utf8_to_utf16_deltas.rank(utf8_offset) as u32;
        utf8_offset - self.trimmed_prefix - shift
    }

    /// Convert UTF-16 offset to UTF-8 offset.
    ///
    /// An offset between the two halves of a surrogate pair converts to the offset of the last byte
    /// of the 4-byte character.
    #[inline]
    pub fn utf8_offset(&self, utf16_offset: u32) -> u32 {
        // ASCII-only or in ASCII prefix block, no shift needed
        if self.utf8_to_utf16_deltas.is_empty() || utf16_offset <= self.first_non_ascii_start {
            return utf16_offset.saturating_add(self.trimmed_prefix);
        }

        // Trailing ASCII
        #[expect(clippy::cast_possible_truncation)]
        let total_shift = self.utf8_to_utf16_deltas.len() as u32;
        if utf16_offset >= self.last_non_ascii_end - total_shift {
            return utf16_offset.saturating_add(self.trimmed_prefix).saturating_add(total_shift);
        }

        #[expect(clippy::cast_possible_truncation)]
        // `shift <= utf8_to_utf16_deltas.len() <= u32::MAX`
        let shift = (self.utf8_to_utf16_deltas.partition_point_by_index(|utf8_offset, shift| {
            utf8_offset - 1 - self.trimmed_prefix - (shift as u32) <= utf16_offset
        })) as u32;
        // Use `saturating_add`, so offset past the end of the text won't overflow
        utf16_offset.saturating_add(self.trimmed_prefix).saturating_add(shift)
    }
}

/// Position within UTF-8 offset ranges which share a UTF-8 to UTF-16 shift.
#[derive(Debug, Clone, Copy)]
pub struct RangeState {
    utf8_to_utf16_deltas: Cursor,
    /// UTF-8 offset of start of current range.
    start_utf8: u32,
    /// Length of current range in UTF-8 bytes (`end - start_utf8`).
    len_utf8: u32,
    /// UTF-16 offset of start of current range (`start_utf8 - shift`).
    /// Storing UTF-16 range start rather than the shift saves 1 instruction and 1 register
    /// on the hot conversion path.
    /// <https://godbolt.org/z/bPvzfE9Wf>
    start_utf16: u32,
}

impl RangeState {
    /// Start of current range in UTF-8 bytes.
    #[inline]
    pub fn start(&self) -> u32 {
        self.start_utf8
    }

    /// Length of current range in UTF-8 bytes.
    #[inline]
    pub fn len(&self) -> u32 {
        self.len_utf8
    }

    /// Returns `true` if the current range has zero length.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len_utf8 == 0
    }

    /// Start of current range in UTF-16 code units.
    #[inline]
    pub fn start_utf16(&self) -> u32 {
        self.start_utf16
    }

    /// End of current range (exclusive). `u32::MAX` for the last range.
    #[inline]
    pub fn end(&self) -> u32 {
        self.start_utf8 + self.len_utf8
    }

    /// Convert UTF-8 offsets `start..end` to UTF-16 by subtracting `shift`.
    #[inline]
    pub fn shift(&self) -> u32 {
        self.start_utf8 - self.start_utf16
    }
}

impl NonAsciiIndex {
    /// Create a [`RangeState`] at the first range.
    pub fn first_range(&self) -> RangeState {
        let mut state = RangeState {
            utf8_to_utf16_deltas: Cursor::default(),
            start_utf8: 0,
            len_utf8: 0,
            start_utf16: 0,
        };
        self.seek_range(&mut state, 0);
        state
    }

    /// Update `state` to the range `start..end` after advancing to that range with the cursor.
    #[inline]
    fn set_range(&self, state: &mut RangeState, (start, end): (u32, Option<u32>)) {
        let count = state.utf8_to_utf16_deltas.index() - usize::from(end.is_some());
        let end = end.unwrap_or(u32::MAX);
        // `count <= utf8_to_utf16_deltas.len() <= u32::MAX`
        #[expect(clippy::cast_possible_truncation)]
        let shift = self.trimmed_prefix + count as u32;
        state.start_utf8 = start;
        state.len_utf8 = end - start;
        state.start_utf16 = start - shift;
    }

    /// Move `state` to the range containing `utf8_offset`.
    pub fn seek_range(&self, state: &mut RangeState, utf8_offset: u32) {
        let prefix = self.trimmed_prefix;
        if utf8_offset < prefix {
            state.utf8_to_utf16_deltas = self.utf8_to_utf16_deltas.cursor_from(0);
            (state.start_utf8, state.len_utf8, state.start_utf16) = (0, prefix, 0);
            return;
        }
        if !self.utf8_to_utf16_deltas.is_empty()
            && utf8_offset - prefix < self.first_non_ascii_start + 2
        {
            state.utf8_to_utf16_deltas = self.utf8_to_utf16_deltas.cursor_after_first();
            (state.start_utf8, state.len_utf8, state.start_utf16) =
                (prefix, self.first_non_ascii_start + 2, 0);
            return;
        }
        state.utf8_to_utf16_deltas = self.utf8_to_utf16_deltas.cursor_from(0);
        let range = self.utf8_to_utf16_deltas.advance_to(
            &mut state.utf8_to_utf16_deltas,
            utf8_offset,
            prefix,
        );
        self.set_range(state, range);
    }

    /// Move `state` to the range containing `utf8_offset`, which must be `>= state.end()`, unless
    /// `state` is on the last range, in which case, no-op.
    #[inline]
    pub fn seek_range_forward(&self, state: &mut RangeState, utf8_offset: u32) {
        let end = state.end();
        let min_offset = if end == u32::MAX { state.start() } else { end };
        debug_assert!(utf8_offset >= min_offset);
        if end != u32::MAX {
            let range = self.utf8_to_utf16_deltas.advance_to(
                &mut state.utf8_to_utf16_deltas,
                utf8_offset,
                end,
            );
            self.set_range(state, range);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BLOCK_SIZE, NonAsciiIndex};

    #[expect(clippy::cast_possible_truncation)]
    fn expected_non_ascii_offsets(source: &str) -> (u32, u32) {
        let mut first = None;
        let mut last_end = None;
        for (index, c) in source.char_indices() {
            if !c.is_ascii() {
                first.get_or_insert(index as u32);
                last_end = Some((index + c.len_utf8()) as u32);
            }
        }
        match (first, last_end) {
            (Some(start), Some(end)) => (start, end),
            _ => (source.len() as u32, 0),
        }
    }

    #[expect(clippy::cast_possible_truncation)]
    fn assert_offsets(source: &str, trimmed_prefix: u32) {
        let non_ascii_index = NonAsciiIndex::build(source, trimmed_prefix);
        assert_eq!(
            non_ascii_index.non_ascii_offsets(),
            expected_non_ascii_offsets(source),
            "non-ASCII offsets for {source:?} (trimmed_prefix={trimmed_prefix})"
        );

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

    fn collect_ranges(index: &NonAsciiIndex) -> Vec<(u32, u32, u32)> {
        let mut state = index.first_range();
        let mut ranges = vec![(state.start(), state.end(), state.shift())];
        while state.end() != u32::MAX {
            let end = state.end();
            index.seek_range_forward(&mut state, end);
            ranges.push((state.start(), state.end(), state.shift()));
        }
        ranges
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
    fn seek_range_forward_across_skip_pointers() {
        let source = "é€🍄".repeat(200);
        let index = NonAsciiIndex::build(&source, 0);
        for step in [1, 7, 100, 700, 1500] {
            let mut state = index.first_range();
            for target in (0..=1800).step_by(step) {
                if target >= state.end() {
                    index.seek_range_forward(&mut state, target);
                }
                assert!(target >= state.start() && target < state.end());
                assert_eq!(target - state.shift(), index.utf16_offset(target), "step {step}");
            }
        }
    }

    #[test]
    fn utf8_offset_before_trimmed_prefix() {
        let non_ascii_index = NonAsciiIndex::build("🍄", 4);
        assert_eq!(non_ascii_index.utf16_offset(0), 0);
        assert_eq!(non_ascii_index.utf16_offset(1), 1);
        assert_eq!(non_ascii_index.utf16_offset(2), 2);
        assert_eq!(non_ascii_index.utf16_offset(3), 3);
    }

    #[test]
    fn non_ascii_straddling_block_boundary() {
        let source = format!("{}€{}", "a".repeat(BLOCK_SIZE - 1), "b".repeat(BLOCK_SIZE));
        assert_offsets(&source, 0);
        assert_offsets(&source, 3);
    }

    #[test]
    fn range_walk_empty_and_ascii() {
        let empty = NonAsciiIndex::build("", 0);
        assert_eq!(collect_ranges(&empty), vec![(0, u32::MAX, 0)]);

        let ascii = NonAsciiIndex::build("Hello", 0);
        assert_eq!(collect_ranges(&ascii), vec![(0, u32::MAX, 0)]);

        let prefixed = NonAsciiIndex::build("Hello", 3);
        assert_eq!(collect_ranges(&prefixed), vec![(0, 3, 0), (3, u32::MAX, 3)]);
    }

    #[test]
    fn range_walk_matches_utf16_offset() {
        let cases =
            [("aébé", 0), ("a€中日", 0), ("a🍄𠜎b", 0), ("Hello, 世界! 🌍", 3), ("é€🍄é€🍄", 0)];

        for (source, prefix) in cases {
            let index = NonAsciiIndex::build(source, prefix);
            let ranges = collect_ranges(&index);

            assert_eq!(ranges.first().unwrap().0, 0);
            assert_eq!(ranges.last().unwrap().1, u32::MAX);

            for window in ranges.windows(2) {
                assert_eq!(window[0].1, window[1].0, "ranges must be contiguous");
            }

            #[expect(clippy::cast_possible_truncation)]
            let total_len = prefix + source.len() as u32;
            let mut state = index.first_range();
            for offset in 0..=total_len {
                while offset >= state.end() {
                    let end = state.end();
                    index.seek_range_forward(&mut state, end);
                }
                assert!(offset >= state.start() && offset < state.end());
                assert_eq!(
                    offset - state.shift(),
                    index.utf16_offset(offset),
                    "mismatch for {source:?} (prefix {prefix}) at offset {offset}"
                );
            }
        }
    }

    #[test]
    fn seek_range_prefix_boundaries_and_tail() {
        let index = NonAsciiIndex::build("aé🍄b", 3);
        let mut state = index.first_range();

        index.seek_range(&mut state, 0);
        assert_eq!((state.start(), state.end(), state.shift()), (0, 3, 0));
        index.seek_range(&mut state, 2);
        assert_eq!((state.start(), state.end(), state.shift()), (0, 3, 0));

        index.seek_range(&mut state, 3);
        assert_eq!(state.start(), 3);
        assert_eq!(state.shift(), 3);
        assert_eq!(3 - state.shift(), index.utf16_offset(3));

        index.seek_range(&mut state, 10_000);
        assert_eq!(state.end(), u32::MAX);
        assert!(state.start() <= 10_000);
        assert_eq!(10_000 - state.shift(), index.utf16_offset(10_000));
    }

    #[test]
    #[expect(clippy::cast_possible_truncation)]
    fn seek_range_forward_short_and_skip_paths() {
        let source = format!(
            "{}{}é{}🍄{}€",
            "é€🍄".repeat(16),
            "a".repeat(BLOCK_SIZE * 2),
            "b".repeat(BLOCK_SIZE),
            "c".repeat(4096)
        );
        let index = NonAsciiIndex::build(&source, 2);
        let probes: Vec<u32> = vec![
            0,
            2,
            3,
            10,
            25,
            60,
            150,
            500,
            BLOCK_SIZE as u32 + 17,
            (BLOCK_SIZE * 2) as u32 + 99,
            (BLOCK_SIZE * 3) as u32 + 500,
            source.len() as u32 + 2,
        ];

        let mut state = index.first_range();
        for &target in &probes[..5] {
            if target < state.end() {
                index.seek_range(&mut state, target);
            } else {
                index.seek_range_forward(&mut state, target);
            }
            assert!(target >= state.start() && target < state.end());
            assert_eq!(target - state.shift(), index.utf16_offset(target));
        }

        let mut state = index.first_range();
        for &target in &probes {
            if target < state.end() {
                index.seek_range(&mut state, target);
            } else {
                index.seek_range_forward(&mut state, target);
            }
            assert!(target >= state.start() && target < state.end());
            assert_eq!(target - state.shift(), index.utf16_offset(target));
        }

        assert_eq!(state.end(), u32::MAX);
        let before = (state.start(), state.end(), state.shift());
        index.seek_range_forward(&mut state, u32::MAX - 1);
        assert_eq!((state.start(), state.end(), state.shift()), before);
    }
}
