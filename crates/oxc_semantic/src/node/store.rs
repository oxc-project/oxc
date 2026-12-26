use rustc_hash::{FxBuildHasher, FxHashMap};

use oxc_ast::{AstKind, Comment, ast::Program};
#[cfg(feature = "cfg")]
use oxc_cfg::BlockNodeId;
use oxc_syntax::{
    node::{NodeFlags, NodeId, NodeIdCounter},
    scope::ScopeId,
};

use super::{Ancestry, AncestryStack, AstNodes};

/// Mapping from pre-traversal [`NodeId`]s to newly-assigned dense [`NodeId`]s,
/// used to keep `Program::comments` ownership in sync when [`AstNodeStoreKind::Full`]
/// renumbers the AST.
///
/// Only non-[`NodeId::ROOT`] comment owners need remapping: `Program` always keeps
/// [`NodeId::ROOT`], and already-orphaned comments (`None`) remain `None`.
#[derive(Default)]
struct CommentNodeIdRemap {
    /// Indexed by old `NodeId`, up to the last owner. An empty table handles both
    /// the no-owner case and the sparse fallback with the same bounds check.
    /// Release builds write every in-range ID; only debug builds mark non-owners
    /// with `DUMMY` so duplicate IDs are diagnosed only for comment owners.
    dense: Vec<Option<NodeId>>,
    /// Hash map pre-seeded with only the comment owner IDs, avoiding large
    /// allocations when an AST has sparse or very high old `NodeId`s.
    sparse: FxHashMap<NodeId, Option<NodeId>>,
}

impl CommentNodeIdRemap {
    #[inline(never)]
    fn new(comments: &[Comment], estimated_nodes: usize) -> Self {
        let mut max_owner: usize = 0;
        let mut non_root_count: usize = 0;
        for comment in comments {
            if let Some(id) = comment.node_id.get()
                && id != NodeId::ROOT
            {
                max_owner = max_owner.max(id.index());
                non_root_count += 1;
            }
        }

        if non_root_count == 0 {
            return Self::default();
        }

        let dense_limit = estimated_nodes.saturating_mul(2).max(1024);
        if max_owner < dense_limit {
            let mut table = vec![cfg!(debug_assertions).then_some(NodeId::DUMMY); max_owner + 1];
            if cfg!(debug_assertions) {
                for comment in comments {
                    if let Some(id) = comment.node_id.get()
                        && id != NodeId::ROOT
                    {
                        table[id.index()] = None;
                    }
                }
            }
            Self { dense: table, ..Self::default() }
        } else {
            let mut map = FxHashMap::with_capacity_and_hasher(non_root_count, FxBuildHasher);
            for comment in comments {
                if let Some(id) = comment.node_id.get()
                    && id != NodeId::ROOT
                {
                    map.insert(id, None);
                }
            }
            Self { sparse: map, ..Self::default() }
        }
    }

    #[inline]
    fn record(&mut self, old_id: NodeId, new_id: NodeId) {
        if let Some(slot) = self.dense.get_mut(old_id.index()) {
            if cfg!(debug_assertions) && *slot == Some(NodeId::DUMMY) {
                return;
            }
            debug_assert!(
                slot.is_none(),
                "duplicate non-DUMMY comment owner NodeId {old_id:?} encountered while remapping comments"
            );
            *slot = Some(new_id);
        } else if !self.sparse.is_empty() {
            self.record_sparse(old_id, new_id);
        }
    }

    #[cold]
    fn record_sparse(&mut self, old_id: NodeId, new_id: NodeId) {
        if let Some(slot) = self.sparse.get_mut(&old_id) {
            debug_assert!(
                slot.is_none(),
                "duplicate non-DUMMY comment owner NodeId {old_id:?} encountered while remapping comments"
            );
            *slot = Some(new_id);
        }
    }

    #[inline(never)]
    fn apply(self, comments: &[Comment]) {
        for comment in comments {
            if let Some(old_id) = comment.node_id.get()
                && old_id != NodeId::ROOT
            {
                let slot = self.dense.get(old_id.index()).or_else(|| self.sparse.get(&old_id));
                comment.node_id.set(slot.copied().flatten());
            }
        }
    }
}

