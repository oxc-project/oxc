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

use crate::source_type::*;

impl<'new_alloc> CloneIn<'new_alloc> for SourceType {
    type Cloned = SourceType;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        SourceType {
            language: CloneIn::clone_in_impl(&self.language, options, allocator),
            module_kind: CloneIn::clone_in_impl(&self.module_kind, options, allocator),
            variant: CloneIn::clone_in_impl(&self.variant, options, allocator),
            extension: CloneIn::clone_in_impl(&self.extension, options, allocator),
        }
    }
}

impl CloneInSize for SourceType {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        CloneInSize::clone_in_size_impl(&self.language, options)
            + CloneInSize::clone_in_size_impl(&self.module_kind, options)
            + CloneInSize::clone_in_size_impl(&self.variant, options)
            + CloneInSize::clone_in_size_impl(&self.extension, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Language {
    type Cloned = Language;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }
}

impl CloneInSize for Language {
    #[inline(always)]
    fn clone_in_size_impl(&self, _options: &CloneInOptions<'_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ModuleKind {
    type Cloned = ModuleKind;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }
}

impl CloneInSize for ModuleKind {
    #[inline(always)]
    fn clone_in_size_impl(&self, _options: &CloneInOptions<'_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for LanguageVariant {
    type Cloned = LanguageVariant;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }
}

impl CloneInSize for LanguageVariant {
    #[inline(always)]
    fn clone_in_size_impl(&self, _options: &CloneInOptions<'_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for FileExtension {
    type Cloned = FileExtension;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }
}

impl CloneInSize for FileExtension {
    #[inline(always)]
    fn clone_in_size_impl(&self, _options: &CloneInOptions<'_>) -> usize {
        0
    }
}
