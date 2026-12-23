use std::hint::select_unpredictable;

use oxc_simd::{Cpu, cpu_multiversion};

/// The most masks a [`MaskList`] is made from: a power of 2, so an index needs no bounds check.
pub(super) const LIST_MASKS: usize = 64;

/// Memory for what a stage finds. The lexer keeps it, as clearing it costs short sources.
pub(super) struct Batch {
    pub masks: [[u64; LIST_MASKS]; 3],
    pub lists: [MaskList; 2],
}

impl Batch {
    pub(super) const fn new() -> Self {
        Self { masks: [[0; LIST_MASKS]; 3], lists: [const { MaskList::new() }; 2] }
    }
}

/// The positions of the set bits of many masks, to go through without a branch between masks.
pub(super) struct MaskList {
    /// The masks that have a set bit.
    masks: [u64; LIST_MASKS],
    /// The position of the first bit of each of these.
    bases: [u32; LIST_MASKS],
    /// The number of set bits.
    count: usize,
}

impl MaskList {
    pub(super) const fn new() -> Self {
        Self { masks: [0; LIST_MASKS], bases: [0; LIST_MASKS], count: 0 }
    }

    /// Replace the list by the set bits of masks, the first of which is for first * 64 on.
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn fill(&mut self, masks: &[u64], first: usize, _cpu: impl Cpu) {
        debug_assert!(masks.len() <= LIST_MASKS);
        let mut len = 0;
        let mut base = (first * 64) as u32;
        self.count = 0;
        for &mask in masks {
            self.masks[len % LIST_MASKS] = mask;
            self.bases[len % LIST_MASKS] = base;
            len += usize::from(mask != 0);
            self.count += mask.count_ones() as usize;
            base += 64;
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// The positions in ascending order.
    #[inline(always)]
    pub(super) fn positions(&self) -> Positions<'_> {
        Positions { list: self, left: self.count, at: 0, mask: self.masks[0], base: self.bases[0] }
    }
}

pub(super) struct Positions<'a> {
    list: &'a MaskList,
    /// How many positions are left.
    left: usize,
    /// The slot of the current mask.
    at: usize,
    /// What is left of the current mask.
    mask: u64,
    base: u32,
}

impl Iterator for Positions<'_> {
    type Item = usize;

    #[inline(always)]
    fn next(&mut self) -> Option<usize> {
        self.left = self.left.checked_sub(1)?;
        let position = (self.base + self.mask.trailing_zeros()) as usize;
        let rest = self.mask & self.mask.wrapping_sub(1);
        let next = self.at + 1;
        // After the last mask this is any other one, which isn't used.
        let slot = next % LIST_MASKS;
        let (next_mask, next_base) = (self.list.masks[slot], self.list.bases[slot]);
        self.at = select_unpredictable(rest == 0, next, self.at);
        self.mask = select_unpredictable(rest == 0, next_mask, rest);
        self.base = select_unpredictable(rest == 0, next_base, self.base);
        Some(position)
    }
}

/// Which of up to 64 masks have a set bit, as a bit per mask.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn nonzero_masks(masks: &[u64], _cpu: impl Cpu) -> u64 {
    debug_assert!(masks.len() <= 64);
    let mut out = 0;
    for (i, mask) in masks.iter().enumerate() {
        out |= u64::from(*mask != 0) << i;
    }
    out
}