/// The node-related state the builder keeps while traversing.
///
/// Bundles the cursor of the node currently being visited and the actual node
/// storage so the [`SemanticBuilder`] doesn't have to track them separately.
///
/// [`SemanticBuilder`]: crate::SemanticBuilder
pub struct AstNodeStore<'a> {
    /// The actual node storage. See [`AstNodeStoreKind`].
    kind: AstNodeStoreKind<'a>,
}

/// The node storage, kept as an enum so the two modes are **mutually exclusive
/// by construction** — the full [`AstNodes`] store and the ancestry stack can
/// never both be maintained at the same time:
///
/// - [`AstNodeStoreKind::Full`] — linter / mangler. The full node store is built
///   and ancestry is read from it.
/// - [`AstNodeStoreKind::Ancestry`] — compiler pipeline. Only the lightweight
///   ancestry stack is maintained; the full store is never built.
enum AstNodeStoreKind<'a> {
    /// Full AST node store (linter / mangler).
    Full(FullStore<'a>),
    /// Ancestry stack only (compiler pipeline). Preserves existing non-`DUMMY`
    /// `NodeId`s and allocates fresh IDs for non-`Program` `DUMMY` nodes from
    /// `Program::next_node_id`.
    Ancestry { stack: AncestryStack<'a>, next_node_id: Option<NodeIdCounter<'a>>, node_count: u32 },
}

#[derive(Default)]
struct FullStore<'a> {
    nodes: AstNodes<'a>,
    comment_remap: CommentNodeIdRemap,
    current_node_id: NodeId,
}

impl<'a> FullStore<'a> {
    #[inline(never)]
    fn enter_node(
        &mut self,
        kind: AstKind<'a>,
        scope_id: ScopeId,
        #[cfg(feature = "cfg")] cfg_id: BlockNodeId,
        flags: NodeFlags,
    ) {
        let parent_node_id = self.current_node_id;
        let node_id = NodeId::new(self.nodes.len());
        self.comment_remap.record(kind.node_id(), node_id);
        kind.set_node_id(node_id);
        self.current_node_id = node_id;
        self.nodes.add_node(
            node_id,
            kind,
            scope_id,
            parent_node_id,
            #[cfg(feature = "cfg")]
            cfg_id,
            flags,
        );
    }
}

impl Default for AstNodeStore<'_> {
    fn default() -> Self {
        Self {
            // Default to the compiler pipeline (ancestry stack, no full store).
            kind: AstNodeStoreKind::Ancestry {
                stack: AncestryStack::default(),
                next_node_id: None,
                node_count: 0,
            },
        }
    }
}

impl<'a> AstNodeStore<'a> {
    pub fn full() -> Self {
        Self { kind: AstNodeStoreKind::Full(FullStore::default()) }
    }

    /// Switch between the two mutually-exclusive modes. Called at construction
    /// before traversal starts.
    pub fn set_build_nodes(&mut self, yes: bool) {
        *self = if yes { Self::full() } else { Self::default() };
    }

    /// Record entering the root `Program` node.
    ///
    /// `Program` always has [`NodeId::ROOT`] and is its own parent.
    #[inline]
    pub fn enter_program(
        &mut self,
        kind: AstKind<'a>,
        program_next_node_id: NodeIdCounter<'a>,
        scope_id: ScopeId,
        #[cfg(feature = "cfg")] cfg_id: BlockNodeId,
        flags: NodeFlags,
    ) {
        kind.set_node_id(NodeId::ROOT);
        match &mut self.kind {
            AstNodeStoreKind::Full(store) => {
                store.current_node_id = NodeId::ROOT;
                store.nodes.add_program_node(
                    kind,
                    scope_id,
                    #[cfg(feature = "cfg")]
                    cfg_id,
                    flags,
                );
            }
            AstNodeStoreKind::Ancestry { stack, next_node_id, node_count } => {
                debug_assert_eq!(*node_count, 0);
                *node_count = 1;
                *next_node_id = Some(program_next_node_id);
                stack.push(kind);
            }
        }
    }

