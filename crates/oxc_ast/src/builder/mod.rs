//! AST builder.
//!
//! AST nodes are created by builder methods defined on the AST types themselves,
//! which are passed an `&impl GetAstBuilder` or an `&impl GetAllocator`:
//!
//! * `Statement::new_expression_statement(span, expr, &builder)`
//! * `Vec::new_in(&builder)`, `Ident::from_str_in(str, &builder)`
//!
//! [`AstBuilder`] provides the memory arena and [`NodeId`]s that these methods use.
//! It is not [`Copy`] or [`Clone`], and is passed by reference.
//! Its `allocator` field is private - use the `allocator` method provided by the [`GetAllocator`] trait.
//!
//! Implementing [`GetAstBuilder`] on types which hold an [`AstBuilder`] allows for a shorter syntax:
//!
//! * Long: `Vec::new_in(&self.ast)`
//! * Short: `Vec::new_in(self)`
//!
//! e.g.:
//!
//! ```
//! use oxc_allocator::{Allocator, ArenaVec, GetAllocator};
//! use oxc_ast::{ast::*, builder::{AstBuilder, GetAstBuilder}};
//! use oxc_span::SPAN;
//!
//! struct MyAstProcessor<'a> {
//!     builder: AstBuilder<'a>,
//! }
//!
//! impl<'a> GetAstBuilder<'a> for MyAstProcessor<'a> {
//!     type Builder = AstBuilder<'a>;
//!
//!     fn builder(&self) -> &AstBuilder<'a> {
//!         &self.builder
//!     }
//! }
//!
//! impl<'a> GetAllocator<'a> for MyAstProcessor<'a> {
//!     fn allocator(&self) -> &'a Allocator {
//!         self.builder.allocator()
//!     }
//! }
//!
//! impl<'a> MyAstProcessor<'a> {
//!     pub fn new(allocator: &'a Allocator) -> Self {
//!         let builder = AstBuilder::new_fresh(allocator);
//!         Self { builder }
//!     }
//!
//!     /// Create a `Vec` of 3 x `null` expressions.
//!     pub fn null_literals_array(&self) -> ArenaVec<'a, Expression<'a>> {
//!         // Can just pass `self` to all these methods, because `GetAstBuilder`
//!         // and `GetAllocator` are implemented on `MyAstProcessor`
//!         ArenaVec::from_array_in(
//!             [
//!                 Expression::new_null_literal(SPAN, self),
//!                 Expression::new_null_literal(SPAN, self),
//!                 Expression::new_null_literal(SPAN, self),
//!             ],
//!             self
//!         )
//!     }
//! }
//! ```
//!
//! These AST type builder methods are defined in `../generated/builder_methods.rs` and `custom.rs`.
//!
//! ## Migration from the old builder
//!
//! [`AstBuilder`] used to be a [`Copy`] type with its own methods for creating AST nodes
//! (e.g. `builder.statement_expression(span, expr)`) and primitives (e.g. `builder.vec()`,`builder.ident(str)`).
//! Those methods have now been removed. Use the AST type builder methods described above instead.
//!
//! [`AstBuilder`] is no longer re-exported from the crate root either -
//! import it from this module instead.
//!
//! Explanation of the motivation for this change here: <https://github.com/oxc-project/oxc/issues/23043>.

use oxc_allocator::{Allocator, GetAllocator};
use oxc_syntax::node::{NodeId, NodeIdCounter};

use crate::ast::Program;

mod custom;

/// Trait for types which can create AST nodes.
///
/// Implemented by [`AstBuilder`], and provides the memory arena and [`NodeId`]s used by the AST node
/// builder methods defined on AST types (e.g. `Statement::new_expression_statement`).
///
/// AST node builder methods are generic over `A: GetAstBuilder<'a>`, so they can be called with a
/// builder directly, or with a type which exposes one by implementing [`GetAstBuilder`]
/// (e.g. parser or traverse context).
///
/// [`AstBuild`] types must also implement:
///
/// * [`GetAstBuilder`] - referring to itself
/// * [`GetAllocator`]
///
/// These bounds mean that any type returned by [`GetAstBuilder::builder`] can be passed to
/// any other method which accepts any `&impl GetAstBuilder<'a>` or `&impl GetAllocator<'a>`
/// (i.e. other AST builder methods).
pub trait AstBuild<'a>: GetAstBuilder<'a, Builder = Self> + GetAllocator<'a> {
    /// Get [`NodeId`] to assign to an AST node.
    fn node_id(&self) -> NodeId;

    /// Return the next unused ID without consuming it. A new [`Program`] starts its own
    /// counter at this value, past all IDs allocated for its children.
    fn next_node_id(&self) -> u32;
}

