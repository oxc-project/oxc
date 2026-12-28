//! Moving backwards through the token stream.
//!
//! These are the primitives which the scans in `disambiguate` are built from.
//! They move around the token stream without deciding what any construct means.
//!
//! Stepping and inspecting:
//! - [`prev_sig`] steps to the previous token, skipping whitespace and comments.
//!
//! Jumping over bracketed groups:
//! - [`match_delim_back`] goes from a `)`, `]` or `}` back to its opener over a bitmap of
//!   the source's bracket bytes ([`Brackets`]), built per lex a word at a time as the matches
//!   reach it. Past [`BRACKET_STEP_CAP`] bracket steps it switches to a table of bracket pairs,
//!   so the answer stays exact.

use std::cell::{Cell, RefCell};

use oxc_simd::{Cpu, DynCpu, cpu_multiversion, cpu_version};

use crate::token::{OP_KIND_BASE, is_trivia_byte};

use crate::pipeline::{
    bitmap::Bitmap,
    bytes::{is_word, unicode_ws_len_at},
    disambiguate::BRACKET_STEP_CAP,
    find::bracket_bits,
    kinds::Kinds,
};

use super::TokensView;

/// The source's bracket bytes (`(){}[]`) as a bitmap, built per lex a 64-byte word at a time
/// as the matches reach it: crossing a group costs a step per bracket, not per token, and a file
/// whose queries stay local never has the whole bitmap built. Owned by the lexer and shared with
/// every [`TokensView`] of the lex, so the words are cells.
pub struct Brackets {
    /// What builds the words. The walks which ask for them have only a generic version.
    cpu: DynCpu,
    /// Bracket bytes of the source. token_start is applied when a word is read, not stored, because
    /// `carve` is still clearing literal interiors while the matches run.
    bits: Vec<Cell<u64>>,
    /// One bit per word of `bits`: built this lex.
    built: Vec<Cell<u64>>,
    /// The closer-to-opener table a match past [`BRACKET_STEP_CAP`] falls back on.
    pairs: RefCell<Pairs>,
}

/// Bracket pairs of the source up to `built_to`, built once, closers in source order.
#[derive(Default)]
struct Pairs {
    built_to: usize,
    pairs: Vec<(u32, u32)>,
    open: [Vec<u32>; 3],
}

impl Brackets {
    #[cpu_version(Generic)]
    pub fn new(cpu: DynCpu) -> Self {
        Self { cpu, bits: Vec::new(), built: Vec::new(), pairs: RefCell::default() }
    }

    /// A new lex over `n` bytes: size the buffers and forget every word of the previous one.
    #[cpu_multiversion]
    pub fn begin(&mut self, n: usize, _cpu: impl Cpu) {
        let nwords = n.div_ceil(64) + 1;
        // Never shrinks, so that a longer source after a shorter one doesn't fill it again.
        if self.bits.len() < nwords {
            self.bits.resize(nwords, Cell::new(0));
        }
        self.built.clear();
        self.built.resize(nwords.div_ceil(64), Cell::new(0));
        let pairs = self.pairs.get_mut();
        pairs.built_to = 0;
        pairs.pairs.clear();
        for stack in &mut pairs.open {
            stack.clear();
        }
    }

    /// The bracket bits of word `w`, built on first use.
    #[cpu_multiversion]
    #[inline]
    fn word(&self, src: &[u8], n: usize, w: usize, _cpu: impl Cpu) -> u64 {
        let (i, b) = (w >> 6, 1u64 << (w & 63));
        let built = &self.built[i];
        if built.get() & b == 0 {
            self.bits[w].set(bracket_word(src, w << 6, n, self.cpu));
            built.set(built.get() | b);
        }
        self.bits[w].get()
    }
}

/// Bits of the 64 bytes at `base` that are brackets (bytes at or past `n` are clear). The source
/// carries `PAD` bytes past `n`, so a whole word is readable whenever `base < n`.
#[cpu_multiversion]
fn bracket_word(src: &[u8], base: usize, n: usize, cpu: impl Cpu) -> u64 {
    if base >= n {
        return 0;
    }
    let mut out = bracket_bits(src, base, cpu);
    if base + 64 > n {
        out &= (1u64 << (n - base)) - 1;
    }
    out
}

