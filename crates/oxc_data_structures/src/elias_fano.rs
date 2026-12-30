//! Elias-Fano encoding of a sorted sequence of `u32` values.
//!
//! The bit arrays are `BitVec`s.
//!
//! Based on "[Quasi-Succinct Indices][vigna2012]" by Sebastiano Vigna (2012). Equivalent to a
//! classical Elias-Fano index with the paper's addition of skip and forward pointers for constant
//! time search/rank performance.
//!
//! [vigna2012]: https://arxiv.org/pdf/1206.4300

use crate::bit_vec::{BitVec, WORD_BITS, select_in_word};

/// Distance between pointers or stride. Described in Vigna 2012 as quantum `q`. Lower values make
/// `select` and `rank` faster, but use more memory.
const SKIP_QUANTUM: usize = 256;

/// Max number of lower bits stored per value, `ℓ`. Ensures `1 << lower_bit_count` is valid.
const MAX_LOWER_BIT_COUNT: u32 = u32::BITS - 1;

/// A sorted sequence of `u32` values, stored in Elias-Fano encoding.
#[derive(Debug, Clone, Default)]
pub struct EliasFano {
    /// Number of values, `n`
    len: usize,
    /// Exclusive upper bound of the values, `u`: the largest value + 1. `0` if
    /// the sequence is empty. `u64` since the largest value could be
    /// `u32::MAX`.
    universe: u64,
    /// Number of bits of each value stored in `lower_bits`, `ℓ`. At most [`MAX_LOWER_BIT_COUNT`].
    lower_bit_count: u32,
    /// Lowest `lower_bit_count` bits of each value, contiguously. `len * lower_bit_count` bits.
    lower_bits: BitVec,
    /// Rest of the bits of each value, as unary-coded gaps. Has `len` one bits, and `max_upper + 1`
    /// zero bits (plus padding in the last word), where `max_upper` is the upper bits of the
    /// largest value.
    upper_bits: BitVec,
    /// Bit position in `upper_bits` of the `k * SKIP_QUANTUM`th one bit, for each `k`.
    forward_pointers: Box<[usize]>,
    /// Bit position in `upper_bits` of the `k * SKIP_QUANTUM`th zero bit, for each `k`.
    skip_pointers: Box<[usize]>,
}

impl EliasFano {
    /// Create an [`EliasFano`] from a slice of values sorted in non-decreasing order.
    ///
    /// Sortedness is only checked in debug. If `values` is not sorted, the result is meaningless,
    /// or this may panic.
    pub fn from_sorted(values: &[u32]) -> Self {
        debug_assert!(values.is_sorted());

        let len = values.len();
        let Some(&max_value) = values.last() else {
            return Self::default();
        };

        let universe = u64::from(max_value) + 1;
        // `max(0, floor(log2(universe / len)))`
        let lower_bit_count = if universe <= (len as u64) {
            0
        } else {
            (universe / (len as u64)).ilog2().min(MAX_LOWER_BIT_COUNT)
        };
        let max_upper = (max_value >> lower_bit_count) as usize;

        let mut lower_bits = BitVec::new(len * (lower_bit_count as usize));
        // `len` ones, and one zero for each of the `max_upper + 1` possible upper bits values
        let mut upper_bits = BitVec::new(len + max_upper + 1);
        let mut forward_pointers = Vec::with_capacity(len.div_ceil(SKIP_QUANTUM));

        for (index, &value) in values.iter().enumerate() {
            let pos = (value >> lower_bit_count) as usize + index;
            upper_bits.set_bit(pos);
            lower_bits.set_bits(
                index * (lower_bit_count as usize),
                u64::from(value),
                lower_bit_count as usize,
            );

            if index % SKIP_QUANTUM == 0 {
                forward_pointers.push(pos);
            }
        }
        debug_assert_eq!(forward_pointers.len(), len.div_ceil(SKIP_QUANTUM));

        // Zero bit for upper bits value `h` is the `h`th zero bit of `upper_bits` (0-indexed), as
        // it comes after exactly `h` other zero bits. Record every `SKIP_QUANTUM`th, by walking the
        // words. (Zero bits past the final bucket's zero are padding: ignore them.)
        let mut skip_pointers = Vec::with_capacity((max_upper + 1).div_ceil(SKIP_QUANTUM));
        let mut zeros_count = 0;
        let mut next_target = 0;
        for (word_index, &word) in upper_bits.words().iter().enumerate() {
            let negated_word = !word;
            let zeros_in_word = negated_word.count_ones() as usize;
            while next_target <= max_upper && next_target < zeros_count + zeros_in_word {
                // `next_target - zeros_count < zeros_in_word <= 64`, so cannot truncate
                #[expect(clippy::cast_possible_truncation)]
                let bit = select_in_word(negated_word, (next_target - zeros_count) as u32) as usize;
                skip_pointers.push(word_index * WORD_BITS + bit);
                next_target += SKIP_QUANTUM;
            }
            zeros_count += zeros_in_word;
        }
        debug_assert_eq!(skip_pointers.len(), (max_upper + 1).div_ceil(SKIP_QUANTUM));

        Self {
            len,
            universe,
            lower_bit_count,
            lower_bits,
            upper_bits,
            forward_pointers: forward_pointers.into_boxed_slice(),
            skip_pointers: skip_pointers.into_boxed_slice(),
        }
    }

