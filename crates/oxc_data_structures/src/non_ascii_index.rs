//! Index of the non-ASCII characters in a source text, for converting offsets between UTF-8 and
//! UTF-16.
//!
//! [`NonAsciiIndex`] stores the end offsets of the counted continuation bytes
//! (`utf8_to_utf16_deltas`) in an [`EliasFano`]. This takes approximately `2 + log2(u / n)` bits
//! per delta, where `n` is the number of offset deltas and `u` is the last delta + 1, plus the
//! [`EliasFano`]'s skip and forward pointers.
//!
//! - UTF-8 to UTF-16: `utf16 = utf8 - prefix - utf8_to_utf16_deltas.rank(utf8)`.
//! - UTF-16 to UTF-8: binary search over `utf8_to_utf16_deltas.select`.

use crate::elias_fano::{Cursor, EliasFano, SKIP_QUANTUM};

/// Size in bytes of block; used for skipping ASCII-only stretches.
const BLOCK_SIZE: usize = 512;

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

/// Push the UTF-8 to UTF-16 deltas for the lead bytes in `word`, which is 8 bytes of the source
/// text starting at `word_start`. The first byte is in the lowest 8 bits of `word` (little-endian).
///
/// A delta is the end offset of a counted continuation byte; there is one delta for the shift from
/// a character's length in UTF-8 to UTF-16. 1 for 2-byte characters, and 2 for 3- or 4-byte
/// characters (4-byte characters are 2 UTF-16 code units). For more information, see [this
/// proof](https://gist.github.com/jeremy-code/5c5346e4854bf8be8f129e408bf084a8).
#[inline]
fn push_deltas(utf8_to_utf16_deltas: &mut Vec<u32>, word: u64, word_start: u32) {
    // Lead non-ASCII UTF-8 bytes start with 0b11. Ignore the continuation bytes.
    let mut leads = word & (word << 1) & 0x8080_8080_8080_8080;
    // If lead UTF-8 byte starts with 0b111, the character is 3 or 4 bytes.
    let third_bits = word << 2;

    while leads != 0 {
        let bit = leads.trailing_zeros();
        let first_end = word_start + bit / 8 + 2; // Position after first continuation byte
        utf8_to_utf16_deltas.push(first_end);
        if third_bits & (1 << bit) != 0 {
            // Position after second continuation byte
            utf8_to_utf16_deltas.push(first_end + 1);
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
        // The scan computes the deltas, which excludes the lead bytes, so the largest value it
        // computes is `trimmed_prefix + len + 2`. Also, ensures `u32::MAX` can be used as sentinel
        // value in `RangeState`.
        assert!(
            u32::try_from(bytes.len() as u64 + u64::from(trimmed_prefix) + 2).is_ok(),
            "source text too long"
        );

        let mut utf8_to_utf16_deltas: Vec<u32> = Vec::new();

        for (block_index, block) in bytes.chunks(BLOCK_SIZE).enumerate() {
            if block.is_ascii() {
                continue;
            }

            #[expect(clippy::cast_possible_truncation)] // Checked by assertion above
            let block_start = (block_index * BLOCK_SIZE) as u32 + trimmed_prefix;

            let (words, tail) = block.as_chunks::<8>();

            for (i, &word) in words.iter().enumerate() {
                #[expect(clippy::cast_possible_truncation)]
                let word_start = block_start + (i as u32) * 8;
                push_deltas(&mut utf8_to_utf16_deltas, u64::from_le_bytes(word), word_start);
            }

            // Pad the last block of the file with zeros (NUL is ASCII) if it exists.
            if !tail.is_empty() {
                let mut last_word = [0u8; 8];
                last_word[..tail.len()].copy_from_slice(tail);
                #[expect(clippy::cast_possible_truncation)]
                let word_start = block_start + (words.len() as u32) * 8;
                push_deltas(&mut utf8_to_utf16_deltas, u64::from_le_bytes(last_word), word_start);
            }
        }

        // The first delta is the end of the second byte of the first non-ASCII character, so that
        // character starts 2 bytes earlier. The last delta can be 1 byte short of the end of the
        // last character (4-byte characters only have 2 deltas), so round up to the character
        // boundary.
        #[expect(clippy::cast_possible_truncation)] // Checked by assertion above
        let (first_non_ascii_start, last_non_ascii_end) =
            match (utf8_to_utf16_deltas.first(), utf8_to_utf16_deltas.last()) {
                (Some(&first), Some(&last)) => (
                    first - 2 - trimmed_prefix,
                    source_text.ceil_char_boundary((last - trimmed_prefix) as usize) as u32,
                ),
                _ => (bytes.len() as u32, 0),
            };

        Self {
            trimmed_prefix,
            utf8_to_utf16_deltas: EliasFano::from_sorted(&utf8_to_utf16_deltas),
            first_non_ascii_start,
            last_non_ascii_end,
        }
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
    pub fn is_ascii_only(&self) -> bool {
        self.trimmed_prefix == 0 && self.utf8_to_utf16_deltas.is_empty()
    }

    /// Convert UTF-8 offset to UTF-16 offset.
    ///
    /// Offsets inside a character have no UTF-16 equivalent. The result for them never decreases as
    /// `utf8_offset` increases, and is at most the offset of the next character.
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
    pub fn utf8_offset(&self, utf16_offset: u32) -> u32 {
        // ASCII-only or in ASCII prefix block, no shift needed
        if self.utf8_to_utf16_deltas.is_empty() || utf16_offset <= self.first_non_ascii_start {
            return utf16_offset.saturating_add(self.trimmed_prefix);
        }

        #[expect(clippy::cast_possible_truncation)]
        // `index <= utf8_to_utf16_deltas.len() <= u32::MAX`
        let utf16_offset_at =
            |delta: u32, index: usize| delta - 1 - self.trimmed_prefix - (index as u32);

        // Delta `i` is on the byte with UTF-16 offset `utf8_to_utf16_deltas[i] - 1 - prefix - i`.
        // That never decreases as `i` increases, so count the deltas for which it is `<=
        // utf16_offset` using forward pointers (O(1) access).
        let (mut low_block, mut high_block) =
            (0, self.utf8_to_utf16_deltas.len().div_ceil(SKIP_QUANTUM));
        while low_block < high_block {
            let mid_block = low_block + (high_block - low_block) / 2;
            let index = mid_block * SKIP_QUANTUM;
            let current_utf16_offset =
                utf16_offset_at(self.utf8_to_utf16_deltas.select(index), index);

            if current_utf16_offset == utf16_offset {
                return utf16_offset
                    .saturating_add(self.trimmed_prefix)
                    .saturating_add(index as u32);
            } else if current_utf16_offset < utf16_offset {
                low_block = mid_block + 1;
            } else {
                high_block = mid_block;
            }
        }
        // Minimum index has been found via forward pointers; walk forward at most SKIP_QUANTUM
        // times.
        let mut index = low_block.saturating_sub(1) * SKIP_QUANTUM;
        let mut cursor = self.utf8_to_utf16_deltas.cursor_from(index);
        while let Some(delta) = self.utf8_to_utf16_deltas.next_at(&mut cursor) {
            if utf16_offset_at(delta, index) > utf16_offset {
                break;
            }
            index += 1;
        }
        #[expect(clippy::cast_possible_truncation)]
        // `index <= utf8_to_utf16_deltas.len() <= u32::MAX`
        // Use `saturating_add`, so offset past the end of the text won't overflow
        utf16_offset.saturating_add(self.trimmed_prefix).saturating_add(index as u32)
    }
}

/// Position within UTF-8 offset ranges which share a UTF-8 to UTF-16 shift.
#[derive(Debug, Clone, Copy)]
pub struct RangeState {
    utf8_to_utf16_deltas: Cursor,
    start: u32,
    end: u32,
    shift: u32,
    /// `true` if current range is the trimmed prefix
    in_prefix: bool,
}

impl RangeState {
    /// Start of current range
    #[inline]
    pub fn start(&self) -> u32 {
        self.start
    }

    /// End of current range (exclusive). `u32::MAX` for the last range.
    #[inline]
    pub fn end(&self) -> u32 {
        self.end
    }

    /// Convert UTF-8 offsets `start..end` to UTF-16 by subtracting `shift`
    #[inline]
    pub fn shift(&self) -> u32 {
        self.shift
    }
}

impl NonAsciiIndex {
    /// Create a [`RangeState`] at the first range.
    pub fn first_range(&self) -> RangeState {
        let mut state = RangeState {
            utf8_to_utf16_deltas: Cursor::default(),
            start: 0,
            end: 0,
            shift: 0,
            in_prefix: false,
        };
        self.seek_range(&mut state, 0);
        state
    }

    /// Advance `state`'s cursor to the range containing `utf8_offset`. `prev` is the last delta
    /// returned by the cursor, or `trimmed_prefix` if none.
    #[inline]
    fn advance_range(&self, state: &mut RangeState, utf8_offset: u32, prev: u32) {
        let (start, end) = self.utf8_to_utf16_deltas.advance_to(
            &mut state.utf8_to_utf16_deltas,
            utf8_offset,
            prev,
        );
        state.start = start;
        state.end = end.unwrap_or(u32::MAX);
        let count = state.utf8_to_utf16_deltas.index() - usize::from(end.is_some());
        // `count <= utf8_to_utf16_deltas.len() <= u32::MAX`
        #[expect(clippy::cast_possible_truncation)]
        {
            state.shift = self.trimmed_prefix + count as u32;
        }
    }

    /// Move `state` to the range containing `utf8_offset`.
    pub fn seek_range(&self, state: &mut RangeState, utf8_offset: u32) {
        let prefix = self.trimmed_prefix;
        if utf8_offset < prefix {
            state.utf8_to_utf16_deltas = self.utf8_to_utf16_deltas.cursor_from(0);
            (state.start, state.end, state.shift) = (0, prefix, 0);
            state.in_prefix = true;
            return;
        }
        state.utf8_to_utf16_deltas = self.utf8_to_utf16_deltas.cursor_from(0);
        self.advance_range(state, utf8_offset, prefix);
        state.in_prefix = false;
    }

    /// Move `state` to the range containing `utf8_offset`, which must be `>= state.end()`, unless
    /// `state` is on the last range, in which case, no-op. Steps forward up to 16 ranges;
    /// otherwise, traverses via skip pointers.
    #[inline]
    pub fn seek_range_forward(&self, state: &mut RangeState, utf8_offset: u32) {
        const STEPS: usize = 16;
        for _ in 0..STEPS {
            if state.end == u32::MAX {
                return;
            }
            self.next_range(state);
            if utf8_offset < state.end {
                return;
            }
        }
        if state.end != u32::MAX {
            self.advance_range(state, utf8_offset, state.end);
        }
    }

    /// Move `state` to the next range. Must not be called when already on the last range.
    #[inline]
    fn next_range(&self, state: &mut RangeState) {
        debug_assert!(state.end != u32::MAX);
        state.shift = if state.in_prefix { self.trimmed_prefix } else { state.shift + 1 };
        state.in_prefix = false;
        state.start = state.end;
        state.end =
            self.utf8_to_utf16_deltas.next_at(&mut state.utf8_to_utf16_deltas).unwrap_or(u32::MAX);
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
            index.next_range(&mut state);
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
                    index.next_range(&mut state);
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
