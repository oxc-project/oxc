use std::mem;

use oxc_simd::{Cpu, DynCpu, cpu_multiversion, cpu_version};
use oxc_span::Span;

use crate::{
    PAD,
    options::LexOptions,
    token::{TokenKind, kind_bytes},
    tokens::Tokens,
};

use crate::pipeline::{
    bitmap::{Bitmap, Bitmaps},
    carve::carve,
    classify::{Planes, classify},
    coalesce::{BATCH_SLOTS, coalesce},
    compress::{STAGE_CAP, compress, lanes_post},
    kinds::Kinds,
    lex::{Lex, LexState},
    misc::{misc_post, misc_pre, retain_code_whitespace},
    source::Source,
};

pub struct Lexer {
    token_start: Vec<u64>,
    word: Vec<u64>,
    keyword_initial: Vec<u64>,
    op_char: Vec<u64>,
    digit: Vec<u64>,
    dot: Vec<u64>,
    misc: Vec<u64>,
    kinds: Vec<u8>,
    kw_candidates: Vec<u32>,
    events: Vec<u32>,
    block_capacity: usize,
    stage_pos: Box<[u32; STAGE_CAP]>,
    stage_kind: Box<[u8; STAGE_CAP]>,
    pub(super) state: LexState,
    cpu: DynCpu,
}

impl Lexer {
    /// Create a new [`Lexer`].
    #[cpu_version(Generic)]
    pub fn new() -> Lexer {
        // Tests and conformance must use `Lexer::new_with_cpu` so that they test both AVX2
        // and generic implementations on x86_64, using the `DynCpu` provided by `#[test_cpus]`
        if cfg!(any(test, feature = "testing")) {
            panic!(
                "Tests must use `Lexer::new_with_cpu` or `testing::lex_with_cpu`, not `Lexer::new`"
            );
        }

        #[expect(clippy::disallowed_methods, reason = "tests call `new_with_cpu` instead")]
        let cpu = DynCpu::detect();
        Self::new_with_cpu(cpu)
    }

    /// Create a new [`Lexer`] with specified CPU feature set.
    ///
    /// Should only be called directly by tests. Use [`new`] for production code.
    ///
    /// [`new`]: Self::new
    #[cpu_version(Generic)]
    #[inline]
    pub(crate) fn new_with_cpu(cpu: DynCpu) -> Lexer {
        Lexer {
            token_start: Vec::new(),
            word: Vec::new(),
            keyword_initial: Vec::new(),
            op_char: Vec::new(),
            digit: Vec::new(),
            dot: Vec::new(),
            misc: Vec::new(),
            kinds: Vec::new(),
            kw_candidates: Vec::new(),
            events: Vec::new(),
            block_capacity: 0,
            stage_pos: Box::new([0; STAGE_CAP]),
            stage_kind: Box::new([0; STAGE_CAP]),
            state: LexState::default(),
            cpu,
        }
    }

    /// # Panics
    ///
    /// Panics if `src` does not extend at least [`PAD`] zeroed bytes past `n`.
    #[cpu_version(Generic)]
    pub fn lex(&mut self, src: &[u8], n: usize, options: LexOptions, tokens: &mut Tokens) {
        // `n.saturating_add(PAD)` not `n + PAD` to ensure this assertion catches
        // e.g. `src.len() == 100, n == usize::MAX`, where `n + PAD` would wrap around to `PAD - 1`
        // so `src.len() >= n + PAD` would be true.
        // Slices are at most `isize::MAX` bytes, so cannot be >= a saturated `usize::MAX`.
        assert!(
            src.len() >= n.saturating_add(PAD),
            "lexer: src must have >= {PAD} bytes of padding past len {n}"
        );
        let src = Source::new(src, n);
        // Lend the caller's lane buffers to the stages, so they fill them in place.
        self.state.begin(mem::take(&mut tokens.lanes), src.len(), &options, self.cpu);
        let count = self.lex_raw(src, &mut tokens.kinds, &mut tokens.spans, options, self.cpu);
        tokens.lanes =
            self.state.finish(src.bytes(), &tokens.kinds[..count], &tokens.spans[..count]);
    }

