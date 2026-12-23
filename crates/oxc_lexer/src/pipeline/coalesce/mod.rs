// Raw kernels: the unsafe fn boundary is the reviewed surface, not each operation inside.
#![allow(unsafe_op_in_unsafe_fn, clippy::missing_safety_doc, clippy::undocumented_unsafe_blocks)]

use std::cell::Cell;

use oxc_simd::{Cpu, cpu_multiversion, prefetch};

use crate::{error::DiagCode, token::TokenKind};

use crate::pipeline::{
    bitmap::{Bitmap, Bitmaps},
    bytes::{is_digit, is_word, is_ws},
    carve::{html_close_comment_at, html_open_comment_at},
    disambiguate::DisambiguateState,
    kinds::Kinds,
    lanes::Lanes,
    lex::{Lex, LexState},
    masks::{MaskList, nonzero_masks},
    operators::{OP2_TABLE, OP3_TABLE, opmap_longest},
    scan::scan_number,
};

mod keywords;

pub use keywords::KWB;
use keywords::{kw_flush, kw_match_word};

#[cpu_multiversion]
#[inline(never)]
pub fn coalesce(lex: Lex, state: &mut LexState, cpu: impl Cpu) {
    let Lex { src, bitmaps, kinds, options } = lex;
    let block_count = src.block_count();
    let lex = Lex { kinds: kinds.first((block_count + 1) * 64), ..lex };
    if src.len() < block_count * 64 {
        // Classify clears these already; clearing here keeps kw_match inside the padding.
        bitmaps.word.clear_range(src.len(), block_count * 64 - 1, cpu);
    }
    state.disambiguate.restart(cpu);
    let mut masks = BatchMasks::new();
    let mut operators = MaskList::new();
    let mut candidates = MaskList::new();
    let mut before = [0; 2];
    // Where the last number and the last operator end, which may be in the next batch.
    let (mut number_end, mut operator_end) = (0, 0);
    for first in (0..block_count).step_by(KWB) {
        let count = (block_count - first).min(KWB);
        // Numbers first: they take their dots and signs, and start the word right after one (`3in`).
        masks.find_numbers(lex, first, count, cpu);
        let numbers = &masks.numbers[..count];
        number_end = glue_numbers(lex, &mut state.lanes, numbers, first, number_end, cpu);
        masks.find_operators_and_words(bitmaps, first, count, &mut before, cpu);
        operators.fill(&masks.operators[..count], first, cpu);
        candidates.fill(&masks.candidates[..count], first, cpu);
        if !operators.is_empty() {
            operator_end = fuse_operators(lex, state, &operators, operator_end, cpu);
        }
        // SAFETY: the masks only have bits inside the source.
        unsafe { kw_flush(options.ts, src, bitmaps.word, lex.kinds, &candidates, cpu) };
    }
}

/// How many blocks the masks are worked out for in one loop, which LLVM turns into vector code.
const MASK_BLOCKS: usize = 16;

/// What coalesce looks at in a batch, a mask per block. Masks past its blocks hold any bits.
struct BatchMasks {
    /// The words which may be a keyword, at their first char.
    candidates: [u64; KWB],
    /// The runs of two or more operator chars, at their first char.
    operators: [u64; KWB],
    /// Numbers that are more than digits: a bit at the leading dot or the last leading digit.
    numbers: [u64; KWB],
}

impl BatchMasks {
    fn new() -> Self {
        Self { candidates: [0; KWB], operators: [0; KWB], numbers: [0; KWB] }
    }

    /// Find the numbers in the count blocks from first on.
    #[cpu_multiversion]
    #[inline(always)]
    fn find_numbers(&mut self, lex: Lex, first: usize, count: usize, cpu: impl Cpu) {
        let Lex { src, bitmaps, kinds, .. } = lex;
        for at in (0..count).step_by(MASK_BLOCKS) {
            // The batch is about to read these lines.
            for block in first + at..first + at + MASK_BLOCKS {
                prefetch(src.as_ptr().wrapping_add(block * 64), cpu);
                prefetch(kinds.as_ptr().wrapping_add(block * 64) as *const u8, cpu);
            }
            let digits: &[Cell<u64>; MASK_BLOCKS + 1] = bitmaps.digit.some_blocks(first + at);
            let words: &[Cell<u64>; MASK_BLOCKS + 1] = bitmaps.word.some_blocks(first + at);
            let dots: &[Cell<u64>; MASK_BLOCKS + 1] = bitmaps.dot.some_blocks(first + at);
            let starts: &[Cell<u64>; MASK_BLOCKS] = bitmaps.token_start.some_blocks(first + at);
            let numbers: &mut [u64; MASK_BLOCKS] = self.numbers[at..].first_chunk_mut().unwrap();
            for i in 0..MASK_BLOCKS {
                let (digit, dot, start) = (digits[i].get(), dots[i].get(), starts[i].get());
                let after = |here: u64, next: u64| (here >> 1) | (next << 63);
                let digit_after = after(digit, digits[i + 1].get());
                let more_after =
                    after(words[i].get() | dot, words[i + 1].get() | dots[i + 1].get());
                // Adding the start of a run of digits carries through all of the run.
                let leading = digit & !digit.wrapping_add(digit & start);
                let last_leading = leading & !(digit >> 1);
                numbers[i] = (last_leading & more_after) | (start & dot & digit_after);
            }
        }
    }

