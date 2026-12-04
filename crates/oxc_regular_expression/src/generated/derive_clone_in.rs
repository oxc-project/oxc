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

use crate::ast::*;

impl<'new_alloc> CloneIn<'new_alloc> for Pattern<'_> {
    type Cloned = Pattern<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Pattern {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }
}

impl CloneInSize for Pattern<'_> {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        CloneInSize::clone_in_size_impl(&self.span, options)
            + CloneInSize::clone_in_size_impl(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Disjunction<'_> {
    type Cloned = Disjunction<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Disjunction {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }
}

impl CloneInSize for Disjunction<'_> {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        CloneInSize::clone_in_size_impl(&self.span, options)
            + CloneInSize::clone_in_size_impl(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Alternative<'_> {
    type Cloned = Alternative<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Alternative {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }
}

impl CloneInSize for Alternative<'_> {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        CloneInSize::clone_in_size_impl(&self.span, options)
            + CloneInSize::clone_in_size_impl(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Term<'_> {
    type Cloned = Term<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::BoundaryAssertion(it) => {
                Term::BoundaryAssertion(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::LookAroundAssertion(it) => {
                Term::LookAroundAssertion(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::Quantifier(it) => {
                Term::Quantifier(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::Character(it) => Term::Character(CloneIn::clone_in_impl(it, options, allocator)),
            Self::Dot(it) => Term::Dot(CloneIn::clone_in_impl(it, options, allocator)),
            Self::CharacterClassEscape(it) => {
                Term::CharacterClassEscape(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::UnicodePropertyEscape(it) => {
                Term::UnicodePropertyEscape(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::CharacterClass(it) => {
                Term::CharacterClass(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::CapturingGroup(it) => {
                Term::CapturingGroup(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::IgnoreGroup(it) => {
                Term::IgnoreGroup(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::IndexedReference(it) => {
                Term::IndexedReference(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::NamedReference(it) => {
                Term::NamedReference(CloneIn::clone_in_impl(it, options, allocator))
            }
        }
    }
}

impl CloneInSize for Term<'_> {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        match self {
            Self::BoundaryAssertion(it) => CloneInSize::clone_in_size_impl(it, options),
            Self::LookAroundAssertion(it) => CloneInSize::clone_in_size_impl(it, options),
            Self::Quantifier(it) => CloneInSize::clone_in_size_impl(it, options),
            Self::Character(it) => CloneInSize::clone_in_size_impl(it, options),
            Self::Dot(it) => CloneInSize::clone_in_size_impl(it, options),
            Self::CharacterClassEscape(it) => CloneInSize::clone_in_size_impl(it, options),
            Self::UnicodePropertyEscape(it) => CloneInSize::clone_in_size_impl(it, options),
            Self::CharacterClass(it) => CloneInSize::clone_in_size_impl(it, options),
            Self::CapturingGroup(it) => CloneInSize::clone_in_size_impl(it, options),
            Self::IgnoreGroup(it) => CloneInSize::clone_in_size_impl(it, options),
            Self::IndexedReference(it) => CloneInSize::clone_in_size_impl(it, options),
            Self::NamedReference(it) => CloneInSize::clone_in_size_impl(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BoundaryAssertion {
    type Cloned = BoundaryAssertion;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        BoundaryAssertion {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            kind: CloneIn::clone_in_impl(&self.kind, options, allocator),
        }
    }
}

impl CloneInSize for BoundaryAssertion {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        CloneInSize::clone_in_size_impl(&self.span, options)
            + CloneInSize::clone_in_size_impl(&self.kind, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BoundaryAssertionKind {
    type Cloned = BoundaryAssertionKind;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }
}

impl CloneInSize for BoundaryAssertionKind {
    #[inline(always)]
    fn clone_in_size_impl(&self, _options: &CloneInOptions<'_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for LookAroundAssertion<'_> {
    type Cloned = LookAroundAssertion<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        LookAroundAssertion {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            kind: CloneIn::clone_in_impl(&self.kind, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }
}

impl CloneInSize for LookAroundAssertion<'_> {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        CloneInSize::clone_in_size_impl(&self.span, options)
            + CloneInSize::clone_in_size_impl(&self.kind, options)
            + CloneInSize::clone_in_size_impl(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for LookAroundAssertionKind {
    type Cloned = LookAroundAssertionKind;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }
}

impl CloneInSize for LookAroundAssertionKind {
    #[inline(always)]
    fn clone_in_size_impl(&self, _options: &CloneInOptions<'_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Quantifier<'_> {
    type Cloned = Quantifier<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Quantifier {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            min: CloneIn::clone_in_impl(&self.min, options, allocator),
            max: CloneIn::clone_in_impl(&self.max, options, allocator),
            greedy: CloneIn::clone_in_impl(&self.greedy, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }
}

impl CloneInSize for Quantifier<'_> {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        CloneInSize::clone_in_size_impl(&self.span, options)
            + CloneInSize::clone_in_size_impl(&self.min, options)
            + CloneInSize::clone_in_size_impl(&self.max, options)
            + CloneInSize::clone_in_size_impl(&self.greedy, options)
            + CloneInSize::clone_in_size_impl(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Character {
    type Cloned = Character;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Character {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            kind: CloneIn::clone_in_impl(&self.kind, options, allocator),
            value: CloneIn::clone_in_impl(&self.value, options, allocator),
        }
    }
}

impl CloneInSize for Character {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        CloneInSize::clone_in_size_impl(&self.span, options)
            + CloneInSize::clone_in_size_impl(&self.kind, options)
            + CloneInSize::clone_in_size_impl(&self.value, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterKind {
    type Cloned = CharacterKind;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }
}

impl CloneInSize for CharacterKind {
    #[inline(always)]
    fn clone_in_size_impl(&self, _options: &CloneInOptions<'_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterClassEscape {
    type Cloned = CharacterClassEscape;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        CharacterClassEscape {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            kind: CloneIn::clone_in_impl(&self.kind, options, allocator),
        }
    }
}

impl CloneInSize for CharacterClassEscape {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        CloneInSize::clone_in_size_impl(&self.span, options)
            + CloneInSize::clone_in_size_impl(&self.kind, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterClassEscapeKind {
    type Cloned = CharacterClassEscapeKind;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }
}

impl CloneInSize for CharacterClassEscapeKind {
    #[inline(always)]
    fn clone_in_size_impl(&self, _options: &CloneInOptions<'_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for UnicodePropertyEscape<'_> {
    type Cloned = UnicodePropertyEscape<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        UnicodePropertyEscape {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            negative: CloneIn::clone_in_impl(&self.negative, options, allocator),
            strings: CloneIn::clone_in_impl(&self.strings, options, allocator),
            name: CloneIn::clone_in_impl(&self.name, options, allocator),
            value: CloneIn::clone_in_impl(&self.value, options, allocator),
        }
    }
}

impl CloneInSize for UnicodePropertyEscape<'_> {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        CloneInSize::clone_in_size_impl(&self.span, options)
            + CloneInSize::clone_in_size_impl(&self.negative, options)
            + CloneInSize::clone_in_size_impl(&self.strings, options)
            + CloneInSize::clone_in_size_impl(&self.name, options)
            + CloneInSize::clone_in_size_impl(&self.value, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Dot {
    type Cloned = Dot;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Dot { span: CloneIn::clone_in_impl(&self.span, options, allocator) }
    }
}

impl CloneInSize for Dot {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        CloneInSize::clone_in_size_impl(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterClass<'_> {
    type Cloned = CharacterClass<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        CharacterClass {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            negative: CloneIn::clone_in_impl(&self.negative, options, allocator),
            strings: CloneIn::clone_in_impl(&self.strings, options, allocator),
            kind: CloneIn::clone_in_impl(&self.kind, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }
}

impl CloneInSize for CharacterClass<'_> {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        CloneInSize::clone_in_size_impl(&self.span, options)
            + CloneInSize::clone_in_size_impl(&self.negative, options)
            + CloneInSize::clone_in_size_impl(&self.strings, options)
            + CloneInSize::clone_in_size_impl(&self.kind, options)
            + CloneInSize::clone_in_size_impl(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterClassContentsKind {
    type Cloned = CharacterClassContentsKind;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }
}

impl CloneInSize for CharacterClassContentsKind {
    #[inline(always)]
    fn clone_in_size_impl(&self, _options: &CloneInOptions<'_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterClassContents<'_> {
    type Cloned = CharacterClassContents<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::CharacterClassRange(it) => CharacterClassContents::CharacterClassRange(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::CharacterClassEscape(it) => CharacterClassContents::CharacterClassEscape(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::UnicodePropertyEscape(it) => CharacterClassContents::UnicodePropertyEscape(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::Character(it) => {
                CharacterClassContents::Character(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::NestedCharacterClass(it) => CharacterClassContents::NestedCharacterClass(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::ClassStringDisjunction(it) => CharacterClassContents::ClassStringDisjunction(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
        }
    }
}

impl CloneInSize for CharacterClassContents<'_> {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        match self {
            Self::CharacterClassRange(it) => CloneInSize::clone_in_size_impl(it, options),
            Self::CharacterClassEscape(it) => CloneInSize::clone_in_size_impl(it, options),
            Self::UnicodePropertyEscape(it) => CloneInSize::clone_in_size_impl(it, options),
            Self::Character(it) => CloneInSize::clone_in_size_impl(it, options),
            Self::NestedCharacterClass(it) => CloneInSize::clone_in_size_impl(it, options),
            Self::ClassStringDisjunction(it) => CloneInSize::clone_in_size_impl(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterClassRange {
    type Cloned = CharacterClassRange;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        CharacterClassRange {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            min: CloneIn::clone_in_impl(&self.min, options, allocator),
            max: CloneIn::clone_in_impl(&self.max, options, allocator),
        }
    }
}

impl CloneInSize for CharacterClassRange {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        CloneInSize::clone_in_size_impl(&self.span, options)
            + CloneInSize::clone_in_size_impl(&self.min, options)
            + CloneInSize::clone_in_size_impl(&self.max, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ClassStringDisjunction<'_> {
    type Cloned = ClassStringDisjunction<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ClassStringDisjunction {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            strings: CloneIn::clone_in_impl(&self.strings, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }
}

impl CloneInSize for ClassStringDisjunction<'_> {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        CloneInSize::clone_in_size_impl(&self.span, options)
            + CloneInSize::clone_in_size_impl(&self.strings, options)
            + CloneInSize::clone_in_size_impl(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ClassString<'_> {
    type Cloned = ClassString<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ClassString {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            strings: CloneIn::clone_in_impl(&self.strings, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }
}

impl CloneInSize for ClassString<'_> {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        CloneInSize::clone_in_size_impl(&self.span, options)
            + CloneInSize::clone_in_size_impl(&self.strings, options)
            + CloneInSize::clone_in_size_impl(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CapturingGroup<'_> {
    type Cloned = CapturingGroup<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        CapturingGroup {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            name: CloneIn::clone_in_impl(&self.name, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }
}

impl CloneInSize for CapturingGroup<'_> {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        CloneInSize::clone_in_size_impl(&self.span, options)
            + CloneInSize::clone_in_size_impl(&self.name, options)
            + CloneInSize::clone_in_size_impl(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for IgnoreGroup<'_> {
    type Cloned = IgnoreGroup<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        IgnoreGroup {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            modifiers: CloneIn::clone_in_impl(&self.modifiers, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }
}

impl CloneInSize for IgnoreGroup<'_> {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        CloneInSize::clone_in_size_impl(&self.span, options)
            + CloneInSize::clone_in_size_impl(&self.modifiers, options)
            + CloneInSize::clone_in_size_impl(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Modifiers {
    type Cloned = Modifiers;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Modifiers {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            enabling: CloneIn::clone_in_impl(&self.enabling, options, allocator),
            disabling: CloneIn::clone_in_impl(&self.disabling, options, allocator),
        }
    }
}

impl CloneInSize for Modifiers {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        CloneInSize::clone_in_size_impl(&self.span, options)
            + CloneInSize::clone_in_size_impl(&self.enabling, options)
            + CloneInSize::clone_in_size_impl(&self.disabling, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Modifier {
    type Cloned = Modifier;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }
}

impl CloneInSize for Modifier {
    #[inline(always)]
    fn clone_in_size_impl(&self, _options: &CloneInOptions<'_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for IndexedReference {
    type Cloned = IndexedReference;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        IndexedReference {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            index: CloneIn::clone_in_impl(&self.index, options, allocator),
        }
    }
}

impl CloneInSize for IndexedReference {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        CloneInSize::clone_in_size_impl(&self.span, options)
            + CloneInSize::clone_in_size_impl(&self.index, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for NamedReference<'_> {
    type Cloned = NamedReference<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        NamedReference {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            name: CloneIn::clone_in_impl(&self.name, options, allocator),
        }
    }
}

impl CloneInSize for NamedReference<'_> {
    fn clone_in_size_impl(&self, options: &CloneInOptions<'_>) -> usize {
        CloneInSize::clone_in_size_impl(&self.span, options)
            + CloneInSize::clone_in_size_impl(&self.name, options)
    }
}
