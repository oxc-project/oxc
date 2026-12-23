use std::{mem::MaybeUninit, slice};

use oxc_simd::{Cpu, DynCpu, cpu_multiversion, cpu_version};
use oxc_span::Span;

#[cfg_attr(target_arch = "wasm32", expect(unused_imports, reason = "not used on wasm32"))]
use crate::PAD;
use crate::token::{SPAN_SENTINELS, TokenKind, debug_assert_kind_bytes, tk};

use crate::pipeline::{bitmap::Bitmap, find::ByteSet, kinds::Kinds, lex::Lex};

mod generic;
mod pair_luts;
mod simd;
mod values;

#[cfg(test)]
mod tests;

use generic::write_tokens_generic;
use simd::write_tokens_simd;

pub use simd::Stage;
pub use values::lanes_post;

/// The kinds of the tokens that aren't in the output. A hashbang comment is.
const TRIVIA: ByteSet<4> =
    ByteSet::new([tk!(LineComment), tk!(BlockComment), tk!(Whitespace), tk!(LineTerminator)]);

/// Fill kinds and spans with the significant tokens, then the sentinels; returns the token count.
#[cpu_multiversion]
#[inline(never)]
pub fn compress(
    lex: Lex,
    stage: &mut Stage,
    out_kinds: &mut Vec<TokenKind>,
    out_spans: &mut Vec<Span>,
    cpu: impl Cpu,
) -> usize {
    let Lex { src, bitmaps, kinds, .. } = lex;
    // The kernels write up to 7 slots past the last token, which on wasm32 are the sentinels.
    const { assert!(SPAN_SENTINELS >= 7) };

    // On wasm32, linear memory never shrinks once grown. Count the exact staged
    // token upper bound from `token_start` instead of reserving `9 * src.len()`
    // bytes with geometric doubling.
    let capacity = cfg_select! {
        target_arch = "wasm32" => {
            (0..src.block_count())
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
    let w = write_tokens(src.len(), bitmaps.token_start, kinds, stage, spans, sig_kinds, cpu);
    let len = w + SPAN_SENTINELS;
    let end = Span::new(src.len() as u32, src.len() as u32);
    spans[w..len].copy_from_slice(&[MaybeUninit::new(end); SPAN_SENTINELS]);
    sig_kinds[w..len].copy_from_slice(&[MaybeUninit::new(tk!(Eof)); SPAN_SENTINELS]);
    // SAFETY: write_tokens filled each slot below w with a Kinds byte, and the sentinels follow.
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

/// Write the tokens that aren't trivia to every slot below the returned count.
#[cpu_multiversion]
#[inline(always)]
fn write_tokens(
    src_len: usize,
    token_start: Bitmap,
    kinds: Kinds,
    stage: &mut Stage,
    spans: &mut [MaybeUninit<Span>],
    sig_kinds: &mut [MaybeUninit<u8>],
    cpu: impl Cpu,
) -> usize {
    match DynCpu::from(cpu) {
        DynCpu::Avx2(cpu) => {
            write_tokens_simd(src_len, token_start, kinds, stage, spans, sig_kinds, cpu)
        }
        DynCpu::Neon(cpu) => {
            write_tokens_simd(src_len, token_start, kinds, stage, spans, sig_kinds, cpu)
        }
        DynCpu::Simd128(cpu) => {
            write_tokens_simd(src_len, token_start, kinds, stage, spans, sig_kinds, cpu)
        }
        DynCpu::Generic(_) => write_tokens_generic(src_len, token_start, kinds, spans, sig_kinds),
    }
}

/// Write a token to a slot. Returns 1, or 0 for trivia, which the next token overwrites.
#[inline(always)]
fn write_token(
    span: Span,
    kind: u8,
    slot: usize,
    spans: &mut [MaybeUninit<Span>],
    sig_kinds: &mut [MaybeUninit<u8>],
) -> usize {
    spans[slot].write(span);
    sig_kinds[slot].write(kind);
    usize::from(!TRIVIA.contains(kind))
}