    /// Number of values in the sequence.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether the sequence has no values.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Get the `index`th smallest value (0-indexed).
    ///
    /// # Panics
    /// Panics if `index >= self.len()`.
    #[expect(clippy::cast_possible_truncation)]
    pub fn select(&self, index: usize) -> u32 {
        assert!(
            index < self.len,
            "index out of bounds: the len is {} but the index is {index}",
            self.len
        );

        let pos = self.select_one(index);
        // Truncation is not possible. Upper bits are at most `last >> lower_bit_count`
        let upper = (pos - index) as u32;
        // Shift cannot overflow, as `upper << lower_bit_count <= last`
        (upper << self.lower_bit_count) | self.lower(index) as u32
    }

    /// Get the number of values which are less than or equal to `x`.
    ///
    /// Equivalent to `values.partition_point(|&value| value <= x)`, where `values` is the slice the
    /// [`EliasFano`] was created from.
    ///
    /// Equivalent to "next geq" operation (Vigna 2012, section 4), expressed as a count: jump to
    /// the start of the bucket for `x`'s upper bits with a skip pointer, then binary search the
    /// lower bits within the bucket.
    pub fn rank(&self, x: u32) -> usize {
        if u64::from(x) + 1 >= self.universe {
            return self.len;
        }

        // `x < last`, so `x >> lower_bit_count <= max_upper`
        let bucket = (x >> self.lower_bit_count) as usize;

        // Values with smaller upper bits are all less than `x`. Bucket `n` is the run of one bits
        // after the zero bit for upper bits `n - 1`.
        let (values_before_bucket, bucket_start_bit) = if bucket == 0 {
            (0, 0)
        } else {
            let zero_position = self.select_zero(bucket - 1);
            (zero_position - (bucket - 1), zero_position + 1)
        };
        let bucket_len = self.upper_bits.get_negated_unary_bits(bucket_start_bit);

        // All values in the bucket are equal to `x`
        if self.lower_bit_count == 0 {
            return values_before_bucket + bucket_len;
        }

        // Binary search within bucket for the number of values with lower bits <= `x`'s lower bits.
        // Since the values are sorted, the lower bits within a bucket are as well.
        let x_lower_bits = u64::from(x) & ((1u64 << self.lower_bit_count) - 1);
        let (mut low, mut high) = (0, bucket_len);
        while low < high {
            let mid = low + (high - low) / 2;
            if self.lower(values_before_bucket + mid) <= x_lower_bits {
                low = mid + 1;
            } else {
                high = mid;
            }
        }
        values_before_bucket + low
    }

