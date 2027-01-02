use std::{
    alloc::Layout,
    fmt::{self, Debug, Display},
    iter::FusedIterator,
    ptr::{self, NonNull},
    slice,
};

use crate::{Allocator, Box, CloneIn, CloneInOptions, clone_in::clone_in_alloc_size};

const USIZE_BITS: usize = usize::BITS as usize;

/// A bitset allocated in an arena.
pub struct BitSet<'alloc> {
    entries: Box<'alloc, [usize]>,
    max_bit_count: usize,
}

impl<'alloc> BitSet<'alloc> {
    /// Create new [`BitSet`] with size `max_bit_count`, in the specified allocator.
    ///
    /// # Panics
    /// Panics if `max_bit_count` is too large.
    pub fn new_in(max_bit_count: usize, allocator: &'alloc Allocator) -> Self {
        let capacity = max_bit_count.div_ceil(USIZE_BITS);

        let layout = Layout::array::<usize>(capacity).unwrap();
        let ptr = allocator.alloc_layout(layout).cast::<usize>();

        // SAFETY: We just allocated space for `capacity` x `usize`s.
        // All zeros is a valid bit pattern for `usize`.
        unsafe { ptr::write_bytes(ptr.as_ptr(), 0, capacity) };
        // SAFETY: We just initialized `capacity` x `usize`s, starting at `ptr`
        let slice = unsafe { slice::from_raw_parts_mut(ptr.as_ptr(), capacity) };
        // SAFETY: `NonNull::from(slice)` produces a valid pointer. The data in the arena.
        // Lifetime of returned `BitSet` matches the `Allocator` the data was allocated in.
        let entries = unsafe { Box::from_non_null(NonNull::from(slice)) };

        Self { entries, max_bit_count }
    }

    /// Returns the maximum number of bits this set can hold.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.max_bit_count
    }

    /// Returns `true` if no bits are set.
    ///
    /// Scans the underlying word array; short-circuits at the first non-zero word.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.entries.iter().all(|word| *word == 0)
    }

    /// Bounds-safe membership test: returns `true` if `bit` is within
    /// capacity AND set. Positions at or beyond [`Self::capacity`] return
    /// `false`, whereas [`Self::has_bit`] may panic or read unspecified
    /// trailing-bit state for such positions.
    #[inline]
    pub fn contains(&self, bit: usize) -> bool {
        bit < self.max_bit_count && self.has_bit(bit)
    }

    /// Returns `true` if the bit at the given position is set.
    #[inline]
    pub fn has_bit(&self, bit: usize) -> bool {
        (self.entries[bit / USIZE_BITS] & (1 << (bit % USIZE_BITS))) != 0
    }

    /// Set the bit at the given position.
    #[inline]
    pub fn set_bit(&mut self, bit: usize) {
        self.entries[bit / USIZE_BITS] |= 1 << (bit % USIZE_BITS);
    }

    /// Remove the bit at the given position.
    #[inline]
    pub fn unset_bit(&mut self, bit: usize) {
        self.entries[bit / USIZE_BITS] &= !(1 << (bit % USIZE_BITS));
    }

    /// Performs a bitwise OR of two bitsets.
    ///
    /// # Note on differing lengths
    /// If the two sets have different lengths, this method only unions the prefix common to both.
    /// It iterates up to the length of the shorter set.
    pub fn union(&mut self, other: &Self) {
        for (self_word, other_word) in self.entries.iter_mut().zip(other.entries.iter()) {
            *self_word |= *other_word;
        }
    }

    /// Clear all bits in the bitset, setting them to 0.
    #[inline]
    pub fn clear(&mut self) {
        self.entries.fill(0);
    }

    /// Returns the position of the first bit that is not set.
    #[inline]
    pub fn first_zero(&self) -> Option<usize> {
        let index = self.entries.iter().position(|word| *word != usize::MAX)?;
        let bit = index * USIZE_BITS + self.entries[index].trailing_ones() as usize;
        (bit < self.max_bit_count).then_some(bit)
    }

    /// Iterates over all enabled bits.
    ///
    /// Iterator element is the index of the `1` bit, type `usize`.
    #[inline]
    pub fn ones(&self) -> Ones<'_> {
        Ones {
            current_word: 0,
            word_base: 0usize.wrapping_sub(USIZE_BITS),
            remaining: self.entries.iter(),
            last_word_mask: usize::MAX >> (self.max_bit_count.wrapping_neg() % USIZE_BITS),
        }
    }
}

