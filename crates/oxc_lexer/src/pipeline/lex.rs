use oxc_simd::{Cpu, DynCpu, cpu_multiversion, cpu_version};

use crate::{error::DiagCode, options::LexOptions};

use crate::pipeline::{
    bitmap::Bitmaps,
    carve::{JsxFrame, Substitutions},
    disambiguate::DisambiguateState,
    kinds::Kinds,
    lanes::Lanes,
    source::Source,
};

/// One lex as the stages see it: the source, the options and the per-block buffers.
#[derive(Clone, Copy)]
pub(super) struct Lex<'a> {
    pub src: Source<'a>,
    pub bitmaps: &'a Bitmaps<'a>,
    pub kinds: Kinds<'a>,
    pub options: &'a LexOptions,
}

/// What the stages keep across a lex besides the per-block buffers.
pub(super) struct LexState {
    /// What the disambiguation questions learn across the lex.
    pub disambiguate: DisambiguateState,
    /// Blocks with non-ASCII chars and the bits of their first bytes, checked as identifier chars once
    /// the tokens are known.
    pub unicode_leads: Vec<(u32, u64)>,
    /// Backslashes of Unicode escapes right after a word char, which may go on an identifier.
    pub joined_escapes: Vec<u32>,
    /// Ranges lexed content-blind (the tsx type-argument skip), whose diagnostics are dropped.
    pub diag_suppress: Vec<(u32, u32)>,
    /// Carve's nesting stacks.
    pub substitutions: Substitutions,
    pub jsx_stack: Vec<JsxFrame>,
    /// Whether carve looks for HTML-like comments. Set if coalesce met one, which restarts the lex.
    pub html_comments: bool,
}

impl LexState {
    #[cpu_version(Generic)]
    pub fn new(cpu: DynCpu) -> Self {
        Self {
            disambiguate: DisambiguateState::new(cpu),
            unicode_leads: Vec::new(),
            joined_escapes: Vec::new(),
            diag_suppress: Vec::new(),
            substitutions: Substitutions::default(),
            jsx_stack: Vec::new(),
            html_comments: false,
        }
    }

    /// Start a lex of n bytes.
    #[cpu_multiversion]
    pub fn begin(&mut self, n: usize, options: &LexOptions, html_comments: bool, cpu: impl Cpu) {
        self.disambiguate.begin(n, options.ts, options.source_type_module, cpu);
        self.unicode_leads.clear();
        self.joined_escapes.clear();
        self.diag_suppress.clear();
        self.html_comments = html_comments;
    }

    /// Drop diagnostics in suppressed ranges.
    #[cpu_version(Generic)]
    pub fn finish(&self, lanes: &mut Lanes) {
        if !self.diag_suppress.is_empty() {
            // InvalidUtf8 survives a dropped range, or invalid UTF-8 could lex with no diagnostic.
            let ranges = &self.diag_suppress;
            lanes.diags.retain(|d| {
                d.code == DiagCode::InvalidUtf8
                    || !ranges.iter().any(|&(a, b)| d.off >= a && d.off < b)
            });
        }
    }
}
