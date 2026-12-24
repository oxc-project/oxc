//! AST Node ID and flags.

use std::{alloc::Layout, cell::Cell, fmt};

use bitflags::bitflags;

use oxc_allocator::{
    Allocator, CloneIn, CloneInOptions, CloneInSemanticIds, Dummy, clone_in::clone_in_alloc_size,
};
use oxc_ast_macros::ast;
use oxc_index::define_nonmax_u32_index_type;

use crate::semantic_id::SemanticId;

define_nonmax_u32_index_type! {
    /// AST Node ID
    #[ast]
    #[clone_in(semantic_id)]
    #[content_eq(skip)]
    #[estree(skip)]
    pub struct NodeId;
}

impl NodeId {
    /// Mock node id.
    ///
    /// This is used for synthetically-created AST nodes, among other things.
    pub const DUMMY: Self = NodeId::new(0);

    /// Node id of the Program node.
    pub const ROOT: Self = NodeId::new(0);
}

impl Default for NodeId {
    #[inline]
    fn default() -> Self {
        Self::DUMMY
    }
}

impl<'a> Dummy<'a> for NodeId {
    #[inline]
    fn dummy(_: &'a Allocator) -> Self {
        Self::DUMMY
    }
}

impl<'alloc> CloneIn<'alloc> for NodeId {
    type Cloned = Self;

    #[expect(clippy::inline_always)]
    #[inline(always)] // Because this method only delegates
    fn clone_in_impl(&self, options: &CloneInOptions<'alloc, '_>, _: &'alloc Allocator) -> Self {
        self.clone_id(options.semantic_ids)
    }

    #[inline]
    fn clone_in_size(&self, _options: &CloneInOptions<'_, '_>) -> usize {
        0
    }
}

impl SemanticId for NodeId {}

/// Arena-backed monotonic counter for allocating unique [`NodeId`]s within an AST.
///
/// Stored on `Program::next_node_id` so multiple builders operating on the same AST
/// share a single counter without needing `&mut Program`.
///
/// [`NodeId::ROOT`] (`0`) is reserved for `Program`, so fresh counters start at `1`.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct NodeIdCounter<'a>(&'a Cell<u32>);

impl<'a> NodeIdCounter<'a> {
    /// Create a new counter in `allocator`, starting at `1` (reserving `0` for [`NodeId::ROOT`]).
    #[inline]
    pub fn new_in(allocator: &'a Allocator) -> Self {
        Self::with_start_in(1, allocator)
    }

    /// Create a new counter in `allocator` starting at `start`.
    ///
    /// `start` must be at least `1`, as `0` is reserved for [`NodeId::ROOT`].
    #[inline]
    pub fn with_start_in(start: u32, allocator: &'a Allocator) -> Self {
        debug_assert!(start >= 1, "NodeId 0 is reserved for Program");
        Self(allocator.alloc(Cell::new(start)))
    }

    /// Get the next [`NodeId`] value that will be allocated.
    #[inline]
    pub fn get(self) -> u32 {
        self.0.get()
    }

    /// Set the next [`NodeId`] value that will be allocated.
    ///
    /// `next` must be at least `1`, as `0` is reserved for [`NodeId::ROOT`].
    #[inline]
    pub fn set(self, next: u32) {
        debug_assert!(next >= 1, "NodeId 0 is reserved for Program");
        self.0.set(next);
    }

    /// Allocate and return the next unique [`NodeId`].
    ///
    /// # Panics
    /// Panics if the counter reaches [`u32::MAX`].
    #[inline]
    pub fn next_id(self) -> NodeId {
        #[cold]
        #[inline(never)]
        fn too_many_ast_nodes() -> ! {
            panic!("Too many AST nodes");
        }

        let id = self.0.get();
        if id == u32::MAX {
            too_many_ast_nodes();
        }
        self.0.set(id + 1);
        // SAFETY: `id != u32::MAX` was checked above.
        unsafe { NodeId::from_raw_unchecked(id) }
    }
}

impl fmt::Debug for NodeIdCounter<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("NodeIdCounter").field(&self.0.get()).finish()
    }
}

impl<'a> Dummy<'a> for NodeIdCounter<'a> {
    #[inline]
    fn dummy(allocator: &'a Allocator) -> Self {
        Self::new_in(allocator)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for NodeIdCounter<'_> {
    type Cloned = NodeIdCounter<'new_alloc>;

    #[inline]
    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        let start = match options.semantic_ids {
            CloneInSemanticIds::With => self.0.get(),
            CloneInSemanticIds::Without => 1,
        };
        NodeIdCounter::with_start_in(start, allocator)
    }

    /// The `Cell<u32>` which [`NodeIdCounter::with_start_in`] allocates.
    #[inline]
    fn clone_in_size(&self, _options: &CloneInOptions<'_, '_>) -> usize {
        clone_in_alloc_size(Layout::new::<Cell<u32>>())
    }
}

/// Get the [`NodeId`] of given AST node.
///
/// Parser-assigned IDs are unique within the parsed AST but may have gaps and
/// do not follow visitor order. Semantic analysis replaces them with dense IDs
/// that index its node store. Synthetically-created nodes may have [`NodeId::DUMMY`].
pub trait GetNodeId {
    /// Get the [`NodeId`] for an AST node.
    fn node_id(&self) -> NodeId;

    /// Read semantic identity through a borrowed row directory.
    #[inline]
    fn node_id_in(&self, _rows: oxc_allocator::RowContext<'_>) -> NodeId {
        self.node_id()
    }
}

impl<T: GetNodeId> GetNodeId for oxc_allocator::ArenaRow<'_, T> {
    #[inline]
    fn node_id(&self) -> NodeId {
        (**self).node_id()
    }

    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        rows.read(self).node_id_in(rows)
    }
}

bitflags! {
    /// Contains additional information about an AST node.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct NodeFlags: u8 {
        /// Set if the Node has a JSDoc comment attached
        const JSDoc     = 1 << 0;
    }
}

impl NodeFlags {
    /// Returns `true` if this node has a JSDoc comment attached to it.
    #[inline]
    pub fn has_jsdoc(self) -> bool {
        self.contains(Self::JSDoc)
    }
}

#[cfg(test)]
mod test {
    use oxc_allocator::{Allocator, CloneIn, Dummy};

    use super::{NodeId, NodeIdCounter};

    #[test]
    fn node_id_counter_shared_and_monotonic() {
        let allocator = Allocator::default();
        let counter = NodeIdCounter::new_in(&allocator);
        let alias = counter;

        assert_eq!(counter.get(), 1);
        assert_eq!(counter.next_id(), NodeId::new(1));
        assert_eq!(alias.next_id(), NodeId::new(2));
        assert_eq!(counter.get(), 3);

        alias.set(10);
        assert_eq!(counter.get(), 10);
        assert_eq!(counter.next_id(), NodeId::new(10));
    }

    #[test]
    fn node_id_counter_clone_in_and_dummy() {
        let alloc1 = Allocator::default();
        let alloc2 = Allocator::default();
        let counter = NodeIdCounter::with_start_in(7, &alloc1);

        let reset = counter.clone_in(&alloc2);
        assert_eq!(reset.get(), 1);
        assert_eq!(counter.get(), 7);

        let preserved = counter.clone_in_with_semantic_ids(&alloc2);
        assert_eq!(preserved.get(), 7);
        assert_eq!(preserved.next_id(), NodeId::new(7));
        assert_eq!(counter.get(), 7);

        let dummy = NodeIdCounter::dummy(&alloc2);
        assert_eq!(dummy.get(), 1);
    }
}
