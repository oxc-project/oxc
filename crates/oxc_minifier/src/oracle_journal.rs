//! Debug-only provenance for the semantic oracle's error messages.
//!
//! The oracle (see `crate::semantic_oracle`) runs after a pass flush, long
//! after the mutation that broke the bookkeeping. To point at that mutation,
//! the `TraverseCtx` helpers that mint, re-flag or drop references record
//! their caller here (through `#[track_caller]`), and every oracle walk
//! records where each live reference sits. A failure then names the pass,
//! the span of the offending node, and the helper call that last touched it.

use std::{
    fmt::{self, Write},
    panic::Location,
};

use rustc_hash::FxHashMap;

use oxc_index::IndexVec;
use oxc_semantic::Scoping;
use oxc_span::Span;
use oxc_syntax::{reference::ReferenceId, symbol::SymbolId};

/// The compression pass that is running, or whose changes are being flushed.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PassLabel {
    Normalize,
    /// Peephole passes, counted from 1.
    Peephole(u32),
}

impl fmt::Display for PassLabel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Normalize => f.write_str("Normalize"),
            Self::Peephole(n) => write!(f, "peephole pass {n}"),
        }
    }
}

/// Formats a span as `start..end`.
pub struct At(pub Span);

impl fmt::Display for At {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}..{}", self.0.start, self.0.end)
    }
}

#[derive(Clone, Copy)]
pub enum ReferenceEventKind {
    Minted,
    MarkedRead,
    MarkedMemberWriteTarget,
    Dropped,
}

/// The last helper call that changed a reference's bookkeeping.
#[derive(Clone, Copy)]
pub struct ReferenceEvent {
    kind: ReferenceEventKind,
    pass: PassLabel,
    location: &'static Location<'static>,
}

impl fmt::Display for ReferenceEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let action = match self.kind {
            ReferenceEventKind::Minted => "minted",
            ReferenceEventKind::MarkedRead => "marked read",
            ReferenceEventKind::MarkedMemberWriteTarget => "marked member write target",
            ReferenceEventKind::Dropped => "dropped",
        };
        write!(f, "{action} in {} at {}", self.pass, self.location)
    }
}

pub struct OracleJournal {
    pass: PassLabel,
    /// Where each reference was last seen in the program, indexed by
    /// `ReferenceId`. Seeded before Normalize and refreshed by every oracle
    /// walk, so a reference that vanished without a helper still has a span.
    reference_spans: IndexVec<ReferenceId, Span>,
    reference_events: FxHashMap<ReferenceId, ReferenceEvent>,
    /// Helper calls that dropped a declaration of a redeclared symbol.
    declaration_drops: FxHashMap<(SymbolId, Span), ReferenceEvent>,
}

impl OracleJournal {
    pub fn new(references_len: usize) -> Self {
        Self {
            pass: PassLabel::Normalize,
            reference_spans: IndexVec::from_vec(vec![Span::default(); references_len]),
            reference_events: FxHashMap::default(),
            declaration_drops: FxHashMap::default(),
        }
    }

    pub fn pass(&self) -> PassLabel {
        self.pass
    }

    /// Start the next peephole pass.
    pub fn next_peephole_pass(&mut self) {
        self.pass = match self.pass {
            PassLabel::Normalize => PassLabel::Peephole(1),
            PassLabel::Peephole(n) => PassLabel::Peephole(n + 1),
        };
    }

    pub fn record_reference(
        &mut self,
        reference_id: ReferenceId,
        kind: ReferenceEventKind,
        location: &'static Location<'static>,
    ) {
        self.reference_events
            .insert(reference_id, ReferenceEvent { kind, pass: self.pass, location });
    }

    pub fn record_declaration_drop(
        &mut self,
        declaration: (SymbolId, Span),
        location: &'static Location<'static>,
    ) {
        self.declaration_drops.insert(
            declaration,
            ReferenceEvent { kind: ReferenceEventKind::Dropped, pass: self.pass, location },
        );
    }

    pub fn record_span(&mut self, reference_id: ReferenceId, span: Span) {
        if reference_id.index() >= self.reference_spans.len() {
            self.reference_spans.resize(reference_id.index() + 1, Span::default());
        }
        self.reference_spans[reference_id] = span;
    }

    /// `at <span>` where the reference was last seen, if it ever was.
    pub fn describe_span(&self, reference_id: ReferenceId) -> String {
        match self.reference_spans.get(reference_id) {
            Some(&span) if !span.is_unspanned() => format!(" at {}", At(span)),
            _ => String::new(),
        }
    }

    /// `; last <event>` for the reference's last recorded helper call.
    pub fn describe_reference(&self, reference_id: ReferenceId) -> String {
        self.reference_events
            .get(&reference_id)
            .map_or_else(String::new, |event| format!("; last {event}"))
    }

    pub fn describe_declaration(&self, declaration: (SymbolId, Span)) -> String {
        self.declaration_drops
            .get(&declaration)
            .map_or_else(String::new, |event| format!("; {event}"))
    }

    /// One line per resolved reference of `symbol_id` with its last span and
    /// helper call, for usage-table mismatches.
    pub fn describe_symbol_references(&self, scoping: &Scoping, symbol_id: SymbolId) -> String {
        let mut out = String::new();
        for &reference_id in scoping.get_resolved_reference_ids(symbol_id) {
            let flags = scoping.get_reference(reference_id).flags();
            let _ = write!(
                out,
                "\n  reference {} ({flags:?}){}{}",
                reference_id.index(),
                self.describe_span(reference_id),
                self.describe_reference(reference_id),
            );
        }
        out
    }
}
