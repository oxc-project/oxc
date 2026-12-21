use std::{mem::MaybeUninit, slice};

use oxc_simd::{Cpu, DynCpu, cpu_multiversion, cpu_version};
use oxc_span::Span;

#[cfg_attr(target_arch = "wasm32", expect(unused_imports, reason = "not used on wasm32"))]
use crate::PAD;
use crate::token::{SPAN_SENTINELS, TokenKind, debug_assert_kind_bytes, tk};

use crate::pipeline::{bitmap::Bitmap, kinds::Kinds, lanes::Lanes, lex::Lex};

mod avx2;
mod common;
mod generic;
mod neon;
mod pair_luts;
mod simd128;

#[cfg(test)]
mod tests;

use avx2::{build_spans_avx2, compress_blocks_avx2, lanes_post_avx2};
use generic::{build_spans_generic, compress_blocks_generic, lanes_post_generic};
use neon::{build_spans_neon, compress_blocks_neon, lanes_post_neon};
use simd128::{build_spans_simd128, compress_blocks_simd128, lanes_post_simd128};

const STAGE_BLOCKS: usize = 32;
pub const STAGE_CAP: usize = STAGE_BLOCKS * 64 + 128;

/// Fill kinds and spans with the significant tokens, then the sentinels; returns the token count.
#[cpu_multiversion]
#[inline(never)]
pub fn compress(
    lex: Lex,
    stage_pos: &mut [u32; STAGE_CAP],
    stage_kind: &mut [u8; STAGE_CAP],
    out_kinds: &mut Vec<TokenKind>,
    out_spans: &mut Vec<Span>,
    cpu: impl Cpu,
) -> usize {
    let Lex { src, bitmaps, kinds, .. } = lex;
    let block_count = src.block_count();

    // On wasm32, linear memory never shrinks once grown. Count the exact staged
    // token upper bound from `token_start` instead of reserving `9 * src.len()`
    // bytes with geometric doubling.
    let capacity = cfg_select! {
        target_arch = "wasm32" => {
            (0..block_count)
                .map(|block_idx| bitmaps.token_start.block(block_idx, cpu).count_ones() as usize)
                .sum::<usize>()
                + SPAN_SENTINELS
        }
        // Can't wrap: n + PAD fits in the source slice, and SPAN_SENTINELS is small
        _ => src.len() + PAD + SPAN_SENTINELS,
    };

    // `grow_outputs` always gives both the same capacity
    debug_assert_eq!(out_kinds.capacity(), out_spans.capacity());
    if out_kinds.capacity() < capacity {
        grow_outputs(out_kinds, out_spans, capacity);
    } else {
        out_kinds.clear();
        out_spans.clear();
    }

    let spans = out_spans.spare_capacity_mut();
    let sig_kinds = kind_slots(out_kinds.spare_capacity_mut());
    let mut c = 0usize;
    let mut w = 0usize;
    let mut b = 0usize;
    while b < block_count {
        let b1 = (b + STAGE_BLOCKS).min(block_count);
        let (pos, kind) = (&mut stage_pos[c..], &mut stage_kind[c..]);
        c += compress_blocks(bitmaps.token_start, kinds, b, b1, pos, kind, cpu);
        b = b1;
        if c > 1 {
            let (kind, pos) = (&stage_kind[..c - 1], &stage_pos[..c]);
            w += build_spans(kind, pos, &mut spans[w..], &mut sig_kinds[w..], cpu);
            stage_pos[0] = stage_pos[c - 1];
            stage_kind[0] = stage_kind[c - 1];
            c = 1;
        }
    }
    if c == 1 {
        stage_pos[1] = src.len() as u32;
        let (kind, pos) = (&stage_kind[..1], &stage_pos[..2]);
        w += build_spans(kind, pos, &mut spans[w..], &mut sig_kinds[w..], cpu);
    }
    let len = w + SPAN_SENTINELS;
    let eof = Span::new(src.len() as u32, src.len() as u32);
    for (span, kind) in spans[w..len].iter_mut().zip(&mut sig_kinds[w..len]) {
        span.write(eof);
        kind.write(tk!(Eof));
    }
    // SAFETY: build_spans filled each slot below w with a Kinds byte, and the loop the sentinels.
    unsafe {
        debug_assert_kind_bytes(slice::from_raw_parts(out_kinds.as_ptr().cast::<u8>(), len));
        out_kinds.set_len(len);
        out_spans.set_len(len);
    }
    w
}

