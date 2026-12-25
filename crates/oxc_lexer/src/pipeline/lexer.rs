use oxc_simd::{Cpu, DynCpu, cpu_multiversion, cpu_version};

use crate::{
    PAD,
    options::LexOptions,
    token::{SPAN_SENTINELS, kind_bytes},
    tokens::Tokens,
};

use crate::pipeline::{
    bitmap::SPARE_BLOCKS,
    carve::carve,
    classify::classify,
    coalesce::coalesce,
    compress::{Stage, compress, lanes_post},
    kinds::Kinds,
    lex::{Lex, LexState},
    masks::Batch,
    misc::{misc_post, misc_pre, retain_code_whitespace},
    planes::OwnedPlanes,
    source::Source,
    unicode_leads::resolve_unicode_leads,
};

pub struct Lexer {
    planes: OwnedPlanes,
    stage: Box<Stage>,
    batch: Box<Batch>,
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
            planes: OwnedPlanes::default(),
            stage: Box::new(Stage::new()),
            batch: Box::new(Batch::new()),
            state: LexState::new(cpu),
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
        debug_assert!(src[n..n + PAD].iter().all(|b| *b == 0), "lexer: padding must be zeroed");
        let src = Source::new(src, n);
        // A script that hides itself from browsers without JavaScript starts with `<!--`.
        let html_comments = src.bytes().trim_ascii_start().starts_with(b"<!--");
        if !self.lex_raw(src, options, html_comments, tokens, self.cpu) {
            // Coalesce met an HTML-like comment that carve didn't look for.
            self.lex_raw(src, options, true, tokens, self.cpu);
        }
        self.state.finish(&mut tokens.lanes);
    }

    /// Returns false if carve has to look for HTML-like comments after all.
    #[cpu_multiversion]
    fn lex_raw(
        &mut self,
        src: Source,
        options: LexOptions,
        html_comments: bool,
        tokens: &mut Tokens,
        cpu: impl Cpu,
    ) -> bool {
        let Self { planes, state, stage, batch, .. } = self;
        let Tokens { kinds: out_kinds, spans: out_spans, lanes } = tokens;
        lanes.clear(cpu);
        state.begin(src.len(), &options, html_comments, cpu);
        let blocks = src.block_count() + SPARE_BLOCKS;
        planes.ensure_capacity(blocks, cpu);
        let (bitmaps, kinds) = planes.as_bitmaps_and_kinds(blocks, cpu);
        classify(src, &options, &bitmaps, kinds, &mut batch.facts, cpu);
        // SAFETY: zeroed is Eof, classify writes declared kinds or bytes in NOT_OUTPUT, and the stages
        // write only declared kinds.
        let kinds = unsafe { Kinds::new(kinds.as_flattened_mut()) };
        let lex = Lex { src, bitmaps: &bitmaps, kinds, options: &options };
        misc_pre(lex, state, lanes, cpu);
        carve(lex, state, lanes, cpu);
        coalesce(lex, state, lanes, batch, cpu);
        if state.disambiguate.html_comment_met && !html_comments && !options.jsx {
            return false;
        }
        misc_post(lex, &state.joined_escapes, cpu);
        if !lanes.irregular_whitespaces.is_empty() {
            retain_code_whitespace(bitmaps.token_start, kinds, &mut lanes.irregular_whitespaces);
        }
        let count = compress(lex, stage, out_kinds, out_spans, cpu);
        let (kinds, spans) = (kind_bytes(out_kinds), &out_spans[..count]);
        lanes_post(src.padded(), kinds, spans, src.len() as u32, lanes, batch, cpu);
        out_kinds.truncate(count + SPAN_SENTINELS);
        if !state.unicode_leads.is_empty() {
            resolve_unicode_leads(lex, &state.unicode_leads, lanes, cpu);
        }
        true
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
