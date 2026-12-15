use oxc_simd::{Neon, Vec128, Vec256, VecData256, cpu_version};

use crate::{
    pipeline::{
        carve::{OPENER_BYTES, OPENER_MODULE_BYTES},
        chunk::mm64,
    },
    token::tk,
};

use super::{
    Planes,
    luts::{
        DIGIT_MASK, DOT_MASK, KWINIT_MASK, MERGED_LUTS, VT_FF_MASK, WORD_LUTS, WORD_MASK, WS_MASK,
    },
    mask_tail,
    punct::{PUNCT_HASH_HI_NEON, PUNCT_HASH_KINDS_NEON, PUNCT_HASH_LO},
};

#[derive(Clone, Copy)]
pub(in crate::pipeline) struct Luts {
    wb_lo: Vec128<Neon>,
    wb_hi: Vec128<Neon>,
    mrg_lo: Vec128<Neon>,
    mrg_hi: Vec128<Neon>,
    punct_lo: Vec128<Neon>,
    punct_hi: Vec128<Neon>,
    punct_kinds: Vec256<Neon>,
    stop_slots: Vec256<Neon>,
}

impl Luts {
    #[cpu_version(Neon)]
    #[inline(always)]
    pub(in crate::pipeline) fn new(ts: bool, module: bool, cpu: Neon) -> Self {
        let mrg_lo = if ts { MERGED_LUTS.lo_ts } else { MERGED_LUTS.lo };
        Self {
            wb_lo: WORD_LUTS.lo.read(cpu),
            wb_hi: WORD_LUTS.hi.read(cpu),
            mrg_lo: mrg_lo.read(cpu),
            mrg_hi: MERGED_LUTS.hi.read(cpu),
            punct_lo: PUNCT_HASH_LO.read(cpu),
            punct_hi: PUNCT_HASH_HI_NEON.read(cpu),
            punct_kinds: PUNCT_HASH_KINDS_NEON.read(cpu),
            stop_slots: if module { STOP_SLOTS_MODULE } else { STOP_SLOTS_SCRIPT }.read(cpu),
        }
    }
}

/// 0xFF at the hash slots of carve's stops, which only word and whitespace bytes share.
const STOP_SLOTS_SCRIPT: VecData256 = stop_slots(&OPENER_BYTES);
const STOP_SLOTS_MODULE: VecData256 = stop_slots(&OPENER_MODULE_BYTES);

const fn stop_slots(stops: &[u8]) -> VecData256 {
    let (lo, hi) = (PUNCT_HASH_LO.as_bytes(), PUNCT_HASH_HI_NEON.as_bytes());
    let (wlo, whi) = (WORD_LUTS.lo.as_bytes(), WORD_LUTS.hi.as_bytes());
    let mut slots = [0u8; 32];
    let mut k = 0;
    while k < stops.len() {
        slots[(lo[(stops[k] & 15) as usize] ^ hi[(stops[k] >> 4) as usize]) as usize] = 0xFF;
        k += 1;
    }
    let mut b = 0x20u8;
    while b < 0x80 {
        let h = (lo[(b & 15) as usize] ^ hi[(b >> 4) as usize]) as usize;
        let word_or_ws =
            wlo[(b & 15) as usize] & whi[(b >> 4) as usize] & (WORD_MASK | WS_MASK) != 0;
        let mut stop = false;
        let mut k = 0;
        while k < stops.len() {
            stop |= stops[k] == b;
            k += 1;
        }
        assert!(stop || word_or_ws || slots[h] == 0, "a non-stop byte hashes to a stop slot");
        b += 1;
    }
    VecData256::from_bytes(slots)
}

/// One block's plane words and kind bytes.
pub(in crate::pipeline) struct Block {
    pub token_start: u64,
    pub word: u64,
    pub keyword_initial: u64,
    pub op_char: u64,
    pub digit: u64,
    pub dot: u64,
    pub misc: u64,
    /// The bytes carve stops at outside template substitutions.
    pub stops: u64,
    pub kinds: [Vec128<Neon>; 4],
}

