//! The Neon lex, where carve drives classify and blocks wholly inside a token are skipped.

use std::mem;

use oxc_simd::{Neon, Vec128, cpu_version};
use oxc_span::Span;

use crate::{error::Diagnostic, token::tk};

use crate::pipeline::{
    bitmap::{Bitmap, Bitmaps},
    carve::{Front, carve_js, carve_jsx},
    classify::{NeonLuts, classify_block_neon},
    lex::{Lex, LexState},
    misc::{MiscOut, MiscWalk},
};

/// Blocks classified and walked past the one carve is about to touch.
const LOOKAHEAD: usize = 1;

/// Classify, misc and carve on Neon. Returns the escaped identifier count, skipped blocks aside.
#[cpu_version(Neon)]
#[inline(never)]
pub(super) fn carve_lazy_neon(
    lex: Lex,
    state: &mut LexState,
    stops: &mut [u64],
    cpu: Neon,
) -> usize {
    // Cut the handles to the source's blocks and a spare, as carve does.
    let blocks = lex.src.block_count() + 1;
    let bitmaps = lex.bitmaps.first(blocks);
    let lex = Lex { bitmaps: &bitmaps, kinds: lex.kinds.first(blocks * 64), ..lex };
    let mut front = Lazy::new(lex, state, Bitmap::new(stops), cpu);
    if lex.options.jsx {
        carve_jsx(lex, state, &mut front, cpu);
    } else {
        carve_js(lex, state, &mut front, cpu);
    }
    front.finish(state)
}

/// Classify on demand.
struct Classifier<'a> {
    lex: Lex<'a>,
    luts: NeonLuts,
    blocks: &'a [[u8; 64]],
    /// The planes in Bitmaps order then stops, and the kinds, all checked to cover nb + 1 blocks.
    planes: [*mut u64; 8],
    kinds: *mut u8,
    /// The source's block count.
    nb: usize,
    /// Blocks before this are classified or skipped.
    next: usize,
    /// The word and whitespace bits of the last classified byte.
    carry: (u64, u64),
    cpu: Neon,
}

impl Classifier<'_> {
    /// Classify the blocks before until, or with SKIP zero those wholly inside the token s..end.
    #[inline(always)]
    fn advance<const SKIP: bool>(&mut self, until: usize, s: usize, end: usize) {
        let until = until.min(self.nb);
        let first = self.next;
        if first >= until {
            return;
        }
        let (l, cpu) = (self.luts, self.cpu);
        let [st, wd, kw, op, dg, dt, ms, sp] = self.planes;
        let mut carry = self.carry;
        for b in first..until {
            let base = b << 6;
            // SAFETY: new checked every plane covers nb + 1 blocks and the kinds as many bytes.
            unsafe {
                // Leave the token's first two bytes, and with UTF-8 checks skip only ASCII blocks.
                if SKIP
                    && base >= s + 2
                    && base + 65 <= end
                    && (!self.lex.options.validate_utf8 || self.is_ascii(b))
                {
                    for plane in self.planes {
                        *plane.add(b) = 0;
                    }
                    // Scans crossing a template by its bytes read only closing brace kinds in here.
                    let brace = Vec128::splat(tk!(RBrace), cpu);
                    for k in 0..4 {
                        brace.store_unaligned(self.kinds.add(base + 16 * k));
                    }
                    // The next block's first byte is inside the token too, so its start is cleared.
                    carry = (0, 0);
                    continue;
                }
                let p = classify_block_neon(&self.blocks[b], &l, &mut carry, cpu);
                *st.add(b) = p.token_start;
                *wd.add(b) = p.word;
                *kw.add(b) = p.keyword_initial;
                *op.add(b) = p.op_char;
                *dg.add(b) = p.digit;
                *dt.add(b) = p.dot;
                *ms.add(b) = p.misc;
                *sp.add(b) = p.stops;
                let at = self.kinds.add(base);
                p.kinds[0].store_unaligned(at);
                p.kinds[1].store_unaligned(at.add(16));
                p.kinds[2].store_unaligned(at.add(32));
                p.kinds[3].store_unaligned(at.add(48));
            }
        }
        self.carry = carry;
        self.next = until;
        let rem = self.lex.src.len() & 63;
        if until == self.nb && rem != 0 {
            // The last block read PAD past n, which would mint spurious tokens past n.
            let keep = (1u64 << rem) - 1;
            for plane in self.planes {
                // SAFETY: as above, and nb - 1 is a block.
                unsafe { *plane.add(until - 1) &= keep };
            }
        }
    }

    #[inline(always)]
    fn classify_to(&mut self, until: usize) {
        self.advance::<false>(until, 0, 0);
    }

    /// Classify through byte x, returning how far the planes are classified, which is past x.
    #[inline(always)]
    fn classify_through(&mut self, x: usize) -> usize {
        self.classify_to((x >> 6) + 1);
        self.next << 6
    }

    #[inline(always)]
    fn is_ascii(&self, b: usize) -> bool {
        let cpu = self.cpu;
        let (q, _) = self.blocks[b].as_chunks::<16>();
        let any = Vec128::read_unaligned(&q[0], cpu)
            | Vec128::read_unaligned(&q[1], cpu)
            | Vec128::read_unaligned(&q[2], cpu)
            | Vec128::read_unaligned(&q[3], cpu);
        any.test_u8(0x80).is_zero()
    }
}