    /// Find the operators and words. `before` carries operator chars and dots across calls.
    #[cpu_multiversion]
    #[inline(always)]
    fn find_operators_and_words(
        &mut self,
        bitmaps: &Bitmaps,
        first: usize,
        count: usize,
        before: &mut [u64; 2],
        cpu: impl Cpu,
    ) {
        for at in (0..count).step_by(MASK_BLOCKS) {
            self.find_some_operators_and_words(bitmaps, first + at, at, before, cpu);
        }
    }

    #[cpu_multiversion]
    #[inline(always)]
    fn find_some_operators_and_words(
        &mut self,
        bitmaps: &Bitmaps,
        first: usize,
        at: usize,
        before: &mut [u64; 2],
        _cpu: impl Cpu,
    ) {
        let words: &[Cell<u64>; MASK_BLOCKS + 1] = bitmaps.word.some_blocks(first);
        let op_chars: &[Cell<u64>; MASK_BLOCKS + 1] = bitmaps.op_char.some_blocks(first);
        let dots: &[Cell<u64>; MASK_BLOCKS] = bitmaps.dot.some_blocks(first);
        let starts: &[Cell<u64>; MASK_BLOCKS] = bitmaps.token_start.some_blocks(first);
        let initials: &[Cell<u64>; MASK_BLOCKS] = bitmaps.keyword_initial.some_blocks(first);
        // Copies with the block before in front.
        let mut op = [0; MASK_BLOCKS + 2];
        let mut dot = [0; MASK_BLOCKS + 1];
        [op[0], dot[0]] = *before;
        for i in 0..=MASK_BLOCKS {
            op[i + 1] = op_chars[i].get();
        }
        for i in 0..MASK_BLOCKS {
            dot[i + 1] = dots[i].get();
        }
        *before = [op[MASK_BLOCKS], dot[MASK_BLOCKS]];
        let candidates: &mut [u64; MASK_BLOCKS] = self.candidates[at..].first_chunk_mut().unwrap();
        let operators: &mut [u64; MASK_BLOCKS] = self.operators[at..].first_chunk_mut().unwrap();
        for i in 0..MASK_BLOCKS {
            let block = BlockMasks {
                op_prev: op[i],
                op: op[i + 1],
                op_next: op[i + 2],
                dot_prev: dot[i],
                dot: dot[i + 1],
                token_start: starts[i].get(),
                word: words[i].get(),
                word_next: words[i + 1].get(),
            };
            candidates[i] = block.keyword_candidates(initials[i].get());
            operators[i] = block.operator_run_starts();
        }
    }
}

/// One block's bitmap words, and its neighbours' where a run carries over.
#[derive(Clone, Copy)]
struct BlockMasks {
    op_prev: u64,
    op: u64,
    op_next: u64,
    dot_prev: u64,
    dot: u64,
    token_start: u64,
    word: u64,
    word_next: u64,
}

impl BlockMasks {
    /// Token starts that can begin a keyword: a keyword initial, 2 to 10 word chars, not a member.
    #[inline(always)]
    fn keyword_candidates(self, keyword_initial: u64) -> u64 {
        let Self { token_start, word, word_next, dot, dot_prev, .. } = self;
        // The first dot of each dot run, and one ending the previous block.
        let run_dot = dot & !((dot << 1) | (dot_prev >> 63));
        let carried_dot = (dot_prev & !(dot_prev << 1)) >> 63;
        let mut candidates = token_start
            & word
            & keyword_initial
            & ((word >> 1) | (word_next << 63))
            & !((run_dot << 1) | carried_dot);
        let r2 = word & (word >> 1);
        let r4 = r2 & (r2 >> 2);
        let r8 = r4 & (r4 >> 4);
        // No keyword is longer than ten chars.
        candidates &= !(r8 & (r2 >> 8) & (word >> 10));
        candidates
    }

