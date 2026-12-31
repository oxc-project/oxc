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

        let mut builder = EliasFanoBuilder::new(len, max_value);
        for &value in values {
            builder.push(value);
        }
        builder.finish()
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

    /// Same as [`select_zero`](Self::select_zero), but faster when the bit is shortly after
    /// `position` and has `zeros_before` 0 bits before it. `index` must be `>= zeros_before`.
    #[inline]
    fn select_zero_after(&self, index: usize, position: usize, zeros_before: usize) -> usize {
        if index / SKIP_QUANTUM == zeros_before / SKIP_QUANTUM {
            self.upper_bits.select_zero_from(index - zeros_before, position)
        } else {
            self.select_zero(index)
        }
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
    /// search in forward pointers, then skips words until it finds one such that `pred` returns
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

    /// Create a [`Cursor`] at `index` 1 without `advance_to`.
    #[inline]
    pub(crate) fn cursor_after_first(&self) -> Cursor {
        let mut cursor = self.cursor_from(0);
        cursor.word &= cursor.word - 1;
        cursor.index = 1;
        cursor
    }

    /// Get the value at the current index of `cursor`, then increment its pointer by one. Returns
    /// `None` if cursor is at the end. `cursor` must have been created from
    /// [`EliasFano::cursor_from`].
    #[expect(clippy::inline_always, clippy::cast_possible_truncation)]
    #[inline(always)] // Utf8ToUtf16Converter::convert_offset_slow may call this frequently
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
    /// Returns `(lower_bound, next)` where `next > x` (or `None`, if it doesn't exist), and
    ///  `lower_bound <= x`, or `prev`. The cursor is left after `next`, as if returned by
    /// [`next_at`](Self::next_at).
    ///
    /// The following must be true:
    /// 1. `x >= prev`
    /// 2. Let `arr` be the array. If the cursor is not at the end, `prev <= arr[cursor.index()]`
    ///    and if `cursor.index()` is not 0, `arr[cursor.index() - 1] <= prev`. This ensures bit
    ///    `(prev >> lower_bit_count) + cursor.index()` has exactly `prev >> lower_bit_count`
    ///    preceding zero bits in `upper_bits`.
    ///
    /// Like calling `next_at` until a value `> x`, except that it skips ahead to `x`'s bucket using
    /// `skip_pointers` (i.e. `lower_bound` may be `(bucket << lower_bit_count)` rather than the exact
    /// preceding element when earlier buckets are skipped).
    #[must_use]
    #[expect(clippy::cast_possible_truncation)]
    pub fn advance_to(&self, cursor: &mut Cursor, x: u32, mut prev: u32) -> (u32, Option<u32>) {
        debug_assert!(x >= prev);
        if cursor.index >= self.len {
            return (prev, None);
        }

        // Work on a copy, so the cursor can stay in registers while stepping
        // https://doc.rust-lang.org/nomicon/aliasing.html
        let mut local_cursor = *cursor;

        // `x >= last`
        if u64::from(x) + 1 >= self.universe {
            local_cursor.index = self.len;
            local_cursor.word = 0;
            *cursor = local_cursor;
            return ((self.universe - 1) as u32, None);
        }
        // Skip to `x`'s bucket if the cursor is behind it. Bucket `n` starts after the `(n - 1)`th
        // 0 bit, and the 1s before that bit correspond to the preceding values.
        let bucket = (x >> self.lower_bit_count) as usize;
        let zeros_before = (prev >> self.lower_bit_count) as usize;
        if bucket > zeros_before {
            // If the next 1 bit is already in `local_cursor.word` at or past `bucket`, skipping via
            // `select_zero_after` is a no-op b/c `values_before_bucket == local_cursor.index`.
            let next_in_or_past_bucket = local_cursor.word != 0 && {
                let next_position = local_cursor.word_index * WORD_BITS
                    + local_cursor.word.trailing_zeros() as usize;
                next_position - local_cursor.index >= bucket
            };
            if !next_in_or_past_bucket {
                let position = zeros_before + local_cursor.index;
                let start = self.select_zero_after(bucket - 1, position, zeros_before) + 1;
                let values_before_bucket = start - bucket;
                if values_before_bucket > local_cursor.index {
                    local_cursor.seek_from_position(self, values_before_bucket, start);
                    // All skipped values are in earlier buckets.
                    prev = prev.max((bucket as u32) << self.lower_bit_count);
                }
            }
        }

        // After skipping, iterate to x.
        loop {
            match self.next_at(&mut local_cursor) {
                Some(value) if value <= x => prev = value,
                next => {
                    *cursor = local_cursor;
                    return (prev, next);
                }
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

/// Builder for [`EliasFano`]. The Elias-Fano fields mirror those in [`EliasFano`]; see its
/// documentation for their descriptions.
#[derive(Default)]
pub(crate) struct EliasFanoBuilder {
    len: usize,
    universe: u64,
    lower_bit_count: u32,
    lower_bits: BitVec,
    upper_bits: BitVec,

    // Iteration state used to incrementally build the bit vectors
    index: usize,
    upper_word: u64,
    upper_word_index: usize,
    lower_word: u64,
    lower_word_bits: u32,
    lower_word_index: usize,
    #[cfg(debug_assertions)]
    last_value: Option<u32>,
}

impl EliasFanoBuilder {
    /// Create a builder for a non-decreasing sequence of exactly `len` values whose final (maximum)
    /// element is `max_value`.
    ///
    /// When `len > 0`, callers must push exactly `len` values in non-decreasing order, and the
    /// final pushed value must equal `max_value` (assumed by [`EliasFano::advance_to`]).
    pub(crate) fn new(len: usize, max_value: u32) -> Self {
        if len == 0 {
            return Self::default();
        }
        let universe = u64::from(max_value) + 1;
        // `max(0, floor(log2(universe / len)))`
        let lower_bit_count = if universe <= (len as u64) {
            0
        } else {
            (universe / (len as u64)).ilog2().min(MAX_LOWER_BIT_COUNT)
        };
        let max_upper = (max_value >> lower_bit_count) as usize;
        let lower_bits = BitVec::new(len * (lower_bit_count as usize));
        // `len` ones, and one zero for each of the `max_upper + 1` possible upper bits values
        let upper_bits = BitVec::new(len + max_upper + 1);

        EliasFanoBuilder {
            len,
            universe,
            lower_bit_count,
            lower_bits,
            upper_bits,
            ..Self::default()
        }
    }

    /// Push the next value. Values must be pushed in non-decreasing order and be `<= max_value`.
    #[inline]
    pub(crate) fn push(&mut self, value: u32) {
        #[cfg(debug_assertions)]
        {
            // Validates that values are pushed in ascending order and there is less than `len`
            // values in the sequence.
            debug_assert!(self.index < self.len, "pushed more than `len` values");
            debug_assert!(
                u64::from(value) < self.universe,
                "value {value} exceeds max_value {}",
                self.universe - 1
            );
            if let Some(prev) = self.last_value {
                debug_assert!(value >= prev, "values must be pushed in non-decreasing order");
            }
            self.last_value = Some(value);
        }

        let pos = (value >> self.lower_bit_count) as usize + self.index;

        // Positions only increase, so a word is complete once a later one is reached
        if pos / WORD_BITS != self.upper_word_index {
            self.upper_bits.words_mut()[self.upper_word_index] = self.upper_word;
            self.upper_word_index = pos / WORD_BITS;
            self.upper_word = 0;
        }
        self.upper_word |= 1 << (pos % WORD_BITS);

        if self.lower_bit_count != 0 {
            let low = u64::from(value) & ((1 << self.lower_bit_count) - 1);
            self.lower_word |= low << self.lower_word_bits;
            self.lower_word_bits += self.lower_bit_count;
            if self.lower_word_bits >= u64::BITS {
                self.lower_bits.words_mut()[self.lower_word_index] = self.lower_word;
                self.lower_word_index += 1;
                self.lower_word_bits -= u64::BITS;
                // Bits of `low` which didn't fit. `self.lower_bit_count - self.lower_word_bits` is
                // at most `self.lower_bit_count`.
                self.lower_word = low >> (self.lower_bit_count - self.lower_word_bits);
            }
        }
        self.index += 1;
    }

    /// Builds the final [`EliasFano`] sequence.
    ///
    /// # Panics
    /// Panics if fewer or more than `len` values were pushed.
    #[inline(never)]
    pub(crate) fn finish(mut self) -> EliasFano {
        assert_eq!(self.index, self.len, "expected {} values, got {}", self.len, self.index);
        if self.len == 0 {
            return EliasFano::default();
        }
        #[cfg(debug_assertions)]
        debug_assert_eq!(
            self.last_value.map(u64::from),
            Some(self.universe - 1),
            "last pushed value must equal `max_value`"
        );
        // Store the partly filled words
        self.upper_bits.words_mut()[self.upper_word_index] = self.upper_word;
        if self.lower_word_bits != 0 {
            self.lower_bits.words_mut()[self.lower_word_index] = self.lower_word;
        }

        #[expect(clippy::cast_possible_truncation)] // `self.universe` is at most `u32::MAX + 1`
        let max_upper = (((self.universe - 1) as u32) >> self.lower_bit_count) as usize;
        let mut forward_pointers = Vec::with_capacity(self.len.div_ceil(SKIP_QUANTUM));
        // Zero bit for upper bits value `h` is the `h`th zero bit of `upper_bits` (0-indexed), as
        // it comes after exactly `h` other zero bits. Record every `SKIP_QUANTUM`th, by walking the
        // words. (Zero bits past the final bucket's zero are padding: ignore them.)
        let mut skip_pointers = Vec::with_capacity(((max_upper) + 1).div_ceil(SKIP_QUANTUM));
        let mut zeros_count = 0;
        let (mut next_one, mut next_zero) = (0, 0);

        for (word_index, &word) in self.upper_bits.words().iter().enumerate() {
            let word_start = word_index * WORD_BITS;
            let ones_count = word_start - zeros_count;
            let ones_in_word = word.count_ones() as usize;
            while next_one < ones_count + ones_in_word {
                // `next_one - ones_count < ones_in_word <= 64`, so cannot truncate
                #[expect(clippy::cast_possible_truncation)]
                let bit = select_in_word(word, (next_one - ones_count) as u32) as usize;
                forward_pointers.push(word_start + bit);
                next_one += SKIP_QUANTUM;
            }
            let zeros_in_word = WORD_BITS - ones_in_word;
            while next_zero <= max_upper && next_zero < zeros_count + zeros_in_word {
                // `next_zero - zeros_count < zeros_in_word <= 64`, so cannot truncate
                #[expect(clippy::cast_possible_truncation)]
                let bit = select_in_word(!word, (next_zero - zeros_count) as u32) as usize;
                skip_pointers.push(word_start + bit);
                next_zero += SKIP_QUANTUM;
            }
            zeros_count += zeros_in_word;
        }
        debug_assert_eq!(forward_pointers.len(), self.len.div_ceil(SKIP_QUANTUM));
        debug_assert_eq!(skip_pointers.len(), (max_upper + 1).div_ceil(SKIP_QUANTUM));

        EliasFano {
            len: self.len,
            universe: self.universe,
            lower_bit_count: self.lower_bit_count,
            lower_bits: self.lower_bits,
            upper_bits: self.upper_bits,
            forward_pointers: forward_pointers.into_boxed_slice(),
            skip_pointers: skip_pointers.into_boxed_slice(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{EliasFano, EliasFanoBuilder};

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
    fn advance_to_matches_linear_scan() {
        let values: Vec<u32> = (0..600)
            .flat_map(|i| [i * 1024; 2])
            .chain((0..600).map(|i| 600 * 1024 + i * 3))
            .collect();
        let elias_fano = EliasFano::from_sorted(&values);
        let max = *values.last().unwrap();

        for start in (0..values.len()).step_by(7) {
            let prev = start.checked_sub(1).map_or(0, |index| values[index]);

            for x in (prev..max + 3).step_by(509).chain([prev, max - 1, max, u32::MAX]) {
                if x < prev {
                    continue;
                }
                let end = values.partition_point(|&value| value <= x).max(start);
                let last = if end == start { prev } else { values[end - 1] };

                let mut cursor = elias_fano.cursor_from(start);
                let (lower_bound, next) = elias_fano.advance_to(&mut cursor, x, prev);

                assert_eq!(next, values.get(end).copied(), "start={start}, x={x}");
                assert!(last <= lower_bound && lower_bound <= x, "start={start}, x={x}");
                assert_eq!(cursor.index(), end + usize::from(next.is_some()));
                assert_eq!(elias_fano.next_at(&mut cursor), values.get(end + 1).copied());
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

    #[test]
    fn builder_empty() {
        for max_value in [0, 1, u32::MAX] {
            let elias_fano = EliasFanoBuilder::new(0, max_value).finish();
            assert!(elias_fano.is_empty());
            assert_eq!(elias_fano.len(), 0);
            assert_eq!(elias_fano.rank(0), 0);
            assert_eq!(elias_fano.rank(u32::MAX), 0);
        }
    }
}
