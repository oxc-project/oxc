//! Implementation of bit vector with fixed size (more accurately, a bit array). Used internally for
//! [`EliasFano`](crate::elias_fano::EliasFano); hence, `pub(crate)` visibility.

/// Get the bit position of the `rank`th (0-indexed) 1 bit in `word`. `rank` must be less than
/// `word.count_ones()`.
#[inline]
pub fn select_in_word(word: u64, rank: u32) -> u32 {
    cfg_select! {
        // As of December 2026, out of all of x86-64 Rust targets, x86_64h-apple-darwin (which oxc
        // does not build) is the only one that supports BMI2. Hence, this branch is only here for
        // documentation for now, and only exists if explicitly compiled.
        //
        // Note: on AMD Zen 1-2 CPUs, `PDEP` is microcoded, benchmark for those architectures to
        // see if this change is worthwhile.
        all(target_arch = "x86_64", target_feature = "bmi2") => {
            debug_assert!(rank < word.count_ones());

            // SAFETY: Feature detection confirmed bmi2 is available
            let bit = unsafe { core::arch::x86_64::_pdep_u64(1u64 << rank, word) };
            bit.trailing_zeros()
        }
        _ => {
            select_in_word_generic(word, rank)
        }
    }
}

/// This implementation is based on Algorithm 2 (selection in a word) described by [Vigna
/// (2008)][vigna2008] and Meta's [folly][folly]'s implementation of it. While it requires a
/// precomputed lookup table, it performs the operation in constant time, unlike other options. This
/// is especially useful for architectures that don't have native POPCNT.
///
/// [vigna2008]: https://doi.org/10.1007/978-3-540-68552-4_12
/// [folly]: https://github.com/meta/folly/blob/v2026.12.07.00/folly/compression/Select64.h#L69
#[inline]
#[cfg(any(test, not(all(target_arch = "x86_64", target_feature = "bmi2"))))]
fn select_in_word_generic(word: u64, rank: u32) -> u32 {
    const ONES_STEP_4: u64 = 0x1111_1111_1111_1111;
    const ONES_STEP_8: u64 = 0x0101_0101_0101_0101;
    const MSBS_STEP_8: u64 = 0x80 * ONES_STEP_8;
    /// If `0 <= byte < 256` and `0 <= rank < 8`, `SELECT_IN_BYTE[256 * rank + byte]` is the index of
    /// the `rank`-th (0-indexed) set bit in the binary representation of `byte`, or 8.
    const SELECT_IN_BYTE: [u8; 2048] = {
        let mut table = [8; 2048];
        let mut byte = 0;
        while byte < 256 {
            let mut rank = 0;
            let mut bit = 0;
            while bit < 8 {
                if byte & (1 << bit) != 0 {
                    table[rank * 256 + byte] = bit;
                    rank += 1;
                }
                bit += 1;
            }
            byte += 1;
        }
        table
    };

    debug_assert!(rank < word.count_ones());

    let mut sums = word - ((word & (0xA * ONES_STEP_4)) >> 1);
    sums = (sums & (0x3 * ONES_STEP_4)) + ((sums >> 2) & (0x3 * ONES_STEP_4));
    sums = (sums + (sums >> 4)) & (0xF * ONES_STEP_8);
    let byte_sums = sums.wrapping_mul(ONES_STEP_8);

    let step_8 = u64::from(rank) * ONES_STEP_8;
    let geq_step_8 = ((step_8 | MSBS_STEP_8).wrapping_sub(byte_sums)) & MSBS_STEP_8;
    // This line differs from Folly's implementation; `count_ones()` defaults to ~12 instructions in
    // x86-64 without native POPCNT. Instead, use line 3 of Algorithm 2 from Vigna 2008 (p.8).
    // https://godbolt.org/z/8r7jzf5n1
    let place = (((geq_step_8 >> 7).wrapping_mul(ONES_STEP_8) >> 53) & !7) as u32;
    let byte_rank = u64::from(rank) - (((byte_sums << 8) >> place) & 0xFF);

    place
        + u32::from(SELECT_IN_BYTE[((((word >> place) & 0xFF) | (byte_rank << 8)) & 2047) as usize])
}

/// Number of bits in each word of a [`BitVec`].
pub const WORD_BITS: usize = u64::BITS as usize;

/// Fixed-size array of bits, stored in `u64` words.
#[derive(Default, Debug, Clone)]
pub struct BitVec {
    words: Box<[u64]>,
    #[cfg(test)]
    len: usize,
}