impl Display for BitSet<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Using big endian representation
        // e.g. 256:
        // 00000001_00000000
        // ^               ^
        // msb             lsb

        if self.entries.is_empty() {
            return Ok(());
        }

        let mut usizes = self.entries.iter().rev();

        // Skip leading zeros
        while usizes.clone().next() == Some(&0) {
            usizes.next();
        }

        let Some(highest_usize) = usizes.next() else {
            // All zeros - print 8 bits
            return f.write_str("00000000");
        };

        // Print highest `usize`
        let bytes = highest_usize.to_ne_bytes();
        #[cfg(target_endian = "little")]
        let mut bytes = bytes.iter().rev();
        #[cfg(target_endian = "big")]
        let mut bytes = bytes.iter();

        // Skip leading zeros
        while bytes.clone().next() == Some(&0) {
            bytes.next();
        }

        let highest_byte = bytes.next().unwrap();
        write!(f, "{highest_byte:08b}")?;

        for byte in bytes {
            write!(f, "_{byte:08b}")?;
        }

        // Print remaining `usize`s without skipping any bytes
        for lower_usize in usizes {
            let bytes = lower_usize.to_ne_bytes();
            #[cfg(target_endian = "little")]
            let bytes = bytes.iter().rev();
            #[cfg(target_endian = "big")]
            let bytes = bytes.iter();

            for byte in bytes {
                write!(f, "_{byte:08b}")?;
            }
        }

        Ok(())
    }
}

impl Debug for BitSet<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("BitSet").field(&self.to_string()).finish()
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BitSet<'_> {
    type Cloned = BitSet<'new_alloc>;

    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> BitSet<'new_alloc> {
        let slice = self.entries.as_ref();

        let layout = Layout::for_value(slice);
        let dst_ptr = allocator.alloc_layout(layout).cast::<usize>();

        // SAFETY: We just allocated space for `slice.len()` x `usize`s, starting at `dst_ptr`
        unsafe { ptr::copy_nonoverlapping(slice.as_ptr(), dst_ptr.as_ptr(), slice.len()) };
        // SAFETY: We just initialized `slice.len()` x `usize`s, starting at `dst_ptr`
        let new_slice = unsafe { slice::from_raw_parts_mut(dst_ptr.as_ptr(), slice.len()) };
        // SAFETY: `NonNull::from(new_slice)` produces a valid pointer. The data is in the arena.
        // Lifetime of returned `BitSet` matches the `Allocator` the data was allocated in.
        let entries = unsafe { Box::from_non_null(NonNull::from(new_slice)) };

        BitSet { entries, max_bit_count: self.max_bit_count }
    }

    fn clone_in_size(&self, _options: &CloneInOptions<'_, '_>) -> usize {
        // `clone_in_impl` makes one allocation, for a copy of `entries`
        clone_in_alloc_size(Layout::for_value(self.entries.as_ref()))
    }
}

/// This struct is created by the [`BitSet::ones`] method.
#[derive(Clone)]
pub struct Ones<'a> {
    current_word: usize,
    word_base: usize,
    remaining: slice::Iter<'a, usize>,
    last_word_mask: usize,
}

impl Iterator for Ones<'_> {
    type Item = usize;

    #[inline]
    fn next(&mut self) -> Option<usize> {
        while self.current_word == 0 {
            let mut word = *self.remaining.next()?;
            self.word_base = self.word_base.wrapping_add(USIZE_BITS);
            if self.remaining.as_slice().is_empty() {
                word &= self.last_word_mask;
            }
            self.current_word = word;
        }
        let bit = self.current_word.trailing_zeros() as usize;
        self.current_word &= self.current_word - 1;
        Some(self.word_base + bit)
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let current = self.current_word.count_ones() as usize;
        let upper = match self.remaining.len() {
            0 => Some(current),
            remaining_words => (remaining_words - 1)
                .checked_mul(USIZE_BITS)
                .and_then(|bits| bits.checked_add(self.last_word_mask.count_ones() as usize))
                .and_then(|bits| bits.checked_add(current)),
        };
        (current, upper)
    }
}

