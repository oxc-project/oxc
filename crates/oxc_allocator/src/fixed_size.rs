//! Fixed-size allocators.
//!
//! - [`Allocator::new_fixed_size`]
//! - [`RawTransferMetadata`]

use oxc_ast_macros::ast;

use crate::{Allocator, arena::Arena};

impl Allocator {
    /// Construct a static-sized [`Allocator`] backed by an allocation made via the [`System`] allocator.
    ///
    /// The returned [`Allocator`] uses a single chunk of `BLOCK_SIZE` bytes, aligned on `BLOCK_ALIGN`.
    /// It cannot grow.
    ///
    /// Allocation is made via [`System`] allocator, bypassing any registered alternative global allocator
    /// (e.g. Mimalloc in linter). Mimalloc complains that it cannot serve allocations with high alignment,
    /// and presumably it's pointless to try to obtain such large allocations from a thread-local heap,
    /// so better to go direct to the system allocator anyway.
    ///
    /// Returns `None` if the allocation fails.
    ///
    /// [`System`]: std::alloc::System
    pub fn new_fixed_size() -> Option<Self> {
        let arena = Arena::new_fixed_size()?;
        Some(Self::from_arena(arena))
    }
}

/// Metadata written to end of raw transfer buffer, at offset `ACTIVE_SIZE`.
///
/// Written by `napi/parser`, and by Oxlint for JS plugins and `RuleTester`. Read on JS side.
#[ast]
pub struct RawTransferMetadata {
    /// Offset of the data within buffer.
    /// In `napi/parser`, it's offset of `RawTransferData`. In Oxlint, it's offset of `Program`.
    pub data_offset: u32,
    /// Offset of lexer `Token`s within buffer.
    pub tokens_offset: u32,
    /// Number of lexer `Token`s.
    pub tokens_len: u32,
    /// `true` if AST is TypeScript.
    pub is_ts: bool,
    /// `true` if AST is JSX. Only used by Oxlint. Always `false` in `napi/parser`.
    pub is_jsx: bool,
    /// `true` if source text has a BOM. Only used by Oxlint. Always `false` in `napi/parser`.
    pub has_bom: bool,
}
