use oxc_simd::{BASELINE, Cpu, cpu_multiversion, cpu_version};
use oxc_span::Span;

use crate::{
    error::{DiagCode, DiagSeverity, Diagnostic},
    token::{TokenKind, tk},
};

use crate::pipeline::{
    bitmap::{Bitmap, Bitmaps},
    bytes::is_id_start,
    kinds::Kinds,
    lanes::Lanes,
    lex::{Lex, LexState},
    scan::scan_ident_esc,
    source::Source,
};

#[cpu_multiversion]
#[inline(never)]
pub fn misc_pre(lex: Lex, state: &mut LexState, cpu: impl Cpu) -> usize {
    if !lex.bitmaps.misc.any(lex.src.block_count(), cpu) {
        return 0;
    }

    let LexState { lanes, unicode_leads, .. } = state;
    let Lanes { diags, irregular_whitespaces, .. } = lanes;
    let mut walk = MiscWalk::default();
    let until = lex.src.block_count();
    let out = &mut MiscOut { diags, irregular_whitespaces, unicode_leads };
    if lex.options.validate_utf8 {
        walk.walk::<true>(lex, out, until, |_| usize::MAX, cpu);
    } else {
        walk.walk::<false>(lex, out, until, |_| usize::MAX, cpu);
    }
    walk.escaped_ident_count
}

/// The lanes the misc walk pushes to.
pub(in crate::pipeline) struct MiscOut<'a> {
    pub diags: &'a mut Vec<Diagnostic>,
    pub irregular_whitespaces: &'a mut Vec<Span>,
    pub unicode_leads: &'a mut Vec<u32>,
}

/// The walk over the misc bits, which can stop at any block and resume.
#[derive(Default)]
pub(in crate::pipeline) struct MiscWalk {
    /// The next block to walk.
    pub w: usize,
    /// VALIDATE_UTF8 only: continuation bits spilling into the next block.
    skip_lo: u64,
    /// VALIDATE_UTF8 only: the once-per-file latch for the UTF-8 diagnostic.
    utf8_bad: bool,
    pub escaped_ident_count: usize,
}

impl MiscWalk {
    /// Walk the misc bits of the blocks before until, validating UTF-8 with VALIDATE_UTF8.
    #[cpu_multiversion]
    #[inline(always)]
    pub(in crate::pipeline) fn walk<const VALIDATE_UTF8: bool>(
        &mut self,
        lex: Lex,
        out: &mut MiscOut,
        until: usize,
        mut ready: impl FnMut(usize) -> usize,
        cpu: impl Cpu,
    ) {
        let Lex { src, bitmaps, kinds, .. } = lex;
        let Bitmaps { token_start, word, misc, .. } = *bitmaps;
        let mut w = self.w;
        loop {
            // Skip empty words in a tight loop, as the walk below keeps the word index on the stack
            let from = w;
            while w < until && misc.block(w, cpu) == 0 {
                w += 1;
            }
            if VALIDATE_UTF8 && w != from {
                // A skipped word consumed the carried continuation bits
                self.skip_lo = 0;
            }
            if w >= until {
                break;
            }
            let blk = w;
            w += 1;
            let mut m = if VALIDATE_UTF8 {
                misc.block(blk, cpu) & !self.skip_lo
            } else {
                misc.block(blk, cpu)
            };
            if VALIDATE_UTF8 {
                self.skip_lo = 0;
            }
            while m != 0 {
                let bit = m.trailing_zeros() as usize;
                m &= m - 1;
                let p = (blk << 6) + bit;
                // Never taken, as classify clears every bit past the end.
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
                            self.skip_lo |= (cm >> 64) as u64;
                        } else if !self.utf8_bad {
                            self.utf8_bad = true;
                            // Span = the maximal invalid subpart; one diag per
                            // file, context-free (fires inside strings too).
                            out.diags.push(Diagnostic {
                                off: p as u32,
                                len: (1 + cont) as u32,
                                code: DiagCode::InvalidUtf8,
                                severity: DiagSeverity::Error,
                            });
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
                        out.irregular_whitespaces.push(Span::new(p as u32, (p + len) as u32));
                    } else if (0xC2..=0xF4).contains(&c) {
                        // Non-whitespace lead: record the position only. The
                        // identifier-char check is deferred to drain, where leads
                        // inside literal tokens drop before ever paying for it.
                        out.unicode_leads.push(p as u32);
                    }
                    continue;
                }
                // Vertical tab or form feed, the only misc bytes below 0x20.
                if c < 0x20 {
                    out.irregular_whitespaces.push(Span::new(p as u32, p as u32 + 1));
                    continue;
                }
                if !token_start.get(p, cpu) {
                    continue;
                }
                if c == b'#' {
                    if p == 0 && src.len() > 1 && src[1] == b'!' {
                        continue;
                    }
                    // Accept an id-start or a leading unicode escape, so a
                    // private name whose first char is itself an escape forms
                    // one token instead of `#` + escape.
                    let c1 = src[p + 1];
                    if !(is_id_start(c1, cpu) || (c1 == b'\\' && src[p + 2] == b'u')) {
                        continue;
                    }
                    let e0 = word.next0_ready(p + 1, src.len(), &mut ready, cpu);
                    let e = if src[e0] == b'\\'
                        && src[e0 + 1] == b'u'
                        && !holds_unicode_ws(src, p + 1, e0)
                    {
                        kinds.set(p, TokenKind::PrivateIdentEscaped);
                        self.escaped_ident_count += 1;
                        scan_ident_esc(src, e0, cpu)
                    } else {
                        kinds.set(p, TokenKind::PrivateIdent);
                        e0
                    };
                    ready(e);
                    token_start.clear_range(p + 1, e - 1, cpu);
                } else {
                    if src[p + 1] != b'u' {
                        continue;
                    }
                    kinds.set(p, TokenKind::IdentEscaped);
                    self.escaped_ident_count += 1;
                    let e = scan_ident_esc(src, p, cpu);
                    ready(e);
                    token_start.clear_range(p + 1, e - 1, cpu);
                }
            }
        }
        self.w = w;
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
