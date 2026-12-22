//! Minifier-owned symbol data, grouped by storage lifetime and density.

use std::cell::Cell;

use rustc_hash::FxHashMap;

use oxc_allocator::{Allocator, ArenaHashMap, ArenaVec, BitSet};
use oxc_index::IndexVec;
use oxc_semantic::Scoping;
use oxc_span::SourceType;
use oxc_syntax::{reference::ReferenceFlags, symbol::SymbolId};

use crate::{
    CompressOptions,
    peephole::{InlineFunction, ObjectReads},
    symbol_liveness::SymbolLiveness,
    symbol_metadata::{FunctionSummary, MemberWriteEffect, PersistentSymbolMetadata},
    symbol_value::{ReferenceCounts, SymbolValue},
};

/// Fact tracking that a [`Mode`](crate::state::Mode) selects.
pub trait FactReadsLike<'a> {
    fn new(symbols_len: usize, allocator: &'a Allocator) -> Self;
    fn reset(&mut self);
    fn is_enabled(&self) -> bool;
    fn query(&self, symbol_id: SymbolId, bits: u8);
    fn queried(&self, symbol_id: SymbolId, bits: u8) -> bool;
    fn mark(&mut self, symbol_id: SymbolId, counts: ReferenceCounts, bits: u8);
    fn counts_changed(
        &mut self,
        symbol_id: SymbolId,
        before: ReferenceCounts,
        after: ReferenceCounts,
        kind: u8,
    );
    fn any_read_changed(&self, usage: &[ReferenceCounts]) -> bool;
}

/// Full mode asks for another pass after any AST change, so it tracks nothing.
pub struct NoFactReads;

impl<'a> FactReadsLike<'a> for NoFactReads {
    fn new(_symbols_len: usize, _allocator: &'a Allocator) -> Self {
        Self
    }
    fn reset(&mut self) {}
    fn is_enabled(&self) -> bool {
        false
    }
    fn query(&self, _symbol_id: SymbolId, _bits: u8) {}
    fn queried(&self, _symbol_id: SymbolId, _bits: u8) -> bool {
        false
    }
    fn mark(&mut self, _symbol_id: SymbolId, _counts: ReferenceCounts, _bits: u8) {}
    fn counts_changed(
        &mut self,
        _symbol_id: SymbolId,
        _before: ReferenceCounts,
        _after: ReferenceCounts,
        _kind: u8,
    ) {
    }
    fn any_read_changed(&self, _usage: &[ReferenceCounts]) -> bool {
        false
    }
}

/// Symbol-indexed data owned by the minifier.
///
/// The fields stay separate because they have different storage and reset
/// contracts:
/// - `usage` is dense and lives for the whole run, kept in step with the
///   references in the AST by the `TraverseCtx` helpers;
/// - `values` and `seen_references` are dense scratch rebuilt for each peephole pass;
/// - `persistent` is dense metadata retained across passes;
/// - `liveness` is stable observability metadata plus optional graph results.
pub struct SymbolState<'a, F = NoFactReads> {
    /// Read/write counts of each symbol's references that are still in the AST.
    ///
    /// Built once from `Scoping`, then kept current by the helpers that
    /// change references: minting one records it, adding `Read` to one
    /// records the read, and dropping a subtree forgets its references at
    /// once. `Scoping` keeps dropped references until the pass flush, so
    /// after every flush the counts equal `Scoping`'s resolved references
    /// (checked by the semantic oracle).
    usage: ArenaVec<'a, ReferenceCounts>,
    /// Per-pass scratch indexed directly by dense semantic symbol IDs.
    ///
    /// Sized once from `Scoping::symbols_len()`; no minifier pass mints new
    /// symbols, so indexed writes intentionally panic if that contract changes.
    values: IndexVec<SymbolId, Option<SymbolValue<'a>>>,
    pub(crate) seen_references: BitSet<'a>,
    pub(crate) inline_functions: ArenaHashMap<'a, SymbolId, InlineFunction<'a>>,
    pub(crate) object_reads: FxHashMap<SymbolId, ObjectReads<'a>>,
    persistent: ArenaVec<'a, PersistentSymbolMetadata>,
    liveness: Option<SymbolLiveness<'a>>,
    /// Which symbol facts this pass read, and which of them changed afterwards.
    fact_reads: F,
}

