//! Word-parallel dense bit set (`SmallVec<[u64; 4]>`, 256 bits inline) for HIR/RF analyses.

use smallvec::SmallVec;

/// Word-parallel dense bitset storing up to 256 bits inline on the stack.
#[derive(Debug, Clone, Default)]
pub struct DenseBitSet {
    words: SmallVec<[u64; 4]>,
}

impl PartialEq for DenseBitSet {
    fn eq(&self, other: &Self) -> bool {
        let common = self.words.len().min(other.words.len());
        if self.words[..common] != other.words[..common] {
            return false;
        }
        self.words[common..].iter().all(|&w| w == 0)
            && other.words[common..].iter().all(|&w| w == 0)
    }
}

impl Eq for DenseBitSet {}

impl DenseBitSet {
    #[inline]
    pub fn new() -> Self {
        Self { words: SmallVec::new() }
    }

    #[inline]
    pub fn with_capacity(bits: usize) -> Self {
        let num_words = bits.div_ceil(64);
        Self { words: SmallVec::with_capacity(num_words) }
    }

    #[inline]
    pub fn clear(&mut self) {
        self.words.clear();
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.words.iter().all(|&w| w == 0)
    }

    #[inline]
    pub fn contains(&self, bit: usize) -> bool {
        let word = bit >> 6;
        self.words.get(word).is_some_and(|&w| (w & (1u64 << (bit & 63))) != 0)
    }

    /// Inserts `bit` and returns `true` if it was not previously present.
    #[inline]
    pub fn insert(&mut self, bit: usize) -> bool {
        let word = bit >> 6;
        if word >= self.words.len() {
            self.words.resize(word + 1, 0);
        }
        let mask = 1u64 << (bit & 63);
        let prev = self.words[word];
        self.words[word] = prev | mask;
        (prev & mask) == 0
    }

    /// Removes `bit` and returns `true` if it was previously present.
    #[inline]
    pub fn remove(&mut self, bit: usize) -> bool {
        let word = bit >> 6;
        if let Some(slot) = self.words.get_mut(word) {
            let mask = 1u64 << (bit & 63);
            let prev = *slot;
            *slot = prev & !mask;
            (prev & mask) != 0
        } else {
            false
        }
    }

    /// Word-parallel union (`self |= other`). Returns `true` if `self` changed.
    #[inline]
    pub fn union_with(&mut self, other: &Self) -> bool {
        let mut changed = false;
        let common = self.words.len().min(other.words.len());
        for i in 0..common {
            let prev = self.words[i];
            let next = prev | other.words[i];
            if next != prev {
                self.words[i] = next;
                changed = true;
            }
        }
        if other.words.len() > common {
            let mut last_nonzero = common;
            for i in common..other.words.len() {
                if other.words[i] != 0 {
                    last_nonzero = i + 1;
                }
            }
            if last_nonzero > common {
                self.words.extend_from_slice(&other.words[common..last_nonzero]);
                changed = true;
            }
        }
        changed
    }

    /// Word-parallel intersection (`self &= other`).
    #[inline]
    pub fn intersect_with(&mut self, other: &Self) {
        let common = self.words.len().min(other.words.len());
        for i in 0..common {
            self.words[i] &= other.words[i];
        }
        self.words.truncate(common);
    }

    /// Returns `true` if `self` and `other` share at least one set bit.
    #[inline]
    pub fn any_in(&self, other: &Self) -> bool {
        let common = self.words.len().min(other.words.len());
        for i in 0..common {
            if (self.words[i] & other.words[i]) != 0 {
                return true;
            }
        }
        false
    }

    #[inline]
    pub fn iter(&self) -> DenseBitSetIter<'_> {
        DenseBitSetIter { words: &self.words, word_idx: 0, current_word: 0 }
    }
}

pub struct DenseBitSetIter<'a> {
    words: &'a [u64],
    word_idx: usize,
    current_word: u64,
}

impl Iterator for DenseBitSetIter<'_> {
    type Item = usize;

    #[inline]
    fn next(&mut self) -> Option<usize> {
        while self.current_word == 0 {
            if self.word_idx >= self.words.len() {
                return None;
            }
            self.current_word = self.words[self.word_idx];
            self.word_idx += 1;
        }
        let tz = self.current_word.trailing_zeros() as usize;
        self.current_word &= self.current_word - 1;
        Some(((self.word_idx - 1) << 6) | tz)
    }
}
