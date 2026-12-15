use oxc_ast::{AstKind, ast::Program};
#[cfg(feature = "cfg")]
use oxc_cfg::BlockNodeId;
use oxc_syntax::{
    node::{NodeFlags, NodeId, NodeIdCounter},
    scope::ScopeId,
};

use super::{Ancestry, AncestryStack, AstNodes};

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
    Full(AstNodes<'a>),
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
            AstNodeStoreKind::Full(AstNodes::default())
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
            AstNodeStoreKind::Full(nodes) => {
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
            AstNodeStoreKind::Full(nodes) => {
                let node_id = NodeId::new(node_index as usize);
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
            AstNodeStoreKind::Full(nodes) => {
                self.current_node_id = nodes.parent_id(self.current_node_id);
            }
            AstNodeStoreKind::Ancestry { stack, .. } => {
                stack.pop();
                self.current_node_id = stack.current_node_id();
            }
        }
    }

    /// Reserve capacity in the full node store (no-op in ancestry mode).
    #[inline]
    pub fn reserve(&mut self, additional: usize) {
        if let AstNodeStoreKind::Full(nodes) = &mut self.kind {
            nodes.reserve(additional);
        }
    }

    /// Upward-walking view of the current node's ancestors. Reads from the full
    /// node store when it is built, otherwise from the standalone ancestry stack.
    #[inline]
    pub fn ancestry(&self) -> Ancestry<'a, '_> {
        match &self.kind {
            AstNodeStoreKind::Full(nodes) => {
                Ancestry::Nodes { nodes, current_node_id: self.current_node_id }
            }
            AstNodeStoreKind::Ancestry { stack, .. } => Ancestry::Stack(stack),
        }
    }

    /// Consume into the full [`AstNodes`] store, or an empty store in ancestry
    /// mode.
    #[inline]
    pub fn finish(self, program: &Program<'a>) -> AstNodes<'a> {
        match self.kind {
            AstNodeStoreKind::Full(nodes) => {
                program.next_node_id.set(self.node_count);
                nodes
            }
            AstNodeStoreKind::Ancestry { .. } => AstNodes::default(),
        }
    }
}