fn filled<T: Clone>(len: usize, value: T, allocator: &Allocator) -> ArenaVec<'_, T> {
    let mut vec = ArenaVec::with_capacity_in(len, &allocator);
    vec.resize(len, value);
    vec
}

/// Per-pass record of the symbol facts that decisions read and the changes
/// that may make those reads stale, so the fixed-point loop can tell whether
/// another pass can decide anything differently. See
/// [Demand-driven passes](../docs/CORRECTNESS.md#demand-driven-passes).
///
/// The query bits are `Cell`s because the queries take `&self`. Each query
/// costs one byte update; everything else runs only when a count changes.
/// Full mode uses [`NoFactReads`] and does not instantiate this tracker.
pub struct FactReads<'a> {
    /// Queries of and changes to each symbol this pass.
    facts: ArenaVec<'a, SymbolFacts>,
    changed: ArenaVec<'a, SymbolId>,
}

#[derive(Clone, Default)]
struct SymbolFacts {
    /// [`query`] bits.
    queries: Cell<u8>,
    /// [`change`] bits.
    bits: u8,
    /// The symbol's [`ReferenceCounts::bucket`] before its first change.
    pass_start_bucket: u8,
}

mod query {
    /// A decision read the symbol's counts, value or function summary.
    pub const ANY: u8 = 1 << 0;
    /// A decision read the symbol's function summary.
    pub const SUMMARY: u8 = 1 << 1;
    /// A decision read counts that include references dropped this pass:
    /// `Scoping` keeps them until the flush, and a value's writes stay
    /// counted until the next pass (see `SymbolValue::written`). Only the
    /// count's `ReferenceCounts::bucket` matters to these queries.
    pub const PASS_START_COUNTS: u8 = 1 << 2;
    /// A decision inspected `Scoping`'s individual references (their scopes,
    /// flags or exact number), so dropping any of them may change the answer.
    pub const PASS_START_REFERENCES: u8 = 1 << 3;
    /// Not a read: the value of a `var` was withheld because its declaration
    /// is not a direct item of the function or program body.
    pub const WITHHELD_BY_POSITION: u8 = 1 << 4;
}

mod change {
    pub const FORGOT: u8 = 1 << 0;
    pub const MINTED: u8 = 1 << 1;
    /// A count crossed a bucket boundary, or the function summary got
    /// stronger, after a decision read it.
    pub const STALE: u8 = 1 << 2;
    pub const BINDING_DROPPED: u8 = 1 << 3;
    pub const BINDING_REEMITTED: u8 = 1 << 4;
    /// The next pass will know a value for the symbol that this pass doesn't.
    pub const VALUE_IMPROVED: u8 = 1 << 5;
}

impl<'a> FactReads<'a> {
    fn new(symbols_len: usize, allocator: &'a Allocator) -> Self {
        Self {
            facts: filled(symbols_len, SymbolFacts::default(), allocator),
            changed: ArenaVec::new_in(&allocator),
        }
    }

    fn reset(&mut self) {
        self.facts.fill(SymbolFacts::default());
        self.changed.clear();
    }

    #[inline]
    fn query(&self, symbol_id: SymbolId, bits: u8) {
        let queries = &self.facts[symbol_id.index()].queries;
        queries.set(queries.get() | bits);
    }

    #[inline]
    fn queried(&self, symbol_id: SymbolId, bits: u8) -> bool {
        self.facts[symbol_id.index()].queries.get() & bits != 0
    }

