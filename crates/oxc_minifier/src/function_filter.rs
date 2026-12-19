use oxc_allocator::{Allocator, BitSet};
use oxc_semantic::Scoping;
use oxc_syntax::scope::ScopeId;

/// The functions that a walk has to enter to reach everything in a set of scopes.
pub struct FunctionFilter<'a> {
    /// The scopes and all of their ancestors.
    path: BitSet<'a>,
}

impl<'a> FunctionFilter<'a> {
    pub fn new(
        scopes: impl IntoIterator<Item = ScopeId>,
        scoping: &Scoping,
        allocator: &'a Allocator,
    ) -> Self {
        let mut filter = Self { path: BitSet::new_in(scoping.scopes_len(), allocator) };
        for scope_id in scopes {
            for ancestor in scoping.scope_ancestors(scope_id) {
                if filter.contains(ancestor) {
                    break;
                }
                filter.path.set_bit(ancestor.index());
            }
        }
        filter
    }

    /// Whether the walk has to enter this function.
    pub fn contains(&self, scope_id: ScopeId) -> bool {
        self.path.has_bit(scope_id.index())
    }
}
