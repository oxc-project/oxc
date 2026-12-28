use oxc_simd::{Avx2, Vec256, cpu_version};

use crate::{
    options::LexOptions,
    pipeline::{bitmap::Bitmaps, coalesce::VECTOR_BLOCKS},
    token::tk,
};

use super::{
    luts::{CHAR_TABLES, ROW_KINDS, WORD_TABLES},
    mask_tail,
};

/// The number of blocks whose masks are collected before their bitmaps are worked out.
const GROUP_BLOCKS: usize = 64;

/// For each fact that [`classify_half`] finds out about a byte, a mask per block of a group.
pub(in crate::pipeline) type FactMasks = [[[u8; 8]; GROUP_BLOCKS]; 5];

struct Luts {
    /// These 2 are flipped, see `word_bits`.
    word_lo: Vec256<Avx2>,
    word_hi: Vec256<Avx2>,
    char_lo: Vec256<Avx2>,
    char_hi: Vec256<Avx2>,
    row_kinds: Vec256<Avx2>,
}

#[cpu_version(Avx2)]
#[inline(never)]
pub(super) fn classify_avx2(
    options: &LexOptions,
    src: &[[u8; 64]],
    n: usize,
    bitmaps: &Bitmaps,
    kinds: &mut [[u8; 64]],
    facts: &mut FactMasks,
    cpu: Avx2,
) {
    let char_tables = &CHAR_TABLES[usize::from(options.ts)][usize::from(options.jsx)];
    let luts = Luts {
        word_lo: !Vec256::splat_v128(WORD_TABLES.lo.read(cpu)),
        word_hi: !Vec256::splat_v128(WORD_TABLES.hi.read(cpu)),
        char_lo: Vec256::splat_v128(char_tables.lo.read(cpu)),
        char_hi: Vec256::splat_v128(char_tables.hi.read(cpu)),
        row_kinds: Vec256::splat_v128(ROW_KINDS.read(cpu)),
    };

    let blocks = n.div_ceil(64);
    let src = &src[..blocks];
    let kinds = &mut kinds[..blocks];
    // The source starts with a token.
    let mut carry = (0, 0);
    for (group, (src, kinds)) in
        src.chunks(GROUP_BLOCKS).zip(kinds.chunks_mut(GROUP_BLOCKS)).enumerate()
    {
        for b in 0..src.len() {
            let (src, _) = src[b].as_chunks::<32>();
            let (kinds, _) = kinds[b].as_chunks_mut::<32>();
            for half in 0..2 {
                let masks = classify_half(&src[half], &mut kinds[half], &luts, cpu);
                for (fact, mask) in facts.iter_mut().zip(masks) {
                    let (halves, _) = fact[b].as_chunks_mut::<4>();
                    halves[half] = mask.movemask().to_le_bytes();
                }
            }
        }
        let count = src.len().next_multiple_of(VECTOR_BLOCKS);
        write_bitmaps(facts, group * GROUP_BLOCKS, count, &mut carry, bitmaps, cpu);
    }
    mask_tail(bitmaps, n, cpu);
}

/// Write the kinds of 32 bytes. Returns a vector per fact, in the top bit of each byte.
#[cpu_version(Avx2)]
#[inline(always)]
fn classify_half(
    src: &[u8; 32],
    kinds: &mut [u8; 32],
    luts: &Luts,
    cpu: Avx2,
) -> [Vec256<Avx2>; 5] {
    let v = Vec256::read_unaligned(src, cpu);
    let row = v.shr_u16::<3>() & 0x0f;
    let not_word = luts.word_lo.shuffle_u8s(v) | luts.word_hi.shuffle_u8s(row);
    let chars = luts.char_lo.shuffle_u8s(v) & luts.char_hi.shuffle_u8s(row);
    let outside = not_word.eq_u8(0xFF);
    // Only the start of a token needs its kind. A punctuator is its own kind.
    let row_kind = luts.row_kinds.shuffle_u8s(row);
    let word_kind = row_kind.blend(tk!(Ident), v);
    let kind = word_kind.blend(v.max_u8(row_kind), outside);
    kind.blend(tk!(Whitespace), chars).write_unaligned(kinds);
    [
        outside,
        // Whitespace and non-ASCII bytes.
        chars | v,
        // Whitespace, or one of the bits 2-6, which carry into the top bit.
        chars.add_u8(0x80 - (1 << 2)),
        chars.shl_u16::<6>(),
        // Clear for a digit and for the lowest bit.
        not_word & !chars.shl_u16::<7>(),
    ]
}

/// Work out count blocks of the bitmaps, a multiple of 4. LLVM vectorizes this loop of its own.
#[cpu_version(Avx2)]
#[inline(always)]
fn write_bitmaps(
    facts: &FactMasks,
    first: usize,
    count: usize,
    carry: &mut (u64, u64),
    out: &Bitmaps,
    _cpu: Avx2,
) {
    let [outside, space_or_non_ascii, space_or_key, quote_or_dot, not_digit_or_hash] =
        facts.each_ref().map(|masks| &masks[..count]);
    let token_start = out.token_start.blocks(first, count);
    let words = out.word.blocks(first, count);
    let keyword_initial = out.keyword_initial.blocks(first, count);
    let op_char = out.op_char.blocks(first, count);
    let digit_dot = out.digit_dot.blocks(first, count);
    let misc = out.misc.blocks(first, count);
    let opener = out.opener.blocks(first, count);
    let (mut word_before, mut ws_before) = *carry;
    for i in 0..count {
        let outside = u64::from_le_bytes(outside[i]);
        let space_or_non_ascii = u64::from_le_bytes(space_or_non_ascii[i]);
        let space_or_key = u64::from_le_bytes(space_or_key[i]);
        let quote_or_dot = u64::from_le_bytes(quote_or_dot[i]);
        let digit_or_hash = !u64::from_le_bytes(not_digit_or_hash[i]);

        let ws = space_or_non_ascii & space_or_key;
        let word = !(outside | ws);
        // Operator chars and whitespace, then all else that isn't in a word.
        let op_or_ws = outside & space_or_key;
        let other = outside & !space_or_key;
        let op = op_or_ws & !space_or_non_ascii;
        let ascii_word = !(outside | space_or_non_ascii);
        words[i].set(word);
        op_char[i].set(op);
        keyword_initial[i].set(ascii_word & space_or_key);
        digit_dot[i].set((ascii_word & digit_or_hash) | (op & quote_or_dot));
        opener[i].set((other & quote_or_dot) | (op_or_ws & digit_or_hash));
        misc[i].set((space_or_non_ascii & !op_or_ws) | (other & digit_or_hash));

        let same =
            (ws & ((ws << 1) | (ws_before >> 63))) | (word & ((word << 1) | (word_before >> 63)));
        token_start[i].set(!same);
        (word_before, ws_before) = (word, ws);
    }
    *carry = (word_before, ws_before);
}