    /// Token starts that begin a run of two or more operator chars.
    #[inline(always)]
    fn operator_run_starts(self) -> u64 {
        let Self { token_start, op_prev, op, op_next, .. } = self;
        op & !((op << 1) | (op_prev >> 63)) & ((op >> 1) | (op_next << 63)) & token_start
    }
}

/// Make a token of each number with a bit in the masks. Takes and returns the last number's end.
#[cpu_multiversion]
#[inline(always)]
fn glue_numbers(
    lex: Lex,
    lanes: &mut Lanes,
    masks: &[u64],
    first: usize,
    mut cursor: usize,
    cpu: impl Cpu,
) -> usize {
    let mut nonzero = nonzero_masks(masks, cpu);
    while nonzero != 0 {
        let i = nonzero.trailing_zeros() as usize;
        nonzero &= nonzero - 1;
        let digits = lex.bitmaps.digit.block(first + i, cpu);
        let mut mask = masks[i];
        while mask != 0 {
            let bit = mask.trailing_zeros();
            mask &= mask - 1;
            // The number starts after the last char before its digits, unless it starts with a dot.
            let is_dot = (digits >> bit) & 1 == 0;
            let others = !digits & (!0u64 >> (63 - bit));
            let start = 64 - others.leading_zeros() as usize - usize::from(is_dot);
            cursor = glue_number_at(lex, lanes, (first + i) * 64 + start, is_dot, cursor, cpu);
        }
    }
    cursor
}

/// Make a token of the number at p, unless it's before the cursor. Returns the new cursor.
#[cpu_multiversion]
#[inline(always)]
fn glue_number_at(
    lex: Lex,
    lanes: &mut Lanes,
    p: usize,
    is_dot: bool,
    cursor: usize,
    cpu: impl Cpu,
) -> usize {
    let Lex { src, bitmaps, kinds, .. } = lex;
    let Bitmaps { token_start, op_char, digit, .. } = *bitmaps;
    if p < cursor {
        return cursor;
    }
    if is_dot && p > cursor && src[p - 1] == b'.' && !dot_starts_number(lex, cursor, p, cpu) {
        return cursor;
    }
    // Nearly every such number has only digits and a dot.
    let digits = digit.get64(p, cpu) & (!0 >> 8);
    let whole = digits.trailing_ones() as usize;
    let dot = p + whole;
    // Past 56 digits, this finds another digit where the dot or the end would have to be.
    if src[dot] != b'.' {
        // Only digits, some of them in the next block, so classify got it right.
        return if is_word(src[dot], cpu) { glue_number(lex, p, whole, lanes, cpu) } else { dot };
    }
    let end = dot + 1 + ((digits >> whole) >> 1).trailing_ones() as usize;
    // A leading zero makes it a legacy octal number, which has no fraction.
    if !is_word(src[end], cpu) && (whole < 2 || src[p] != b'0') {
        kinds.set(p, TokenKind::Number);
        token_start.clear_short(p + 1, end - 1, cpu);
        op_char.clear(dot, cpu);
        if end < src.len() {
            // Only missing for a hyphen in a malformed JSX tag, which carving takes for a name's.
            token_start.set(end, cpu);
        }
        return end;
    }
    glue_number(lex, p, whole, lanes, cpu)
}

/// Does the dot at p, after a dot and before a digit, start a number? Not in `...5`.
#[cpu_multiversion]
#[cold]
#[inline(never)]
fn dot_starts_number(lex: Lex, cursor: usize, p: usize, cpu: impl Cpu) -> bool {
    let Lex { src, bitmaps, .. } = lex;
    let mut q = p;
    while q > cursor && bitmaps.op_char.get(q - 1, cpu) {
        q -= 1;
    }
    while q < p {
        q += opmap_longest(src.u32_at(q).to_le_bytes(), (p + 1 - q) as u32, cpu).1 as usize;
    }
    q == p
}

