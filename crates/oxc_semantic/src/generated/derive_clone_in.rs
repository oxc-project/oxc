// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/derives/clone_in.rs`.

#![allow(
    unused_imports,
    unused_variables,
    clippy::default_trait_access,
    clippy::inline_always,
    clippy::match_same_arms
)]

use std::cell::Cell;

use oxc_allocator::{Allocator, CloneIn, CloneInOptions, CloneInSize};

use crate::scoping::*;

impl<'new_alloc> CloneIn<'new_alloc> for Redeclaration {
    type Cloned = Redeclaration;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Redeclaration {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            declaration: CloneIn::clone_in_impl(&self.declaration, options, allocator),
            flags: CloneIn::clone_in_impl(&self.flags, options, allocator),
        }
    }
}

impl CloneInSize for Redeclaration {
    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneInSize::clone_in_size(&self.span, options)
            + CloneInSize::clone_in_size(&self.declaration, options)
            + CloneInSize::clone_in_size(&self.flags, options)
    }
}