    #[cpu_multiversion]
    fn lex_raw(
        &mut self,
        src: Source,
        out_kinds: &mut Vec<TokenKind>,
        out_spans: &mut Vec<Span>,
        options: LexOptions,
        cpu: impl Cpu,
    ) -> usize {
        self.ensure(src, cpu);
        let planes = Planes {
            token_start: &mut self.token_start,
            word: &mut self.word,
            keyword_initial: &mut self.keyword_initial,
            op_char: &mut self.op_char,
            digit: &mut self.digit,
            dot: &mut self.dot,
            misc: &mut self.misc,
            kinds: self.kinds.as_chunks_mut().0,
        };
        // Only TS input gets the TS keyword initials.
        classify(src, options.ts, planes, cpu);

        let bitmaps = &Bitmaps {
            token_start: Bitmap::new(&mut self.token_start),
            word: Bitmap::new(&mut self.word),
            keyword_initial: Bitmap::new(&mut self.keyword_initial),
            op_char: Bitmap::new(&mut self.op_char),
            digit: Bitmap::new(&mut self.digit),
            dot: Bitmap::new(&mut self.dot),
            misc: Bitmap::new(&mut self.misc),
        };
        // SAFETY: zeroed is Eof, and classify and the stages write only declared kinds.
        let kinds = unsafe { Kinds::new(&mut self.kinds) };
        let lex = Lex { src, bitmaps, kinds, options: &options };
        if src.len() == 0 {
            return compress(
                lex,
                &mut self.stage_pos,
                &mut self.stage_kind,
                out_kinds,
                out_spans,
                cpu,
            );
        }
        let escaped_ident_count = misc_pre(lex, &mut self.state, cpu);
        carve(lex, &mut self.state, cpu);
        coalesce(lex, &mut self.kw_candidates, &mut self.events, &mut self.state, cpu);
        misc_post(lex, escaped_ident_count, cpu);
        if !self.state.lanes.irregular_whitespaces.is_empty() {
            let spans = &mut self.state.lanes.irregular_whitespaces;
            retain_code_whitespace(bitmaps.token_start, kinds, spans);
        }
        let count =
            compress(lex, &mut self.stage_pos, &mut self.stage_kind, out_kinds, out_spans, cpu);
        let (values, spans) = (kind_bytes(&out_kinds[..count]), &out_spans[..count]);
        lanes_post(src.padded(), values, spans, src.len() as u32, &mut self.state.lanes, cpu);
        count
    }

    /// Grow the scratch buffers to fit `src`, if they're too small.
    #[cpu_multiversion]
    fn ensure(&mut self, src: Source, _cpu: impl Cpu) {
        // One spare block past the source, which the bit scans may read
        let blocks = src.block_count() + 1;
        if self.block_capacity < blocks {
            self.grow_blocks(blocks);
        }

        if self.kw_candidates.is_empty() {
            self.init_batches();
        }
    }

    /// Replace the plane buffers with zeroed ones holding at least `blocks` blocks.
    #[cpu_version(Generic)]
    #[cold]
    #[inline(never)]
    fn grow_blocks(&mut self, blocks: usize) {
        // On wasm32, allocate exactly `blocks` blocks, because linear memory never shrinks
        // once grown. On other platforms, at least double the size, so a reused `Lexer`
        // doesn't reallocate every time it gets a source a bit longer than any before.
        let new_blocks = cfg_select! {
            target_arch = "wasm32" => blocks,
            _ => blocks.max(self.block_capacity * 2),
        };

        // Reset capacity before freeing so that, if an allocation failure unwinds,
        // `ensure` calls this function again next time
        self.block_capacity = 0;

        // Free all old scratch buffers before allocating new ones, rather than reallocating.
        // Their contents are stale, so copying them would be wasted work, and the allocator
        // can reuse their space (in wasm linear memory, dlmalloc can coalesce them).
        self.token_start = Vec::new();
        self.word = Vec::new();
        self.keyword_initial = Vec::new();
        self.op_char = Vec::new();
        self.digit = Vec::new();
        self.dot = Vec::new();
        self.misc = Vec::new();
        self.kinds = Vec::new();

        self.token_start = vec![0; new_blocks];
        self.word = vec![0; new_blocks];
        self.keyword_initial = vec![0; new_blocks];
        self.op_char = vec![0; new_blocks];
        self.digit = vec![0; new_blocks];
        self.dot = vec![0; new_blocks];
        self.misc = vec![0; new_blocks];
        self.kinds = vec![0; new_blocks * 64];

        self.block_capacity = new_blocks;
    }

    /// Allocate the zeroed keyword candidate and event buffers.
    #[cpu_version(Generic)]
    #[cold]
    #[inline(never)]
    fn init_batches(&mut self) {
        self.kw_candidates = vec![0; BATCH_SLOTS];
        self.events = vec![0; BATCH_SLOTS];
    }
}

impl Default for Lexer {
    #[cpu_version(Generic)]
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use oxc_simd::{DynCpu, test_cpus};

    use crate::{LexOptions, PAD, Tokens};

    use super::Lexer;

    #[test_cpus]
    #[should_panic(expected = "bytes of padding past len")]
    fn lex_panics_if_n_plus_pad_overflows(cpu: DynCpu) {
        let src = [0; PAD];
        let mut tokens = Tokens::new();
        Lexer::new_with_cpu(cpu).lex(&src, usize::MAX, LexOptions::default(), &mut tokens);
    }
}