/// The front that classifies and walks the misc bits as carve gets to each block.
struct Lazy<'a> {
    classifier: Classifier<'a>,
    walk: MiscWalk,
    /// Carve may touch the bytes before this: they are classified and walked.
    ready_to: usize,
    /// Where carve stops outside template substitutions.
    stops: Bitmap<'a>,
    /// The misc walk's lanes, taken from the state while carve borrows it.
    diags: Vec<Diagnostic>,
    irregular_whitespaces: Vec<Span>,
    unicode_leads: Vec<u32>,
}

impl<'a> Lazy<'a> {
    #[inline(always)]
    fn new(lex: Lex<'a>, state: &mut LexState, stops: Bitmap<'a>, cpu: Neon) -> Self {
        let nb = lex.src.block_count();
        let (blocks, _) = lex.src.padded().as_chunks::<64>();
        let Bitmaps { token_start, word, keyword_initial, op_char, digit, dot, misc } =
            *lex.bitmaps;
        let all = [token_start, word, keyword_initial, op_char, digit, dot, misc, stops];
        assert!(blocks.len() >= nb && lex.kinds.len() >= (nb + 1) * 64);
        assert!(all.iter().all(|plane| plane.len() > nb));
        for plane in all {
            plane.store(nb, 0);
        }
        Self {
            classifier: Classifier {
                lex,
                // JSX's JS mode stops at the module set, which has no closing angle bracket.
                luts: NeonLuts::new(
                    lex.options.ts,
                    lex.options.source_type_module || lex.options.jsx,
                    cpu,
                ),
                blocks,
                planes: all.map(Bitmap::as_ptr),
                kinds: lex.kinds.as_ptr(),
                nb,
                next: 0,
                carry: (0, 0),
                cpu,
            },
            walk: MiscWalk::default(),
            ready_to: 0,
            stops,
            diags: Vec::new(),
            irregular_whitespaces: mem::take(&mut state.lanes.irregular_whitespaces),
            unicode_leads: mem::take(&mut state.unicode_leads),
        }
    }

    /// Walk the misc bits of the blocks before until, all of which and one more are classified.
    #[inline(always)]
    fn walk_to(&mut self, until: usize) {
        let c = &mut self.classifier;
        let until = until.min(c.nb);
        let out = &mut MiscOut {
            diags: &mut self.diags,
            irregular_whitespaces: &mut self.irregular_whitespaces,
            unicode_leads: &mut self.unicode_leads,
        };
        let (lex, nb, cpu) = (c.lex, c.nb, c.cpu);
        let ready = |x| c.classify_through(x);
        if lex.options.validate_utf8 {
            self.walk.walk::<true>(lex, out, until, ready, cpu);
        } else {
            self.walk.walk::<false>(lex, out, until, ready, cpu);
        }
        self.ready_to = if self.walk.w >= nb { usize::MAX } else { self.walk.w << 6 };
    }

    /// Classify and walk through end plus the lookahead, with SKIP zeroing blocks inside s..end.
    #[inline(never)]
    fn fill<const SKIP: bool>(&mut self, s: usize, end: usize) {
        let until = (end >> 6) + 1 + LOOKAHEAD;
        self.classifier.advance::<SKIP>(until + 1, s, end);
        self.walk_to(until);
    }

    #[inline(never)]
    fn classify_more(&mut self, w: usize) {
        self.classifier.classify_to(w + 1 + LOOKAHEAD);
    }

    /// Classify and walk the rest, and hand the misc walk's lanes back.
    #[inline(always)]
    fn finish(mut self, state: &mut LexState) -> usize {
        let nb = self.classifier.nb;
        self.classifier.classify_to(nb);
        self.walk_to(nb);
        // The eager lex walks misc before carve, so its diagnostics come first.
        if !self.diags.is_empty() {
            state.lanes.diags.splice(0..0, self.diags);
        }
        state.lanes.irregular_whitespaces = self.irregular_whitespaces;
        state.unicode_leads = self.unicode_leads;
        self.walk.escaped_ident_count
    }
}

impl Front for Lazy<'_> {
    const LAZY: bool = true;

    #[inline(always)]
    fn next_stop(&mut self, i: usize) -> Option<usize> {
        let n = self.classifier.lex.src.len();
        let mut w = i >> 6;
        let mut from = !0u64 << (i & 63);
        loop {
            if w >= self.classifier.nb {
                return Some(n);
            }
            if w >= self.classifier.next {
                self.classify_more(w);
            }
            let m = self.stops.block(w, self.classifier.cpu) & from;
            if m != 0 {
                return Some((w << 6) + m.trailing_zeros() as usize);
            }
            w += 1;
            from = !0;
        }
    }

    #[inline(always)]
    fn ready(&mut self, x: usize) -> usize {
        if x >= self.ready_to {
            self.fill::<false>(x, x);
        }
        self.ready_to
    }

    #[inline(always)]
    fn cover(&mut self, s: usize, end: usize) {
        if end >= self.ready_to {
            self.fill::<true>(s, end);
        }
    }
}
