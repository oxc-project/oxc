//! Minifier-owned symbol data, grouped by storage lifetime and density.

use rustc_hash::FxHashMap;

use oxc_allocator::{Allocator, ArenaVec};
use oxc_index::IndexVec;
use oxc_semantic::Scoping;
use oxc_span::SourceType;
use oxc_syntax::{reference::ReferenceFlags, symbol::SymbolId};

use crate::{
    CompressOptions,
    symbol_liveness::SymbolLiveness,
    symbol_metadata::{FunctionSummary, MemberWriteEffect, PersistentSymbolMetadata},
    symbol_value::{ReferenceCounts, SymbolValue},
};

/// Symbol-indexed data owned by the minifier.
///
/// The fields stay separate because they have different storage and reset
/// contracts:
/// - `usage` is dense and lives for the whole run, kept in step with
///   `Scoping`'s resolved references by the journaling helpers;
/// - `values` is dense scratch rebuilt for each peephole pass;
/// - `persistent` is sparse metadata retained across passes;
/// - `liveness` is stable observability metadata plus optional graph results.
pub struct SymbolState<'a> {
    /// Read/write counts of each symbol's resolved references.
    ///
    /// Built once from `Scoping` and then maintained by the same helpers that
    /// journal reference changes: minting a reference records it, changing a
    /// reference's flags moves its counts, and the pass flush unrecords the
    /// references it prunes from `Scoping`. After every flush the counts equal
    /// those of `Scoping::get_resolved_references` (checked by the semantic
    /// oracle). Within a pass they match `Scoping` too: dropped references stay
    /// counted until the flush, like their resolved-reference entries.
    usage: ArenaVec<'a, ReferenceCounts>,

    /// Per-pass scratch indexed directly by dense semantic symbol IDs.
    ///
    /// Sized once from `Scoping::symbols_len()`; no minifier pass mints new
    /// symbols, so indexed writes intentionally panic if that contract changes.
    values: IndexVec<SymbolId, Option<SymbolValue<'a>>>,
    persistent: FxHashMap<SymbolId, PersistentSymbolMetadata>,
    liveness: Option<SymbolLiveness<'a>>,
}

impl<'a> SymbolState<'a> {
    pub fn new(
        source_type: SourceType,
        options: &CompressOptions,
        scoping: &Scoping,
        allocator: &'a Allocator,
    ) -> Self {
        // Arena-allocated: one bump allocation sized from the exact symbol count.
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
        let mut values = IndexVec::with_capacity(scoping.symbols_len());
        values.resize_with(scoping.symbols_len(), || None);
        Self {
            usage,
            values,
            persistent: FxHashMap::default(),
            liveness: SymbolLiveness::new_if_enabled(source_type, options, scoping, allocator),
        }
    }

    /// Counts of the symbol's resolved references.
    #[inline]
    pub fn usage(&self, symbol_id: SymbolId) -> ReferenceCounts {
        self.usage[symbol_id.index()]
    }

    /// Whether the symbol has no resolved references. Matches
    /// `Scoping::symbol_is_unused`.
    #[inline]
    pub fn is_unused(&self, symbol_id: SymbolId) -> bool {
        self.usage[symbol_id.index()].is_unused()
    }

    /// Record a reference resolved to `symbol_id`. Only the journaling
    /// helpers in `traverse_context` call this, alongside the `Scoping` write.
    #[inline]
    pub(crate) fn record_reference(&mut self, symbol_id: SymbolId, flags: ReferenceFlags) {
        self.usage[symbol_id.index()].record(flags);
    }

    /// Undo [`Self::record_reference`] for a reference removed from
    /// `symbol_id`'s resolved references.
    #[inline]
    pub(crate) fn unrecord_reference(&mut self, symbol_id: SymbolId, flags: ReferenceFlags) {
        self.usage[symbol_id.index()].unrecord(flags);
    }

    /// Clear values without releasing the buffer so the next pass stays on
    /// the indexed-write fast path.
    pub fn reset_values(&mut self) {
        for value in &mut self.values {
            *value = None;
        }
    }

    #[inline]
    pub fn init_value(
        &mut self,
        symbol_id: SymbolId,
        value: SymbolValue<'a>,
    ) -> &mut SymbolValue<'a> {
        self.values[symbol_id].insert(value)
    }

    #[inline]
    pub fn value(&self, symbol_id: SymbolId) -> Option<&SymbolValue<'a>> {
        self.values.get(symbol_id)?.as_ref()
    }

    pub fn set_function_summary(&mut self, symbol_id: SymbolId, summary: FunctionSummary) {
        self.persistent.entry(symbol_id).or_default().set_function_summary(summary);
    }

    pub fn clear_function_summary(&mut self, symbol_id: SymbolId) {
        if let Some(metadata) = self.persistent.get_mut(&symbol_id) {
            // Clear in place: removing this shared entry would also erase its
            // monotone member-write effect.
            metadata.set_function_summary(FunctionSummary::Unknown);
        }
    }

    pub fn function_summary(&self, symbol_id: SymbolId) -> FunctionSummary {
        self.persistent
            .get(&symbol_id)
            .map_or(FunctionSummary::Unknown, PersistentSymbolMetadata::function_summary)
    }

    pub fn record_member_write_effect(&mut self, symbol_id: SymbolId, effect: MemberWriteEffect) {
        self.persistent.entry(symbol_id).or_default().record_member_write_effect(effect);
    }

    pub fn member_write_effect(&self, symbol_id: SymbolId) -> MemberWriteEffect {
        self.persistent
            .get(&symbol_id)
            .map_or(MemberWriteEffect::None, PersistentSymbolMetadata::member_write_effect)
    }

    /// Whether runtime semantics have an implicit observation channel that
    /// remains even if every resolved reference disappears from the current
    /// AST. Returns `false` when liveness state is absent, which is only the
    /// case when Normalize recorded no such binding.
    pub fn is_implicitly_observable(&self, symbol_id: SymbolId) -> bool {
        self.liveness.as_ref().is_some_and(|liveness| liveness.is_implicitly_observable(symbol_id))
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
