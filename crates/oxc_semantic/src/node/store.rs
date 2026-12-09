use rustc_hash::{FxBuildHasher, FxHashMap};

use oxc_ast::{AstKind, Comment, ast::Program};
#[cfg(feature = "cfg")]
use oxc_cfg::BlockNodeId;
use oxc_syntax::{
    node::{NodeFlags, NodeId, NodeIdCounter},
    scope::ScopeId,
};

use super::{Ancestry, AncestryStack, AstNodes};

/// Sentinel in [`CommentNodeIdRemap::Dense`] marking a comment owner whose new
/// dense `NodeId` has not been recorded yet. Safe because valid `NodeId` values
/// use `NonMaxU32` and never equal `u32::MAX`.
const OWNER_UNMAPPED: u32 = u32::MAX;

/// Mapping from pre-traversal [`NodeId`]s to newly-assigned dense [`NodeId`]s,
/// used to keep `Program::comments` ownership in sync when [`AstNodeStoreKind::Full`]
/// renumbers the AST.
///
/// Only non-[`NodeId::ROOT`] comment owners need remapping: `Program` always keeps
/// [`NodeId::ROOT`], and already-orphaned comments (`None`) remain `None`.
enum CommentNodeIdRemap {
    /// No non-root comment owners exist; skip recording and remapping completely.
    None,
    /// Flat lookup table indexed by old `NodeId` when the maximum comment owner ID
    /// is bounded relative to the estimated node count. Each slot holds:
    /// - `0`: not a comment owner (untouched zero page; skipped during traversal)
    /// - [`OWNER_UNMAPPED`]: comment owner not yet visited (becomes `None` if removed)
    /// - `1..u32::MAX`: mapped dense `NodeId` index
    Dense(Vec<u32>),
    /// Hash map pre-seeded with only the comment owner IDs, avoiding large
    /// allocations when an AST has sparse or very high old `NodeId`s.
    Sparse(FxHashMap<NodeId, Option<NodeId>>),
}

impl CommentNodeIdRemap {
    #[inline(never)]
    fn new(comments: &[Comment], estimated_nodes: usize) -> Self {
        if comments.is_empty() {
            return Self::None;
        }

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
            return Self::None;
        }

        let dense_limit = estimated_nodes.saturating_mul(2).max(1024);
        if max_owner < dense_limit {
            let mut table = vec![0; max_owner + 1];
            for comment in comments {
                if let Some(id) = comment.node_id.get()
                    && id != NodeId::ROOT
                {
                    table[id.index()] = OWNER_UNMAPPED;
                }
            }
            Self::Dense(table)
        } else {
            let mut map = FxHashMap::with_capacity_and_hasher(non_root_count, FxBuildHasher);
            for comment in comments {
                if let Some(id) = comment.node_id.get()
                    && id != NodeId::ROOT
                {
                    map.insert(id, None);
                }
            }
            Self::Sparse(map)
        }
    }

    #[inline]
    fn record_kind(&mut self, kind: AstKind<'_>, new_index: u32, new_id: NodeId) {
        match self {
            Self::None => {}
            Self::Dense(table) => {
                let old_id = kind.node_id();
                // Non-owners (including slot `0` / `NodeId::DUMMY`) hold `0` and are skipped
                // without writing, matching `Sparse` and avoiding dirtying zero pages.
                if let Some(slot) = table.get_mut(old_id.index()) {
                    let current = *slot;
                    if current != 0 {
                        debug_assert_eq!(
                            current, OWNER_UNMAPPED,
                            "duplicate non-DUMMY comment owner NodeId {old_id:?} encountered while remapping comments"
                        );
                        *slot = new_index;
                    }
                }
            }
            Self::Sparse(map) => {
                let old_id = kind.node_id();
                if old_id != NodeId::DUMMY
                    && let Some(slot) = map.get_mut(&old_id)
                {
                    debug_assert!(
                        slot.is_none(),
                        "duplicate non-DUMMY comment owner NodeId {old_id:?} encountered while remapping comments"
                    );
                    *slot = Some(new_id);
                }
            }
        }
    }

    #[inline(never)]
    fn apply(self, comments: &[Comment]) {
        match self {
            Self::None => {}
            Self::Dense(table) => {
                for comment in comments {
                    if let Some(old_id) = comment.node_id.get()
                        && old_id != NodeId::ROOT
                    {
                        let raw = table.get(old_id.index()).copied().unwrap_or(0);
                        let new_id =
                            (raw != 0 && raw != OWNER_UNMAPPED).then(|| NodeId::new(raw as usize));
                        comment.node_id.set(new_id);
                    }
                }
            }
            Self::Sparse(map) => {
                for comment in comments {
                    if let Some(old_id) = comment.node_id.get()
                        && old_id != NodeId::ROOT
                    {
                        let new_id = map.get(&old_id).copied().flatten();
                        comment.node_id.set(new_id);
                    }
                }
            }
        }
    }
}