    /// Get lower bits of value at `index`.
    #[inline]
    fn lower(&self, index: usize) -> u64 {
        let width = self.lower_bit_count as usize;
        self.lower_bits.get_bits(index * width, width)
    }

    /// Get bit position in `upper_bits` of the `index`th zero bit, via
    /// [`skip_pointers`][Self::skip_pointers]. `index` must be at most the largest upper bits
    /// value, or this will panic or return a meaningless position.
    #[inline]
    fn select_zero(&self, index: usize) -> usize {
        if index.is_multiple_of(SKIP_QUANTUM) {
            return self.skip_pointers[index / SKIP_QUANTUM];
        }

        self.upper_bits
            .select_zero_from(index % SKIP_QUANTUM, self.skip_pointers[index / SKIP_QUANTUM])
    }

    /// Get bit position in `upper_bits` of the `index`th one bit, via
    /// [`forward_pointers`][Self::forward_pointers]. `index` must be less than `self.len`, or this
    /// will panic or return a meaningless position.
    #[inline]
    fn select_one(&self, index: usize) -> usize {
        if index.is_multiple_of(SKIP_QUANTUM) {
            return self.forward_pointers[index / SKIP_QUANTUM];
        }

        self.upper_bits
            .select_one_from(index % SKIP_QUANTUM, self.forward_pointers[index / SKIP_QUANTUM])
    }

    /// Get the number of leading values such that `pred(value, index)` is `true`. Uses binary
    /// search in skip pointers, then skips words until it finds one such that `pred` returns
    /// `false` on its last element. Then, finds the partition point in that word.
    #[inline]
    pub(crate) fn partition_point_by_index(&self, pred: impl Fn(u32, usize) -> bool) -> usize {
        #[expect(clippy::cast_possible_truncation)]
        let value_at = |position: usize, index: usize| {
            // Reconstruct value via upper bits position and lower bits instead of `select`
            (((position - index) as u32) << self.lower_bit_count) | self.lower(index) as u32
        };

        let (mut low, mut high) = (0, self.len.div_ceil(SKIP_QUANTUM));
        while low < high {
            let mid = low + (high - low) / 2;
            let index = mid * SKIP_QUANTUM;
            if pred(value_at(self.forward_pointers[mid], index), index) {
                low = mid + 1;
            } else {
                high = mid;
            }
        }
        if low == 0 {
            return 0;
        }

        let mut index = (low - 1) * SKIP_QUANTUM;
        let start = self.forward_pointers[low - 1];
        let mut word_index = start / WORD_BITS;
        // Mask out everything before the forward pointer
        let mut word = self.upper_bits.word(word_index) & (u64::MAX << (start % WORD_BITS));
        // Skip whole words whose last value still matches
        loop {
            let count = word.count_ones() as usize;
            if count != 0 {
                // Position of last set bit
                let position =
                    word_index * WORD_BITS + (WORD_BITS - 1) - word.leading_zeros() as usize;
                let last_index = index + count - 1;
                if !pred(value_at(position, last_index), last_index) {
                    // The last element in this word is `false`
                    break;
                }
                index += count;
                if index >= self.len {
                    return self.len;
                }
            }
            word_index += 1;
            word = self.upper_bits.word(word_index);
        }
        // The boundary is in this word
        while word != 0 {
            let position = word_index * WORD_BITS + word.trailing_zeros() as usize;
            if !pred(value_at(position, index), index) {
                break;
            }
            word &= word - 1;
            index += 1;
        }
        index
    }

    /// Iterate over all values, in ascending order.
    pub fn iter(&self) -> EliasFanoIterator<'_> {
        EliasFanoIterator { elias_fano: self, cursor: self.cursor_from(0) }
    }

    /// Iterate over values starting at `index`. Empty if `index >= self.len()`.
    pub fn iter_from(&self, index: usize) -> EliasFanoIterator<'_> {
        EliasFanoIterator { elias_fano: self, cursor: self.cursor_from(index) }
    }
}

