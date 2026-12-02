//! The `Scoping` writes of a pass flush.
//!
//! Peephole code reaches `Scoping` only through the journaling helpers on
//! [`TraverseCtx`]; `scoping_mut()` is private to this module tree. The pass
//! flush in `crate::compression_pass` decides what to apply, and applies it
//! through the methods below.

use rustc_hash::FxHashSet;

use oxc_syntax::scope::{ScopeFlags, ScopeId};

use super::TraverseCtx;
use crate::state::{MinifierState, PassChanges};

impl<'a> TraverseCtx<'a, MinifierState<'a>> {
    /// Remove the references dropped this pass from their symbols' resolved
    /// references, and unrecord them from the symbol usage table.
    #[expect(
        clippy::disallowed_methods,
        reason = "the pass flush applies the journaled reference drops"
    )]
    pub(crate) fn prune_removed_references(&mut self) {
        // Disjoint-field borrows: `state.pass_changes`, `state.symbols` and
        // `scoping` don't overlap.
        let PassChanges { removed_references, removed_reference_ids, .. } =
            &mut self.state.pass_changes;
        let scoping = self.scoping.scoping_mut();
        for reference_id in removed_reference_ids.drain(..) {
            let reference = scoping.get_reference(reference_id);
            if let Some(symbol_id) = reference.symbol_id() {
                self.state.symbols.unrecord_reference(symbol_id, reference.flags());
            }
        }
        scoping.retain_resolved_references_excluding(removed_references);
    }

    /// Refresh `ScopeFlags::DirectEval` from live direct-eval call sites.
    ///
    /// `direct_eval_scopes` lists scopes that still contain a direct `eval(...)` call.
    /// Clears `DirectEval` from every scope, then re-propagates from each scope in the
    /// set up to the root.
    ///
    /// Skipping this leaves `DirectEval` set on scopes whose only eval call was just
    /// DCE'd, which keeps unused-declaration removal conservative until reparse.
    #[expect(
        clippy::disallowed_methods,
        reason = "the pass flush re-derives direct-eval flags after an eval call was dropped"
    )]
    pub(crate) fn refresh_direct_eval_flags(&mut self, direct_eval_scopes: &FxHashSet<ScopeId>) {
        let scoping = self.scoping.scoping_mut();
        // Semantic propagates `DirectEval` to the root, so an empty live set plus a
        // clean root means no scope has the flag — nothing to clear or set.
        if direct_eval_scopes.is_empty() && !scoping.root_scope_flags().contains_direct_eval() {
            return;
        }

        for index in 0..scoping.scopes_len() {
            scoping.scope_flags_mut(ScopeId::from_usize(index)).remove(ScopeFlags::DirectEval);
        }

        for &scope_id in direct_eval_scopes {
            let mut ancestor = Some(scope_id);
            while let Some(scope_id) = ancestor {
                let flags = scoping.scope_flags_mut(scope_id);
                // An earlier iteration already flagged this chain; stop walking up.
                if flags.contains_direct_eval() {
                    break;
                }
                flags.insert(ScopeFlags::DirectEval);
                ancestor = scoping.scope_parent_id(scope_id);
            }
        }
    }

    /// Remove `PassChanges::removed_declarations` from
    /// `Scoping::symbol_redeclarations`. The caller has already filtered out
    /// declarations that are still live.
    #[expect(
        clippy::disallowed_methods,
        reason = "the pass flush applies the journaled declaration drops"
    )]
    pub(crate) fn remove_dropped_declarations(&mut self) {
        let scoping = self.scoping.scoping_mut();
        for &(symbol_id, span) in &self.state.pass_changes.removed_declarations {
            scoping.remove_symbol_declaration(symbol_id, span);
        }
    }
}
