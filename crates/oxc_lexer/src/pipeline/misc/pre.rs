use oxc_simd::{
    Avx2, BASELINE, Cpu, DynCpu, Neon, Simd128, Vec128, Vec256, cpu_multiversion, cpu_version,
};
use oxc_span::Span;

use crate::{
    error::DiagCode,
    token::{TokenKind, tk},
};

use crate::pipeline::{
    bitmap::{Bitmap, Bitmaps},
    bytes::{UNICODE_WS_SECOND_BYTES, is_id_start},
    chunk::{mm64, movemask64},
    find::{ByteSet, hits64},
    kinds::Kinds,
    lanes::Lanes,
    lex::{Lex, LexState},
    scan::scan_ident_esc,
    source::Source,
};

#[cpu_multiversion]
#[inline(never)]
pub fn misc_pre(lex: Lex, state: &mut LexState, lanes: &mut Lanes, cpu: impl Cpu) {
    if lex.options.validate_utf8 {
        misc_pre_impl::<true>(lex, state, lanes, cpu)
    } else {
        misc_pre_impl::<false>(lex, state, lanes, cpu)
    }
}

/// VALIDATE_UTF8 (LexOptions::validate_utf8) adds UTF-8 well-formedness
/// validation to the non-ASCII walk. Monomorphized so the default `false`
/// copy pays nothing for it.
///
/// `#[inline(always)]` so it gets compiled as part of each of [`misc_pre`]'s entry points.
#[cpu_multiversion]
#[inline(always)]
fn misc_pre_impl<const VALIDATE_UTF8: bool>(
    lex: Lex,
    state: &mut LexState,
    lanes: &mut Lanes,
    cpu: impl Cpu,
) {
    let Lex { src, bitmaps, kinds, .. } = lex;
    let Bitmaps { token_start, word, misc, .. } = *bitmaps;
    let LexState { unicode_leads, joined_escapes, .. } = state;
    let block_count = src.block_count();
    // VALIDATE_UTF8 only: continuation bits spilling into the next word, and the
    // once-per-file latch for the UTF-8 diagnostic (parser parity; also
    // bounds the diag Vec on binary input).
    let mut skip_lo: u64 = 0;
    let mut utf8_bad = false;
    let misc = misc.first(block_count);
    let mut next = 0;
    for first in (0..block_count).step_by(64) {
        let mut some = misc.nonzero_blocks(first, cpu);
        while some != 0 {
            let blk = first + some.trailing_zeros() as usize;
            some &= some - 1;
            if VALIDATE_UTF8 && blk != next {
                // A skipped block consumed the carried continuation bits
                skip_lo = 0;
            }
            next = blk + 1;
            let mut m =
                if VALIDATE_UTF8 { misc.block(blk, cpu) & !skip_lo } else { misc.block(blk, cpu) };
            let mut leads = 0u64;
            if VALIDATE_UTF8 {
                skip_lo = 0;
            } else {
                // Branches on a byte's kind predict badly in non-ASCII text, so only look at leads that
                // may start whitespace.
                let continuation = continuation_bytes(src.window::<64>(blk << 6), cpu);
                // The other misc bytes aren't word bytes.
                leads = m & word.block(blk, cpu) & !continuation;
                let after = src.window::<64>((blk << 6) + 1);
                let maybe_ws =
                    hits64(after, &const { ByteSet::new([]) }, UNICODE_WS_SECOND_BYTES, cpu);
                m &= !(continuation | (leads & !maybe_ws));
            }
            while m != 0 {
                let bit = m.trailing_zeros() as usize;
                m &= m - 1;
                let p = (blk << 6) + bit;
                // Never taken: classify clears every bit past the end, but the compiler cannot know.
                if p >= src.len() {
                    break;
                }
                let c = src[p];
                // Multi-byte Unicode whitespace was bulk-classified as an
                // identifier char; re-mark it as a whitespace token boundary.
                // Continuation bytes and non-ws leads fall through cheaply.
                if c >= 0x80 {
                    if VALIDATE_UTF8 {
                        let (ok, cont) = utf8_seq_check(src, p, cpu);
                        if ok {
                            // Consume the verified continuation bits so they are
                            // not re-visited; a continuation still visible to the
                            // walk had no valid lead - that is the stray-
                            // continuation check.
                            let cm: u128 = (((1u128 << cont) - 1) << 1) << (p & 63);
                            m &= !(cm as u64);
                            skip_lo |= (cm >> 64) as u64;
                        } else if !utf8_bad {
                            utf8_bad = true;
                            // Span = the maximal invalid subpart; one diag per
                            // file, context-free (fires inside strings too).
                            lanes.push_diag(p as u32, (1 + cont) as u32, DiagCode::InvalidUtf8);
                            continue;
                        } else {
                            continue;
                        }
                    }
                    let len = src.unicode_ws_len_at(p, cpu);
                    if len != 0 {
                        kinds.set(p, TokenKind::Whitespace);
                        word.clear_range(p, p + len - 1, cpu);
                        token_start.set(p, cpu);
                        token_start.clear_range(p + 1, p + len - 1, cpu);
                        if p + len < src.len() {
                            token_start.set(p + len, cpu);
                        }
                        lanes.irregular_whitespaces.push(Span::new(p as u32, (p + len) as u32));
                        leads &= !(1 << bit);
                    } else if VALIDATE_UTF8 {
                        leads |= 1 << bit;
                    }
                    continue;
                }
                // Vertical tab or form feed, the only misc bytes below 0x20.
                if c < 0x20 {
                    lanes.irregular_whitespaces.push(Span::new(p as u32, p as u32 + 1));
                    continue;
                }
                if c == b'\\' && src[p + 1] == b'u' && p > 0 && word.get(p - 1, cpu) {
                    joined_escapes.push(p as u32);
                }
                if !token_start.get(p, cpu) {
                    continue;
                }
                lex_hash_or_backslash(lex, p, cpu);
            }
            if leads != 0 {
                // Which of them are identifier chars is checked at the end, when most turn out to be
                // in a comment or a literal.
                unicode_leads.push((blk as u32, leads));
            }
        }
    }
}

