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
    symbol_value::{ReferenceCounts, SymbolValue, ValueKnowledge},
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
    /// Bindings that lost references in this pass.
    pub(crate) less_used: BitSet<'a>,
    /// Those that lost enough of them to allow a transform where they are used.
    pub(crate) symbols_to_revisit: BitSet<'a>,
    /// The best that was known about the value of each binding so far.
    knowledge: ArenaVec<'a, ValueKnowledge>,
    /// Bindings about whose value more is known since this pass, and whether the pass had already
    /// seen a reference by then.
    pub(crate) better_known: Vec<(SymbolId, bool)>,
    /// Bindings to an object whose reads were all found, and can be resolved if there is a next pass.
    pub(crate) collected_objects: Vec<SymbolId>,
    /// Functions about which every call knows more since this pass.
    pub(crate) summarized_functions: BitSet<'a>,
    persistent: ArenaVec<'a, PersistentSymbolMetadata>,
    liveness: Option<SymbolLiveness<'a>>,
}

impl<'a> SymbolState<'a> {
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
            object_reads: FxHashMap::default(),
            less_used: BitSet::new_in(scoping.symbols_len(), allocator),
            symbols_to_revisit: BitSet::new_in(scoping.symbols_len(), allocator),
            knowledge: ArenaVec::from_iter_in(
                scoping.symbol_ids().map(|_| ValueKnowledge::Nothing),
                &allocator,
            ),
            better_known: vec![],
            collected_objects: vec![],
            summarized_functions: BitSet::new_in(scoping.symbols_len(), allocator),
            persistent: ArenaVec::from_iter_in(
                scoping.symbol_ids().map(|_| PersistentSymbolMetadata::default()),
                &allocator,
            ),
            liveness: SymbolLiveness::new_if_enabled(source_type, options, scoping, allocator),
        }
    }

    /// Clear values without releasing the buffer so the next pass stays on
    /// the indexed-write fast path.
    pub fn reset_values(&mut self) {
        self.seen_references.clear();
        self.less_used.clear();
        self.symbols_to_revisit.clear();
        self.better_known.clear();
        self.collected_objects.clear();
        self.summarized_functions.clear();
        for value in &mut self.values {
            *value = None;
        }
    }

    #[inline]
    pub fn init_value(&mut self, symbol_id: SymbolId, value: SymbolValue<'a>) {
        let knowledge = value.knowledge();
        let known_before = &mut self.knowledge[symbol_id.index()];
        if knowledge > *known_before {
            *known_before = knowledge;
            let has_earlier_reads = self.seen_references.has_bit(symbol_id.index());
            self.better_known.push((symbol_id, has_earlier_reads));
        }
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
        self.less_used.set_bit(symbol_id.index());
        let counts = &mut self.usage[symbol_id.index()];
        let limits = counts.limits();
        let became_unused = counts.forget(flags);
        if counts.limits() != limits {
            self.symbols_to_revisit.set_bit(symbol_id.index());
        }
        became_unused
    }

    pub fn set_function_summary(&mut self, symbol_id: SymbolId, summary: FunctionSummary) {
        let metadata = &mut self.persistent[symbol_id.index()];
        if metadata.function_summary() != summary {
            metadata.set_function_summary(summary);
            self.summarized_functions.set_bit(symbol_id.index());
        }
    }

    pub fn clear_function_summary(&mut self, symbol_id: SymbolId) {
        self.persistent[symbol_id.index()].set_function_summary(FunctionSummary::Unknown);
    }

    pub fn function_summary(&self, symbol_id: SymbolId) -> FunctionSummary {
        self.persistent[symbol_id.index()].function_summary()
    }

    pub fn record_member_write_effect(&mut self, symbol_id: SymbolId, effect: MemberWriteEffect) {
        self.persistent[symbol_id.index()].record_member_write_effect(effect);
    }

    /// `to` now also stands for the value of `from`.
    pub fn copy_member_write_effect(&mut self, from: SymbolId, to: SymbolId) {
        self.record_member_write_effect(to, self.member_write_effect(from));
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
