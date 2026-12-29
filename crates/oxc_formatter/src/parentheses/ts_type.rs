use oxc_ast::ast::*;
use oxc_span::GetSpan;

use super::NeedsParentheses;
use crate::{
    ast_nodes::{AstNode, AstNodeKind, AstNodes},
    formatter::JsFormatter,
};

/// Looks through single-member `TSUnionType` and `TSIntersectionType` to find the effective parent.
///
/// In Prettier's AST (Babel), single-member unions/intersections (e.g., from leading `|` in
/// `(| number)[]`) don't exist — the parser unwraps them. In oxc's AST, they do exist, so inner
/// types need to "see through" them when checking `needs_parentheses` to get the correct parent
/// context.
fn effective_parent<'b, 'a>(parent: &'b AstNodes<'b, 'a>) -> &'b AstNodes<'b, 'a> {
    match parent {
        AstNodes::TSUnionType(union) if union.types.len() <= 1 => effective_parent(union.parent()),
        AstNodes::TSIntersectionType(intersection) if intersection.types.len() <= 1 => {
            effective_parent(intersection.parent())
        }
        other => other,
    }
}

impl NeedsParentheses<'_> for AstNode<'_, '_, TSType<'_>> {
    fn needs_parentheses(&self, f: &JsFormatter<'_, '_>) -> bool {
        match self.as_kind() {
            AstNodeKind::TSFunctionType(it) => it.needs_parentheses(f),
            AstNodeKind::TSInferType(it) => it.needs_parentheses(f),
            AstNodeKind::TSConstructorType(it) => it.needs_parentheses(f),
            AstNodeKind::TSUnionType(it) => it.needs_parentheses(f),
            AstNodeKind::TSIntersectionType(it) => it.needs_parentheses(f),
            AstNodeKind::TSConditionalType(it) => it.needs_parentheses(f),
            AstNodeKind::TSTypeOperator(it) => it.needs_parentheses(f),
            AstNodeKind::TSTypeQuery(it) => it.needs_parentheses(f),
            AstNodeKind::JSDocNullableType(it) => it.needs_parentheses(f),
            _ => {
                // TODO: incomplete
                false
            }
        }
    }
}

impl NeedsParentheses<'_> for AstNode<'_, '_, TSFunctionType<'_>> {
    #[inline]
    fn needs_parentheses(&self, _f: &JsFormatter<'_, '_>) -> bool {
        let parent = effective_parent(self.parent());

        // TSFunctionType needs parens when used as an arrow function's return type
        // to resolve syntactic ambiguity: `(): () => void => ...` is ambiguous without parens.
        // TSConstructorType does NOT need this — the `new` keyword is unambiguous.
        //
        // https://github.com/prettier/prettier/blob/812a4d0071270f61a7aa549d625b618be7e09d71/src/language-js/parentheses/needs-parentheses.js#L514-L525
        if let AstNodes::TSTypeAnnotation(type_annotation) = parent
            && matches!(type_annotation.parent(), AstNodes::ArrowFunctionExpression(_))
        {
            return true;
        }

        // A generic function type after these `<`s would print `<<`, which TypeScript reads as a left shift;
        // only these owners' type arguments are parsed without splitting it back (`tryParseTypeArguments`).
        // Containment, since `parent` looks through a single-member union.
        // (DIVERGENCES.md#generic-function-type-after-lt-parens)
        if self.type_parameters.is_some()
            && match parent {
                AstNodes::TSTypeAssertion(_) => true,
                AstNodes::TSTypeParameterInstantiation(args) => {
                    matches!(
                        args.parent(),
                        AstNodes::Class(_)
                            | AstNodes::TSClassImplements(_)
                            | AstNodes::TSInterfaceHeritage(_)
                            | AstNodes::TSTypeQuery(_)
                            | AstNodes::JSXOpeningElement(_)
                    ) && args.params[0].span().contains_inclusive(self.span)
                }
                _ => false,
            }
        {
            return true;
        }

        function_like_type_needs_parentheses(self.span(), parent, Some(&self.return_type))
    }
}

impl NeedsParentheses<'_> for AstNode<'_, '_, TSInferType<'_>> {
    fn needs_parentheses(&self, _f: &JsFormatter<'_, '_>) -> bool {
        let parent = effective_parent(self.parent());
        match parent {
            AstNodes::TSIntersectionType(_) | AstNodes::TSUnionType(_) => true,
            AstNodes::TSRestType(_) => false,
            _ => operator_type_or_higher_needs_parens(self.span, parent),
        }
    }
}

impl NeedsParentheses<'_> for AstNode<'_, '_, TSConstructorType<'_>> {
    #[inline]
    fn needs_parentheses(&self, _f: &JsFormatter<'_, '_>) -> bool {
        function_like_type_needs_parentheses(
            self.span(),
            effective_parent(self.parent()),
            Some(&self.return_type),
        )
    }
}

impl NeedsParentheses<'_> for AstNode<'_, '_, TSUnionType<'_>> {
    fn needs_parentheses(&self, _f: &JsFormatter<'_, '_>) -> bool {
        // Single-member unions are transparent (formatted as just the member).
        // In Prettier/Babel, these don't exist in the AST.
        if self.types.len() <= 1 {
            return false;
        }
        match effective_parent(self.parent()) {
            AstNodes::TSUnionType(union) => union.types.len() > 1,
            AstNodes::TSIntersectionType(intersection) => intersection.types.len() > 1,
            parent => operator_type_or_higher_needs_parens(self.span(), parent),
        }
    }
}

/// Returns `true` if a function-like TS type (TSFunctionType, TSConstructorType)
/// needs parentheses based on their parent context.
///
/// Note: The arrow-function-return-type case is handled separately by each caller,
/// because only `TSFunctionType` needs parens there (syntactic ambiguity with `=>`),
/// while `TSConstructorType` does not (the `new` keyword is unambiguous).
///
/// Ported from Biome's function_like_type_needs_parentheses
fn function_like_type_needs_parentheses<'a>(
    span: Span,
    parent: &'a AstNodes<'_, 'a>,
    return_type: Option<&'a TSTypeAnnotation<'a>>,
) -> bool {
    match parent {
        // In conditional types
        AstNodes::TSConditionalType(conditional) => {
            let is_check_type = conditional.check_type().span() == span;
            if is_check_type {
                return true;
            }

            let is_extends_type = conditional.extends_type().span() == span;
            if is_extends_type {
                // Need parentheses if return type is TSInferType with constraint
                // or TSTypePredicate with type annotation
                if let Some(return_type) = return_type {
                    match &return_type.type_annotation {
                        TSType::TSInferType(infer_type) => {
                            return infer_type.type_parameter.constraint.is_some();
                        }
                        TSType::TSTypePredicate(predicate) => {
                            return predicate.type_annotation.is_some();
                        }
                        _ => {}
                    }
                }
            }
            false
        }
        AstNodes::TSUnionType(union) => union.types.len() > 1,
        AstNodes::TSIntersectionType(intersection) => intersection.types.len() > 1,
        _ => operator_type_or_higher_needs_parens(span, parent),
    }
}

