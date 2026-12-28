use std::mem::MaybeUninit;

use oxc_simd::{BASELINE, cpu_version};
use oxc_span::Span;

use crate::token::tk;

use crate::pipeline::{bitmap::Bitmap, kinds::Kinds};

use super::write_token;

/// Fill `spans` and `sig_kinds` with the tokens that aren't trivia, and return their count.
#[cpu_version(Generic)]
pub(super) fn write_tokens_generic(
    src_len: usize,
    token_start: Bitmap,
    kinds: Kinds,
    spans: &mut [MaybeUninit<Span>],
    sig_kinds: &mut [MaybeUninit<u8>],
) -> usize {
    let cpu = BASELINE;

    let mut written = 0;
    // A token ends where the next one starts. At first it's trivia, which isn't kept.
    let (mut start, mut kind) = (0, tk!(Whitespace));
    for block in 0..src_len.div_ceil(64) {
        let mut mask = token_start.block(block, cpu);
        while mask != 0 {
            let next = block * 64 + mask.trailing_zeros() as usize;
            mask &= mask - 1;
            written += write_token(Span::new(start, next as u32), kind, written, spans, sig_kinds);
            (start, kind) = (next as u32, kinds.get(next));
        }
    }
    written + write_token(Span::new(start, src_len as u32), kind, written, spans, sig_kinds)
}