/// Bits of the UTF-8 continuation bytes in block. Generic finds none, which is also right.
#[cpu_multiversion]
#[inline(always)]
fn continuation_bytes(block: &[u8; 64], cpu: impl Cpu) -> u64 {
    match DynCpu::from(cpu) {
        DynCpu::Avx2(cpu) => continuation_bytes_avx2(block, cpu),
        DynCpu::Neon(cpu) => continuation_bytes_neon(block, cpu),
        DynCpu::Simd128(cpu) => continuation_bytes_simd128(block, cpu),
        DynCpu::Generic(_) => 0,
    }
}

/// 0x80 to 0xBF are the lowest 64 values as signed bytes.
const FIRST_LEAD: i8 = 0xC0_u8 as i8;

#[cpu_version(Avx2)]
#[inline(always)]
fn continuation_bytes_avx2(block: &[u8; 64], cpu: Avx2) -> u64 {
    let (halves, _) = block.as_chunks::<32>();
    let lo = Vec256::read_unaligned(&halves[0], cpu).lt_i8(FIRST_LEAD).movemask();
    let hi = Vec256::read_unaligned(&halves[1], cpu).lt_i8(FIRST_LEAD).movemask();
    u64::from(lo) | (u64::from(hi) << 32)
}

#[cpu_version(Neon)]
#[inline(always)]
fn continuation_bytes_neon(block: &[u8; 64], cpu: Neon) -> u64 {
    let (quarters, _) = block.as_chunks::<16>();
    mm64(
        Vec128::read_unaligned(&quarters[0], cpu).lt_i8(FIRST_LEAD),
        Vec128::read_unaligned(&quarters[1], cpu).lt_i8(FIRST_LEAD),
        Vec128::read_unaligned(&quarters[2], cpu).lt_i8(FIRST_LEAD),
        Vec128::read_unaligned(&quarters[3], cpu).lt_i8(FIRST_LEAD),
    )
}

#[cpu_version(Simd128)]
#[inline(always)]
fn continuation_bytes_simd128(block: &[u8; 64], cpu: Simd128) -> u64 {
    let (quarters, _) = block.as_chunks::<16>();
    movemask64(
        Vec128::read_unaligned(&quarters[0], cpu).lt_i8(FIRST_LEAD),
        Vec128::read_unaligned(&quarters[1], cpu).lt_i8(FIRST_LEAD),
        Vec128::read_unaligned(&quarters[2], cpu).lt_i8(FIRST_LEAD),
        Vec128::read_unaligned(&quarters[3], cpu).lt_i8(FIRST_LEAD),
    )
}

