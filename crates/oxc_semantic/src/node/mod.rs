mod ancestry;
mod nodes;
mod store;

pub use ancestry::{Ancestry, AncestryStack};
pub use nodes::AstNodes;
pub use store::AstNodeStore;

use oxc_allocator::{Address, GetAddress};
use oxc_ast::AstKind;
use oxc_span::{GetSpan, Span};
use oxc_syntax::{
    node::{NodeFlags, NodeId},
    scope::ScopeId,
};

/// Semantic node contains all the semantic information about an ast node.
#[derive(Debug, Clone, Copy)]
pub struct AstNode<'a> {
    /// A pointer to the ast node, which resides in the memory arena.
    kind: AstKind<'a>,

    /// Associated Scope (initialized by binding)
    scope_id: ScopeId,

    flags: NodeFlags,
}

impl<'a> AstNode<'a> {
    pub(crate) fn new(kind: AstKind<'a>, scope_id: ScopeId, flags: NodeFlags) -> Self {
        Self { kind, scope_id, flags }
    }

    /// Access the underlying struct from [`oxc_ast`].
    #[inline]
    pub fn kind(&self) -> AstKind<'a> {
        self.kind
    }

    /// Node id assigned to this AST node.
    #[inline]
    pub fn id(&self) -> NodeId {
        self.kind.node_id()
    }

    /// The scope in which this node was declared.
    ///
    /// It is important to note that this is _not_ the scope created _by_ the
    /// node. For example, given a function declaration, this is the scope where
    /// the function is declared, not the scope created by its body.
    #[inline]
    pub fn scope_id(&self) -> ScopeId {
        self.scope_id
    }
}

impl GetSpan for AstNode<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.kind.span()
    }
}

impl GetAddress for AstNode<'_> {
    #[inline]
    fn address(&self) -> Address {
        self.kind.address()
    }
}