    /// Set `bits` for `symbol_id`. `counts` must be the symbol's counts before
    /// whatever change `bits` describes.
    #[inline]
    fn mark(&mut self, symbol_id: SymbolId, counts: ReferenceCounts, bits: u8) {
        let changes = &mut self.facts[symbol_id.index()];
        if changes.bits == 0 {
            changes.pass_start_bucket = counts.bucket();
            self.changed.push(symbol_id);
        }
        changes.bits |= bits;
    }

    /// Record that `symbol_id`'s counts changed from `before` to `after`.
    ///
    /// Only a lost reference can make an earlier read stale: a decision that
    /// saw fewer references than the symbol ends the pass with is still valid,
    /// because a reference never enables an optimization.
    #[inline]
    fn counts_changed(
        &mut self,
        symbol_id: SymbolId,
        before: ReferenceCounts,
        after: ReferenceCounts,
        kind: u8,
    ) {
        let mut bits = kind;
        if kind & change::FORGOT != 0
            && self.queried(symbol_id, query::ANY)
            && before.bucket() != after.bucket()
        {
            bits |= change::STALE;
        }
        self.mark(symbol_id, before, bits);
    }

    fn any_read_changed(&self, usage: &[ReferenceCounts]) -> bool {
        self.changed.iter().any(|&symbol_id| {
            let index = symbol_id.index();
            let SymbolFacts { bits, pass_start_bucket, .. } = self.facts[index];
            if bits & (change::BINDING_DROPPED | change::BINDING_REEMITTED)
                == change::BINDING_DROPPED
            {
                return false;
            }
            bits & change::STALE != 0
                || (bits & change::VALUE_IMPROVED != 0 && usage[index].has_reads())
                || (bits & change::FORGOT != 0
                    && self.queried(symbol_id, query::PASS_START_REFERENCES))
                || (self.queried(symbol_id, query::PASS_START_COUNTS)
                    && (usage[index].bucket() != pass_start_bucket
                        || bits & (change::FORGOT | change::MINTED)
                            == change::FORGOT | change::MINTED))
        })
    }
}

impl<'a> FactReadsLike<'a> for FactReads<'a> {
    #[inline]
    fn new(symbols_len: usize, allocator: &'a Allocator) -> Self {
        Self::new(symbols_len, allocator)
    }
    #[inline]
    fn reset(&mut self) {
        Self::reset(self);
    }
    #[inline]
    fn is_enabled(&self) -> bool {
        true
    }
    #[inline]
    fn query(&self, symbol_id: SymbolId, bits: u8) {
        Self::query(self, symbol_id, bits);
    }
    #[inline]
    fn queried(&self, symbol_id: SymbolId, bits: u8) -> bool {
        Self::queried(self, symbol_id, bits)
    }
    #[inline]
    fn mark(&mut self, symbol_id: SymbolId, counts: ReferenceCounts, bits: u8) {
        Self::mark(self, symbol_id, counts, bits);
    }
    #[inline]
    fn counts_changed(
        &mut self,
        symbol_id: SymbolId,
        before: ReferenceCounts,
        after: ReferenceCounts,
        kind: u8,
    ) {
        Self::counts_changed(self, symbol_id, before, after, kind);
    }
    #[inline]
    fn any_read_changed(&self, usage: &[ReferenceCounts]) -> bool {
        Self::any_read_changed(self, usage)
    }
}

