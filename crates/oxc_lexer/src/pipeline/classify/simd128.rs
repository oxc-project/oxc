use oxc_simd::{Simd128, Vec128, Vec256, cpu_version};

use crate::{
    options::LexOptions,
    pipeline::{
        chunk::movemask64,
        find::{JSX_OPENERS, OPENERS},
    },
    token::tk,
};

use super::{
    Planes,
    luts::{DIGIT_MASK, KWINIT_MASK, MERGED_LUTS, WORD_HI_SIMD128, WORD_LUTS, WORD_MASK, WS_MASK},
    mask_tail,
    punct::{PUNCT_HASH_HI_NEON, PUNCT_HASH_KINDS_NEON, PUNCT_HASH_LO},
};

struct Luts {
    wb_lo: Vec128<Simd128>,
    wb_hi: Vec128<Simd128>,
    mrg_lo: Vec128<Simd128>,
    mrg_hi: Vec128<Simd128>,
    punct_lo: Vec128<Simd128>,
    punct_hi: Vec128<Simd128>,
    punct_kinds: Vec256<Simd128>,
    openers: Vec128<Simd128>,
    nibble: Vec128<Simd128>,
    word_mask: Vec128<Simd128>,
    ws_mask: Vec128<Simd128>,
    digit_mask: Vec128<Simd128>,
    kwinit_mask: Vec128<Simd128>,
    zero: Vec128<Simd128>,
}

/// One chunk's lanes, of which movemask only reads the top bit, plus its kind bytes.
struct Classified {
    not_word: Vec128<Simd128>,
    not_ws: Vec128<Simd128>,
    not_digit: Vec128<Simd128>,
    dot: Vec128<Simd128>,
    not_kwinit: Vec128<Simd128>,
    opch: Vec128<Simd128>,
    misc: Vec128<Simd128>,
    opener: Vec128<Simd128>,
    kind: Vec128<Simd128>,
}

/// The Neon kernel with movemasks, and its tables: swizzle zeroes an index of 16 or more like TBL.
#[cpu_version(Simd128)]
#[inline(never)]
pub(super) fn classify_simd128(
    options: &LexOptions,
    src: &[[u8; 64]],
    n: usize,
    out: Planes,
    cpu: Simd128,
) {
    let mrg_lo = if options.ts { MERGED_LUTS.lo_ts } else { MERGED_LUTS.lo };
    let openers = if options.jsx { JSX_OPENERS.lut } else { OPENERS.lut };
    let l = Luts {
        wb_lo: WORD_LUTS.lo.read(cpu),
        wb_hi: WORD_HI_SIMD128.read(cpu),
        mrg_lo: mrg_lo.read(cpu),
        mrg_hi: MERGED_LUTS.hi.read(cpu),
        punct_lo: PUNCT_HASH_LO.read(cpu),
        punct_hi: PUNCT_HASH_HI_NEON.read(cpu),
        punct_kinds: PUNCT_HASH_KINDS_NEON.read(cpu),
        openers: openers.read(cpu),
        nibble: Vec128::splat(0x0f, cpu),
        word_mask: Vec128::splat(WORD_MASK, cpu),
        ws_mask: Vec128::splat(WS_MASK, cpu),
        digit_mask: Vec128::splat(DIGIT_MASK, cpu),
        kwinit_mask: Vec128::splat(KWINIT_MASK, cpu),
        zero: Vec128::zero(cpu),
    };
    // Hidden, so LLVM neither rebuilds the constants in the loop nor rewrites the compares
    let l = std::hint::black_box(l);

    let mut cw: u64 = 0;
    let mut cs: u64 = 0;
    let nb_ceil = n.div_ceil(64);
    let (src, out) = (&src[..nb_ceil], out.first(nb_ceil));
    let Planes {
        token_start: st,
        word,
        keyword_initial: kwinit,
        op_char: opch,
        digit,
        dot,
        misc,
        opener,
        kinds: kind,
    } = out;
    for b in 0..nb_ceil {
        // The last block reads up to 63 bytes of PAD past n, masked out below.
        let (q, _) = src[b].as_chunks::<16>();
        let c0 = chunk(Vec128::read_unaligned(&q[0], cpu), &l);
        let c1 = chunk(Vec128::read_unaligned(&q[1], cpu), &l);
        let c2 = chunk(Vec128::read_unaligned(&q[2], cpu), &l);
        let c3 = chunk(Vec128::read_unaligned(&q[3], cpu), &l);

        let (k, _) = kind[b].as_chunks_mut::<16>();
        c0.kind.write_unaligned(&mut k[0]);
        c1.kind.write_unaligned(&mut k[1]);
        c2.kind.write_unaligned(&mut k[2]);
        c3.kind.write_unaligned(&mut k[3]);

        let wordm = !movemask64(c0.not_word, c1.not_word, c2.not_word, c3.not_word);
        let wsm = !movemask64(c0.not_ws, c1.not_ws, c2.not_ws, c3.not_ws);
        word[b] = wordm;
        digit[b] = !movemask64(c0.not_digit, c1.not_digit, c2.not_digit, c3.not_digit);
        dot[b] = movemask64(c0.dot, c1.dot, c2.dot, c3.dot);
        kwinit[b] = !movemask64(c0.not_kwinit, c1.not_kwinit, c2.not_kwinit, c3.not_kwinit);
        opch[b] = movemask64(c0.opch, c1.opch, c2.opch, c3.opch);
        misc[b] = movemask64(c0.misc, c1.misc, c2.misc, c3.misc);
        opener[b] = movemask64(c0.opener, c1.opener, c2.opener, c3.opener);

        let wprev = (wordm << 1) | cw;
        let sprev = (wsm << 1) | cs;
        cw = wordm >> 63;
        cs = wsm >> 63;
        // A byte starts a token unless it continues a whitespace or word run
        st[b] = !((wsm & sprev) | (wordm & wprev));
    }
    // Zero PAD bytes classify as a token start, which would mint spurious tokens past n.
    mask_tail([st, word, kwinit, opch, digit, dot, misc, opener], n);
}

