use std::hint::select_unpredictable;

use oxc_simd::{Avx2, Cpu, DynCpu, Vec256, VecData256, cpu_multiversion, cpu_version};

use super::{bitmap::nonzero_words, classify::FactMasks};

/// The most masks a [`MaskList`] is made from: a power of 2, so an index needs no bounds check.
pub(super) const LIST_MASKS: usize = 64;

/// Memory for what a stage finds. The lexer keeps it, as clearing it costs short sources.
pub(super) struct Batch {
    pub masks: [[u64; LIST_MASKS]; 3],
    pub lists: [MaskList; 2],
    /// Only for the AVX2 kernel of `classify`.
    pub facts: FactMasks,
}

impl Batch {
    pub(super) const fn new() -> Self {
        Self {
            masks: [[0; LIST_MASKS]; 3],
            lists: [const { MaskList::new() }; 2],
            facts: [[[0; 8]; 64]; 5],
        }
    }
}

/// The positions of the set bits of many masks, to go through without a branch between masks.
pub(super) struct MaskList {
    /// The masks that have a set bit. `fill` writes 4 at once, so it needs room for 3 more.
    masks: [u64; LIST_MASKS + 3],
    /// The position of the first bit of each of these, one element later than the mask.
    bases: [u64; LIST_MASKS + 4],
    /// The number of masks.
    len: usize,
}

impl MaskList {
    pub(super) const fn new() -> Self {
        Self { masks: [0; LIST_MASKS + 3], bases: [0; LIST_MASKS + 4], len: 0 }
    }

    /// Replace the list by the set bits of masks, the first of which is for first * 64 on.
    /// The number of masks is a multiple of 4.
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn fill(&mut self, masks: &[u64], first: usize, cpu: impl Cpu) {
        debug_assert!(masks.len() <= LIST_MASKS && masks.len().is_multiple_of(4));
        if let DynCpu::Avx2(cpu) = DynCpu::from(cpu) {
            return self.fill_avx2(masks.as_chunks::<4>().0, first, cpu);
        }
        self.fill_from(masks.iter().copied(), first);
    }

    /// Replace the list by the set bits of up to [`LIST_MASKS`] masks.
    #[inline(always)]
    pub(super) fn fill_from(&mut self, masks: impl Iterator<Item = u64>, first: usize) {
        let mut len = 0;
        for (i, mask) in masks.enumerate() {
            self.masks[len % LIST_MASKS] = mask;
            self.bases[len % LIST_MASKS + 1] = ((first + i) * 64) as u64;
            len += usize::from(mask != 0);
        }
        self.len = len;
    }

    #[cpu_version(Avx2)]
    #[inline(always)]
    fn fill_avx2(&mut self, quads: &[[u64; 4]], first: usize, cpu: Avx2) {
        let mut len = 0;
        let base = (first * 64) as u64;
        let mut bases = Vec256::read_unaligned(&[base, base + 64, base + 128, base + 192], cpu);
        let step = Vec256::read_unaligned(&[256_u64; 4], cpu);
        for quad in quads {
            let masks = Vec256::read_unaligned(quad, cpu);
            let zeros = masks.zero_u64s();
            let order = Vec256::read(&NONZERO_FIRST[zeros as usize % 16], cpu);
            let slot = len % LIST_MASKS;
            // The arrays have room for 4 more elements from any slot on.
            self.masks[slot..][..4].copy_from_slice(&masks.shuffle_u32s(order).to_u64s());
            self.bases[slot + 1..][..4].copy_from_slice(&bases.shuffle_u32s(order).to_u64s());
            // The positions are under 4 GiB, so nothing carries into the upper halves.
            bases = bases.add_u32(step);
            len += 4 - zeros.count_ones() as usize;
        }
        self.len = len;
    }

    pub(super) fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The number of positions.
    pub(super) fn count(&self) -> usize {
        self.masks[..self.len].iter().map(|mask| mask.count_ones() as usize).sum()
    }

    /// The positions in ascending order.
    #[inline(always)]
    pub(super) fn positions(&self) -> Positions<'_> {
        // One element more than there are masks: the last mask loads the one after it, unused.
        let (masks, bases) = (&self.masks[..=self.len], &self.bases[..=self.len]);
        Positions { masks, bases, next: 1, mask: self.masks[0] }
    }
}

/// For each set of zero `u64`s out of 4, the order of their `u32` halves which puts the others first.
static NONZERO_FIRST: [VecData256; 16] = {
    let mut table = [VecData256::from_u32s([0; 8]); 16];
    let mut zeros = 0;
    while zeros < 16 {
        let mut order = [0; 8];
        let (mut from, mut to) = (0, 0);
        while from < 4 {
            if (zeros >> from) & 1 == 0 {
                order[to] = from * 2;
                order[to + 1] = from * 2 + 1;
                to += 2;
            }
            from += 1;
        }
        table[zeros] = VecData256::from_u32s(order);
        zeros += 1;
    }
    table
};

pub(super) struct Positions<'a> {
    masks: &'a [u64],
    bases: &'a [u64],
    /// The index of the mask after the current one, and of the current one's base.
    next: usize,
    /// What is left of the current mask.
    mask: u64,
}

impl Iterator for Positions<'_> {
    type Item = usize;

    #[inline(always)]
    fn next(&mut self) -> Option<usize> {
        let (&next_mask, &base) = (self.masks.get(self.next)?, self.bases.get(self.next)?);
        let position = base as usize + self.mask.trailing_zeros() as usize;
        let rest = self.mask & self.mask.wrapping_sub(1);
        self.next = select_unpredictable(rest == 0, self.next + 1, self.next);
        self.mask = select_unpredictable(rest == 0, next_mask, rest);
        Some(position)
    }
}

/// Which of up to 64 masks, a multiple of 4, have a set bit, as a bit per mask.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn nonzero_masks(masks: &[u64], cpu: impl Cpu) -> u64 {
    debug_assert!(masks.len() <= 64 && masks.len().is_multiple_of(4));
    let mut out = 0;
    for (i, quad) in masks.as_chunks::<4>().0.iter().enumerate() {
        out |= nonzero_words(quad, cpu) << (4 * i);
    }
    out
}

#[cfg(test)]
mod tests {
    use oxc_simd::test_cpus;

    use super::*;

    #[test_cpus]
    fn positions_of_any_masks(cpu: impl Cpu) {
        let mut list = MaskList::new();
        for zeros in 0..16 {
            for len in [4, 8] {
                let masks = [1 << 63, 0b101, u64::MAX, 1, 0, 0b110, 1 << 40, 1];
                let masks: Vec<u64> = (0..len)
                    .map(|i| if (zeros >> (i % 4)) & 1 == 0 { masks[i] } else { 0 })
                    .collect();
                let expected: Vec<usize> = (0..len * 64)
                    .filter(|i| (masks[i / 64] >> (i % 64)) & 1 != 0)
                    .map(|i| i + 640)
                    .collect();
                list.fill(&masks, 10, cpu);
                assert_eq!(list.count(), expected.len());
                assert_eq!(list.positions().collect::<Vec<_>>(), expected);
            }
        }
    }
}
