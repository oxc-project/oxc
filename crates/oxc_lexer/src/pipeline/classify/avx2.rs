use oxc_simd::{Avx2, Vec256, VecData128, cpu_version};

use crate::{
    options::LexOptions,
    pipeline::{
        bitmap::Bitmaps,
        find::{JSX_OPENERS, OPENERS},
    },
    token::{OP_KIND_BASE, tk},
};

use super::{
    luts::{MERGED_LUTS, VT_FF_MASK, WORD_HI_AVX2, WORD_LUTS},
    mask_tail,
};

/// Lookup tables with their bits flipped. Then a byte is in none of the classes if the OR of its
/// lookups is all ones, which takes 1 compare, and the top bit is clear if it's in that bit's class.
struct Luts {
    word_lo: Vec256<Avx2>,
    word_hi: Vec256<Avx2>,
    merged_lo: Vec256<Avx2>,
    merged_hi: Vec256<Avx2>,
    openers: Vec256<Avx2>,
}

/// The lookup tables which depend on an option, to pick without a branch.
static KEYWORD_LUTS: [VecData128; 2] = [MERGED_LUTS.lo, MERGED_LUTS.lo_ts];
static OPENER_LUTS: [VecData128; 2] = [OPENERS.lut, JSX_OPENERS.lut];

#[cpu_version(Avx2)]
#[inline(never)]
pub(super) fn classify_avx2(
    options: &LexOptions,
    src: &[[u8; 64]],
    n: usize,
    bitmaps: &Bitmaps,
    kinds: &mut [[u8; 64]],
    cpu: Avx2,
) {
    // The merged LUT variants differ only in the keyword-initial bits; the
    // selection happens once, outside the loop.
    let merged_lo = KEYWORD_LUTS[usize::from(options.ts)];
    let openers = OPENER_LUTS[usize::from(options.jsx)];
    let luts = Luts {
        word_lo: !Vec256::splat_v128(WORD_LUTS.lo.read(cpu)),
        word_hi: !Vec256::splat_v128(WORD_HI_AVX2.read(cpu)),
        merged_lo: !Vec256::splat_v128(merged_lo.read(cpu)),
        merged_hi: !Vec256::splat_v128(MERGED_LUTS.hi.read(cpu)),
        openers: Vec256::splat_v128(openers.read(cpu)),
    };

    let blocks = n.div_ceil(64);
    let (src, kinds) = (&src[..blocks], &mut kinds[..blocks]);
    let bitmaps = bitmaps.first(blocks);
    // The source starts with a token.
    let mut carry = (0, 0);
    for b in 0..blocks {
        let (src, _) = src[b].as_chunks::<32>();
        let (kinds, _) = kinds[b].as_chunks_mut::<32>();
        let low = classify_half(&src[0], &mut kinds[0], &luts, cpu);
        let high = classify_half(&src[1], &mut kinds[1], &luts, cpu);
        write_block(&low, &high, b, &mut carry, &bitmaps, cpu);
    }
    mask_tail(&bitmaps, n, cpu);
}

/// Vectors for half a block, of which movemask reads the top bit of each byte.
struct Half {
    not_word_or_ws: Vec256<Avx2>,
    ws: Vec256<Avx2>,
    /// Clear for a digit and for `.`.
    not_digit_dot: Vec256<Avx2>,
    /// Clear for an operator char and for a letter that starts a keyword.
    not_op_keyword: Vec256<Avx2>,
    misc: Vec256<Avx2>,
    opener: Vec256<Avx2>,
}

#[cpu_version(Avx2)]
#[inline(always)]
fn classify_half(src: &[u8; 32], kinds: &mut [u8; 32], luts: &Luts, cpu: Avx2) -> Half {
    let v = Vec256::read_unaligned(src, cpu);
    let high = v.shr_u16::<4>() & 0x0f;
    // `.opaque()` stops LLVM from rewriting the compares and blends below, which costs more.
    let word = (luts.word_lo.shuffle_u8s(v) | luts.word_hi.shuffle_u8s(high)).opaque();
    let merged = (luts.merged_lo.shuffle_u8s(v) | luts.merged_hi.shuffle_u8s(high)).opaque();
    let not_word_or_ws = word.eq_u8(0xFF).opaque();
    // The whitespace bits are below the top bit and above those of the identifier chars.
    let ws = word.lt_i8(!VT_FF_MASK as i8).opaque();
    // Only the start of a token needs its kind. The top bit of word is clear for a digit.
    // A punctuator's kind is its byte. A control char that isn't whitespace has none.
    let punct = v.blend(tk!(Invalid), v.lt_i8(OP_KIND_BASE as i8));
    let kind = Vec256::splat(tk!(Ident), cpu).blend(punct, not_word_or_ws);
    let kind = kind.blend(tk!(Whitespace), ws);
    Vec256::splat(tk!(Number), cpu).blend(kind, word).write_unaligned(kinds);
    let hash_backslash = v.eq_u8(b'#') | v.eq_u8(b'\\');
    Half {
        not_word_or_ws,
        ws,
        not_digit_dot: word & merged,
        not_op_keyword: merged.eq_u8(0xFF),
        // The bit of VT, FF and the non-ASCII bytes, moved to the top.
        misc: hash_backslash | (!word).shl_u16::<3>(),
        opener: luts.openers.shuffle_u8s(v).eq_u8(v),
    }
}

#[cpu_version(Avx2)]
#[inline(always)]
fn write_block(
    low: &Half,
    high: &Half,
    b: usize,
    carry: &mut (u64, u64),
    out: &Bitmaps,
    _cpu: Avx2,
) {
    let ws = mask64(low.ws, high.ws);
    let word = !(mask64(low.not_word_or_ws, high.not_word_or_ws) | ws);
    let not_op_keyword = mask64(low.not_op_keyword, high.not_op_keyword);
    out.word.set_block(b, word);
    out.digit_dot.set_block(b, !mask64(low.not_digit_dot, high.not_digit_dot));
    out.keyword_initial.set_block(b, word & !not_op_keyword);
    out.op_char.set_block(b, !(word | not_op_keyword));
    out.misc.set_block(b, mask64(low.misc, high.misc));
    out.opener.set_block(b, mask64(low.opener, high.opener));
    let word_before = (word << 1) | carry.0;
    let ws_before = (ws << 1) | carry.1;
    *carry = (word >> 63, ws >> 63);
    out.token_start.set_block(b, !((ws & ws_before) | (word & word_before)));
}

#[cpu_version(Avx2)]
#[inline(always)]
fn mask64(low: Vec256<Avx2>, high: Vec256<Avx2>) -> u64 {
    u64::from(low.movemask()) | (u64::from(high.movemask()) << 32)
}
