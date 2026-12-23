use std::mem::MaybeUninit;

use oxc_simd::{BASELINE, cpu_version};
use oxc_span::Span;

use crate::token::{is_trivia_byte, tk};

use crate::pipeline::{bitmap::Bitmap, kinds::Kinds};

#[cpu_version(Generic)]
pub(super) fn compress_blocks_generic(
    token_start: Bitmap,
    kinds: Kinds,
    b0: usize,
    b1: usize,
    starts: &mut [u32],
    stage_kinds: &mut [u8],
) -> usize {
    let cpu = BASELINE;

    let mut m = 0usize;
    for b in b0..b1 {
        let mut w = token_start.block(b, cpu);
        let base = b * 64;
        while w != 0 {
            let pos = base + w.trailing_zeros() as usize;
            w &= w - 1;
            starts[m] = pos as u32;
            stage_kinds[m] = kinds.get(pos);
            m += 1;
        }
    }
    m
}

/// Write the kept staged tokens to every slot below the returned count; also the SIMD tails.
#[cpu_version(Generic)]
pub(super) fn build_spans_generic(
    stage_kind: &[u8],
    stage_pos: &[u32],
    spans: &mut [MaybeUninit<Span>],
    sig_kinds: &mut [MaybeUninit<u8>],
) -> usize {
    let cpu = BASELINE;

    let mut w = 0usize;
    for (j, &k) in stage_kind.iter().enumerate() {
        spans[w].write(Span::new(stage_pos[j], stage_pos[j + 1]));
        sig_kinds[w].write(k);
        w += usize::from(!is_trivia_byte(k, cpu) || k == tk!(Hashbang));
    }
    w
}