impl<'a, F: FactReadsLike<'a>> SymbolState<'a, F> {
    /// The fact-tracking implementation is selected statically by `F`.
    pub fn new(
        source_type: SourceType,
        options: &CompressOptions,
        scoping: &Scoping,
        allocator: &'a Allocator,
    ) -> Self {
        let mut values = IndexVec::with_capacity(scoping.symbols_len());
        values.resize_with(scoping.symbols_len(), || None);
        // One bump allocation sized from the exact symbol count.
        let usage = ArenaVec::from_iter_in(
            scoping.resolved_references().map(|reference_ids| {
                let mut counts = ReferenceCounts::default();
                for &reference_id in reference_ids {
                    counts.record(scoping.get_reference(reference_id).flags());
                }
                counts
            }),
            &allocator,
        );
        Self {
            usage,
            values,
            seen_references: BitSet::new_in(scoping.symbols_len(), allocator),
            inline_functions: ArenaHashMap::new_in(allocator),
            object_reads: FxHashMap::default(),
            persistent: ArenaVec::from_iter_in(
                scoping.symbol_ids().map(|_| PersistentSymbolMetadata::default()),
                &allocator,
            ),
            liveness: SymbolLiveness::new_if_enabled(source_type, options, scoping, allocator),
            fact_reads: F::new(scoping.symbols_len(), allocator),
        }
    }

    /// Clear values without releasing the buffer so the next pass stays on
    /// the indexed-write fast path.
    pub fn reset_values(&mut self) {
        self.seen_references.clear();
        for value in &mut self.values {
            *value = None;
        }
        self.fact_reads.reset();
    }

    #[inline]
    pub fn init_value(&mut self, symbol_id: SymbolId, value: SymbolValue<'a>) {
        self.values[symbol_id] = Some(value);
    }

    #[inline]
    pub fn value(&self, symbol_id: SymbolId) -> Option<&SymbolValue<'a>> {
        self.fact_reads.query(symbol_id, query::ANY);
        self.values.get(symbol_id)?.as_ref()
    }

    /// [`Self::value`] for a caller that already read [`Self::references`].
    #[inline]
    pub(crate) fn value_after_references(&self, symbol_id: SymbolId) -> Option<&SymbolValue<'a>> {
        self.values.get(symbol_id)?.as_ref()
    }

    /// Whether this pass knows a constant value for `symbol_id`. Makes no
    /// optimization decision, so it records no read.
    pub(crate) fn has_initialized_constant(&self, symbol_id: SymbolId) -> bool {
        self.values
            .get(symbol_id)
            .and_then(Option::as_ref)
            .is_some_and(|value| value.initialized_constant().is_some())
    }

    /// Record that the next pass will know a constant or fresh value for
    /// `symbol_id` that this pass doesn't, so reads left at the end of this
    /// pass may fold.
    pub(crate) fn mark_value_improved(&mut self, symbol_id: SymbolId) {
        let counts = self.usage[symbol_id.index()];
        self.fact_reads.mark(symbol_id, counts, change::VALUE_IMPROVED);
    }

    /// Record that `symbol_id`'s initializer would give it a value if its
    /// `var` declaration were a direct item of the body.
    #[inline]
    pub(crate) fn mark_value_withheld_by_position(&self, symbol_id: SymbolId) {
        self.fact_reads.query(symbol_id, query::WITHHELD_BY_POSITION);
    }

    /// Whether [`Self::mark_value_withheld_by_position`] was called this pass.
    #[inline]
    pub(crate) fn value_was_withheld_by_position(&self, symbol_id: SymbolId) -> bool {
        self.fact_reads.queried(symbol_id, query::WITHHELD_BY_POSITION)
    }

    /// Counts of `symbol_id`'s references that are still in the AST.
    ///
    /// With an initialized value, a write dropped this pass still counts:
    /// see [`SymbolValue::written`].
    #[inline]
    pub fn references(&self, symbol_id: SymbolId) -> ReferenceCounts {
        self.fact_reads.query(symbol_id, query::ANY | query::PASS_START_COUNTS);
        let counts = self.usage[symbol_id.index()];
        match self.values[symbol_id].as_ref() {
            Some(value) => counts.with_written(value.written),
            None => counts,
        }
    }

    /// Counts of `symbol_id`'s references that are still in the AST, without
    /// the per-pass write rule of [`Self::references`].
    #[inline]
    pub fn usage(&self, symbol_id: SymbolId) -> ReferenceCounts {
        self.fact_reads.query(symbol_id, query::ANY);
        self.usage[symbol_id.index()]
    }

    /// [`Self::usage`] for checks that make no optimization decision.
    #[cfg(debug_assertions)]
    #[inline]
    pub(crate) fn usage_untracked(&self, symbol_id: SymbolId) -> ReferenceCounts {
        self.usage[symbol_id.index()]
    }

    /// Record that a decision read `Scoping`'s view of `symbol_id`'s
    /// references, which still includes those dropped this pass, and only
    /// compared their number with zero, one or two.
    #[inline]
    pub(crate) fn mark_pass_start_counts_queried(&self, symbol_id: SymbolId) {
        self.fact_reads.query(symbol_id, query::ANY | query::PASS_START_COUNTS);
    }

    /// Record that a decision inspected `Scoping`'s individual references to
    /// `symbol_id`, which still include those dropped this pass.
    #[inline]
    pub(crate) fn mark_pass_start_references_queried(&self, symbol_id: SymbolId) {
        self.fact_reads.query(symbol_id, query::ANY | query::PASS_START_REFERENCES);
    }

    /// Record that the binding of `symbol_id` left the AST with a dropped
    /// subtree. Facts about a removed binding can no longer drive a decision.
    #[inline]
    pub(crate) fn mark_binding_dropped(&mut self, symbol_id: SymbolId) {
        let counts = self.usage[symbol_id.index()];
        self.fact_reads.mark(symbol_id, counts, change::BINDING_DROPPED);
    }

    /// Record that `KeepVar` declared `symbol_id` again after dropping it.
    #[inline]
    pub(crate) fn mark_binding_reemitted(&mut self, symbol_id: SymbolId) {
        let counts = self.usage[symbol_id.index()];
        self.fact_reads.mark(symbol_id, counts, change::BINDING_REEMITTED);
    }

    /// Whether a fact some decision read this pass has changed since, so the
    /// next pass may decide differently.
    pub(crate) fn read_fact_changed(&self) -> bool {
        self.fact_reads.any_read_changed(&self.usage)
    }

    /// Count a reference to `symbol_id` that entered the AST. Only the
    /// `TraverseCtx` helpers that mint or re-flag references call this.
    #[inline]
    pub(crate) fn record_reference(&mut self, symbol_id: SymbolId, flags: ReferenceFlags) {
        if self.fact_reads.is_enabled() {
            let before = self.usage[symbol_id.index()];
            self.usage[symbol_id.index()].record(flags);
            let after = self.usage[symbol_id.index()];
            self.fact_reads.counts_changed(symbol_id, before, after, change::MINTED);
        } else {
            self.usage[symbol_id.index()].record(flags);
        }
        if flags.is_write()
            && let Some(value) = self.values.get_mut(symbol_id).and_then(Option::as_mut)
        {
            value.written = true;
        }
    }

    /// Count `Read` added to a reference to `symbol_id` that is already
    /// counted.
    #[inline]
    pub(crate) fn record_read(&mut self, symbol_id: SymbolId) {
        if self.fact_reads.is_enabled() {
            let before = self.usage[symbol_id.index()];
            self.usage[symbol_id.index()].add_read();
            let after = self.usage[symbol_id.index()];
            self.fact_reads.counts_changed(symbol_id, before, after, change::MINTED);
        } else {
            self.usage[symbol_id.index()].add_read();
        }
    }

    /// Stop counting a reference to `symbol_id` that left the AST. Returns
    /// whether that was the binding's last counted live reference.
    #[inline]
    pub(crate) fn forget_reference(&mut self, symbol_id: SymbolId, flags: ReferenceFlags) -> bool {
        if self.fact_reads.is_enabled() {
            let before = self.usage[symbol_id.index()];
            let became_unused = self.usage[symbol_id.index()].forget(flags);
            let after = self.usage[symbol_id.index()];
            self.fact_reads.counts_changed(symbol_id, before, after, change::FORGOT);
            became_unused
        } else {
            self.usage[symbol_id.index()].forget(flags)
        }
    }

    /// Recount a live reference to `symbol_id` whose flags changed from
    /// `old_flags` to `new_flags`.
    pub(crate) fn reflag_reference(
        &mut self,
        symbol_id: SymbolId,
        old_flags: ReferenceFlags,
        new_flags: ReferenceFlags,
    ) {
        if self.fact_reads.is_enabled() {
            let before = self.usage[symbol_id.index()];
            let counts = &mut self.usage[symbol_id.index()];
            counts.forget(old_flags);
            counts.record(new_flags);
            let after = *counts;
            // A new flag can enable a decision (only member-write-target reads
            // left), so treat the change like a lost reference.
            self.fact_reads.counts_changed(
                symbol_id,
                before,
                after,
                change::FORGOT | change::MINTED,
            );
        } else {
            let counts = &mut self.usage[symbol_id.index()];
            counts.forget(old_flags);
            counts.record(new_flags);
        }
    }

    pub fn set_function_summary(&mut self, symbol_id: SymbolId, summary: FunctionSummary) {
        let metadata = &mut self.persistent[symbol_id.index()];
        let strengthened = summary > metadata.function_summary();
        metadata.set_function_summary(summary);
        if strengthened && self.fact_reads.queried(symbol_id, query::SUMMARY) {
            let counts = self.usage[symbol_id.index()];
            self.fact_reads.mark(symbol_id, counts, change::STALE);
        }
    }

    pub fn clear_function_summary(&mut self, symbol_id: SymbolId) {
        self.set_function_summary(symbol_id, FunctionSummary::Unknown);
    }

    pub fn function_summary(&self, symbol_id: SymbolId) -> FunctionSummary {
        self.fact_reads.query(symbol_id, query::SUMMARY);
        self.persistent[symbol_id.index()].function_summary()
    }

    pub fn record_member_write_effect(&mut self, symbol_id: SymbolId, effect: MemberWriteEffect) {
        self.persistent[symbol_id.index()].record_member_write_effect(effect);
    }

    pub fn member_write_effect(&self, symbol_id: SymbolId) -> MemberWriteEffect {
        self.persistent[symbol_id.index()].member_write_effect()
    }

    /// Whether runtime semantics have an implicit observation channel that
    /// remains even if every resolved reference disappears from the current
    /// AST. Returns `false` when liveness state is absent, which is only the
    /// case when Normalize recorded no such binding.
    pub fn is_implicitly_observable(&self, symbol_id: SymbolId) -> bool {
        self.liveness.as_ref().is_some_and(|liveness| liveness.is_implicitly_observable(symbol_id))
    }

    /// Whether an export declaration (`export const x`) declares the binding.
    pub fn is_exported_declaration(&self, symbol_id: SymbolId) -> bool {
        self.liveness.as_ref().is_some_and(|liveness| liveness.is_exported_declaration(symbol_id))
    }

    /// Whether post-flush graph analysis proved a function declaration
    /// unreachable from executing code. Returns `false` when liveness state is
    /// absent because deadness was not proved.
    pub fn function_is_dead(&self, symbol_id: SymbolId) -> bool {
        self.liveness.as_ref().is_some_and(|liveness| liveness.function_is_dead(symbol_id))
    }

    pub fn liveness(&self) -> Option<&SymbolLiveness<'a>> {
        self.liveness.as_ref()
    }

    pub fn liveness_mut(&mut self) -> Option<&mut SymbolLiveness<'a>> {
        self.liveness.as_mut()
    }

    pub fn ensure_liveness(
        &mut self,
        create: impl FnOnce() -> SymbolLiveness<'a>,
    ) -> &mut SymbolLiveness<'a> {
        self.liveness.get_or_insert_with(create)
    }
}
