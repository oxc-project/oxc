//! Per-function lowering metadata built in a single AST pass by
//! [`crate::react_compiler_lowering::find_context_identifiers::build_lowering_indices`].
//!
//! Stores:
//! * resolved identifier reference locations (including TS type-annotation references)
//! * binding declaration spans
//! * sorted nested function `(start, end)` source windows (including `ObjectMethodProperty`
//!   extended windows) for O(log F) block-hoisting range queries
//! * pre-indexed non-type captured references per nested function scope, replacing the
//!   O(file_symbols) `gather_captured_context` scan and removing all `AstNodes` reference walks

use rustc_hash::FxHashMap;

use oxc_span::Span;

use crate::{
    react_compiler_utils::FxIndexMap,
    scope::{ReferenceId, ScopeId, SymbolId},
};

/// Source location data for a resolved identifier reference.
pub struct IdentifierLocEntry {
    pub span: Span,
    /// For JSX element-name identifiers, the enclosing `JSXOpeningElement`'s
    /// span (which spans the full tag).
    pub opening_element_span: Option<Span>,
}

impl IdentifierLocEntry {
    /// True for JSX element-name identifiers. The TS hoisting analysis does
    /// not traverse JSX elements, so hoisting skips these references.
    #[inline]
    pub fn is_jsx(&self) -> bool {
        self.opening_element_span.is_some()
    }
}

/// Identifier locations and pre-indexed lowering metadata for a single compiled function.
#[derive(Default)]
pub struct IdentifierLocIndex {
    /// Resolved identifier references, keyed by their `reference_id` cell.
    pub(crate) refs: FxHashMap<ReferenceId, IdentifierLocEntry>,
    /// Declaration (binding) identifier spans, keyed by their `symbol_id` cell.
    /// First declaration wins for redeclared symbols.
    pub(crate) decl_spans: FxHashMap<SymbolId, Span>,
    /// Source windows `(start, end)` of nested functions within the compiled function,
    /// sorted by `start`. Includes the enclosing `ObjectMethodProperty` window for
    /// object methods.
    pub(crate) function_ranges: Vec<(u32, u32)>,
    /// True if any nested function or arrow was visited inside the compiled function.
    pub(crate) has_nested_functions: bool,
    /// For each nested function scope, the earliest non-type reference `(min_start, span)`
    /// to each symbol captured from an enclosing scope within `component_scope`.
    pub(crate) captures_by_fn: FxHashMap<ScopeId, Vec<(SymbolId, u32, Option<Span>)>>,
}

impl IdentifierLocIndex {
    #[inline]
    pub fn reference(&self, reference_id: ReferenceId) -> Option<&IdentifierLocEntry> {
        self.refs.get(&reference_id)
    }

    #[inline]
    pub fn declaration_span(&self, symbol_id: SymbolId) -> Option<Span> {
        self.decl_spans.get(&symbol_id).copied()
    }

    /// Zero-allocation slice of nested function windows whose start falls strictly
    /// inside `(stmt_start, stmt_end)`.
    #[inline]
    pub fn function_ranges_within(&self, stmt_start: u32, stmt_end: u32) -> &[(u32, u32)] {
        if self.function_ranges.is_empty() {
            return &[];
        }
        let lo = self.function_ranges.partition_point(|&(start, _)| start <= stmt_start);
        let hi = self.function_ranges[lo..].partition_point(|&(start, _)| start < stmt_end) + lo;
        &self.function_ranges[lo..hi]
    }

    /// Whether the compiled function contains any nested functions.
    #[inline]
    pub fn has_nested_functions(&self) -> bool {
        self.has_nested_functions
    }

    /// Return the captured outer bindings for `function_scope` sorted in source
    /// order by earliest reference position (matching TS `gatherCapturedContext`).
    pub fn captured_context_for(
        &self,
        function_scope: ScopeId,
    ) -> FxIndexMap<SymbolId, Option<Span>> {
        let Some(entries) = self.captures_by_fn.get(&function_scope) else {
            return FxIndexMap::default();
        };
        let mut sorted = entries.clone();
        sorted.sort_unstable_by_key(|&(_, pos, _)| pos);
        sorted.into_iter().map(|(sid, _, span)| (sid, span)).collect()
    }
}