/// Match the close punctuator at `from` back to its opener over the bracket bitmap, counting
/// only punctuator delimiters - template-closing `}`s and cleared literal interiors are
/// invisible. Past [`BRACKET_STEP_CAP`] bracket steps the answer comes from a per-lex
/// closer-to-opener table built once, so it stays exact; None if unbalanced.
#[cpu_multiversion]
#[inline]
pub(super) fn match_delim_back(
    tokens: &TokensView,
    from: usize,
    open: u8,
    close: u8,
    cpu: impl Cpu,
) -> Option<usize> {
    let (src, token_start, kinds, n, b) =
        (tokens.src, tokens.token_start, tokens.kinds, tokens.n, tokens.brackets);
    let mut depth: i32 = 1;
    let mut steps: u32 = 0;
    let mut w = from >> 6;
    let mut bits = b.word(src, n, w, cpu) & token_start.block(w, cpu) & ((1u64 << (from & 63)) - 1);
    loop {
        while bits != 0 {
            let i = 63 - bits.leading_zeros() as usize;
            bits &= !(1u64 << i);
            let pos = (w << 6) | i;
            if kinds.get(pos) >= OP_KIND_BASE {
                let c = src[pos];
                if c == close {
                    depth += 1;
                } else if c == open {
                    depth -= 1;
                    if depth == 0 {
                        return Some(pos);
                    }
                }
            }
            steps += 1;
            if steps > BRACKET_STEP_CAP {
                return delim_memo_opener(tokens, from, cpu);
            }
        }
        if w == 0 {
            return None;
        }
        w -= 1;
        bits = b.word(src, n, w, cpu) & token_start.block(w, cpu);
    }
}

#[cpu_multiversion]
#[inline(never)]
fn delim_memo_opener(tokens: &TokensView, from: usize, cpu: impl Cpu) -> Option<usize> {
    let (src, token_start, kinds, n, b) =
        (tokens.src, tokens.token_start, tokens.kinds, tokens.n, tokens.brackets);
    let mut m = b.pairs.borrow_mut();
    if from >= m.built_to {
        let first = m.built_to >> 6;
        let last = from >> 6;
        let mut w = first;
        while w <= last {
            let mut bits = b.word(src, n, w, cpu) & token_start.block(w, cpu);
            if w == first {
                bits &= !((1u64 << (m.built_to & 63)) - 1);
            }
            if w == last {
                bits &= u64::MAX >> (63 - (from & 63));
            }
            while bits != 0 {
                let p = (w << 6) | bits.trailing_zeros() as usize;
                bits &= bits - 1;
                if kinds.get(p) >= OP_KIND_BASE {
                    let c = src[p];
                    match c {
                        b'(' | b'[' | b'{' => m.open[delim_slot(c, cpu)].push(p as u32),
                        b')' | b']' | b'}' => {
                            if let Some(o) = m.open[delim_slot(c, cpu)].pop() {
                                m.pairs.push((p as u32, o));
                            }
                        }
                        _ => {}
                    }
                }
            }
            w += 1;
        }
        m.built_to = from + 1;
    }
    match m.pairs.binary_search_by_key(&(from as u32), |pr| pr.0) {
        Ok(i) => Some(m.pairs[i].1 as usize),
        Err(_) => None,
    }
}

#[cpu_multiversion]
fn delim_slot(c: u8, _cpu: impl Cpu) -> usize {
    match c {
        b'(' | b')' => 0,
        b'[' | b']' => 1,
        _ => 2,
    }
}

#[cpu_multiversion]
#[inline(always)]
pub fn word_len(src: &[u8], w: usize, cpu: impl Cpu) -> usize {
    let mut e = w + 1;
    while is_word(src[e], cpu) {
        e += 1;
    }
    e - w
}

/// Does the identifier at `pos` equal exactly `kw`? The following-byte check
/// rejects longer identifiers (the source pad makes it safe at EOF).
#[cpu_multiversion]
#[inline]
pub(super) fn ident_is(src: &[u8], pos: usize, kw: &[u8], cpu: impl Cpu) -> bool {
    src[pos..].starts_with(kw) && {
        let after = pos + kw.len();
        !is_word(src[after], cpu) || unicode_ws_len_at(src, after, cpu) != 0
    }
}

/// Previous significant token start before `pos` (skipping trivia), or `None` at start of input.
#[cpu_multiversion]
#[inline]
pub fn prev_sig(token_start: Bitmap, kinds: Kinds, pos: usize, cpu: impl Cpu) -> Option<usize> {
    let mut q = token_start.prev1(pos, cpu);
    while let Some(p) = q {
        if !is_trivia_byte(kinds.get(p), cpu) {
            break;
        }
        q = token_start.prev1(p, cpu);
    }
    q
}
