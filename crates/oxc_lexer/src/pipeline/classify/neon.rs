use oxc_simd::{Neon, Vec128, cpu_version};

use crate::{
    options::LexOptions,
    pipeline::{
        bitmap::Bitmaps,
        chunk::mm64,
        find::{JSX_OPENERS, OPENERS},
    },
    token::{OP_KIND_BASE, tk},
};

use super::{
    luts::{
        DIGIT_MASK, DOT_MASK, KWINIT_MASK, MERGED_LUTS, VT_FF_MASK, WORD_LUTS, WORD_MASK, WS_MASK,
    },
    mask_tail,
};

struct Luts {
    wb_lo: Vec128<Neon>,
    wb_hi: Vec128<Neon>,
    mrg_lo: Vec128<Neon>,
    mrg_hi: Vec128<Neon>,
    openers: Vec128<Neon>,
}

/// One chunk's lanes, each 0xFF or 0x00 as mm64 requires, plus its kind bytes.
struct Classified {
    word: Vec128<Neon>,
    ws: Vec128<Neon>,
    digit_dot: Vec128<Neon>,
    kwinit: Vec128<Neon>,
    opch: Vec128<Neon>,
    misc: Vec128<Neon>,
    opener: Vec128<Neon>,
    kind: Vec128<Neon>,
}

#[cpu_version(Neon)]
#[inline(never)]
pub(super) fn classify_neon(
    options: &LexOptions,
    src: &[[u8; 64]],
    n: usize,
    bitmaps: &Bitmaps,
    kinds: &mut [[u8; 64]],
    cpu: Neon,
) {
    let mrg_lo = if options.ts { MERGED_LUTS.lo_ts } else { MERGED_LUTS.lo };
    let openers = if options.jsx { JSX_OPENERS.lut } else { OPENERS.lut };
    let l = Luts {
        wb_lo: WORD_LUTS.lo.read(cpu),
        wb_hi: WORD_LUTS.hi.read(cpu),
        mrg_lo: mrg_lo.read(cpu),
        mrg_hi: MERGED_LUTS.hi.read(cpu),
        openers: openers.read(cpu),
    };

    let mut cw: u64 = 0;
    let mut cs: u64 = 0;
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

        let wordm = mm64(c0.word, c1.word, c2.word, c3.word);
        let wsm = mm64(c0.ws, c1.ws, c2.ws, c3.ws);
        word.set_block(b, wordm);
        digit_dot.set_block(b, mm64(c0.digit_dot, c1.digit_dot, c2.digit_dot, c3.digit_dot));
        kwinit.set_block(b, mm64(c0.kwinit, c1.kwinit, c2.kwinit, c3.kwinit));
        opch.set_block(b, mm64(c0.opch, c1.opch, c2.opch, c3.opch));
        misc.set_block(b, mm64(c0.misc, c1.misc, c2.misc, c3.misc));
        opener.set_block(b, mm64(c0.opener, c1.opener, c2.opener, c3.opener));

        let wprev = (wordm << 1) | cw;
        let sprev = (wsm << 1) | cs;
        cw = wordm >> 63;
        cs = wsm >> 63;
        // A byte starts a token unless it continues a whitespace or word run
        st.set_block(b, !((wsm & sprev) | (wordm & wprev)));
    }
    // Zero PAD bytes classify as a token start, which would mint spurious tokens past n.
    mask_tail(&bitmaps, n, cpu);
}

#[cpu_version(Neon)]
#[inline(always)]
fn chunk(v: Vec128<Neon>, l: &Luts) -> Classified {
    // Mask keeps the index in TBL range; hi has no 8-15 entry, so bytes >= 0x80 give zero.
    let lo = v & 0x0f;
    let hn = v.shr_u8::<4>();
    let tb = l.wb_lo.shuffle_u8s(lo) & l.wb_hi.shuffle_u8s(hn);
    let t = l.mrg_lo.shuffle_u8s(lo) & l.mrg_hi.shuffle_u8s(hn);

    let na = v.test_u8(0x80);
    let word = tb.test_u8(WORD_MASK) | na;
    let ws = tb.test_u8(WS_MASK);
    let digit = tb.test_u8(DIGIT_MASK);
    let misc = v.eq_u8(b'#') | v.eq_u8(b'\\') | na | tb.test_u8(VT_FF_MASK);

    let kind = v
        .blend(tk!(Invalid), v.lt_u8(OP_KIND_BASE))
        .blend(tk!(Whitespace), ws)
        .blend(tk!(Ident), word)
        .blend(tk!(Number), digit);

    Classified {
        word,
        ws,
        digit_dot: digit | t.test_u8(DOT_MASK),
        kwinit: t.test_u8(KWINIT_MASK),
        // Any set bit above the keyword-start bits implies an operator char
        opch: t.gt_u8(KWINIT_MASK),
        misc,
        opener: l.openers.shuffle_u8s(lo).eq_u8(v),
        kind,
    }
}
