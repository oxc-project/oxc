use oxc_ast::ast::{Expression, IdentifierReference};
use oxc_compat::EngineTargets;

use crate::GlobalContext;

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertyReadSideEffects {
    /// Treat all property read accesses as side effect free.
    None,
    /// Treat all property read accesses as possible side effects.
    #[default]
    All,
}

pub trait MayHaveSideEffectsContext<'a>: GlobalContext<'a> {
    /// Target engines used to decide whether runtime features are supported.
    ///
    /// The default returns `None`. This means target information is unavailable; callers must treat
    /// runtime features as unsupported rather than unconstrained, because unsupported syntax can
    /// make an otherwise pure expression throw at runtime.
    fn engine_targets(&self) -> Option<&EngineTargets> {
        None
    }

    /// Whether to respect the pure annotations.
    ///
    /// Pure annotations are the comments that marks that a expression is pure.
    /// For example, `/* @__PURE__ */`, `/* #__NO_SIDE_EFFECTS__ */`.
    ///
    /// <https://rollupjs.org/configuration-options/#treeshake-annotations>
    fn annotations(&self) -> bool;

    /// Whether to treat this function call as pure.
    ///
    /// This function is called for normal function calls, new calls, and
    /// tagged template calls (`foo()`, `new Foo()`, ``foo`b` ``).
    ///
    /// <https://rollupjs.org/configuration-options/#treeshake-manualpurefunctions>
    fn manual_pure_functions(&self, callee: &Expression) -> bool;

    /// Whether property read accesses have side effects.
    ///
    /// <https://rollupjs.org/configuration-options/#treeshake-propertyreadsideeffects>
    fn property_read_side_effects(&self) -> PropertyReadSideEffects;

    /// Whether property write accesses have side effects.
    ///
    /// <https://rolldown.rs/reference/InputOptions.treeshake#propertywritesideeffects>
    fn property_write_side_effects(&self) -> bool {
        true
    }

    /// Whether looking up this reference can consult a `with` object.
    fn may_resolve_through_with(&self, _ident: &IdentifierReference<'_>) -> bool {
        false
    }

    /// Whether accessing a global variable has side effects.
    ///
    /// Accessing a non-existing global variable will throw an error.
    /// Global variable may be a getter that has side effects.
    ///
    /// <https://rollupjs.org/configuration-options/#treeshake-unknownglobalsideeffects>
    fn unknown_global_side_effects(&self) -> bool;
}

impl<'a, T: MayHaveSideEffectsContext<'a>> MayHaveSideEffectsContext<'a> for &T {
    #[inline]
    fn engine_targets(&self) -> Option<&EngineTargets> {
        (**self).engine_targets()
    }

    #[inline]
    fn annotations(&self) -> bool {
        (**self).annotations()
    }

    #[inline]
    fn manual_pure_functions(&self, callee: &Expression) -> bool {
        (**self).manual_pure_functions(callee)
    }

    #[inline]
    fn property_read_side_effects(&self) -> PropertyReadSideEffects {
        (**self).property_read_side_effects()
    }

    #[inline]
    fn property_write_side_effects(&self) -> bool {
        (**self).property_write_side_effects()
    }

    #[inline]
    fn may_resolve_through_with(&self, ident: &IdentifierReference<'_>) -> bool {
        (**self).may_resolve_through_with(ident)
    }

    #[inline]
    fn unknown_global_side_effects(&self) -> bool {
        (**self).unknown_global_side_effects()
    }
}

impl<'a, T: MayHaveSideEffectsContext<'a>> MayHaveSideEffectsContext<'a> for &mut T {
    #[inline]
    fn engine_targets(&self) -> Option<&EngineTargets> {
        (**self).engine_targets()
    }

    #[inline]
    fn annotations(&self) -> bool {
        (**self).annotations()
    }

    #[inline]
    fn manual_pure_functions(&self, callee: &Expression) -> bool {
        (**self).manual_pure_functions(callee)
    }

    #[inline]
    fn property_read_side_effects(&self) -> PropertyReadSideEffects {
        (**self).property_read_side_effects()
    }

    #[inline]
    fn property_write_side_effects(&self) -> bool {
        (**self).property_write_side_effects()
    }

    #[inline]
    fn may_resolve_through_with(&self, ident: &IdentifierReference<'_>) -> bool {
        (**self).may_resolve_through_with(ident)
    }

    #[inline]
    fn unknown_global_side_effects(&self) -> bool {
        (**self).unknown_global_side_effects()
    }
}