/// Classify one 64-byte block; carry holds the last byte's word and whitespace bits across blocks.
#[cpu_version(Neon)]
#[inline(always)]
pub(in crate::pipeline) fn block(
    src: &[u8; 64],
    l: &Luts,
    carry: &mut (u64, u64),
    cpu: Neon,
) -> Block {
    let (q, _) = src.as_chunks::<16>();
    let c0 = chunk(Vec128::read_unaligned(&q[0], cpu), l);
    let c1 = chunk(Vec128::read_unaligned(&q[1], cpu), l);
    let c2 = chunk(Vec128::read_unaligned(&q[2], cpu), l);
    let c3 = chunk(Vec128::read_unaligned(&q[3], cpu), l);
    let wordm = mm64(c0.word, c1.word, c2.word, c3.word);
    let wsm = mm64(c0.ws, c1.ws, c2.ws, c3.ws);
    let wprev = (wordm << 1) | carry.0;
    let sprev = (wsm << 1) | carry.1;
    *carry = (wordm >> 63, wsm >> 63);
    Block {
        // A byte starts a token unless it continues a whitespace or word run
        token_start: !((wsm & sprev) | (wordm & wprev)),
        word: wordm,
        keyword_initial: mm64(c0.kwinit, c1.kwinit, c2.kwinit, c3.kwinit),
        op_char: mm64(c0.opch, c1.opch, c2.opch, c3.opch),
        digit: mm64(c0.digit, c1.digit, c2.digit, c3.digit),
        dot: mm64(c0.dot, c1.dot, c2.dot, c3.dot),
        misc: mm64(c0.misc, c1.misc, c2.misc, c3.misc),
        // Word and whitespace bytes hash anywhere, so their slot says nothing.
        stops: mm64(c0.stop, c1.stop, c2.stop, c3.stop) & !(wordm | wsm),
        kinds: [c0.kind, c1.kind, c2.kind, c3.kind],
    }
}

/// One chunk's lanes, each 0xFF or 0x00 as mm64 requires, plus its kind bytes.
struct Classified {
    word: Vec128<Neon>,
    ws: Vec128<Neon>,
    digit: Vec128<Neon>,
    dot: Vec128<Neon>,
    kwinit: Vec128<Neon>,
    opch: Vec128<Neon>,
    misc: Vec128<Neon>,
    kind: Vec128<Neon>,
    stop: Vec128<Neon>,
}

#[cpu_version(Neon)]
#[inline(never)]
pub(super) fn classify_neon(ts: bool, src: &[[u8; 64]], n: usize, out: Planes, cpu: Neon) {
    let l = Luts::new(ts, false, cpu);
    let mut carry = (0, 0);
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
        kinds: kind,
    } = out;
    for b in 0..nb_ceil {
        // The last block reads up to 63 bytes of PAD past n, masked out below.
        let p = block(&src[b], &l, &mut carry, cpu);
        let (k, _) = kind[b].as_chunks_mut::<16>();
        p.kinds[0].write_unaligned(&mut k[0]);
        p.kinds[1].write_unaligned(&mut k[1]);
        p.kinds[2].write_unaligned(&mut k[2]);
        p.kinds[3].write_unaligned(&mut k[3]);
        st[b] = p.token_start;
        word[b] = p.word;
        kwinit[b] = p.keyword_initial;
        opch[b] = p.op_char;
        digit[b] = p.digit;
        dot[b] = p.dot;
        misc[b] = p.misc;
    }
    // Zero PAD bytes classify as a token start, which would mint spurious tokens past n.
    mask_tail([st, word, kwinit, opch, digit, dot, misc], n);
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

    let kind = punct_kinds(lo, hn, l)
        .blend(tk!(Whitespace), ws)
        .blend(tk!(Ident), word)
        .blend(tk!(Number), digit);

    Classified {
        word,
        ws,
        digit,
        dot: t.test_u8(DOT_MASK),
        kwinit: t.test_u8(KWINIT_MASK),
        // Any set bit above the keyword-start bits implies an operator char
        opch: t.gt_u8(KWINIT_MASK),
        misc,
        kind,
        // The same hash as punct_kinds, so LLVM shares it.
        stop: l.stop_slots.shuffle_u8s(l.punct_lo.shuffle_u8s(lo) ^ l.punct_hi.shuffle_u8s(hn)),
    }
}

#[cpu_version(Neon)]
#[inline(always)]
fn punct_kinds(lo: Vec128<Neon>, hn: Vec128<Neon>, l: &Luts) -> Vec128<Neon> {
    // `h` is under 32 except for control chars, whose `h` is 0x80 or more.
    // `PUNCT_HASH_KINDS_NEON` holds each kind + 1. Indexing the 32-entry `l.punct_kinds`
    // with 32 or more gives 0, which subtracting 1 wraps round to `Invalid`.
    let h = l.punct_lo.shuffle_u8s(lo) ^ l.punct_hi.shuffle_u8s(hn);
    l.punct_kinds.shuffle_u8s(h).sub_u8(1)
}