impl BitVec {
    /// Create a [`BitVec`] of `len` zero bits.
    pub fn new(len: usize) -> Self {
        Self {
            words: vec![0; len.div_ceil(WORD_BITS)].into_boxed_slice(),
            #[cfg(test)]
            len,
        }
    }

    /// Number of bits.
    #[cfg(test)]
    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    /// The words which make up the bit vector.
    #[inline]
    pub fn words(&self) -> &[u64] {
        &self.words
    }

    /// Mutable words which make up the bit vector.
    #[inline]
    pub fn words_mut(&mut self) -> &mut [u64] {
        &mut self.words
    }

    /// Get the word at `index` of [`words`](Self::words).
    #[inline]
    pub fn word(&self, index: usize) -> u64 {
        self.words[index]
    }

    /// Get bit at `pos`.
    #[cfg(test)]
    #[inline]
    pub fn has_bit(&self, pos: usize) -> bool {
        debug_assert!(pos < self.len);
        (self.words[pos / WORD_BITS] >> (pos % WORD_BITS)) & 1 != 0
    }

    /// Set bit at `pos` to 1.
    #[cfg(test)]
    #[inline]
    pub fn set_bit(&mut self, pos: usize) {
        debug_assert!(pos < self.len);
        self.words[pos / WORD_BITS] |= 1 << (pos % WORD_BITS);
    }

    /// Reads `width` bits starting at `pos` as u64. `width` must be at most 64.
    #[inline]
    pub fn get_bits(&self, pos: usize, width: usize) -> u64 {
        debug_assert!(width <= WORD_BITS);
        #[cfg(test)]
        debug_assert!(pos + width <= self.len);
        if width == 0 {
            return 0;
        }
        let (word_index, bit_index) = (pos / WORD_BITS, pos % WORD_BITS);
        let mask = u64::MAX >> (WORD_BITS - width);

        let low = self.words[word_index] >> bit_index;
        if bit_index + width <= WORD_BITS {
            low & mask
        } else {
            let high = self.words[word_index + 1] << (WORD_BITS - bit_index);
            (low | high) & mask
        }
    }

    /// Write the lower `width` bits of `value` into bits `pos..pos + width`. Since this uses
    /// bitwise OR, those bits should be zero beforehand. `width` must be at most 64.
    #[cfg(test)]
    #[inline]
    pub fn set_bits(&mut self, pos: usize, value: u64, width: usize) {
        debug_assert!(width <= WORD_BITS);
        debug_assert!(pos + width <= self.len);
        if width == 0 {
            return;
        }
        let value = if width == WORD_BITS { value } else { value & ((1 << width) - 1) };
        let (word_index, bit_index) = (pos / WORD_BITS, pos % WORD_BITS);
        self.words[word_index] |= value << bit_index;
        if bit_index + width > WORD_BITS {
            self.words[word_index + 1] |= value >> (WORD_BITS - bit_index);
        }
    }

    /// Whether there are no bits.
    #[cfg(test)]
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Get the position of the `k`th 0 or 1 bit starting at or after `start_pos`. Searches for
    /// 0 bits if `ZEROS` is `true`, or 1 bits if it is `false`.
    fn select_from<const ZEROS: bool>(&self, mut k: usize, start_pos: usize) -> usize {
        let mut word_index = start_pos / WORD_BITS;

        // Invert word when looking for 0s. Mask bits before `start_pos`.
        let mut word = if ZEROS { !self.words[word_index] } else { self.words[word_index] }
            & (u64::MAX << (start_pos % WORD_BITS));

        loop {
            let ones = word.count_ones() as usize;
            if k < ones {
                // `k < count <= 64`, so cannot truncate
                #[expect(clippy::cast_possible_truncation)]
                return (word_index * WORD_BITS) + select_in_word(word, k as u32) as usize;
            }
            k -= ones;
            word_index += 1;
            word = if ZEROS { !self.words[word_index] } else { self.words[word_index] };
        }
    }

    /// Finds the position of the `k`-th 0 bit starting at or after `start_pos`.
    pub fn select_zero_from(&self, k: usize, start_pos: usize) -> usize {
        self.select_from::<true>(k, start_pos)
    }

    /// Finds the position of the `k`-th 1 bit starting at or after `start_pos`.
    pub fn select_one_from(&self, k: usize, start_pos: usize) -> usize {
        self.select_from::<false>(k, start_pos)
    }

