// Raw kernels: the unsafe fn boundary is the reviewed surface, not each operation inside.
#![allow(unsafe_op_in_unsafe_fn, clippy::missing_safety_doc, clippy::undocumented_unsafe_blocks)]

use oxc_simd::{Cpu, cpu_multiversion};

use crate::{error::DiagCode, token::TokenKind};

use crate::pipeline::{
    bitmap::Bitmaps,
    bytes::{is_digit, is_word, is_ws},
    carve::{html_close_comment_at, html_open_comment_at},
    disambiguate::DisambiguateState,
    lanes::Lanes,
    lex::{Lex, LexState},
    masks::{Batch, MaskList, nonzero_masks},
    operators::{OPERATORS, OPERATORS_NOT_BRACKETS, opmap_longest},
    scan::scan_number,
};

mod keywords;

pub use keywords::KWB;
use keywords::{kw_flush, kw_match_word};

#[cpu_multiversion]
#[inline(never)]
pub fn coalesce(
    lex: Lex,
    state: &mut LexState,
    lanes: &mut Lanes,
    batch: &mut Batch,
    cpu: impl Cpu,
) {
    let Lex { src, bitmaps, options, .. } = lex;
    let block_count = src.block_count();
    state.disambiguate.restart(cpu);
    let Batch { masks: [numbers, operators, words], lists: [operator_list, word_list], .. } = batch;
    let (mut dot_before, mut op_before) = (0, 0);
    // Where the last number ends, which may be in the next batch.
    let mut number_end = 0;
    for first in (0..block_count).step_by(KWB) {
        let count = (block_count - first).min(KWB).next_multiple_of(VECTOR_BLOCKS);
        let (numbers, operators) = (&mut numbers[..count], &mut operators[..count]);
        let words = &mut words[..count];
        find_numbers_and_words(bitmaps, first, count, &mut dot_before, numbers, words, cpu);
        word_list.fill(words, first, cpu);
        // SAFETY: the masks only have bits inside the source, as classify clears the others, and the
        // kinds have spare blocks.
        unsafe { kw_flush(options.ts, src, bitmaps.word, lex.kinds, word_list, cpu) };
        // Numbers before operators: they take their dots and signs.
        number_end = glue_numbers(lex, lanes, numbers, first, number_end, cpu);
        find_operators(bitmaps, first, count, &mut op_before, operators, cpu);
        operator_list.fill(operators, first, cpu);
        if !operator_list.is_empty() {
            let disambiguate = &mut state.disambiguate;
            fuse_operators(lex, disambiguate, operator_list, cpu);
        }
    }
}

/// LLVM vectorizes [`find_numbers_and_words`] and [`find_operators`] by this many blocks.
pub(super) const VECTOR_BLOCKS: usize = 4;

/// Find numbers that are more than digits: a bit at the leading dot or the last leading digit.
/// Find possible keywords as well. `before` carries dots across calls.
#[cpu_multiversion]
#[inline(never)]
fn find_numbers_and_words(
    bitmaps: &Bitmaps,
    first: usize,
    count: usize,
    before: &mut u64,
    numbers: &mut [u64],
    candidates: &mut [u64],
    _cpu: impl Cpu,
) {
    let Bitmaps { token_start, word, keyword_initial, digit_dot, .. } = *bitmaps;
    let next = first + 1;
    // All as long, so that there are no more bounds checks.
    let (digit_dots, next_digit_dots) =
        (digit_dot.blocks(first, count), digit_dot.blocks(next, count));
    let (words, next_words) = (word.blocks(first, count), word.blocks(next, count));
    let starts = token_start.blocks(first, count);
    let initials = keyword_initial.blocks(first, count);
    let (numbers, candidates) = (&mut numbers[..count], &mut candidates[..count]);
    let mut dot_before = *before;
    for i in 0..count {
        let (digit_dot, word, start) = (digit_dots[i].get(), words[i].get(), starts[i].get());
        let (next_digit_dot, next_word) = (next_digit_dots[i].get(), next_words[i].get());
        let (digit, dot) = (digit_dot & word, digit_dot & !word);
        let after = |here: u64, next: u64| (here >> 1) | (next << 63);
        let digit_after = after(digit, next_digit_dot & next_word);
        let more_after = after(word | digit_dot, next_word | next_digit_dot);
        // Adding the start of a run of digits carries through all of the run.
        let leading = digit & !digit.wrapping_add(digit & start);
        let last_leading = leading & !(digit >> 1);
        numbers[i] = (last_leading & more_after) | (start & dot & digit_after);

        // A name after a single dot is a member's. This is that dot, or the previous block's last.
        let run_dot = dot & !((dot << 1) | (dot_before >> 63));
        let carried_dot = (dot_before & !(dot_before << 1)) >> 63;
        dot_before = dot;
        // No keyword has fewer than 2 or more than 10 chars.
        let r2 = word & (word >> 1);
        let r4 = r2 & (r2 >> 2);
        let r8 = r4 & (r4 >> 4);
        candidates[i] = start
            & word
            & initials[i].get()
            & after(word, next_word)
            & !((run_dot << 1) | carried_dot)
            & !(r8 & (r2 >> 8) & (word >> 10));
    }
    *before = dot_before;
}

