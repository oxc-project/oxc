// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/derives/clone_in.rs`.

#![allow(unused_imports, unused_variables, clippy::default_trait_access, clippy::inline_always)]

use std::cell::Cell;

use oxc_allocator::{Allocator, CloneIn, CloneInSemanticIds};

use crate::scoping::*;

impl<'new_alloc> CloneIn<'new_alloc> for Redeclaration {
    type Cloned = Redeclaration;

    fn clone_in_impl(
        &self,
        with_semantic_ids: CloneInSemanticIds,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Redeclaration {
            span: CloneIn::clone_in_impl(&self.span, with_semantic_ids, allocator),
            declaration: CloneIn::clone_in_impl(&self.declaration, with_semantic_ids, allocator),
            flags: CloneIn::clone_in_impl(&self.flags, with_semantic_ids, allocator),
        }
    }
}
