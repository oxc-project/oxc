use oxc_allocator::{Allocator, BitSet};
use oxc_semantic::Scoping;
use oxc_syntax::scope::ScopeId;

/// The functions that a walk has to enter to reach everything in a set of scopes.
pub struct FunctionFilter<'a> {
    /// All ancestors of the scopes.
    outer: BitSet<'a>,
    /// Only the scopes themselves.
    scopes: BitSet<'a>,
}

impl<'a> FunctionFilter<'a> {
    pub fn new(
        scopes: impl IntoIterator<Item = ScopeId>,
        scoping: &Scoping,
        allocator: &'a Allocator,
    ) -> Self {
        let new_set = || BitSet::new_in(scoping.scopes_len(), allocator);
        let mut filter = Self { outer: new_set(), scopes: new_set() };
        for scope_id in scopes {
            filter.scopes.set_bit(scope_id.index());
            for ancestor in scoping.scope_ancestors(scope_id).skip(1) {
                if filter.has_inner(ancestor) {
                    break;
                }
                filter.outer.set_bit(ancestor.index());
            }
        }
        filter
    }

    /// Whether the walk has to enter this function.
    pub fn contains(&self, scope_id: ScopeId) -> bool {
        self.includes(scope_id) || self.has_inner(scope_id)
    }

    /// Whether one of the scopes is inside this function.
    pub fn has_inner(&self, scope_id: ScopeId) -> bool {
        self.outer.has_bit(scope_id.index())
    }

    /// Whether the function is one of the scopes, and not just on the way to one.
    pub fn includes(&self, scope_id: ScopeId) -> bool {
        self.scopes.has_bit(scope_id.index())
    }
}