/// Fuse the operators at the given positions in order. Takes and returns the end of the last one.
#[cpu_multiversion]
#[inline(never)]
fn fuse_operators(
    lex: Lex,
    state: &mut LexState,
    operators: &MaskList,
    mut cursor: usize,
    cpu: impl Cpu,
) -> usize {
    let Lex { src, bitmaps, kinds, options } = lex;
    let Bitmaps { token_start, op_char, .. } = *bitmaps;
    let disambiguate = &mut state.disambiguate;
    let is_ts = options.ts;
    for p in operators.positions() {
        if p < cursor {
            continue;
        }
        let run = op_char.get64(p, cpu).trailing_ones() as usize;
        let q = src.u32_at(p);
        let b0 = q as u8;
        let b1 = (q >> 8) as u8;
        // In TS, `>` may close nested type args including `Foo<T>= 1`, so fusing can diverge.
        // Cheap inline byte checks handle this
        if b0 == b'>' && is_ts && (b1 == b'>' || (b1 == b'=' && p > 0 && !is_ws(src[p - 1], cpu))) {
            // Keyword kinds are final only below this batch.
            let kw_final = ((p >> 6) & !(KWB - 1)) << 6;
            let g = disambiguate.gt_run_split(lex, kw_final, p, run, cpu);
            if g != 0 {
                // Only `>`s stay split; the rest still munches, or `>>&&` would emit two `&`s.
                cursor = munch_walk(lex, p + g, disambiguate, cpu);
                continue;
            }
        }
        // A << may open two lists; longer runs always reach munch_walk.
        if b1 == b'<' && is_ts && (b0 == b'<' || (q >> 16) as u8 == b'<') {
            cursor = munch_walk(lex, p, disambiguate, cpu);
            continue;
        }
        if run == 2 {
            cursor = fuse_pair(kinds, token_start, p, q, cpu);
            continue;
        }
        if run > 3 {
            cursor = munch_walk(lex, p, disambiguate, cpu);
            continue;
        }
        if q & 0xFF_FFFF == u32::from_le_bytes(*b"-->\0") {
            disambiguate.html_comment_met |=
                html_close_comment_at(src, p + 2, options.source_type_module, cpu);
        }
        cursor = fuse_triple(kinds, token_start, p, q, cpu);
    }
    cursor
}

/// Fuse the operator pair at p into one token if it spells one; returns the cursor.
#[cpu_multiversion]
#[inline(always)]
fn fuse_pair(kinds: Kinds, token_start: Bitmap, p: usize, q: u32, cpu: impl Cpu) -> usize {
    let (pack, kind) = OP2_TABLE.pack(q & 0xFFFF, cpu);
    let mut ok = pack as u16 == q as u16;
    ok &= !((kind == TokenKind::OptionalChain) && is_digit((q >> 16) as u8, cpu));
    kinds.set_if(p, ok, kind);
    token_start.clear_if(p + 1, ok, cpu);
    p + 1 + ok as usize
}

/// Fuse the 3-char operator run at p into one token, or a pair at p or p + 1; returns the cursor.
#[cpu_multiversion]
#[inline(always)]
fn fuse_triple(kinds: Kinds, token_start: Bitmap, p: usize, q: u32, cpu: impl Cpu) -> usize {
    let b2 = (q >> 16) as u8;
    let key3 = q & 0xFF_FFFF;
    let (p3, k3) = OP3_TABLE.pack(key3, cpu);
    let ok3 = ((p3 ^ q) & 0xFF_FFFF) == 0;
    let key2a = q & 0xFFFF;
    let (pa, ka) = OP2_TABLE.pack(key2a, cpu);
    let mut ok2a = pa as u16 == q as u16;
    ok2a &= !((ka == TokenKind::OptionalChain) && is_digit(b2, cpu));
    let key2b = key3 >> 8;
    let (pb, kb) = OP2_TABLE.pack(key2b, cpu);
    let mut ok2b = pb as u16 == key2b as u16;
    ok2b &= !((kb == TokenKind::OptionalChain) && is_digit((q >> 24) as u8, cpu));
    let c1 = ok3 | ok2a; // the token at p is 2 or more bytes
    let sel2b = !c1 & ok2b; // a 2-byte token starts at p + 1
    let c2 = ok3 | sel2b; // p + 2 is not a token start
    kinds.set_if(p, c1, if ok3 { k3 } else { ka });
    kinds.set_if(p + 1, sel2b, kb);
    token_start.clear_if(p + 1, c1, cpu);
    token_start.clear_if(p + 2, c2, cpu);
    p + 2 + c2 as usize
}

