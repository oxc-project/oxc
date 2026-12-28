//! Detect decorators and auto-accessors in class syntax.

use oxc_ast::ast::{Class, ClassBody, ClassElement, FormalParameters, PrivateIdentifier};
use oxc_ast_visit::VisitJs;
use oxc_str::Str;
use rustc_hash::FxHashSet;

use crate::context::TraverseCtx;

/// Reserve declarations and references, including uses of enclosing private names in nested classes.
#[derive(Clone, Default)]
pub struct PrivateNames<'a>(FxHashSet<&'a str>);

impl<'a> VisitJs<'a> for PrivateNames<'a> {
    fn visit_private_identifier(&mut self, ident: &PrivateIdentifier<'a>) {
        self.0.insert(ident.name.as_str());
    }
}

impl<'a> PrivateNames<'a> {
    pub fn generate(&mut self, base: Str<'a>, ctx: &TraverseCtx<'a>) -> Str<'a> {
        let mut name = base;
        let mut n = 2u32;
        while !self.0.insert(name.as_str()) {
            name = Str::from_strs_array_in([&base, itoa::Buffer::new().format(n)], ctx);
            n += 1;
        }
        name
    }
}

/// Whether a class contains runtime auto-accessors.
pub fn class_body_has_auto_accessors(body: &ClassBody<'_>) -> bool {
    body.body.iter().any(is_auto_accessor)
}

/// Whether a class contains runtime static auto-accessors.
pub fn class_body_has_static_auto_accessor(body: &ClassBody<'_>) -> bool {
    body.body.iter().any(|element| is_auto_accessor(element) && element.r#static())
}

/// Whether a class element is a runtime auto-accessor.
pub fn is_auto_accessor(element: &ClassElement<'_>) -> bool {
    matches!(element, ClassElement::AccessorProperty(prop) if !prop.r#type.is_abstract())
}

/// Whether the class or one of its runtime elements is decorated.
///
/// Decorators on elements that TypeScript erases (`declare` fields, abstract members and method
/// overloads) never run, so they do not make the class decorated.
pub fn class_has_decorators(class: &Class<'_>) -> bool {
    !class.declare
        && (!class.decorators.is_empty()
            || class.body.body.iter().any(|element| match element {
                ClassElement::MethodDefinition(method) => {
                    !method.decorators.is_empty()
                        && !method.r#type.is_abstract()
                        && method.value.body.is_some()
                }
                ClassElement::PropertyDefinition(prop) => {
                    !prop.decorators.is_empty() && !prop.declare && !prop.r#type.is_abstract()
                }
                ClassElement::AccessorProperty(prop) => {
                    !prop.decorators.is_empty() && !prop.r#type.is_abstract()
                }
                ClassElement::StaticBlock(_) | ClassElement::TSIndexSignature(_) => false,
            }))
}

pub fn has_parameter_decorators(params: &FormalParameters<'_>) -> bool {
    params.items.iter().any(|param| !param.decorators.is_empty())
        || params.rest.as_ref().is_some_and(|rest| !rest.decorators.is_empty())
}

/// Whether legacy decorators lower this class by decorating the class itself, which reassigns
/// the class binding to the value returned by `_decorate`.
///
/// That is the case for a runtime class declaration whose class or constructor parameters are
/// decorated.
pub fn legacy_decorators_reassign_class_binding(class: &Class<'_>) -> bool {
    if class.is_expression() || class.declare {
        return false;
    }
    !class.decorators.is_empty()
        || class.body.body.iter().any(|element| {
            matches!(element, ClassElement::MethodDefinition(method)
                if method.kind.is_constructor()
                    && has_parameter_decorators(&method.value.params))
        })
}
