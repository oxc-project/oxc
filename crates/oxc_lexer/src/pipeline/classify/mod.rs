use oxc_simd::{Cpu, DynCpu, cpu_multiversion};

use crate::{
    options::LexOptions,
    pipeline::{
        bitmap::{Bitmaps, SPARE_BLOCKS},
        source::Source,
    },
};

mod avx2;
mod generic;
mod luts;
mod neon;
mod simd128;

#[cfg(test)]
mod tests;

pub(super) use avx2::FactMasks;
use avx2::classify_avx2;
use generic::classify_generic;
use neon::classify_neon;
use simd128::classify_simd128;

/// Clear the bits at and past n in the last block, which a kernel fills from the padding.
#[cpu_multiversion]
#[inline(always)]
fn mask_tail(bitmaps: &Bitmaps, n: usize, cpu: impl Cpu) {
    if n & 63 != 0 {
        for bitmap in bitmaps.all() {
            bitmap.set_block(n >> 6, bitmap.block(n >> 6, cpu) & !(!0 << (n & 63)));
        }
    }
}

/// Fill in the bitmaps, which have [`SPARE_BLOCKS`] past the source, and the kinds.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn classify(
    src: Source,
    options: &LexOptions,
    bitmaps: &Bitmaps,
    kinds: &mut [[u8; 64]],
    facts: &mut FactMasks,
    cpu: impl Cpu,
) {
    let (blocks, _) = src.padded().as_chunks::<64>();
    match DynCpu::from(cpu) {
        DynCpu::Avx2(cpu) => classify_avx2(options, blocks, src.len(), bitmaps, kinds, facts, cpu),
        DynCpu::Neon(cpu) => classify_neon(options, blocks, src.len(), bitmaps, kinds, cpu),
        DynCpu::Simd128(cpu) => classify_simd128(options, blocks, src.len(), bitmaps, kinds, cpu),
        DynCpu::Generic(_) => classify_generic(options, blocks, src.len(), bitmaps, kinds),
    }
    // The AVX2 kernel goes by 4 blocks, so it also writes to some of these.
    for bitmap in bitmaps.all() {
        for block in bitmap.blocks(src.block_count(), SPARE_BLOCKS) {
            block.set(0);
        }
    }
}