/// Returns `true` if a TS primary type needs parentheses
/// This is for types that have higher precedence operators as parents
fn operator_type_or_higher_needs_parens(span: Span, parent: &AstNodes) -> bool {
    match parent {
        // These parent types always require parentheses for their operands
        AstNodes::TSArrayType(_)
        | AstNodes::TSTypeOperator(_)
        | AstNodes::TSRestType(_)
        | AstNodes::TSOptionalType(_)
        | AstNodes::JSDocNullableType(_)
        | AstNodes::JSDocNonNullableType(_) => true,
        // Indexed access requires parens if this is the object type
        AstNodes::TSIndexedAccessType(indexed) => indexed.object_type.span() == span,
        _ => false,
    }
}

impl NeedsParentheses<'_> for AstNode<'_, '_, TSIntersectionType<'_>> {
    fn needs_parentheses(&self, _f: &JsFormatter<'_, '_>) -> bool {
        // Single-member intersections are transparent (formatted as just the member).
        if self.types.len() <= 1 {
            return false;
        }
        match effective_parent(self.parent()) {
            AstNodes::TSUnionType(union) => union.types.len() > 1,
            AstNodes::TSIntersectionType(intersection) => intersection.types.len() > 1,
            parent => operator_type_or_higher_needs_parens(self.span(), parent),
        }
    }
}