#[cpu_version(Simd128)]
#[inline(always)]
fn chunk(v: Vec128<Simd128>, l: &Luts) -> Classified {
    // Mask keeps the index in swizzle range; WORD_HI_SIMD128 gives bytes >= 0x80 word bits only.
    let lo = v & l.nibble;
    let hn = v.shr_u8::<4>();
    let tb = l.wb_lo.shuffle_u8s(lo) & l.wb_hi.shuffle_u8s(hn);
    let t = l.mrg_lo.shuffle_u8s(lo) & l.mrg_hi.shuffle_u8s(hn);

    // Inverted, as a compare for equality is one op where a test for any bit takes two
    let not_word = (tb & l.word_mask).eq_u8(l.zero);
    let not_ws = (tb & l.ws_mask).eq_u8(l.zero);
    let not_digit = (tb & l.digit_mask).eq_u8(l.zero);

    let kind = Vec128::splat(tk!(Whitespace), v.cpu()).blend(punct_kinds(lo, hn, l), not_ws);
    let kind = Vec128::splat(tk!(Ident), v.cpu()).blend(kind, not_word);
    let kind = Vec128::splat(tk!(Number), v.cpu()).blend(kind, not_digit);

    Classified {
        not_word,
        not_ws,
        not_digit,
        // DOT_MASK is the top bit
        dot: t,
        not_kwinit: (t & l.kwinit_mask).eq_u8(l.zero),
        // The top bit is set when t > KWINIT_MASK, as an operator char or `.` sets a higher bit
        opch: t.saturating_add_u8(0x7c),
        // The top bits of v and tb are non-ASCII and VT/FF
        misc: v.eq_u8(b'#') | v.eq_u8(b'\\') | v | tb,
        opener: l.openers.shuffle_u8s(lo).eq_u8(v),
        kind,
    }
}

#[cpu_version(Simd128)]
#[inline(always)]
fn punct_kinds(lo: Vec128<Simd128>, hn: Vec128<Simd128>, l: &Luts) -> Vec128<Simd128> {
    // Control chars hash to 0x80 or more and look up 0, which the kind + 1 table wraps to Invalid.
    let h = l.punct_lo.shuffle_u8s(lo) ^ l.punct_hi.shuffle_u8s(hn);
    l.punct_kinds.shuffle_u8s(h).sub_u8(1)
}
