use std::hint::select_unpredictable;

use oxc_simd::{Cpu, cpu_multiversion};

use crate::pipeline::bitmap::Bitmap;

/// Takes the openers in order, keeping its place in registers.
pub(super) struct Openers<'a> {
    openers: Bitmap<'a>,
    /// The block of the last opener taken, and its openers after that one.
    block: usize,
    bits: u64,
    /// Which blocks of the run of 64 around `block` have an opener.
    some: u64,
    /// Those of them after `block`.
    later: u64,
}

impl<'a> Openers<'a> {
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn new(openers: Bitmap<'a>, i: usize, cpu: impl Cpu) -> Self {
        let some = openers.nonzero_blocks((i >> 12) << 6, cpu);
        let mut cursor = Self { openers, block: i >> 6, bits: 0, some, later: 0 };
        cursor.seek(i, cpu);
        cursor
    }

    /// Continue at i.
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn seek(&mut self, i: usize, cpu: impl Cpu) {
        let block = i >> 6;
        if block >> 6 != self.block >> 6 {
            self.some = self.openers.nonzero_blocks((block >> 6) << 6, cpu);
        }
        self.block = block;
        self.bits = self.openers.block(block, cpu) & (!0u64 << (i & 63));
        self.later = self.some & (!1u64 << (block & 63));
    }

    /// Take the next opener. A position past the source if there is none.
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn take(&mut self, cpu: impl Cpu) -> usize {
        if (self.bits | self.later) == 0 {
            (self.block, self.some) = next_chunk(self.openers, self.block, cpu);
            self.later = self.some;
            if self.some == 0 {
                return usize::MAX;
            }
        }
        // Whether the opener is in this block or a later one is hard to predict.
        let next = (self.block & !63) + (self.later.trailing_zeros() & 63) as usize;
        let there = self.openers.block(next, cpu);
        let is_here = self.bits != 0;
        let bits = select_unpredictable(is_here, self.bits, there);
        self.block = select_unpredictable(is_here, self.block, next);
        let later = self.later & self.later.wrapping_sub(1);
        self.later = select_unpredictable(is_here, self.later, later);
        self.bits = bits & bits.wrapping_sub(1);
        (self.block << 6) + bits.trailing_zeros() as usize
    }
}

/// The next run of 64 blocks with an opener after the run of block, and which of them have one.
/// None have if there is no such run. By value, or the cursor would have to be in memory.
#[cpu_multiversion]
#[inline(never)]
fn next_chunk(openers: Bitmap, block: usize, cpu: impl Cpu) -> (usize, u64) {
    let mut first = block & !63;
    loop {
        first += 64;
        if first >= openers.len() {
            return (block, 0);
        }
        let some = openers.nonzero_blocks(first, cpu);
        if some != 0 {
            return (first, some);
        }
    }
}
