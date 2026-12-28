use std::cell::Cell;

use oxc_simd::{Cpu, DynCpu, Vec256, cpu_multiversion};

use crate::pipeline::coalesce::VECTOR_BLOCKS;

/// Cleared blocks of each bitmap past the source, for loops that go by 4 blocks and look 1 ahead.
pub(super) const SPARE_BLOCKS: usize = VECTOR_BLOCKS;

/// One bit per source byte, a u64 per 64-byte block, shared by the stages that refine it.
#[derive(Clone, Copy)]
pub(super) struct Bitmap<'a>(&'a [Cell<u64>]);

impl<'a> Bitmap<'a> {
    pub(super) fn new(blocks: &'a mut [u64]) -> Self {
        Self(Cell::from_mut(blocks).as_slice_of_cells())
    }

    /// The first count blocks, checked once, for code that reads or writes below count.
    #[inline(always)]
    pub(super) fn first(self, count: usize) -> Self {
        Self(&self.0[..count])
    }

    /// The number of blocks.
    #[inline(always)]
    pub(super) fn len(self) -> usize {
        self.0.len()
    }

    #[inline(always)]
    pub(super) fn set_block(self, block_idx: usize, bits: u64) {
        self.0[block_idx].set(bits);
    }

    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn block(self, block_idx: usize, _cpu: impl Cpu) -> u64 {
        self.0[block_idx].get()
    }

    /// The count blocks from first on.
    #[inline(always)]
    pub(super) fn blocks(self, first: usize, count: usize) -> &'a [Cell<u64>] {
        &self.0[first..first + count]
    }

    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn get(self, i: usize, _cpu: impl Cpu) -> bool {
        (self.0[i >> 6].get() >> (i & 63)) & 1 != 0
    }

    /// The 64 bits from i on, for which there has to be a block after the one of bit i.
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn get64(self, i: usize, _cpu: impl Cpu) -> u64 {
        let blocks = &self.0[i >> 6..][..2];
        bits_from(i, blocks[0].get(), blocks[1].get())
    }

    /// First set bit at or after i, or n.
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn next1(self, i: usize, n: usize, _cpu: impl Cpu) -> usize {
        let mut w = i >> 6;
        let x = self.0[w].get() & !((1u64 << (i & 63)).wrapping_sub(1));
        if x != 0 {
            return ((w << 6) + x.trailing_zeros() as usize).min(n);
        }
        w += 1;
        while (w << 6) < n {
            let x = self.0[w].get();
            if x != 0 {
                return ((w << 6) + x.trailing_zeros() as usize).min(n);
            }
            w += 1;
        }
        n
    }

    /// First clear bit at or after i, or n if bits i..n are all set.
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn next0(self, i: usize, n: usize, _cpu: impl Cpu) -> usize {
        let mut w = i >> 6;
        // Reads one block past the source when i == n and n is a multiple of 64.
        let mut inv = !self.0[w].get() & !((1u64 << (i & 63)).wrapping_sub(1));
        while inv == 0 {
            w += 1;
            if (w << 6) >= n {
                return n;
            }
            inv = !self.0[w].get();
        }
        let r = (w << 6) + inv.trailing_zeros() as usize;
        if r < n { r } else { n }
    }

    /// Last set bit before p.
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn prev1(self, p: usize, _cpu: impl Cpu) -> Option<usize> {
        if p == 0 {
            return None;
        }
        let i = p - 1;
        let mut w = i >> 6;
        let lim = i & 63;
        let mask = if lim == 63 { !0u64 } else { (1u64 << (lim + 1)) - 1 };
        let x = self.0[w].get() & mask;
        if x != 0 {
            return Some((w << 6) + (63 - x.leading_zeros() as usize));
        }
        while w > 0 {
            w -= 1;
            let x = self.0[w].get();
            if x != 0 {
                return Some((w << 6) + (63 - x.leading_zeros() as usize));
            }
        }
        None
    }

    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn set(self, i: usize, _cpu: impl Cpu) {
        let block = &self.0[i >> 6];
        block.set(block.get() | (1u64 << (i & 63)));
    }

    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn clear(self, i: usize, _cpu: impl Cpu) {
        let block = &self.0[i >> 6];
        block.set(block.get() & !(1u64 << (i & 63)));
    }

    /// Clears bits a..=b, or nothing if a > b.
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn clear_range(self, a: usize, b: usize, _cpu: impl Cpu) {
        if a > b {
            return;
        }
        let blocks = &self.0[a >> 6..=b >> 6];
        clear_ends(&blocks[0], &blocks[blocks.len() - 1], a, b);
        if blocks.len() > 2 {
            for block in &blocks[1..blocks.len() - 1] {
                block.set(0);
            }
        }
    }

    /// Clear the bits between a and b, and set bit b if asked. Without a branch on up to 3 blocks.
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn clear_between(self, a: usize, b: usize, set_b: bool, _cpu: impl Cpu) {
        debug_assert!(a < b);
        let (first, last) = ((a + 1) >> 6, b >> 6);
        let blocks = &self.0[..=last];
        let head = blocks[first].get() & !(!0u64 << ((a + 1) & 63));
        let tail = (blocks[last].get() & (!0u64 << (b & 63))) | (u64::from(set_b) << (b & 63));
        // Some of these may be the same block. The last write to it is the right one.
        blocks[first].set(head);
        blocks[last.min(first + 1)].set(0);
        blocks[last].set(if first == last { head | tail } else { tail });
        if last > first + 2 {
            for block in &blocks[first + 2..last] {
                block.set(0);
            }
        }
    }

    /// Clear bits a..=b, which are at most 65, without a branch.
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn clear_short(self, a: usize, b: usize, _cpu: impl Cpu) {
        debug_assert!(a <= b && b - a <= 64);
        clear_ends(&self.0[a >> 6], &self.0[b >> 6], a, b);
    }

    /// Clear the len < 64 bits from i on without a branch. Bit i's block needs one after it.
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn clear_len(self, i: usize, len: usize, cpu: impl Cpu) {
        debug_assert!(len < 64);
        self.clear_mask(i, (1u64 << (len & 63)) - 1, cpu);
    }

    /// Clear the bits of mask, whose bit 0 is bit i. Bit i's block needs one after it.
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn clear_mask(self, i: usize, mask: u64, _cpu: impl Cpu) {
        let blocks = &self.0[i >> 6..][..2];
        blocks[0].set(blocks[0].get() & !(mask << (i & 63)));
        blocks[1].set(blocks[1].get() & !((mask >> 1) >> (63 - (i & 63))));
    }

    /// Which of the 64 blocks from first on have a set bit: bit i for block first + i.
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn nonzero_blocks(self, first: usize, cpu: impl Cpu) -> u64 {
        // At most 3 blocks are left out, which are spare ones.
        let (quads, _) = self.0[first..self.0.len().min(first + 64)].as_chunks::<4>();
        let mut out = 0;
        for (i, quad) in quads.iter().enumerate() {
            out |= nonzero_words(&quad.each_ref().map(Cell::get), cpu) << (4 * i);
        }
        out
    }
}

