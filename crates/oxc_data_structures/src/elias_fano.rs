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
        self.upper_bits
            .select_zero_from(index % SKIP_QUANTUM, self.skip_pointers[index / SKIP_QUANTUM])
    }

    /// Get bit position in `upper_bits` of the `index`th one bit, via
    /// [`forward_pointers`][Self::forward_pointers]. `index` must be less than `self.len`, or this
    /// will panic or return a meaningless position.
    #[inline]
    fn select_one(&self, index: usize) -> usize {
        self.upper_bits
            .select_one_from(index % SKIP_QUANTUM, self.forward_pointers[index / SKIP_QUANTUM])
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
}
