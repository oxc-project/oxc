use std::mem;

use oxc_data_structures::box_macros::boxed_array;
use oxc_simd::{Cpu, DynCpu, cpu_multiversion, cpu_version};
use oxc_span::Span;

use crate::{
    PAD,
    options::LexOptions,
    token::{TokenKind, kind_bytes},
    tokens::Tokens,
};

use crate::pipeline::{
    carve::carve,
    classify::classify,
    coalesce::{BATCH_SLOTS, coalesce},
    compress::{STAGE_CAP, compress, lanes_post},
    kinds::Kinds,
    lex::{Lex, LexState},
    misc::{misc_post, misc_pre, retain_code_whitespace},
    planes::OwnedPlanes,
    source::Source,
};

pub struct Lexer {
    planes: OwnedPlanes,
    kw_candidates: Box<[u32; BATCH_SLOTS]>,
    events: Box<[u32; BATCH_SLOTS]>,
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
            planes: OwnedPlanes::default(),
            kw_candidates: boxed_array![0; BATCH_SLOTS],
            events: boxed_array![0; BATCH_SLOTS],
            stage_pos: boxed_array![0; STAGE_CAP],
            stage_kind: boxed_array![0; STAGE_CAP],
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
        let src = Source::new(src, n);
        // Lend the caller's lane buffers to the stages, so they fill them in place.
        self.state.begin(mem::take(&mut tokens.lanes), src.len(), &options, self.cpu);
        // A script that hides itself from browsers without JavaScript starts with `<!--`.
        self.state.html_comments = src.bytes().trim_ascii_start().starts_with(b"<!--");
        let (kinds, spans) = (&mut tokens.kinds, &mut tokens.spans);
        let count = self.lex_raw(src, kinds, spans, options, self.cpu).unwrap_or_else(|| {
            // Coalesce met an HTML-like comment that carve didn't look for.
            let lanes = mem::take(&mut self.state.lanes);
            self.state.begin(lanes, src.len(), &options, self.cpu);
            self.state.html_comments = true;
            self.lex_raw(src, kinds, spans, options, self.cpu).unwrap()
        });
        tokens.lanes =
            self.state.finish(src.bytes(), &tokens.kinds[..count], &tokens.spans[..count]);
    }

    /// Returns the number of tokens, or None if carve has to look for HTML-like comments after all.
    #[cpu_multiversion]
    fn lex_raw(
        &mut self,
        src: Source,
        out_kinds: &mut Vec<TokenKind>,
        out_spans: &mut Vec<Span>,
        options: LexOptions,
        cpu: impl Cpu,
    ) -> Option<usize> {
        // One spare block past the source, which the bit scans may read.
        self.planes.ensure_capacity(src.block_count() + 1, cpu);

        // Only TS input gets the TS keyword initials.
        classify(src, options.ts, self.planes.as_planes(cpu), cpu);

        let (bitmaps, kinds) = self.planes.as_bitmaps_and_kinds(cpu);
        // SAFETY: zeroed is Eof, and classify and the stages write only declared kinds.
        let kinds = unsafe { Kinds::new(kinds) };
        let lex = Lex { src, bitmaps: &bitmaps, kinds, options: &options };
        if src.len() == 0 {
            return Some(compress(
                lex,
                &mut self.stage_pos,
                &mut self.stage_kind,
                out_kinds,
                out_spans,
                cpu,
            ));
        }
        let escaped_ident_count = misc_pre(lex, &mut self.state, cpu);
        carve(lex, &mut self.state, cpu);
        coalesce(lex, &mut self.kw_candidates, &mut self.events, &mut self.state, cpu);
        if self.state.disambiguate.html_comment_met && !self.state.html_comments && !options.jsx {
            return None;
        }
        misc_post(lex, escaped_ident_count, cpu);
        if !self.state.lanes.irregular_whitespaces.is_empty() {
            let spans = &mut self.state.lanes.irregular_whitespaces;
            retain_code_whitespace(bitmaps.token_start, kinds, spans);
        }
        let count =
            compress(lex, &mut self.stage_pos, &mut self.stage_kind, out_kinds, out_spans, cpu);
        let (values, spans) = (kind_bytes(&out_kinds[..count]), &out_spans[..count]);
        lanes_post(src.padded(), values, spans, src.len() as u32, &mut self.state.lanes, cpu);
        Some(count)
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
