//! Implementation of bit vector with fixed size (more accurately, a bit array). Used internally for
//! [`EliasFano`](crate::elias_fano::EliasFano); hence, `pub(crate)` visibility.

/// Number of bits in each word of a [`BitVec`].
pub const WORD_BITS: usize = u64::BITS as usize;

/// Fixed-size array of bits, stored in `u64` words.
#[derive(Default, Debug, Clone)]
pub struct BitVec {
    words: Box<[u64]>,
    len: usize,
}

impl BitVec {
    /// Create a [`BitVec`] of `len` zero bits.
    pub fn new(len: usize) -> Self {
        Self { words: vec![0; len.div_ceil(WORD_BITS)].into_boxed_slice(), len }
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
    #[inline]
    pub fn set_bit(&mut self, pos: usize) {
        debug_assert!(pos < self.len);
        self.words[pos / WORD_BITS] |= 1 << (pos % WORD_BITS);
    }

    /// Reads `width` bits starting at `pos` as u64. `width` must be at most 64.
    #[inline]
    pub fn get_bits(&self, pos: usize, width: usize) -> u64 {
        debug_assert!(width <= WORD_BITS);
        debug_assert!(pos + width <= self.len);
        if width == 0 {
            return 0;
        }
        let (word_index, bit_index) = (pos / WORD_BITS, pos % WORD_BITS);
        let mask = if width == WORD_BITS { u64::MAX } else { (1 << width) - 1 };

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
                for _ in 0..k {
                    word &= word - 1;
                }
                return (word_index * 64) + word.trailing_zeros() as usize;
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
}

#[cfg(test)]
mod tests {
    use super::{BitVec, WORD_BITS};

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