/// Replace `out_kinds` and `out_spans` with empty `Vec`s with room for at least `capacity` items.
#[cpu_version(Generic)]
#[cold]
#[inline(never)]
fn grow_outputs(out_kinds: &mut Vec<TokenKind>, out_spans: &mut Vec<Span>, capacity: usize) {
    // On wasm32, allocate exactly `capacity`. On other platforms, at least double the size,
    // so reused `Tokens` don't reallocate every time they get a source a bit longer.
    let new_capacity = cfg_select! {
        target_arch = "wasm32" => capacity,
        _ => capacity.max(out_kinds.capacity() * 2),
    };

    // Free the old buffers before allocating new ones, rather than reallocating.
    // Their contents are stale, so copying them would be wasted work, and the allocator
    // can reuse their space (in wasm linear memory, dlmalloc can coalesce them).
    *out_kinds = Vec::new();
    *out_spans = Vec::new();

    *out_kinds = Vec::with_capacity(new_capacity);
    *out_spans = Vec::with_capacity(new_capacity);
}

/// The kind slots as bytes, for the kernels to fill from the staged kinds.
fn kind_slots(slots: &mut [MaybeUninit<TokenKind>]) -> &mut [MaybeUninit<u8>] {
    // SAFETY: TokenKind is repr(u8), and a MaybeUninit byte may hold any value.
    unsafe { slice::from_raw_parts_mut(slots.as_mut_ptr().cast(), slots.len()) }
}

/// Stage the token starts and kinds of blocks b0..b1, at most 64 a block; returns the count.
#[cpu_multiversion]
#[inline(always)]
fn compress_blocks(
    token_start: Bitmap,
    kinds: Kinds,
    b0: usize,
    b1: usize,
    starts: &mut [u32],
    stage_kinds: &mut [u8],
    cpu: impl Cpu,
) -> usize {
    match DynCpu::from(cpu) {
        DynCpu::Avx2(cpu) => {
            compress_blocks_avx2(token_start, kinds, b0, b1, starts, stage_kinds, cpu)
        }
        DynCpu::Neon(cpu) => {
            compress_blocks_neon(token_start, kinds, b0, b1, starts, stage_kinds, cpu)
        }
        DynCpu::Simd128(cpu) => {
            compress_blocks_simd128(token_start, kinds, b0, b1, starts, stage_kinds, cpu)
        }
        DynCpu::Generic(_) => {
            compress_blocks_generic(token_start, kinds, b0, b1, starts, stage_kinds)
        }
    }
}

/// Write the kept staged tokens to every slot below the returned count, which compress relies on.
#[cpu_multiversion]
#[inline(always)]
fn build_spans(
    stage_kind: &[u8],
    stage_pos: &[u32],
    spans: &mut [MaybeUninit<Span>],
    sig_kinds: &mut [MaybeUninit<u8>],
    cpu: impl Cpu,
) -> usize {
    match DynCpu::from(cpu) {
        DynCpu::Avx2(cpu) => build_spans_avx2(stage_kind, stage_pos, spans, sig_kinds, cpu),
        DynCpu::Neon(cpu) => build_spans_neon(stage_kind, stage_pos, spans, sig_kinds, cpu),
        DynCpu::Simd128(cpu) => build_spans_simd128(stage_kind, stage_pos, spans, sig_kinds, cpu),
        DynCpu::Generic(_) => build_spans_generic(stage_kind, stage_pos, spans, sig_kinds),
    }
}

/// Push the values of the number and escaped identifier tokens, and flag the invalid ones.
#[cpu_multiversion]
#[inline(never)]
pub fn lanes_post(
    src: &[u8],
    kinds: &[u8],
    spans: &[Span],
    src_len: u32,
    lanes: &mut Lanes,
    cpu: impl Cpu,
) {
    match DynCpu::from(cpu) {
        DynCpu::Avx2(cpu) => lanes_post_avx2(src, kinds, spans, src_len, lanes, cpu),
        DynCpu::Neon(cpu) => lanes_post_neon(src, kinds, spans, src_len, lanes, cpu),
        DynCpu::Simd128(cpu) => lanes_post_simd128(src, kinds, spans, src_len, lanes, cpu),
        DynCpu::Generic(_) => lanes_post_generic(src, kinds, spans, src_len, lanes),
    };
}