/// The 64 bits from i on, given the block of bit i and the one after it.
#[inline(always)]
pub(super) fn bits_from(i: usize, block: u64, next_block: u64) -> u64 {
    (block >> (i & 63)) | ((next_block << 1) << (63 - (i & 63)))
}

/// Clear bits a..=b in the blocks holding a and b. If they're the same, twice beats a branch.
#[inline(always)]
fn clear_ends(first: &Cell<u64>, last: &Cell<u64>, a: usize, b: usize) {
    let one_block = a >> 6 == b >> 6;
    let from_a = !0u64 << (a & 63);
    let to_b = !0u64 >> (63 - (b & 63));
    first.set(first.get() & !(from_a & if one_block { to_b } else { !0 }));
    last.set(last.get() & !(to_b & if one_block { from_a } else { !0 }));
}

/// Which of 4 words have a set bit, as a bit per word.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn nonzero_words(words: &[u64; 4], cpu: impl Cpu) -> u64 {
    match DynCpu::from(cpu) {
        DynCpu::Avx2(cpu) => u64::from(!Vec256::read_unaligned(words, cpu).zero_u64s() & 0xf),
        _ => (0..4).map(|i| u64::from(words[i] != 0) << i).sum(),
    }
}

/// The per-byte bitmaps classify fills in and the later stages refine.
#[derive(Clone, Copy)]
pub(super) struct Bitmaps<'a> {
    pub token_start: Bitmap<'a>,
    /// Identifier chars, including every non-ASCII byte.
    pub word: Bitmap<'a>,
    pub keyword_initial: Bitmap<'a>,
    /// Chars a multi-byte operator is made of.
    pub op_char: Bitmap<'a>,
    /// Digits and dots. Only the digits are in `word` too.
    pub digit_dot: Bitmap<'a>,
    /// Bytes the misc passes look at: hash, backslash, non-ASCII, vertical tab and form feed.
    pub misc: Bitmap<'a>,
    /// Bytes which may open a literal or a comment, whether or not they're inside one.
    pub opener: Bitmap<'a>,
}

impl Bitmaps<'_> {
    /// The first count blocks of each bitmap.
    #[inline(always)]
    pub(super) fn first(&self, count: usize) -> Self {
        Self {
            token_start: self.token_start.first(count),
            word: self.word.first(count),
            keyword_initial: self.keyword_initial.first(count),
            op_char: self.op_char.first(count),
            digit_dot: self.digit_dot.first(count),
            misc: self.misc.first(count),
            opener: self.opener.first(count),
        }
    }

    #[inline(always)]
    pub(super) fn all(&self) -> [Bitmap<'_>; 7] {
        let Self { token_start, word, keyword_initial, op_char, digit_dot, misc, opener } = *self;
        [token_start, word, keyword_initial, op_char, digit_dot, misc, opener]
    }
}

#[cfg(test)]
mod tests {
    use oxc_simd::{Cpu, test_cpus};

    use super::*;

    #[test_cpus]
    fn clear_between_leaves_other_bits(cpu: impl Cpu) {
        for a in 0..64 {
            for b in a + 1..320 {
                for set_b in [false, true] {
                    let mut blocks = [!0u64; 6];
                    if set_b {
                        blocks[b >> 6] &= !(1 << (b & 63));
                    }
                    Bitmap::new(&mut blocks).clear_between(a, b, set_b, cpu);
                    for i in 0..384 {
                        let is_set = blocks[i >> 6] & (1 << (i & 63)) != 0;
                        assert_eq!(is_set, i <= a || i >= b, "bit {i} of {a}..{b}");
                    }
                }
            }
        }
    }
}