/// Make tokens of the number at p and those glued to it. `whole` digits start it, 56 means more.
#[cpu_multiversion]
#[inline(never)]
fn glue_number(lex: Lex, mut p: usize, whole: usize, lanes: &mut Lanes, cpu: impl Cpu) -> usize {
    let Lex { src, bitmaps, kinds, options } = lex;
    let Bitmaps { token_start, word, op_char, digit, .. } = *bitmaps;
    let is_ts = options.ts;
    if whole >= 56 {
        // This may be a number of only digits too, but it's too long for glue_number_at to tell.
        let digits_end = digit.next0(p, src.len(), cpu);
        let next_block_end = ((p >> 6) + 2) << 6;
        if digits_end < next_block_end && src[digits_end] != b'.' && !is_word(src[digits_end], cpu)
        {
            // An even longer number's end gets its token start below, as it may be a hyphen.
            return digits_end;
        }
    }
    loop {
        let number_end = scan_number(src, p, cpu);
        let bigint = src[number_end - 1] == b'n';
        kinds.set(p, if bigint { TokenKind::BigInt } else { TokenKind::Number });
        if number_end > p + 1 {
            token_start.clear_range(p + 1, number_end - 1, cpu);
            op_char.clear_range(p, number_end - 1, cpu);
        }
        if number_end >= src.len() {
            return src.len();
        }
        token_start.set(number_end, cpu);
        let c = src[number_end];
        // A word char abutting the number end (`1.5n`, `3in`, `0b12`, `1π`)
        // is a spec-invalid adjacency. Never true on valid input, so the
        // whole arm is cold.
        if is_word(c, cpu) {
            if c < 0x80 {
                // A surviving `n` is a misplaced bigint suffix; scan_number
                // consumes legal ones. Token spans are unchanged either way.
                let code = if c == b'n' {
                    DiagCode::InvalidBigint
                } else {
                    DiagCode::InvalidNumericLiteral
                };
                lanes.push_num_end_diag(src.bytes(), number_end, code);
                if is_digit(c, cpu) {
                    // Digit invalid for the radix (`0b12`) or after a bigint
                    // suffix (`1n2`): keep gluing from it.
                    p = number_end;
                    continue;
                }
                // This word may not be among the keyword candidates, see
                // kw_match_word, so resolve any keyword kind inline (`3in` is `3`
                // + KW_IN). Same inputs as kw_verify_batch: length from the
                // word bitmap, no match right after a member `.` (a number
                // ending in `.` is that dot-run's first dot).
                if src[number_end - 1] != b'.' {
                    let kk = kw_match_word(is_ts, src, word, number_end, cpu);
                    if kk != TokenKind::Ident {
                        kinds.set(number_end, kk);
                    }
                }
            } else {
                // Cold decode; flags only a real Unicode IdentifierStart.
                lanes.push_num_end_diag_unicode(src.bytes(), number_end);
            }
        }
        return number_end;
    }
}

/// Cold path. Kept out of line so it does not slow the coalesce loop.
#[cpu_multiversion]
#[inline(never)]
fn munch_walk(
    lex: Lex,
    mut pos: usize,
    disambiguate: &mut DisambiguateState,
    cpu: impl Cpu,
) -> usize {
    let Lex { src, bitmaps, kinds, options } = lex;
    let Bitmaps { token_start, op_char, .. } = *bitmaps;
    let is_ts = options.ts;
    let end = op_char.next0(pos, src.len(), cpu);
    if end - pos >= 3 {
        let module = options.source_type_module;
        disambiguate.html_comment_met |= html_close_comment_at(src, pos + 2, module, cpu)
            || (pos..end - 2).any(|p| src[p] == b'<' && html_open_comment_at(src, p, module, cpu));
    }
    while end - pos >= 2 {
        token_start.set(pos, cpu);
        let rem = end - pos;
        let bytes = src.u32_at(pos).to_le_bytes();
        let (opk, opl) = opmap_longest(bytes, rem as u32, cpu);
        if let Some(opk) = opk {
            // Two list openers, not a shift: Array<<T>(x: T) => T>, a?.<<T>(x: T) => T>(b).
            if is_ts && opk == TokenKind::LShift && disambiguate.lt_run_split(lex, pos, cpu) {
                pos += 2;
                continue;
            }
            kinds.set(pos, opk);
            let mut j = 1usize;
            while j < opl as usize {
                token_start.clear(pos + j, cpu);
                j += 1;
            }
            pos += opl as usize;
        } else {
            pos += 1;
        }
    }
    if end - pos == 1 {
        token_start.set(pos, cpu);
    }
    pos
}