impl FusedIterator for Ones<'_> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic() {
        let allocator = Allocator::default();
        let mut bs = BitSet::new_in(64, &allocator);
        assert_eq!(bs.to_string(), "00000000");
        bs.set_bit(0);
        bs.set_bit(1);
        bs.set_bit(7);
        assert_eq!(bs.to_string(), "10000011");
        bs.set_bit(9);
        assert_eq!(bs.to_string(), "00000010_10000011");
        bs.set_bit(63);
        assert_eq!(
            bs.to_string(),
            "10000000_00000000_00000000_00000000_00000000_00000000_00000010_10000011"
        );

        let mut bs = BitSet::new_in(65, &allocator);
        assert_eq!(bs.to_string(), "00000000");
        bs.set_bit(0);
        bs.set_bit(1);
        bs.set_bit(7);
        assert_eq!(bs.to_string(), "10000011");
        bs.set_bit(8);
        assert_eq!(bs.to_string(), "00000001_10000011");
        bs.set_bit(15);
        assert_eq!(bs.to_string(), "10000001_10000011");
        bs.set_bit(63);
        assert_eq!(
            bs.to_string(),
            "10000000_00000000_00000000_00000000_00000000_00000000_10000001_10000011"
        );
        bs.set_bit(64);
        assert_eq!(
            bs.to_string(),
            "00000001_10000000_00000000_00000000_00000000_00000000_00000000_10000001_10000011"
        );
    }

    #[test]
    fn clone_in() {
        let allocator = Allocator::default();
        let mut bs = BitSet::new_in(16, &allocator);
        assert_eq!(bs.to_string(), "00000000");
        bs.set_bit(0);
        bs.set_bit(1);
        bs.set_bit(7);
        assert_eq!(bs.to_string(), "10000011");
        bs.set_bit(8);
        assert_eq!(bs.to_string(), "00000001_10000011");

        let mut bs2 = bs.clone_in(&allocator);
        bs2.set_bit(15);
        assert_eq!(bs2.to_string(), "10000001_10000011");
    }

    #[test]
    fn clone_in_size() {
        let allocator = Allocator::default();
        let options = CloneInOptions::new(crate::CloneInSemanticIds::Without);
        // Bits which take 0, 1 and 3 `usize`s
        for (max_bit_count, len) in [(0, 0), (1, 1), (USIZE_BITS * 2 + 1, 3)] {
            let mut bs = BitSet::new_in(max_bit_count, &allocator);
            if max_bit_count > 0 {
                bs.set_bit(max_bit_count - 1);
            }
            let size = bs.clone_in_size(&options);
            assert_eq!(size, len * size_of::<usize>());

            let new_allocator = Allocator::with_capacity(size);
            let cloned = bs.clone_in_with_options(&options, &new_allocator);
            assert_eq!(cloned.entries.as_ref(), bs.entries.as_ref());
            assert!(new_allocator.used_bytes() <= size);
        }
    }

    #[test]
    fn unset_bit() {
        let allocator = Allocator::default();
        let mut bs = BitSet::new_in(16, &allocator);
        bs.set_bit(0);
        bs.set_bit(1);
        bs.set_bit(7);
        bs.set_bit(8);
        assert_eq!(bs.to_string(), "00000001_10000011");
        bs.unset_bit(1);
        assert_eq!(bs.to_string(), "00000001_10000001");
        bs.unset_bit(8);
        assert_eq!(bs.to_string(), "10000001");
        bs.unset_bit(0);
        assert_eq!(bs.to_string(), "10000000");
        bs.unset_bit(7);
        assert_eq!(bs.to_string(), "00000000");
    }

    #[test]
    fn union() {
        let allocator = Allocator::default();
        let mut bs1 = BitSet::new_in(16, &allocator);
        bs1.set_bit(0);
        bs1.set_bit(3);
        bs1.set_bit(8);
        assert_eq!(bs1.to_string(), "00000001_00001001");

        let mut bs2 = BitSet::new_in(16, &allocator);
        bs2.set_bit(1);
        bs2.set_bit(3);
        bs2.set_bit(9);
        assert_eq!(bs2.to_string(), "00000010_00001010");

        bs1.union(&bs2);
        assert_eq!(bs1.to_string(), "00000011_00001011");
    }

    #[test]
    fn clear() {
        let allocator = Allocator::default();
        let mut bs = BitSet::new_in(128, &allocator);
        bs.set_bit(0);
        bs.set_bit(7);
        bs.set_bit(64);
        bs.set_bit(127);
        assert!(bs.has_bit(0));
        assert!(bs.has_bit(7));
        assert!(bs.has_bit(64));
        assert!(bs.has_bit(127));

        bs.clear();
        assert_eq!(bs.to_string(), "00000000");
        assert!(!bs.has_bit(0));
        assert!(!bs.has_bit(7));
        assert!(!bs.has_bit(64));
        assert!(!bs.has_bit(127));

        // Can set bits again after clear
        bs.set_bit(42);
        assert!(bs.has_bit(42));
    }

    #[test]
    fn ones() {
        let allocator = Allocator::default();
        let mut bs = BitSet::new_in(3, &allocator);
        bs.set_bit(0);
        bs.set_bit(2);
        assert_eq!(bs.ones().collect::<Vec<_>>(), [0, 2]);

        let bs_empty = BitSet::new_in(0, &allocator);
        let mut empty_iter = bs_empty.ones();
        assert_eq!(empty_iter.size_hint(), (0, Some(0)));
        assert_eq!(empty_iter.next(), None);
        assert_eq!(empty_iter.next(), None);

        let bs_zero = BitSet::new_in(USIZE_BITS * 3 + 5, &allocator);
        assert_eq!(bs_zero.ones().size_hint(), (0, Some(USIZE_BITS * 3 + 5)));
        assert_eq!(bs_zero.ones().collect::<Vec<_>>(), Vec::<usize>::new());

        for &max_bits in
            &[1, USIZE_BITS - 1, USIZE_BITS, USIZE_BITS + 1, USIZE_BITS * 2, USIZE_BITS * 3 + 7]
        {
            let mut full = BitSet::new_in(max_bits, &allocator);
            for bit in 0..max_bits {
                full.set_bit(bit);
            }
            assert_eq!(full.ones().collect::<Vec<_>>(), (0..max_bits).collect::<Vec<_>>());
        }

        // Sparse bits across zero words and word boundaries
        let sparse_len = USIZE_BITS * 4 + 5;
        let mut sparse = BitSet::new_in(sparse_len, &allocator);
        let expected =
            [0, USIZE_BITS - 1, USIZE_BITS, USIZE_BITS * 3 + 1, USIZE_BITS * 4, USIZE_BITS * 4 + 4];
        for &bit in &expected {
            sparse.set_bit(bit);
        }
        let mut iter = sparse.ones();
        for (idx, &expected_bit) in expected.iter().enumerate() {
            let remaining = expected.len() - idx;
            let (lo, hi) = iter.size_hint();
            assert!(lo <= remaining);
            assert!(hi.unwrap() >= remaining);
            if idx == 1 {
                assert_eq!(iter.clone().collect::<Vec<_>>(), expected[idx..]);
            }
            assert_eq!(iter.next(), Some(expected_bit));
        }
        assert_eq!(iter.size_hint(), (0, Some(0)));
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);

        // Only bits in the last word (all leading words zero)
        let mut tail_only = BitSet::new_in(USIZE_BITS * 3 + 3, &allocator);
        tail_only.set_bit(USIZE_BITS * 3 + 2);
        assert_eq!(tail_only.ones().collect::<Vec<_>>(), [USIZE_BITS * 3 + 2]);

        // Out-of-bounds trailing bits in the final word are masked out
        let mut small = BitSet::new_in(3, &allocator);
        small.set_bit(1);
        small.set_bit(3);
        small.set_bit(USIZE_BITS - 1);
        assert_eq!(small.ones().collect::<Vec<_>>(), [1]);

        let mut only_oob = BitSet::new_in(3, &allocator);
        only_oob.set_bit(3);
        only_oob.set_bit(USIZE_BITS - 1);
        assert_eq!(only_oob.ones().collect::<Vec<_>>(), Vec::<usize>::new());

        let mut dst = BitSet::new_in(USIZE_BITS + 2, &allocator);
        let mut src = BitSet::new_in(USIZE_BITS * 2, &allocator);
        src.set_bit(0);
        src.set_bit(USIZE_BITS + 1);
        src.set_bit(USIZE_BITS + 2);
        src.set_bit(USIZE_BITS * 2 - 1);
        dst.union(&src);
        assert_eq!(dst.ones().collect::<Vec<_>>(), [0, USIZE_BITS + 1]);
    }

    #[test]
    fn capacity_and_is_empty() {
        let allocator = Allocator::default();
        let mut bs = BitSet::new_in(128, &allocator);
        assert_eq!(bs.capacity(), 128);
        assert!(bs.is_empty());
        bs.set_bit(100);
        assert!(!bs.is_empty());
        bs.unset_bit(100);
        assert!(bs.is_empty());

        // Zero-capacity bitset is always empty.
        let bs0 = BitSet::new_in(0, &allocator);
        assert_eq!(bs0.capacity(), 0);
        assert!(bs0.is_empty());
        assert!(!bs0.contains(0));

        // `contains` is bounds-safe: out-of-range is `false`, not a panic.
        bs.set_bit(100);
        assert!(bs.contains(100));
        assert!(!bs.contains(99));
        assert!(!bs.contains(128));
        assert!(!bs.contains(usize::MAX));
    }
}