/// The node-related state the builder keeps while traversing.
///
/// Bundles the three independent pieces of traversal state — the standalone
/// visited-node counter, the cursor of the node currently being visited, and the
/// actual node storage — so the [`SemanticBuilder`] doesn't have to track them
/// as separate fields.
///
/// [`SemanticBuilder`]: crate::SemanticBuilder
pub struct AstNodeStore<'a> {
    /// Number of visited AST nodes. Used both for stats verification and to assign
    /// dense `NodeId`s when building the full node store.
    node_count: u32,
    /// `NodeId` of the node currently being visited.
    pub current_node_id: NodeId,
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
    Full { nodes: AstNodes<'a>, comment_remap: CommentNodeIdRemap },
    /// Ancestry stack only (compiler pipeline). Preserves existing non-`DUMMY`
    /// `NodeId`s and allocates fresh IDs for non-`Program` `DUMMY` nodes from
    /// `Program::next_node_id`.
    Ancestry { stack: AncestryStack<'a>, next_node_id: Option<NodeIdCounter<'a>> },
}

impl Default for AstNodeStore<'_> {
    fn default() -> Self {
        Self {
            node_count: 0,
            current_node_id: NodeId::new(0),
            // Default to the compiler pipeline (ancestry stack, no full store).
            kind: AstNodeStoreKind::Ancestry {
                stack: AncestryStack::default(),
                next_node_id: None,
            },
        }
    }
}

impl<'a> AstNodeStore<'a> {
    /// Switch between the two mutually-exclusive modes. Called at construction
    /// before traversal starts.
    pub fn set_build_nodes(&mut self, yes: bool) {
        self.kind = if yes {
            AstNodeStoreKind::Full {
                nodes: AstNodes::default(),
                comment_remap: CommentNodeIdRemap::None,
            }
        } else {
            AstNodeStoreKind::Ancestry { stack: AncestryStack::default(), next_node_id: None }
        };
    }

    /// Number of nodes allocated so far. Source of truth, valid in both modes.
    #[inline]
    pub fn node_count(&self) -> u32 {
        self.node_count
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
        debug_assert_eq!(self.node_count, 0);
        self.node_count = 1;
        kind.set_node_id(NodeId::ROOT);
        self.current_node_id = NodeId::ROOT;
        match &mut self.kind {
            AstNodeStoreKind::Full { nodes, .. } => {
                nodes.add_program_node(
                    kind,
                    scope_id,
                    #[cfg(feature = "cfg")]
                    cfg_id,
                    flags,
                );
            }
            AstNodeStoreKind::Ancestry { stack, next_node_id } => {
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
        let parent_node_id = self.current_node_id;
        let node_index = self.node_count;
        self.node_count += 1;

        match &mut self.kind {
            AstNodeStoreKind::Full { nodes, comment_remap } => {
                let node_id = NodeId::new(node_index as usize);
                comment_remap.record_kind(kind, node_index, node_id);
                kind.set_node_id(node_id);
                self.current_node_id = node_id;
                nodes.add_node(
                    node_id,
                    kind,
                    scope_id,
                    parent_node_id,
                    #[cfg(feature = "cfg")]
                    cfg_id,
                    flags,
                );
            }
            AstNodeStoreKind::Ancestry { stack, next_node_id } => {
                let existing = kind.node_id();
                let node_id = if existing == NodeId::DUMMY {
                    let id = next_node_id
                        .expect("enter_program must be called before enter_node")
                        .next_id();
                    kind.set_node_id(id);
                    id
                } else {
                    existing
                };
                self.current_node_id = node_id;
                stack.push(kind);
            }
        }
    }

    /// Restore `current_node_id` to the parent when leaving the current node.
    #[inline]
    pub fn leave_node(&mut self) {
        match &mut self.kind {
            AstNodeStoreKind::Full { nodes, .. } => {
                self.current_node_id = nodes.parent_id(self.current_node_id);
            }
            AstNodeStoreKind::Ancestry { stack, .. } => {
                stack.pop();
                self.current_node_id = stack.current_node_id();
            }
        }
    }

    /// Reserve capacity in the full node store and initialize comment `NodeId`
    /// remapping (no-op in ancestry mode).
    #[inline]
    pub fn prepare(&mut self, estimated_nodes: usize, comments: &[Comment]) {
        if let AstNodeStoreKind::Full { nodes, comment_remap } = &mut self.kind {
            nodes.reserve(estimated_nodes);
            *comment_remap = CommentNodeIdRemap::new(comments, estimated_nodes);
        }
    }

    /// Upward-walking view of the current node's ancestors. Reads from the full
    /// node store when it is built, otherwise from the standalone ancestry stack.
    #[inline]
    pub fn ancestry(&self) -> Ancestry<'a, '_> {
        match &self.kind {
            AstNodeStoreKind::Full { nodes, .. } => {
                Ancestry::Nodes { nodes, current_node_id: self.current_node_id }
            }
            AstNodeStoreKind::Ancestry { stack, .. } => Ancestry::Stack(stack),
        }
    }

    /// Finalize traversal and consume into the full [`AstNodes`] store, or an
    /// empty store in ancestry mode.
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
    pub fn finish(self, program: &Program<'a>) -> AstNodes<'a> {
        match self.kind {
            AstNodeStoreKind::Full { nodes, comment_remap } => {
                comment_remap.apply(&program.comments);
                program.next_node_id.set(self.node_count);
                nodes
            }
            AstNodeStoreKind::Ancestry { .. } => AstNodes::default(),
        }
    }
}
