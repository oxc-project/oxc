//! Minifier-owned symbol data, grouped by storage lifetime and density.

use rustc_hash::FxHashMap;

use oxc_allocator::{Allocator, ArenaVec, BitSet};
use oxc_index::IndexVec;
use oxc_semantic::Scoping;
use oxc_span::SourceType;
use oxc_syntax::{reference::ReferenceFlags, symbol::SymbolId};

use crate::{
    CompressOptions,
    peephole::ObjectReads,
    symbol_liveness::SymbolLiveness,
    symbol_metadata::{FunctionSummary, MemberWriteEffect, PersistentSymbolMetadata},
    symbol_value::{ReferenceCounts, SymbolValue},
};

/// Symbol-indexed data owned by the minifier.
///
/// The fields stay separate because they have different storage and reset
/// contracts:
/// - `usage` is dense and lives for the whole run, kept in step with the
///   references in the AST by the `TraverseCtx` helpers;
/// - `values` and `seen_references` are dense scratch rebuilt for each peephole pass;
/// - `persistent` is dense metadata retained across passes;
/// - `liveness` is stable observability metadata plus optional graph results.
pub struct SymbolState<'a> {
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
    pub(crate) object_reads: FxHashMap<SymbolId, ObjectReads<'a>>,
    persistent: ArenaVec<'a, PersistentSymbolMetadata>,
    liveness: Option<SymbolLiveness<'a>>,
    /// `PassChanges::ast_changes` when each function was last classified,
    /// telling whether its declaration changed since. Kept across passes:
    /// a stale mark can only differ from the current count, which asks for
    /// a classification that is merely redundant. Empty in full mode.
    classified_at: ArenaVec<'a, u32>,
}

fn filled<T: Clone>(len: usize, value: T, allocator: &Allocator) -> ArenaVec<'_, T> {
    let mut vec = ArenaVec::with_capacity_in(len, &allocator);
    vec.resize(len, value);
    vec
}

impl<'a> SymbolState<'a> {
    /// `tree_shake_only` allocates the tables only that mode uses.
    pub fn new(
        source_type: SourceType,
        options: &CompressOptions,
        tree_shake_only: bool,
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
            object_reads: FxHashMap::default(),
            persistent: ArenaVec::from_iter_in(
                scoping.symbol_ids().map(|_| PersistentSymbolMetadata::default()),
                &allocator,
            ),
            liveness: SymbolLiveness::new_if_enabled(source_type, options, scoping, allocator),
            classified_at: filled(
                if tree_shake_only { scoping.symbols_len() } else { 0 },
                0,
                allocator,
            ),
        }
    }

    /// Clear values without releasing the buffer so the next pass stays on
    /// the indexed-write fast path.
    pub fn reset_values(&mut self) {
        self.seen_references.clear();
        for value in &mut self.values {
            *value = None;
        }
    }

    #[inline]
    pub fn init_value(&mut self, symbol_id: SymbolId, value: SymbolValue<'a>) {
        self.values[symbol_id] = Some(value);
    }

    #[inline]
    pub fn value(&self, symbol_id: SymbolId) -> Option<&SymbolValue<'a>> {
        self.values.get(symbol_id)?.as_ref()
    }

    /// Counts of `symbol_id`'s references that are still in the AST.
    ///
    /// With an initialized value, a write dropped this pass still counts:
    /// see [`SymbolValue::written`].
    #[inline]
    pub fn references(&self, symbol_id: SymbolId) -> ReferenceCounts {
        let counts = self.usage[symbol_id.index()];
        match self.value(symbol_id) {
            Some(value) => counts.with_written(value.written),
            None => counts,
        }
    }

    /// Counts of `symbol_id`'s references that are still in the AST, without
    /// the per-pass write rule of [`Self::references`].
    #[inline]
    pub fn usage(&self, symbol_id: SymbolId) -> ReferenceCounts {
        self.usage[symbol_id.index()]
    }

    /// Record that `symbol_id`'s function summary is being classified now,
    /// after `ast_changes` AST changes. Returns whether its declaration may
    /// have changed since the previous classification. Tree-shake-only mode
    /// only.
    #[inline]
    pub(crate) fn mark_function_classified(
        &mut self,
        symbol_id: SymbolId,
        ast_changes: u32,
    ) -> bool {
        std::mem::replace(&mut self.classified_at[symbol_id.index()], ast_changes) != ast_changes
    }

    /// Count a reference to `symbol_id` that entered the AST. Only the
    /// `TraverseCtx` helpers that mint or re-flag references call this.
    #[inline]
    pub(crate) fn record_reference(&mut self, symbol_id: SymbolId, flags: ReferenceFlags) {
        self.usage[symbol_id.index()].record(flags);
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
        self.usage[symbol_id.index()].add_read();
    }

    /// Stop counting a reference to `symbol_id` that left the AST. Returns
    /// whether that was the binding's last counted live reference.
    #[inline]
    pub(crate) fn forget_reference(&mut self, symbol_id: SymbolId, flags: ReferenceFlags) -> bool {
        self.usage[symbol_id.index()].forget(flags)
    }

    pub fn set_function_summary(&mut self, symbol_id: SymbolId, summary: FunctionSummary) {
        self.persistent[symbol_id.index()].set_function_summary(summary);
    }

    pub fn clear_function_summary(&mut self, symbol_id: SymbolId) {
        self.set_function_summary(symbol_id, FunctionSummary::Unknown);
    }

    pub fn function_summary(&self, symbol_id: SymbolId) -> FunctionSummary {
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