impl<'a> IntoIterator for &'a EliasFano {
    type Item = u32;
    type IntoIter = EliasFanoIterator<'a>;

    fn into_iter(self) -> EliasFanoIterator<'a> {
        self.iter()
    }
}

/// Iteration helper for [`EliasFano`].
#[derive(Debug, Clone, Copy, Default)]
pub struct Cursor {
    /// Index of next value to return
    index: usize,
    /// Index of `word` in `upper_bits`
    word_index: usize,
    /// Remaining set bits of current word in `upper_bits`
    word: u64,
}

impl Cursor {
    /// Count of values before cursor position (i.e. the index of the next returned value).
    #[inline]
    pub fn index(&self) -> usize {
        self.index
    }

    /// Move `cursor` to `index`, starting the upper-bit scan at `position`. `position` must have
    /// exactly `index` set bits before it.
    #[inline]
    fn seek_from_position(&mut self, elias_fano: &EliasFano, index: usize, position: usize) {
        let word_index = position / WORD_BITS;
        self.index = index;
        self.word_index = word_index;
        self.word = elias_fano.upper_bits.word(word_index) & (u64::MAX << (position % WORD_BITS));
    }
}

impl EliasFano {
    /// Create a [`Cursor`] at `index`. If `index >= self.len()`, the cursor is at the end.
    pub fn cursor_from(&self, index: usize) -> Cursor {
        let mut cursor = Cursor { index: self.len, word_index: 0, word: 0 };
        if index < self.len {
            cursor.seek_from_position(self, index, self.select_one(index));
        }
        cursor
    }

    /// Get the value at the current index of `cursor`, then increment its pointer by one. Returns
    /// `None` if cursor is at the end. `cursor` must have been created from
    /// [`EliasFano::cursor_from`].
    #[inline]
    #[expect(clippy::cast_possible_truncation)]
    pub fn next_at(&self, cursor: &mut Cursor) -> Option<u32> {
        if cursor.index >= self.len {
            return None;
        }

        // Since there are at least `len - index` set bits, a bit will be found
        while cursor.word == 0 {
            cursor.word_index += 1;
            cursor.word = self.upper_bits.word(cursor.word_index);
        }
        let bit = cursor.word.trailing_zeros() as usize;
        cursor.word &= cursor.word - 1; // Clear lowest set bit

        let position = cursor.word_index * WORD_BITS + bit;
        // Truncation is not possible (see `EliasFano::select`).
        let upper_bits = (position - cursor.index) as u32;
        let value = (upper_bits << self.lower_bit_count) | self.lower(cursor.index) as u32;
        cursor.index += 1;
        Some(value)
    }

    /// Iterate `cursor` forward while current values `<= x`.
    ///
    /// Returns `(last, next)` where `next > x` (or `None`, if it doesn't exist), and `last` is the
    /// last value `<= x`, or `prev`. The cursor is left after `next`, as if returned by
    /// [`next_at`](Self::next_at). `x` must be `>=` the last value the cursor returned, which the
    /// caller passes as `prev`.
    ///
    /// Equivalent to calling `next_at` until a value `> x`, but has the optimization that we skip
    /// to `x`'s bucket using `skip_pointers`.
    #[must_use]
    #[expect(clippy::cast_possible_truncation)]
    pub fn advance_to(&self, cursor: &mut Cursor, x: u32, mut prev: u32) -> (u32, Option<u32>) {
        if cursor.index >= self.len {
            return (prev, None);
        }
        // `x >= last`
        if u64::from(x) + 1 >= self.universe {
            cursor.index = self.len;
            cursor.word = 0;
            return ((self.universe - 1) as u32, None);
        }

        // Skip to `x`'s bucket if the cursor is behind it. Bucket `n` starts after the `(n - 1)`th
        // 0 bit, and the 1s before that bit correspond to the preceding values.
        let bucket = (x >> self.lower_bit_count) as usize;
        if bucket > 0 {
            let start = self.select_zero(bucket - 1) + 1;
            let values_before_bucket = start - bucket;
            if values_before_bucket > cursor.index {
                cursor.seek_from_position(self, values_before_bucket, start);

                // Find the last set bit before `start` to recompute `prev` from the value it encodes.
                let mut ones =
                    self.upper_bits.word(start / WORD_BITS) & !(u64::MAX << (start % WORD_BITS));
                let mut ones_index = start / WORD_BITS;
                while ones == 0 {
                    ones_index -= 1;
                    ones = self.upper_bits.word(ones_index);
                }
                let position =
                    ones_index * WORD_BITS + (WORD_BITS - 1 - ones.leading_zeros() as usize);
                let index = values_before_bucket - 1;
                prev = (((position - index) as u32) << self.lower_bit_count)
                    | self.lower(index) as u32;
            }
        }

        // After skipping, iterate to x.
        loop {
            match self.next_at(cursor) {
                Some(value) if value <= x => prev = value,
                next => return (prev, next),
            }
        }
    }
}

