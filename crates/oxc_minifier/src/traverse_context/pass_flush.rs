//! The pass flush's writes to `Scoping`.
//!
//! `compression_pass` decides what to flush, but cannot reach a mutable
//! `Scoping` itself. These are the only writes it makes.

use rustc_hash::FxHashSet;

use oxc_syntax::scope::{ScopeFlags, ScopeId};

use super::TraverseCtx;
use crate::state::MinifierState;

impl<'a> TraverseCtx<'a, MinifierState<'a>> {
    pub(crate) fn flush_dissolved_iife_scopes(&mut self) {
        let scoping = self.scoping.scoping_mut();
        for scope_id in self.state.pass_changes.dissolved_iife_scopes.drain(..) {
            scoping.scope_flags_mut(scope_id).remove(ScopeFlags::Function | ScopeFlags::Arrow);
        }
    }

    /// Remove this pass's dropped references from `Scoping`.
    pub(crate) fn prune_removed_references(&mut self) {
        // Disjoint-field borrows: `state.pass_changes` and `scoping` don't overlap.
        self.scoping
            .scoping_mut()
            .retain_resolved_references_excluding(&self.state.pass_changes.removed_references);
    }

    /// Refresh `ScopeFlags::DirectEval` from live direct-eval call sites.
    ///
    /// `direct_eval_scopes` lists scopes that still contain a direct `eval(...)` call.
    /// Clears `DirectEval` from every scope, then re-propagates from each scope in the
    /// set up to the root.
    ///
    /// Skipping this leaves `DirectEval` set on scopes whose only eval call was just
    /// DCE'd, which keeps unused-declaration removal conservative until reparse.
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

    /// Remove the declarations left in `pass_changes.removed_declarations`.
    pub(crate) fn remove_dropped_declarations(&mut self) {
        let scoping = self.scoping.scoping_mut();
        for &(symbol_id, span) in &self.state.pass_changes.removed_declarations {
            scoping.remove_symbol_declaration(symbol_id, span);
        }
    }
}
