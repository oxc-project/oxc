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

use oxc_allocator::{Allocator, CloneIn, CloneInOptions};

use crate::ast::*;

impl<'new_alloc> CloneIn<'new_alloc> for Pattern<'_> {
    type Cloned = Pattern<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Pattern {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.span, options) + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Disjunction<'_> {
    type Cloned = Disjunction<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Disjunction {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.span, options) + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Alternative<'_> {
    type Cloned = Alternative<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Alternative {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.span, options) + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Term<'_> {
    type Cloned = Term<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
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

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::BoundaryAssertion(it) => CloneIn::clone_in_size(it, options),
            Self::LookAroundAssertion(it) => CloneIn::clone_in_size(it, options),
            Self::Quantifier(it) => CloneIn::clone_in_size(it, options),
            Self::Character(it) => CloneIn::clone_in_size(it, options),
            Self::Dot(it) => CloneIn::clone_in_size(it, options),
            Self::CharacterClassEscape(it) => CloneIn::clone_in_size(it, options),
            Self::UnicodePropertyEscape(it) => CloneIn::clone_in_size(it, options),
            Self::CharacterClass(it) => CloneIn::clone_in_size(it, options),
            Self::CapturingGroup(it) => CloneIn::clone_in_size(it, options),
            Self::IgnoreGroup(it) => CloneIn::clone_in_size(it, options),
            Self::IndexedReference(it) => CloneIn::clone_in_size(it, options),
            Self::NamedReference(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BoundaryAssertion {
    type Cloned = BoundaryAssertion;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        BoundaryAssertion {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            kind: CloneIn::clone_in_impl(&self.kind, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.span, options) + CloneIn::clone_in_size(&self.kind, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BoundaryAssertionKind {
    type Cloned = BoundaryAssertionKind;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }

    #[inline(always)]
    fn clone_in_size(&self, _options: &CloneInOptions<'_, '_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for LookAroundAssertion<'_> {
    type Cloned = LookAroundAssertion<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        LookAroundAssertion {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            kind: CloneIn::clone_in_impl(&self.kind, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.kind, options)
            + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for LookAroundAssertionKind {
    type Cloned = LookAroundAssertionKind;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }

    #[inline(always)]
    fn clone_in_size(&self, _options: &CloneInOptions<'_, '_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Quantifier<'_> {
    type Cloned = Quantifier<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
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

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.min, options)
            + CloneIn::clone_in_size(&self.max, options)
            + CloneIn::clone_in_size(&self.greedy, options)
            + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Character {
    type Cloned = Character;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Character {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            kind: CloneIn::clone_in_impl(&self.kind, options, allocator),
            value: CloneIn::clone_in_impl(&self.value, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.kind, options)
            + CloneIn::clone_in_size(&self.value, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterKind {
    type Cloned = CharacterKind;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }

    #[inline(always)]
    fn clone_in_size(&self, _options: &CloneInOptions<'_, '_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterClassEscape {
    type Cloned = CharacterClassEscape;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        CharacterClassEscape {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            kind: CloneIn::clone_in_impl(&self.kind, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.span, options) + CloneIn::clone_in_size(&self.kind, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterClassEscapeKind {
    type Cloned = CharacterClassEscapeKind;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }

    #[inline(always)]
    fn clone_in_size(&self, _options: &CloneInOptions<'_, '_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for UnicodePropertyEscape<'_> {
    type Cloned = UnicodePropertyEscape<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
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

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.negative, options)
            + CloneIn::clone_in_size(&self.strings, options)
            + CloneIn::clone_in_size(&self.name, options)
            + CloneIn::clone_in_size(&self.value, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Dot {
    type Cloned = Dot;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Dot { span: CloneIn::clone_in_impl(&self.span, options, allocator) }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterClass<'_> {
    type Cloned = CharacterClass<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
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

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.negative, options)
            + CloneIn::clone_in_size(&self.strings, options)
            + CloneIn::clone_in_size(&self.kind, options)
            + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterClassContentsKind {
    type Cloned = CharacterClassContentsKind;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }

    #[inline(always)]
    fn clone_in_size(&self, _options: &CloneInOptions<'_, '_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterClassContents<'_> {
    type Cloned = CharacterClassContents<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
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

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::CharacterClassRange(it) => CloneIn::clone_in_size(it, options),
            Self::CharacterClassEscape(it) => CloneIn::clone_in_size(it, options),
            Self::UnicodePropertyEscape(it) => CloneIn::clone_in_size(it, options),
            Self::Character(it) => CloneIn::clone_in_size(it, options),
            Self::NestedCharacterClass(it) => CloneIn::clone_in_size(it, options),
            Self::ClassStringDisjunction(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CharacterClassRange {
    type Cloned = CharacterClassRange;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        CharacterClassRange {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            min: CloneIn::clone_in_impl(&self.min, options, allocator),
            max: CloneIn::clone_in_impl(&self.max, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.min, options)
            + CloneIn::clone_in_size(&self.max, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ClassStringDisjunction<'_> {
    type Cloned = ClassStringDisjunction<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ClassStringDisjunction {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            strings: CloneIn::clone_in_impl(&self.strings, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.strings, options)
            + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ClassString<'_> {
    type Cloned = ClassString<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ClassString {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            strings: CloneIn::clone_in_impl(&self.strings, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.strings, options)
            + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CapturingGroup<'_> {
    type Cloned = CapturingGroup<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        CapturingGroup {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            name: CloneIn::clone_in_impl(&self.name, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.name, options)
            + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for IgnoreGroup<'_> {
    type Cloned = IgnoreGroup<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        IgnoreGroup {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            modifiers: CloneIn::clone_in_impl(&self.modifiers, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.modifiers, options)
            + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Modifiers {
    type Cloned = Modifiers;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Modifiers {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            enabling: CloneIn::clone_in_impl(&self.enabling, options, allocator),
            disabling: CloneIn::clone_in_impl(&self.disabling, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.enabling, options)
            + CloneIn::clone_in_size(&self.disabling, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Modifier {
    type Cloned = Modifier;

    #[inline(always)]
    fn clone_in_impl(
        &self,
        _options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        *self
    }

    #[inline(always)]
    fn clone_in_size(&self, _options: &CloneInOptions<'_, '_>) -> usize {
        0
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for IndexedReference {
    type Cloned = IndexedReference;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        IndexedReference {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            index: CloneIn::clone_in_impl(&self.index, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.span, options) + CloneIn::clone_in_size(&self.index, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for NamedReference<'_> {
    type Cloned = NamedReference<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        NamedReference {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            name: CloneIn::clone_in_impl(&self.name, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.span, options) + CloneIn::clone_in_size(&self.name, options)
    }
}