    /// Record entering a non-`Program` AST node.
    ///
    /// In [`AstNodeStoreKind::Full`] mode, assigns a dense [`NodeId`] matching the
    /// index in [`AstNodes`]. In [`AstNodeStoreKind::Ancestry`] mode, preserves
    /// any existing non-[`NodeId::DUMMY`] ID and allocates a fresh ID from
    /// `Program::next_node_id` for [`NodeId::DUMMY`] nodes.
    #[inline]
    pub fn enter_node(
        &mut self,
        kind: AstKind<'a>,
        scope_id: ScopeId,
        #[cfg(feature = "cfg")] cfg_id: BlockNodeId,
        flags: NodeFlags,
    ) {
        match &mut self.kind {
            AstNodeStoreKind::Full(store) => {
                store.enter_node(
                    kind,
                    scope_id,
                    #[cfg(feature = "cfg")]
                    cfg_id,
                    flags,
                );
            }
            AstNodeStoreKind::Ancestry { stack, next_node_id, node_count } => {
                *node_count += 1;
                if kind.node_id() == NodeId::DUMMY {
                    Self::assign_missing_id(kind, *next_node_id);
                }
                stack.push(kind);
            }
        }
    }

    #[cold]
    #[inline(never)]
    fn assign_missing_id(kind: AstKind<'a>, next_node_id: Option<NodeIdCounter<'a>>) {
        let counter = next_node_id.expect("enter_program must be called before enter_node");
        kind.set_node_id(counter.next_id());
    }

    #[inline]
    pub fn current_node_id(&self) -> NodeId {
        match &self.kind {
            AstNodeStoreKind::Full(store) => store.current_node_id,
            AstNodeStoreKind::Ancestry { stack, .. } => stack.current_node_id(),
        }
    }

    /// Restore the parent when leaving the current node.
    #[inline]
    pub fn leave_node(&mut self) {
        match &mut self.kind {
            AstNodeStoreKind::Full(store) => {
                store.current_node_id = store.nodes.parent_id(store.current_node_id);
            }
            AstNodeStoreKind::Ancestry { stack, .. } => stack.pop(),
        }
    }

    /// Reserve capacity in the full node store and initialize comment `NodeId`
    /// remapping (no-op in ancestry mode).
    #[inline]
    pub fn prepare(&mut self, estimated_nodes: usize, comments: &[Comment]) {
        if let AstNodeStoreKind::Full(store) = &mut self.kind {
            store.nodes.reserve(estimated_nodes);
            store.comment_remap = CommentNodeIdRemap::new(comments, estimated_nodes);
        }
    }

    /// Upward-walking view of the current node's ancestors. Reads from the full
    /// node store when it is built, otherwise from the standalone ancestry stack.
    #[inline]
    pub fn ancestry(&self) -> Ancestry<'a, '_> {
        match &self.kind {
            AstNodeStoreKind::Full(store) => {
                Ancestry::Nodes { nodes: &store.nodes, current_node_id: store.current_node_id }
            }
            AstNodeStoreKind::Ancestry { stack, .. } => Ancestry::Stack(stack),
        }
    }

    /// Return the node store (empty in ancestry mode) and the visited node count.
    ///
    /// In [`AstNodeStoreKind::Full`] mode, remaps `program.comments` to the newly
    /// assigned dense `NodeId`s (orphaning comments whose owners are no longer in
    /// the AST) and compacts `program.next_node_id` to the visited node count.
    ///
    /// Note: comments retain their pre-traversal IDs until `finish` runs, so
    /// traversal must not read `Comment::node_id`. Compacting `program.next_node_id`
    /// invalidates any [`NodeId`]s held outside the visited `Program` (such as
    /// detached subtrees or prior `Scoping`/`AstNodes`).
    #[inline]
    pub fn finish(self, program: &Program<'a>) -> (AstNodes<'a>, u32) {
        match self.kind {
            AstNodeStoreKind::Full(FullStore { nodes, comment_remap, .. }) => {
                let node_count = u32::try_from(nodes.len()).unwrap();
                comment_remap.apply(&program.comments);
                program.next_node_id.set(node_count);
                (nodes, node_count)
            }
            AstNodeStoreKind::Ancestry { node_count, .. } => (AstNodes::default(), node_count),
        }
    }
}
