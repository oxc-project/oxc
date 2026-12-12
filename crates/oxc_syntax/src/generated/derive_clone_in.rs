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

use crate::operator::*;
use crate::reference::*;
use crate::symbol::*;

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentOperator {
    type Cloned = AssignmentOperator;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }
}

impl CloneInSize for AssignmentOperator {
    #[inline(always)]
    fn clone_in_size(&self, _options: &CloneInOptions<'_, '_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BinaryOperator {
    type Cloned = BinaryOperator;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }
}

impl CloneInSize for BinaryOperator {
    #[inline(always)]
    fn clone_in_size(&self, _options: &CloneInOptions<'_, '_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for LogicalOperator {
    type Cloned = LogicalOperator;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }
}

impl CloneInSize for LogicalOperator {
    #[inline(always)]
    fn clone_in_size(&self, _options: &CloneInOptions<'_, '_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for UnaryOperator {
    type Cloned = UnaryOperator;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }
}

impl CloneInSize for UnaryOperator {
    #[inline(always)]
    fn clone_in_size(&self, _options: &CloneInOptions<'_, '_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for UpdateOperator {
    type Cloned = UpdateOperator;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }
}

impl CloneInSize for UpdateOperator {
    #[inline(always)]
    fn clone_in_size(&self, _options: &CloneInOptions<'_, '_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ReferenceFlags {
    type Cloned = ReferenceFlags;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }
}

impl CloneInSize for ReferenceFlags {
    #[inline(always)]
    fn clone_in_size(&self, _options: &CloneInOptions<'_, '_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for SymbolFlags {
    type Cloned = SymbolFlags;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }
}

impl CloneInSize for SymbolFlags {
    #[inline(always)]
    fn clone_in_size(&self, _options: &CloneInOptions<'_, '_>) -> usize {
        0
    }
}