    /// Count the consecutive set bits starting at bit `start_pos`. There must be an index at or
    /// after `start_pos` that is 0, or this will panic.
    #[inline]
    pub fn get_negated_unary_bits(&self, start_pos: usize) -> usize {
        let (mut word_index, bit_index) = (start_pos / WORD_BITS, start_pos % WORD_BITS);

        let mut count = (self.word(word_index) >> bit_index).trailing_ones() as usize;
        if count < WORD_BITS - bit_index {
            return count;
        }
        loop {
            word_index += 1;
            let ones = self.word(word_index).trailing_ones() as usize;
            count += ones;
            if ones < WORD_BITS {
                return count;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BitVec, WORD_BITS, select_in_word, select_in_word_generic};

    #[test]
    fn select_in_word_matches_naive_scan() {
        let words = [1, 1 << 63, u64::MAX, 0x8000_0000_0000_0001, 0xAAAA_AAAA_AAAA_AAAA];
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let random = std::iter::repeat_with(|| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        });
        for word in words.into_iter().chain(random.take(1000)) {
            let set_bits = (0..u64::BITS).filter(|bit| (word >> bit) & 1 != 0);
            for (rank, bit) in (0..).zip(set_bits) {
                assert_eq!(select_in_word(word, rank), bit, "word {word:#x}, rank {rank}");
                assert_eq!(select_in_word_generic(word, rank), bit, "word {word:#x}, rank {rank}");
            }
        }
    }

    #[test]
    fn select_from_across_word_boundaries() {
        let mut vec = BitVec::new(192);
        for pos in [0, 63, 64, 130] {
            vec.set_bit(pos);
        }
        assert_eq!(vec.select_one_from(0, 0), 0);
        assert_eq!(vec.select_one_from(0, 1), 63);
        assert_eq!(vec.select_one_from(1, 1), 64);
        assert_eq!(vec.select_one_from(0, 65), 130);
        assert_eq!(vec.select_zero_from(0, 0), 1);
        assert_eq!(vec.select_zero_from(0, 63), 65);
        assert_eq!(vec.select_zero_from(62, 0), 65);
    }

    #[test]
    fn negated_unary_bits_across_word_boundaries() {
        let mut vec = BitVec::new(192);
        for pos in 60..128 {
            vec.set_bit(pos);
        }
        assert_eq!(vec.get_negated_unary_bits(59), 0);
        assert_eq!(vec.get_negated_unary_bits(60), 68);
        assert_eq!(vec.get_negated_unary_bits(64), 64);
        assert_eq!(vec.get_negated_unary_bits(127), 1);
    }

    #[test]
    fn empty() {
        let vec = BitVec::default();
        assert!(vec.is_empty());
        assert_eq!(vec.len(), 0);
        assert_eq!(vec.words(), []);
    }

    #[test]
    fn new_creates_zeroed_words() {
        let len = 192;
        let vec = BitVec::new(len);
        let word_count = len.div_ceil(WORD_BITS);

        assert_eq!(vec.len(), len);
        assert_eq!(vec.words().len(), word_count);
        assert!(vec.words().iter().all(|&word| word == 0));
    }

    #[test]
    fn set_across_word_boundaries() {
        let mut vec = BitVec::new(130);
        let mut expected = [false; 130];
        let positions = [0, 1, 31, 32, 63, 64, 65, 95, 127, 128, 129];

        for &pos in &positions {
            assert!(!vec.has_bit(pos));
            vec.set_bit(pos);
            expected[pos] = true;
            assert!(vec.has_bit(pos));
            vec.set_bit(pos);
            assert!(vec.has_bit(pos));
        }

        for (pos, &expected) in expected.iter().enumerate() {
            assert_eq!(vec.has_bit(pos), expected, "bit position {pos}");
        }
    }

    #[test]
    fn set_bits_preserves_bits_outside_written_range() {
        let mut vec = BitVec::new(130);

        vec.set_bit(30);
        vec.set_bit(95);
        vec.set_bit(129);
        assert!(vec.has_bit(30));
        assert!(vec.has_bit(95));
        assert!(vec.has_bit(129));

        vec.set_bits(31, u64::MAX, 64);
        for pos in 31..95 {
            assert!(vec.has_bit(pos), "bit position {pos}");
        }
        assert_eq!(vec.get_bits(31, 64), u64::MAX);
    }

    #[test]
    fn set_bits_every_width() {
        let mut vec = BitVec::new(64);

        vec.set_bits(0, 0b10_1010, 6);
        for i in 0..6 {
            assert_eq!(vec.has_bit(i), i % 2 == 1);
        }

        let values: [(u64, usize); 64] = std::array::from_fn(|i| (u64::MAX >> (63 - i), i + 1));
        for (value, width) in values {
            vec.set_bits(0, value, width);
            assert_eq!(vec.get_bits(0, width), value);
        }
    }
}