/// Iterator over the values of a [`EliasFano`], in ascending order. Created in [`EliasFano::iter`].
#[derive(Debug, Clone)]
pub struct EliasFanoIterator<'a> {
    elias_fano: &'a EliasFano,
    cursor: Cursor,
}

impl Iterator for EliasFanoIterator<'_> {
    type Item = u32;

    #[inline]
    fn next(&mut self) -> Option<u32> {
        self.elias_fano.next_at(&mut self.cursor)
    }
}

#[cfg(test)]
mod tests {
    use super::EliasFano;

    #[test]
    fn empty() {
        let elias_fano = EliasFano::from_sorted(&[]);
        assert!(elias_fano.is_empty());
        assert_eq!(elias_fano.len(), 0);
        assert_eq!(elias_fano.rank(0), 0);
        assert_eq!(elias_fano.rank(u32::MAX), 0);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn select_out_of_bounds() {
        EliasFano::from_sorted(&[1, 2, 3]).select(3);
    }

    #[test]
    fn select_and_rank() {
        let arr = [0, 1, 2, 3, u32::from(u16::MAX), u32::MAX];
        let elias_fano = EliasFano::from_sorted(&arr);
        assert_eq!(elias_fano.len(), arr.len());
        for (i, &val) in arr.iter().enumerate() {
            assert_eq!(elias_fano.select(i), val);
            assert_eq!(elias_fano.rank(val), arr.partition_point(|&v| v <= val));
        }
    }

    #[test]
    fn single_max_value() {
        let elias_fano = EliasFano::from_sorted(&[u32::MAX]);
        assert_eq!(elias_fano.lower_bit_count, super::MAX_LOWER_BIT_COUNT);
        assert_eq!(elias_fano.select(0), u32::MAX);
        assert_eq!(elias_fano.rank(u32::MAX - 1), 0);
        assert_eq!(elias_fano.rank(u32::MAX), 1);
    }

    #[test]
    fn duplicates_and_all_equal() {
        for case in [
            vec![0u32; 200],
            vec![u32::MAX; 200],
            [0, 0, 0, 5, 5, 5, 5, 100, 100, 1_000_000, 1_000_000, 1_000_000, u32::MAX, u32::MAX]
                .to_vec(),
        ] {
            let elias_fano = EliasFano::from_sorted(&case);
            for (i, &val) in case.iter().enumerate() {
                assert_eq!(elias_fano.select(i), val);
                assert_eq!(elias_fano.rank(val), case.partition_point(|&v| v <= val));
            }
        }
    }

    #[test]
    fn partition_point_by_index_matches_linear_scan() {
        fn assert_matches(
            values: &[u32],
            elias_fano: &EliasFano,
            pred: impl Fn(u32, usize) -> bool,
        ) {
            let expected =
                (0..values.len()).take_while(|&index| pred(values[index], index)).count();

            assert_eq!(elias_fano.partition_point_by_index(pred), expected);
        }

        let values: Vec<u32> = (0..1200u32).flat_map(|i| [i * i; 2]).collect();
        let elias_fano = EliasFano::from_sorted(&values);

        for boundary in [
            0, 1, 63, 64, 255, 256, 257, 511, 512, 767, 1024, 1279, 1280, 1536, 1792, 2048, 2303,
            2399, 2400,
        ] {
            assert_matches(&values, &elias_fano, |_, index| index < boundary);
        }

        for target in [
            0,
            1,
            127 * 127 - 1,
            127 * 127,
            255 * 255,
            256 * 256 - 1,
            256 * 256,
            777 * 777,
            1199 * 1199,
            u32::MAX,
        ] {
            assert_matches(&values, &elias_fano, |value, _| value <= target);
        }

        for (value_limit, index_limit) in
            [(127 * 127, 256), (255 * 255, 777), (777 * 777, 1537), (u32::MAX, 2399)]
        {
            assert_matches(&values, &elias_fano, |value, index| {
                value <= value_limit && index < index_limit
            });
        }

        let empty = EliasFano::default();
        assert_eq!(empty.partition_point_by_index(|_, _| true), 0);
        assert_eq!(empty.partition_point_by_index(|_, _| false), 0);
    }

    #[test]
    fn iter_from_matches_select() {
        let values: Vec<u32> = (0..1000u32).map(|i| i * 7 + (i % 5)).collect();
        let elias_fano = EliasFano::from_sorted(&values);
        for start in [0, 1, 63, 64, 255, 256, 257, 999, 1000, 1001] {
            let expected: Vec<u32> = values.iter().skip(start).copied().collect();
            assert_eq!(elias_fano.iter_from(start).collect::<Vec<_>>(), expected, "start {start}");
        }
        assert_eq!(EliasFano::default().iter_from(0).count(), 0);
    }

    #[test]
    #[expect(clippy::cast_possible_truncation)]
    fn advance_to_matches_linear_scan() {
        let values: Vec<u32> = (0..512).flat_map(|i| [i * 1024; 2]).collect();
        let elias_fano = EliasFano::from_sorted(&values);
        let starts = [0, 1, 2, 255, 256, 257, 511, 512, 513, 767, 1022, 1023, 1024];
        let targets = [
            0,
            1,
            1023,
            1024,
            1025,
            255 * 1024,
            256 * 1024 - 1,
            256 * 1024,
            257 * 1024,
            511 * 1024 - 1,
            511 * 1024,
            u32::MAX,
        ];

        for start in starts {
            let prev = (start as u32).checked_sub(1).map_or(0, |index| values[index as usize]);

            for x in targets {
                if x < prev {
                    continue;
                }
                let end = values.partition_point(|&value| value <= x);
                let expected_last = if end == start { prev } else { values[end - 1] };
                let expected_next = values.get(end).copied();

                let mut cursor = elias_fano.cursor_from(start);
                let actual = elias_fano.advance_to(&mut cursor, x, prev);

                assert_eq!(actual, (expected_last, expected_next), "start={start}, x={x}");
                let expected_cursor_index = match expected_next {
                    Some(_) => end + 1,
                    None => end,
                };
                assert_eq!(
                    cursor.index(),
                    expected_cursor_index,
                    "cursor index: start={start}, x={x}",
                );

                assert_eq!(
                    elias_fano.next_at(&mut cursor),
                    values.get(expected_cursor_index).copied(),
                    "next_at after advance_to: start={start}, x={x}",
                );
            }
        }
    }

    #[test]
    fn advance_to_with_zero_lower_bits() {
        let values = [7; 300];
        let elias_fano = EliasFano::from_sorted(&values);

        assert_eq!(elias_fano.lower_bit_count, 0);

        let mut cursor = elias_fano.cursor_from(0);

        assert_eq!(elias_fano.advance_to(&mut cursor, 6, 0), (0, Some(7)));
        assert_eq!(cursor.index(), 1);

        assert_eq!(elias_fano.advance_to(&mut cursor, 7, 7), (7, None));
        assert_eq!(cursor.index(), values.len());
    }
}