/// Lex the private name or the identifier with an escape that starts with the # or \ at p.
///
/// Any other is an [`Invalid`](TokenKind::Invalid) token.
#[cpu_multiversion]
#[inline(always)]
fn lex_hash_or_backslash(lex: Lex, p: usize, cpu: impl Cpu) {
    let Lex { src, bitmaps, kinds, .. } = lex;
    let Bitmaps { token_start, word, .. } = *bitmaps;
    let c = src[p];
    // Classify leaves both as they are, which is not a kind.
    kinds.set(p, TokenKind::Invalid);
    if c == b'#' {
        if p == 0 && src.len() > 1 && src[1] == b'!' {
            return;
        }
        // Accept an id-start or a leading unicode escape, so a
        // private name whose first char is itself an escape forms
        // one token instead of `#` + escape.
        let c1 = src[p + 1];
        if !(is_id_start(c1, cpu) || (c1 == b'\\' && src[p + 2] == b'u')) {
            return;
        }
        let e0 = word.next0(p + 1, src.len(), cpu);
        let e = if src[e0] == b'\\' && src[e0 + 1] == b'u' && !holds_unicode_ws(src, p + 1, e0) {
            kinds.set(p, TokenKind::PrivateIdentEscaped);
            scan_ident_esc(src, e0, cpu)
        } else {
            kinds.set(p, TokenKind::PrivateIdent);
            e0
        };
        token_start.clear_range(p + 1, e - 1, cpu);
    } else {
        if src[p + 1] != b'u' {
            return;
        }
        kinds.set(p, TokenKind::IdentEscaped);
        let e = scan_ident_esc(src, p, cpu);
        token_start.clear_range(p + 1, e - 1, cpu);
    }
}

/// Drop the irregular whitespace candidates that carve put inside a literal, comment or JSX text.
#[cpu_version(Generic)]
#[cold]
#[inline(never)]
pub fn retain_code_whitespace(token_start: Bitmap, kinds: Kinds, spans: &mut Vec<Span>) {
    let cpu = BASELINE;

    spans.retain(|span| {
        let token = token_start.prev1(span.start as usize + 1, cpu);
        token.is_some_and(|q| kinds.get(q) == tk!(Whitespace))
    });
}

/// Cold: whether src[a..b] holds a multi-byte WhiteSpace or LineTerminator.
#[cpu_version(Generic)]
#[cold]
#[inline(never)]
fn holds_unicode_ws(src: Source, a: usize, b: usize) -> bool {
    let cpu = BASELINE;
    (a..b).any(|i| src[i] >= 0x80 && src.unicode_ws_len_at(i, cpu) != 0)
}

/// Validate the UTF-8 sequence led by the byte at `p` (>= 0x80). Returns
/// `(valid, cont)` where `cont` is the count of range-valid continuation
/// bytes after the lead. Second-byte ranges are per-lead, so overlongs,
/// surrogates, and out-of-range sequences report the same maximal subpart
/// as `std::str::from_utf8`'s `error_len`.
#[cpu_multiversion]
#[inline]
fn utf8_seq_check(src: Source, p: usize, _cpu: impl Cpu) -> (bool, usize) {
    let (need, lo, hi): (usize, u8, u8) = match src[p] {
        0xC2..=0xDF => (1, 0x80, 0xBF),
        0xE0 => (2, 0xA0, 0xBF),
        0xE1..=0xEC | 0xEE..=0xEF => (2, 0x80, 0xBF),
        0xED => (2, 0x80, 0x9F),
        0xF0 => (3, 0x90, 0xBF),
        0xF1..=0xF3 => (3, 0x80, 0xBF),
        0xF4 => (3, 0x80, 0x8F),
        // 0x80..=0xBF stray continuation, 0xC0/0xC1 overlong leads, 0xF5..=0xFF
        _ => return (false, 0),
    };
    let mut cont = 0usize;
    if p + 1 < src.len() && src[p + 1] >= lo && src[p + 1] <= hi {
        cont = 1;
        while cont < need && p + 1 + cont < src.len() {
            let b = src[p + 1 + cont];
            if !(0x80..=0xBF).contains(&b) {
                break;
            }
            cont += 1;
        }
    }
    (cont == need, cont)
}