impl NeedsParentheses<'_> for AstNode<'_, '_, TSConditionalType<'_>> {
    fn needs_parentheses(&self, _f: &JsFormatter<'_, '_>) -> bool {
        let parent = effective_parent(self.parent());
        match parent {
            AstNodes::TSConditionalType(ty) => {
                ty.extends_type().span() == self.span() || ty.check_type().span() == self.span()
            }
            // A conditional type is not allowed bare in a type parameter's constraint position:
            // `<T extends (A extends B ? C : D)>` requires the parentheses.
            // The default position (`= ...`) does not.
            AstNodes::TSTypeParameter(param) => {
                param.constraint().is_some_and(|c| c.span() == self.span())
            }
            AstNodes::TSUnionType(union) => union.types.len() > 1,
            AstNodes::TSIntersectionType(intersection) => intersection.types.len() > 1,
            _ => operator_type_or_higher_needs_parens(self.span, parent),
        }
    }
}

impl NeedsParentheses<'_> for AstNode<'_, '_, TSTypeOperator<'_>> {
    fn needs_parentheses(&self, _f: &JsFormatter<'_, '_>) -> bool {
        operator_type_or_higher_needs_parens(self.span(), effective_parent(self.parent()))
    }
}

impl NeedsParentheses<'_> for AstNode<'_, '_, TSTypeQuery<'_>> {
    fn needs_parentheses(&self, _f: &JsFormatter<'_, '_>) -> bool {
        match effective_parent(self.parent()) {
            AstNodes::TSArrayType(_) => true,
            // Typeof operators are parenthesized when used as an object type in an indexed access
            // to avoid ambiguity of precedence, as it's higher than the JS equivalent:
            // ```typescript
            // const array = [1, 2, 3]
            // type T = typeof array[0]; // => number
            // type T2 = (typeof array)[0]; // => number
            // const J1 = typeof array[0]; // => 'number'
            // const J2 = (typeof array)[0]; // => 'o', because `typeof array` is 'object'
            // ```
            AstNodes::TSIndexedAccessType(indexed) => {
                // The typeof operator only needs parens if it's the object of the indexed access.
                // If it's the index_type, then the braces already act as the visual precedence.
                indexed.object_type().span() == self.span()
            }
            _ => false,
        }
    }
}

/// A prefix `?` takes the whole type behind it (`?A[]` is `?(A[])`),
/// and a postfix one before what can start a type (`[`, `|`, `?`, ...) is read as a conditional type's.
/// So both need parens but at the right end of their parent.
/// Not there: TypeScript reads `(A?` as the start of a function type (`?(A?)` does not parse).
/// A `!` needs none, it binds tighter (`!A[]` is `(!A)[]`).
/// (DIVERGENCES.md#jsdoc-nullable-type-parens)
impl NeedsParentheses<'_> for AstNode<'_, '_, JSDocNullableType<'_>> {
    fn needs_parentheses(&self, _f: &JsFormatter<'_, '_>) -> bool {
        // Containment, since the parent is looked up through a single-member union
        let is_in = |ty: &TSType<'_>| ty.span().contains_inclusive(self.span());
        match effective_parent(self.parent()) {
            AstNodes::TSUnionType(union) => !union.types.last().is_some_and(is_in),
            AstNodes::TSIntersectionType(intersection) => {
                !intersection.types.last().is_some_and(is_in)
            }
            AstNodes::TSConditionalType(conditional) => is_in(if self.postfix() {
                &conditional.extends_type
            } else {
                &conditional.check_type
            }),
            AstNodes::TSTypeOperator(_) | AstNodes::TSRestType(_) => false,
            // `??` is another token
            AstNodes::JSDocNullableType(parent) => parent.postfix() || !self.postfix(),
            parent => operator_type_or_higher_needs_parens(self.span(), parent),
        }
    }
}
