use oxc_simd::{BASELINE, Const, cpu_version};

use crate::{
    options::LexOptions,
    token::{OP_KIND_BASE, TokenKind, tk},
};

use crate::pipeline::{
    bitmap::Bitmaps,
    bytes::{is_digit, is_word, is_ws},
    find::{JSX_OPENERS, OPENERS},
    keywords::{is_kw_init, is_kw_init_ts},
    kinds::NOT_OUTPUT,
    operators::is_op_char,
};

use super::mask_tail;

/// For each byte, the bitmaps it has a bit in, as one byte per bitmap that is 1 or 0.
static BITMAPS_JS: [u64; 256] = bitmaps_of(false, false);
static BITMAPS_JSX: [u64; 256] = bitmaps_of(false, true);
static BITMAPS_TS: [u64; 256] = bitmaps_of(true, false);
static BITMAPS_TSX: [u64; 256] = bitmaps_of(true, true);

/// Kind of a token that starts with the byte.
static KINDS: [u8; 256] = kinds();

// `Kinds` relies on this. The other kernels write the same kinds, which the tests check.
const _: () = {
    let kinds = kinds();
    let mut i = 0;
    while i < 256 {
        assert!(TokenKind::from_u8(kinds[i], Const).is_some() || NOT_OUTPUT.contains(kinds[i]));
        i += 1;
    }
};

/// Only called at compile time.
const fn bitmaps_of(ts: bool, jsx: bool) -> [u64; 256] {
    let mut out = [0; 256];
    let mut i = 0;
    while i < 256 {
        let b = i as u8;
        let keyword_initial = if ts { is_kw_init_ts(b) } else { is_kw_init(b) };
        let opener = if jsx { JSX_OPENERS.contains(b) } else { OPENERS.contains(b) };
        out[i] = u64::from_le_bytes([
            is_word(b, Const) as u8,
            is_ws(b, Const) as u8,
            keyword_initial as u8,
            is_op_char(b, Const) as u8,
            (is_digit(b, Const) || b == b'.') as u8,
            (b == b'#' || b == b'\\' || b >= 0x80 || b == 0x0b || b == 0x0c) as u8,
            opener as u8,
            0,
        ]);
        i += 1;
    }
    out
}

/// Only called at compile time.
const fn kinds() -> [u8; 256] {
    let mut out = [tk!(Invalid); 256];
    let mut i = 0;
    while i < 256 {
        let b = i as u8;
        if is_ws(b, Const) {
            out[i] = tk!(Whitespace);
        } else if is_digit(b, Const) {
            out[i] = tk!(Number);
        } else if is_word(b, Const) {
            out[i] = tk!(Ident);
        } else if b >= OP_KIND_BASE {
            out[i] = b;
        }
        i += 1;
    }
    out
}

#[cpu_version(Generic)]
#[inline(never)]
pub(super) fn classify_generic(
    options: &LexOptions,
    src: &[[u8; 64]],
    n: usize,
    bitmaps: &Bitmaps,
    kinds: &mut [[u8; 64]],
) {
    let bitmaps_of = match (options.ts, options.jsx) {
        (false, false) => &BITMAPS_JS,
        (false, true) => &BITMAPS_JSX,
        (true, false) => &BITMAPS_TS,
        (true, true) => &BITMAPS_TSX,
    };
    let nb_ceil = n.div_ceil(64);
    let (src, kind) = (&src[..nb_ceil], &mut kinds[..nb_ceil]);
    let bitmaps = bitmaps.first(nb_ceil);
    let Bitmaps {
        token_start: st,
        word,
        keyword_initial: kwinit,
        op_char: opch,
        digit_dot,
        misc,
        opener,
    } = bitmaps;
    let mut cw: u64 = 0;
    let mut cs: u64 = 0;
    for b in 0..nb_ceil {
        // Bit j of byte p of rows[g] is for byte g * 8 + j of the block in bitmap p.
        let mut rows = [0u64; 8];
        for g in 0..8 {
            for j in 0..8 {
                let c = src[b][g * 8 + j] as usize;
                rows[g] |= bitmaps_of[c] << j;
                kind[b][g * 8 + j] = KINDS[c];
            }
        }
        let [mw, ms, mkw, mop, mdd, mmi, mon, _] = transpose(rows);
        let wprev = (mw << 1) | cw;
        let sprev = (ms << 1) | cs;
        // A byte starts a token unless it continues a whitespace or word run
        st.set_block(b, !((ms & sprev) | (mw & wprev)));
        cw = mw >> 63;
        cs = ms >> 63;
        word.set_block(b, mw);
        kwinit.set_block(b, mkw);
        opch.set_block(b, mop);
        digit_dot.set_block(b, mdd);
        misc.set_block(b, mmi);
        opener.set_block(b, mon);
    }
    // The last block is classified whole, padding included, like the vector kernels do.
    mask_tail(&bitmaps, n, BASELINE);
}

/// Transpose the 8x8 bytes of rows, so that byte p of row g becomes byte g of row p.
#[cpu_version(Generic)]
#[inline(always)]
fn transpose(mut rows: [u64; 8]) -> [u64; 8] {
    let mut swap = |upper: usize, lower: usize, shift: u32, mask: u64| {
        let swapped = ((rows[upper] >> shift) ^ rows[lower]) & mask;
        rows[upper] ^= swapped << shift;
        rows[lower] ^= swapped;
    };
    // Transpose: swap the off-diagonal squares of 4x4 bytes, then of 2x2, then of 1x1.
    for i in [0, 1, 2, 3] {
        swap(i, i + 4, 32, 0x0000_0000_ffff_ffff);
    }
    for i in [0, 1, 4, 5] {
        swap(i, i + 2, 16, 0x0000_ffff_0000_ffff);
    }
    for i in [0, 2, 4, 6] {
        swap(i, i + 1, 8, 0x00ff_00ff_00ff_00ff);
    }
    rows
}
