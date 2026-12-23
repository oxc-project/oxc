use std::hint::select_unpredictable;

use oxc_simd::{Cpu, cpu_multiversion};

use crate::pipeline::bitmap::Bitmap;

/// Finds the next opener without an unpredictable loop: `some` tells which blocks have one.
pub(super) struct Openers<'a> {
    openers: Bitmap<'a>,
    /// Which run of 64 blocks `some` is for.
    chunk: usize,
    /// Bit `b` is set if block `b` of the chunk has an opener.
    some: u64,
}

impl<'a> Openers<'a> {
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn new(openers: Bitmap<'a>, cpu: impl Cpu) -> Self {
        Self { openers, chunk: 0, some: openers.nonzero_blocks(0, cpu) }
    }

    /// First opener at or after i, or a position past the source if there is none.
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn next(&mut self, i: usize, cpu: impl Cpu) -> usize {
        let block = i >> 6;
        if block >> 6 != self.chunk {
            self.chunk = block >> 6;
            self.some = self.openers.nonzero_blocks(self.chunk << 6, cpu);
        }
        let here = self.openers.block(block, cpu) & (!0u64 << (i & 63));
        let later = self.some & (!1u64 << (block & 63));
        if (here | later) == 0 {
            let is_last_chunk = (self.chunk + 1) << 6 >= self.openers.len();
            return if is_last_chunk { usize::MAX } else { self.next_chunk(cpu) };
        }
        // Whether the opener is in this block or a later one is hard to predict too.
        let later_block = (self.chunk << 6) + (later.trailing_zeros() & 63) as usize;
        let there = self.openers.block(later_block, cpu);
        let found_block = select_unpredictable(here != 0, block, later_block);
        let bits = select_unpredictable(here != 0, here, there);
        (found_block << 6) + bits.trailing_zeros() as usize
    }

    /// First opener in a later chunk, or a position past the source if there is none.
    #[cpu_multiversion]
    #[inline(never)]
    fn next_chunk(&mut self, cpu: impl Cpu) -> usize {
        loop {
            self.chunk += 1;
            let first = self.chunk << 6;
            if first >= self.openers.len() {
                return usize::MAX;
            }
            self.some = self.openers.nonzero_blocks(first, cpu);
            if self.some != 0 {
                let block = first + self.some.trailing_zeros() as usize;
                return (block << 6) + self.openers.block(block, cpu).trailing_zeros() as usize;
            }
        }
    }
}
