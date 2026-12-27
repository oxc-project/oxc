mod ancestry;
mod nodes;
mod store;

pub use ancestry::{Ancestry, AncestryStack};
pub use nodes::AstNodes;
pub use store::AstNodeStore;

use std::{fmt, marker::PhantomData, mem, ptr::NonNull};

use oxc_allocator::{Address, GetAddress};
use oxc_ast::{AstKind, AstType};
use oxc_span::{GetSpan, Span};
use oxc_syntax::{
    node::{NodeFlags, NodeId},
    scope::ScopeId,
};

// Mirrors the tag and payload union of `#[repr(C, u8)] AstKind`.
#[repr(C)]
struct AstKindParts {
    ty: AstType,
    ptr: NonNull<()>,
}

/// Semantic information about an AST node.
#[derive(Clone, Copy)]
pub struct AstNode<'a> {
    // Store the parts separately so scope_id and flags fit in AstKind's padding
    // on 64-bit targets. Always keep the tag and pointer from the same AstKind.
    ptr: NonNull<()>,
    ty: AstType,
    marker: PhantomData<AstKind<'a>>,
    scope_id: ScopeId,
    flags: NodeFlags,
}

const _: () = {
    #[cfg(target_pointer_width = "64")]
    assert!(size_of::<AstNode>() == 16);
    #[cfg(target_pointer_width = "32")]
    assert!(size_of::<AstNode>() == 12);
    assert!(align_of::<AstNode>() == align_of::<AstKind>());
};

impl fmt::Debug for AstNode<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AstNode")
            .field("kind", &self.kind())
            .field("scope_id", &self.scope_id)
            .field("flags", &self.flags)
            .finish()
    }
}

impl<'a> AstNode<'a> {
    pub(crate) fn new(kind: AstKind<'a>, scope_id: ScopeId, flags: NodeFlags) -> Self {
        // SAFETY: AstKind has AstType's u8 discriminants and every variant
        // contains one thin shared reference, with the layout of NonNull<()>.
        let AstKindParts { ty, ptr } = unsafe { mem::transmute::<AstKind<'a>, AstKindParts>(kind) };
        Self { ptr, ty, marker: PhantomData, scope_id, flags }
    }

    /// Access the underlying struct from [`oxc_ast`].
    #[inline]
    pub fn kind(&self) -> AstKind<'a> {
        // SAFETY: This reverses the conversion in `new`. The tag and pointer
        // are unchanged and the marker retains the original borrow for 'a.
        unsafe {
            mem::transmute::<AstKindParts, AstKind<'a>>(AstKindParts { ty: self.ty, ptr: self.ptr })
        }
    }

    /// Node id assigned to this AST node.
    #[inline]
    pub fn id(&self) -> NodeId {
        self.kind().node_id()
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
        self.kind().span()
    }
}

impl GetAddress for AstNode<'_> {
    #[inline]
    fn address(&self) -> Address {
        self.kind().address()
    }
}