/// Find the token starts that begin a run of two or more operator chars. `before` carries them.
#[cpu_multiversion]
#[inline(never)]
fn find_operators(
    bitmaps: &Bitmaps,
    first: usize,
    count: usize,
    before: &mut u64,
    operators: &mut [u64],
    _cpu: impl Cpu,
) {
    let Bitmaps { token_start, op_char, .. } = *bitmaps;
    let (ops, next_ops) = (op_char.blocks(first, count), op_char.blocks(first + 1, count));
    let starts = token_start.blocks(first, count);
    let operators = &mut operators[..count];
    let mut op_before = *before;
    for i in 0..count {
        let (op, op_next) = (ops[i].get(), next_ops[i].get());
        operators[i] =
            op & !((op << 1) | (op_before >> 63)) & ((op >> 1) | (op_next << 63)) & starts[i].get();
        op_before = op;
    }
    *before = op_before;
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
        let Bitmaps { word, digit_dot, .. } = lex.bitmaps;
        let digits = digit_dot.block(first + i, cpu) & word.block(first + i, cpu);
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
    let Bitmaps { token_start, word, op_char, digit_dot, .. } = *bitmaps;
    if p < cursor {
        return cursor;
    }
    if is_dot && p > cursor && src[p - 1] == b'.' && !dot_starts_number(lex, cursor, p, cpu) {
        return cursor;
    }
    // Nearly every such number has only digits and a dot.
    let digits = digit_dot.get64(p, cpu) & word.get64(p, cpu) & (!0 >> 8);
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

/// Fuse the runs of operator chars at the given positions into operators.
#[cpu_multiversion]
#[inline(never)]
fn fuse_operators(lex: Lex, disambiguate: &mut DisambiguateState, runs: &MaskList, cpu: impl Cpu) {
    let Lex { src, bitmaps, kinds, options } = lex;
    let Bitmaps { token_start, op_char, .. } = *bitmaps;
    let operators = if options.ts { &OPERATORS_NOT_BRACKETS } else { &OPERATORS };
    for p in runs.positions() {
        // How many chars there are, up to 5, which no operator has. Nearly every run is one operator.
        let len = (!op_char.get64(p, cpu) | 0x20).trailing_zeros();
        if let Some(kind) = operators.get(src.u64_at(p), len, cpu) {
            kinds.set(p, kind);
            token_start.clear_len(p + 1, len as usize - 1, cpu);
        } else {
            munch_walk(lex, p, disambiguate, cpu);
        }
    }
}

/// Make tokens of the number at p and those glued to it. `whole` digits start it, 56 means more.
#[cpu_multiversion]
#[inline(never)]
fn glue_number(lex: Lex, mut p: usize, whole: usize, lanes: &mut Lanes, cpu: impl Cpu) -> usize {
    let Lex { src, bitmaps, kinds, options } = lex;
    let Bitmaps { token_start, word, op_char, .. } = *bitmaps;
    let is_ts = options.ts;
    if whole >= 56 {
        // This may be a number of only digits too, but it's too long for glue_number_at to tell.
        let digits = src.bytes()[p..].iter().take_while(|c| c.is_ascii_digit());
        let digits_end = p + digits.count();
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
                // + KW_IN). Same inputs as kw_flush: length from the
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

/// Fuse the operators in the run at pos, of which there is more than one, or a bracket.
#[cpu_multiversion]
#[inline(never)]
fn munch_walk(lex: Lex, mut pos: usize, disambiguate: &mut DisambiguateState, cpu: impl Cpu) {
    let Lex { src, bitmaps, kinds, options } = lex;
    let Bitmaps { token_start, op_char, .. } = *bitmaps;
    let is_ts = options.ts;
    let end = op_char.next0(pos, src.len(), cpu);
    let next = src[pos + 1];
    // In TS, `>` may close nested type args including `Foo<T>= 1`.
    if is_ts
        && src[pos] == b'>'
        && (next == b'>' || (next == b'=' && pos > 0 && !is_ws(src[pos - 1], cpu)))
    {
        // Keyword kinds are final up to the end of this batch.
        let kw_final = (((pos >> 6) & !(KWB - 1)) + KWB) << 6;
        // Only these `>`s stay split; the rest still munches, or `>>&&` would emit two `&`s.
        pos += disambiguate.gt_run_split(lex, kw_final, pos, end - pos, cpu);
    }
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
}