/// Trait for types which provide access to an [`AstBuild`]er.
///
/// Implemented by the [`AstBuild`]ers themselves (returning `self`), and by types which hold one
/// (e.g. parser or traverse context). AST node builder methods take any `&impl GetAstBuilder<'a>`,
/// so they can be called with a builder directly, or with a type which holds one.
pub trait GetAstBuilder<'a> {
    /// The [`AstBuild`]er type that this provides access to.
    type Builder: AstBuild<'a>;

    /// Get the [`AstBuild`]er.
    fn builder(&self) -> &Self::Builder;
}

/// AST builder which allocates unique [`NodeId`]s from a [`NodeIdCounter`].
///
/// Construct via [`AstBuilder::from_program`] to allocate IDs in the same sequence as an existing
/// [`Program`], [`AstBuilder::from_counter`] to share an existing counter, or
/// [`AstBuilder::new_fresh`] when building a new AST before a [`Program`] exists.
///
/// For detached AST snippets or tests that intentionally want [`NodeId::DUMMY`], use
/// [`DummyAstBuilder`].
pub struct AstBuilder<'a> {
    /// The memory allocator used to allocate AST nodes in the arena.
    allocator: &'a Allocator,
    /// Shared counter used to assign unique [`NodeId`]s to newly built AST nodes.
    next_node_id: NodeIdCounter<'a>,
}

impl<'a> AstBuilder<'a> {
    /// Create an [`AstBuilder`] that allocates AST nodes in `allocator` and draws
    /// unique [`NodeId`]s from `program.next_node_id`.
    ///
    /// Does not keep `program` borrowed because [`NodeIdCounter`] is arena-backed and [`Copy`].
    #[inline]
    pub fn from_program(allocator: &'a Allocator, program: &Program<'a>) -> Self {
        Self { allocator, next_node_id: program.next_node_id }
    }

    /// Create an [`AstBuilder`] backed by a specific [`NodeIdCounter`].
    #[inline]
    pub fn from_counter(allocator: &'a Allocator, next_node_id: NodeIdCounter<'a>) -> Self {
        Self { allocator, next_node_id }
    }

    /// Create an [`AstBuilder`] with a fresh [`NodeIdCounter`] starting at `1`.
    ///
    /// Use this builder for the children and the [`Program`] itself. After construction,
    /// use [`Self::from_program`] to add nodes to the program.
    #[inline]
    pub fn new_fresh(allocator: &'a Allocator) -> Self {
        Self { allocator, next_node_id: NodeIdCounter::new_in(allocator) }
    }

    /// Get the [`NodeIdCounter`] backing this builder.
    #[inline]
    pub fn counter(&self) -> NodeIdCounter<'a> {
        self.next_node_id
    }

    /// Switch this builder to allocate [`NodeId`]s from `next_node_id`.
    #[inline]
    pub fn set_counter(&mut self, next_node_id: NodeIdCounter<'a>) {
        self.next_node_id = next_node_id;
    }
}

impl<'a> AstBuild<'a> for AstBuilder<'a> {
    /// Get [`NodeId`] to assign to an AST node.
    #[inline]
    fn node_id(&self) -> NodeId {
        self.next_node_id.next_id()
    }

    #[inline]
    fn next_node_id(&self) -> u32 {
        self.next_node_id.get()
    }
}

impl<'a> GetAstBuilder<'a> for AstBuilder<'a> {
    type Builder = Self;

    #[inline]
    fn builder(&self) -> &Self {
        self
    }
}

impl<'a> GetAllocator<'a> for AstBuilder<'a> {
    /// Get the memory [`Allocator`] to allocate AST types in.
    #[inline]
    fn allocator(&self) -> &'a Allocator {
        self.allocator
    }
}

/// AST builder which assigns [`NodeId::DUMMY`] to all AST nodes.
///
/// For detached AST snippets, unit tests, and codegen-only helpers that do not attach
/// built nodes to a [`Program`].
pub struct DummyAstBuilder<'a> {
    /// The memory allocator used to allocate AST nodes in the arena.
    allocator: &'a Allocator,
}

impl<'a> DummyAstBuilder<'a> {
    /// Create a new [`DummyAstBuilder`] that allocates AST types in the provided [`Allocator`].
    #[inline]
    pub fn new(allocator: &'a Allocator) -> Self {
        Self { allocator }
    }
}

impl<'a> AstBuild<'a> for DummyAstBuilder<'a> {
    /// Always returns [`NodeId::DUMMY`].
    #[inline]
    fn node_id(&self) -> NodeId {
        NodeId::DUMMY
    }

    #[inline]
    fn next_node_id(&self) -> u32 {
        1
    }
}

impl<'a> GetAstBuilder<'a> for DummyAstBuilder<'a> {
    type Builder = Self;

    #[inline]
    fn builder(&self) -> &Self {
        self
    }
}

impl<'a> GetAllocator<'a> for DummyAstBuilder<'a> {
    /// Get the memory [`Allocator`] to allocate AST types in.
    #[inline]
    fn allocator(&self) -> &'a Allocator {
        self.allocator
    }
}
