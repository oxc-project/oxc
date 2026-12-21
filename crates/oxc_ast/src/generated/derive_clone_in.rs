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

use crate::ast::comment::*;
use crate::ast::js::*;
use crate::ast::jsx::*;
use crate::ast::literal::*;
use crate::ast::ts::*;

impl<'new_alloc> CloneIn<'new_alloc> for Program<'_> {
    type Cloned = Program<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Program {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            source_type: CloneIn::clone_in_impl(&self.source_type, options, allocator),
            source_text: CloneIn::clone_in_impl(&self.source_text, options, allocator),
            comments: CloneIn::clone_in_impl(&self.comments, options, allocator),
            hashbang: CloneIn::clone_in_impl(&self.hashbang, options, allocator),
            directives: CloneIn::clone_in_impl(&self.directives, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
            next_node_id: CloneIn::clone_in_impl(&self.next_node_id, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.source_type, options)
            + CloneIn::clone_in_size(&self.source_text, options)
            + CloneIn::clone_in_size(&self.comments, options)
            + CloneIn::clone_in_size(&self.hashbang, options)
            + CloneIn::clone_in_size(&self.directives, options)
            + CloneIn::clone_in_size(&self.body, options)
            + CloneIn::clone_in_size(&self.next_node_id, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Expression<'_> {
    type Cloned = Expression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::BooleanLiteral(it) => {
                Expression::BooleanLiteral(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::NullLiteral(it) => {
                Expression::NullLiteral(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::NumericLiteral(it) => {
                Expression::NumericLiteral(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::BigIntLiteral(it) => {
                Expression::BigIntLiteral(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::RegExpLiteral(it) => {
                Expression::RegExpLiteral(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::StringLiteral(it) => {
                Expression::StringLiteral(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TemplateLiteral(it) => {
                Expression::TemplateLiteral(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::Identifier(it) => {
                Expression::Identifier(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::Super(it) => Expression::Super(CloneIn::clone_in_impl(it, options, allocator)),
            Self::ArrayExpression(it) => {
                Expression::ArrayExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ArrowFunctionExpression(it) => {
                Expression::ArrowFunctionExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::AssignmentExpression(it) => {
                Expression::AssignmentExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::AwaitExpression(it) => {
                Expression::AwaitExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::BinaryExpression(it) => {
                Expression::BinaryExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::CallExpression(it) => {
                Expression::CallExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ChainExpression(it) => {
                Expression::ChainExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ClassExpression(it) => {
                Expression::ClassExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ConditionalExpression(it) => {
                Expression::ConditionalExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::FunctionExpression(it) => {
                Expression::FunctionExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ImportExpression(it) => {
                Expression::ImportExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::LogicalExpression(it) => {
                Expression::LogicalExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::NewExpression(it) => {
                Expression::NewExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ObjectExpression(it) => {
                Expression::ObjectExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ParenthesizedExpression(it) => {
                Expression::ParenthesizedExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::SequenceExpression(it) => {
                Expression::SequenceExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TaggedTemplateExpression(it) => {
                Expression::TaggedTemplateExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ThisExpression(it) => {
                Expression::ThisExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::UnaryExpression(it) => {
                Expression::UnaryExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::UpdateExpression(it) => {
                Expression::UpdateExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::YieldExpression(it) => {
                Expression::YieldExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::PrivateInExpression(it) => {
                Expression::PrivateInExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ImportMeta(it) => {
                Expression::ImportMeta(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::NewTarget(it) => {
                Expression::NewTarget(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::JSXElement(it) => {
                Expression::JSXElement(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::JSXFragment(it) => {
                Expression::JSXFragment(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSAsExpression(it) => {
                Expression::TSAsExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSSatisfiesExpression(it) => {
                Expression::TSSatisfiesExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSTypeAssertion(it) => {
                Expression::TSTypeAssertion(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSNonNullExpression(it) => {
                Expression::TSNonNullExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSInstantiationExpression(it) => Expression::TSInstantiationExpression(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::V8IntrinsicExpression(it) => {
                Expression::V8IntrinsicExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => Expression::from(CloneIn::clone_in_impl(
                self.to_member_expression(),
                options,
                allocator,
            )),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::BooleanLiteral(it) => CloneIn::clone_in_size(it, options),
            Self::NullLiteral(it) => CloneIn::clone_in_size(it, options),
            Self::NumericLiteral(it) => CloneIn::clone_in_size(it, options),
            Self::BigIntLiteral(it) => CloneIn::clone_in_size(it, options),
            Self::RegExpLiteral(it) => CloneIn::clone_in_size(it, options),
            Self::StringLiteral(it) => CloneIn::clone_in_size(it, options),
            Self::TemplateLiteral(it) => CloneIn::clone_in_size(it, options),
            Self::Identifier(it) => CloneIn::clone_in_size(it, options),
            Self::Super(it) => CloneIn::clone_in_size(it, options),
            Self::ArrayExpression(it) => CloneIn::clone_in_size(it, options),
            Self::ArrowFunctionExpression(it) => CloneIn::clone_in_size(it, options),
            Self::AssignmentExpression(it) => CloneIn::clone_in_size(it, options),
            Self::AwaitExpression(it) => CloneIn::clone_in_size(it, options),
            Self::BinaryExpression(it) => CloneIn::clone_in_size(it, options),
            Self::CallExpression(it) => CloneIn::clone_in_size(it, options),
            Self::ChainExpression(it) => CloneIn::clone_in_size(it, options),
            Self::ClassExpression(it) => CloneIn::clone_in_size(it, options),
            Self::ConditionalExpression(it) => CloneIn::clone_in_size(it, options),
            Self::FunctionExpression(it) => CloneIn::clone_in_size(it, options),
            Self::ImportExpression(it) => CloneIn::clone_in_size(it, options),
            Self::LogicalExpression(it) => CloneIn::clone_in_size(it, options),
            Self::NewExpression(it) => CloneIn::clone_in_size(it, options),
            Self::ObjectExpression(it) => CloneIn::clone_in_size(it, options),
            Self::ParenthesizedExpression(it) => CloneIn::clone_in_size(it, options),
            Self::SequenceExpression(it) => CloneIn::clone_in_size(it, options),
            Self::TaggedTemplateExpression(it) => CloneIn::clone_in_size(it, options),
            Self::ThisExpression(it) => CloneIn::clone_in_size(it, options),
            Self::UnaryExpression(it) => CloneIn::clone_in_size(it, options),
            Self::UpdateExpression(it) => CloneIn::clone_in_size(it, options),
            Self::YieldExpression(it) => CloneIn::clone_in_size(it, options),
            Self::PrivateInExpression(it) => CloneIn::clone_in_size(it, options),
            Self::ImportMeta(it) => CloneIn::clone_in_size(it, options),
            Self::NewTarget(it) => CloneIn::clone_in_size(it, options),
            Self::JSXElement(it) => CloneIn::clone_in_size(it, options),
            Self::JSXFragment(it) => CloneIn::clone_in_size(it, options),
            Self::TSAsExpression(it) => CloneIn::clone_in_size(it, options),
            Self::TSSatisfiesExpression(it) => CloneIn::clone_in_size(it, options),
            Self::TSTypeAssertion(it) => CloneIn::clone_in_size(it, options),
            Self::TSNonNullExpression(it) => CloneIn::clone_in_size(it, options),
            Self::TSInstantiationExpression(it) => CloneIn::clone_in_size(it, options),
            Self::V8IntrinsicExpression(it) => CloneIn::clone_in_size(it, options),
            Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => {
                CloneIn::clone_in_size(self.to_member_expression(), options)
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for IdentifierName<'_> {
    type Cloned = IdentifierName<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        IdentifierName {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            name: CloneIn::clone_in_impl(&self.name, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.name, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for IdentifierReference<'_> {
    type Cloned = IdentifierReference<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        IdentifierReference {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            name: CloneIn::clone_in_impl(&self.name, options, allocator),
            reference_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.reference_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.name, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BindingIdentifier<'_> {
    type Cloned = BindingIdentifier<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        BindingIdentifier {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            name: CloneIn::clone_in_impl(&self.name, options, allocator),
            symbol_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.symbol_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.name, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for LabelIdentifier<'_> {
    type Cloned = LabelIdentifier<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        LabelIdentifier {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            name: CloneIn::clone_in_impl(&self.name, options, allocator),
            label_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.label_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.name, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ThisExpression {
    type Cloned = ThisExpression;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ThisExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ArrayExpression<'_> {
    type Cloned = ArrayExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ArrayExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            elements: CloneIn::clone_in_impl(&self.elements, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.elements, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ArrayExpressionElement<'_> {
    type Cloned = ArrayExpressionElement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::SpreadElement(it) => ArrayExpressionElement::SpreadElement(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::Elision(it) => {
                ArrayExpressionElement::Elision(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::BooleanLiteral(_)
            | Self::NullLiteral(_)
            | Self::NumericLiteral(_)
            | Self::BigIntLiteral(_)
            | Self::RegExpLiteral(_)
            | Self::StringLiteral(_)
            | Self::TemplateLiteral(_)
            | Self::Identifier(_)
            | Self::Super(_)
            | Self::ArrayExpression(_)
            | Self::ArrowFunctionExpression(_)
            | Self::AssignmentExpression(_)
            | Self::AwaitExpression(_)
            | Self::BinaryExpression(_)
            | Self::CallExpression(_)
            | Self::ChainExpression(_)
            | Self::ClassExpression(_)
            | Self::ConditionalExpression(_)
            | Self::FunctionExpression(_)
            | Self::ImportExpression(_)
            | Self::LogicalExpression(_)
            | Self::NewExpression(_)
            | Self::ObjectExpression(_)
            | Self::ParenthesizedExpression(_)
            | Self::SequenceExpression(_)
            | Self::TaggedTemplateExpression(_)
            | Self::ThisExpression(_)
            | Self::UnaryExpression(_)
            | Self::UpdateExpression(_)
            | Self::YieldExpression(_)
            | Self::PrivateInExpression(_)
            | Self::ImportMeta(_)
            | Self::NewTarget(_)
            | Self::JSXElement(_)
            | Self::JSXFragment(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::TSNonNullExpression(_)
            | Self::TSInstantiationExpression(_)
            | Self::V8IntrinsicExpression(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => ArrayExpressionElement::from(
                CloneIn::clone_in_impl(self.to_expression(), options, allocator),
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::SpreadElement(it) => CloneIn::clone_in_size(it, options),
            Self::Elision(it) => CloneIn::clone_in_size(it, options),
            Self::BooleanLiteral(_)
            | Self::NullLiteral(_)
            | Self::NumericLiteral(_)
            | Self::BigIntLiteral(_)
            | Self::RegExpLiteral(_)
            | Self::StringLiteral(_)
            | Self::TemplateLiteral(_)
            | Self::Identifier(_)
            | Self::Super(_)
            | Self::ArrayExpression(_)
            | Self::ArrowFunctionExpression(_)
            | Self::AssignmentExpression(_)
            | Self::AwaitExpression(_)
            | Self::BinaryExpression(_)
            | Self::CallExpression(_)
            | Self::ChainExpression(_)
            | Self::ClassExpression(_)
            | Self::ConditionalExpression(_)
            | Self::FunctionExpression(_)
            | Self::ImportExpression(_)
            | Self::LogicalExpression(_)
            | Self::NewExpression(_)
            | Self::ObjectExpression(_)
            | Self::ParenthesizedExpression(_)
            | Self::SequenceExpression(_)
            | Self::TaggedTemplateExpression(_)
            | Self::ThisExpression(_)
            | Self::UnaryExpression(_)
            | Self::UpdateExpression(_)
            | Self::YieldExpression(_)
            | Self::PrivateInExpression(_)
            | Self::ImportMeta(_)
            | Self::NewTarget(_)
            | Self::JSXElement(_)
            | Self::JSXFragment(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::TSNonNullExpression(_)
            | Self::TSInstantiationExpression(_)
            | Self::V8IntrinsicExpression(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => {
                CloneIn::clone_in_size(self.to_expression(), options)
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Elision {
    type Cloned = Elision;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Elision {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ObjectExpression<'_> {
    type Cloned = ObjectExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ObjectExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            properties: CloneIn::clone_in_impl(&self.properties, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.properties, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ObjectPropertyKind<'_> {
    type Cloned = ObjectPropertyKind<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::ObjectProperty(it) => {
                ObjectPropertyKind::ObjectProperty(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::MethodProperty(it) => {
                ObjectPropertyKind::MethodProperty(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::SpreadProperty(it) => {
                ObjectPropertyKind::SpreadProperty(CloneIn::clone_in_impl(it, options, allocator))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::ObjectProperty(it) => CloneIn::clone_in_size(it, options),
            Self::MethodProperty(it) => CloneIn::clone_in_size(it, options),
            Self::SpreadProperty(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ObjectProperty<'_> {
    type Cloned = ObjectProperty<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ObjectProperty {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            key: CloneIn::clone_in_impl(&self.key, options, allocator),
            value: CloneIn::clone_in_impl(&self.value, options, allocator),
            shorthand: CloneIn::clone_in_impl(&self.shorthand, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.key, options)
            + CloneIn::clone_in_size(&self.value, options)
            + CloneIn::clone_in_size(&self.shorthand, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ObjectMethodProperty<'_> {
    type Cloned = ObjectMethodProperty<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ObjectMethodProperty {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            kind: CloneIn::clone_in_impl(&self.kind, options, allocator),
            key: CloneIn::clone_in_impl(&self.key, options, allocator),
            value: CloneIn::clone_in_impl(&self.value, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.kind, options)
            + CloneIn::clone_in_size(&self.key, options)
            + CloneIn::clone_in_size(&self.value, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ObjectMethodKind {
    type Cloned = ObjectMethodKind;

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

impl<'new_alloc> CloneIn<'new_alloc> for PropertyKey<'_> {
    type Cloned = PropertyKey<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::StaticIdentifier(it) => {
                PropertyKey::StaticIdentifier(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::StaticStringLiteral(it) => {
                PropertyKey::StaticStringLiteral(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::StaticNumericLiteral(it) => {
                PropertyKey::StaticNumericLiteral(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::StaticBigIntLiteral(it) => {
                PropertyKey::StaticBigIntLiteral(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::PrivateIdentifier(it) => {
                PropertyKey::PrivateIdentifier(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::BooleanLiteral(_)
            | Self::NullLiteral(_)
            | Self::NumericLiteral(_)
            | Self::BigIntLiteral(_)
            | Self::RegExpLiteral(_)
            | Self::StringLiteral(_)
            | Self::TemplateLiteral(_)
            | Self::Identifier(_)
            | Self::Super(_)
            | Self::ArrayExpression(_)
            | Self::ArrowFunctionExpression(_)
            | Self::AssignmentExpression(_)
            | Self::AwaitExpression(_)
            | Self::BinaryExpression(_)
            | Self::CallExpression(_)
            | Self::ChainExpression(_)
            | Self::ClassExpression(_)
            | Self::ConditionalExpression(_)
            | Self::FunctionExpression(_)
            | Self::ImportExpression(_)
            | Self::LogicalExpression(_)
            | Self::NewExpression(_)
            | Self::ObjectExpression(_)
            | Self::ParenthesizedExpression(_)
            | Self::SequenceExpression(_)
            | Self::TaggedTemplateExpression(_)
            | Self::ThisExpression(_)
            | Self::UnaryExpression(_)
            | Self::UpdateExpression(_)
            | Self::YieldExpression(_)
            | Self::PrivateInExpression(_)
            | Self::ImportMeta(_)
            | Self::NewTarget(_)
            | Self::JSXElement(_)
            | Self::JSXFragment(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::TSNonNullExpression(_)
            | Self::TSInstantiationExpression(_)
            | Self::V8IntrinsicExpression(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => {
                PropertyKey::from(CloneIn::clone_in_impl(self.to_expression(), options, allocator))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::StaticIdentifier(it) => CloneIn::clone_in_size(it, options),
            Self::StaticStringLiteral(it) => CloneIn::clone_in_size(it, options),
            Self::StaticNumericLiteral(it) => CloneIn::clone_in_size(it, options),
            Self::StaticBigIntLiteral(it) => CloneIn::clone_in_size(it, options),
            Self::PrivateIdentifier(it) => CloneIn::clone_in_size(it, options),
            Self::BooleanLiteral(_)
            | Self::NullLiteral(_)
            | Self::NumericLiteral(_)
            | Self::BigIntLiteral(_)
            | Self::RegExpLiteral(_)
            | Self::StringLiteral(_)
            | Self::TemplateLiteral(_)
            | Self::Identifier(_)
            | Self::Super(_)
            | Self::ArrayExpression(_)
            | Self::ArrowFunctionExpression(_)
            | Self::AssignmentExpression(_)
            | Self::AwaitExpression(_)
            | Self::BinaryExpression(_)
            | Self::CallExpression(_)
            | Self::ChainExpression(_)
            | Self::ClassExpression(_)
            | Self::ConditionalExpression(_)
            | Self::FunctionExpression(_)
            | Self::ImportExpression(_)
            | Self::LogicalExpression(_)
            | Self::NewExpression(_)
            | Self::ObjectExpression(_)
            | Self::ParenthesizedExpression(_)
            | Self::SequenceExpression(_)
            | Self::TaggedTemplateExpression(_)
            | Self::ThisExpression(_)
            | Self::UnaryExpression(_)
            | Self::UpdateExpression(_)
            | Self::YieldExpression(_)
            | Self::PrivateInExpression(_)
            | Self::ImportMeta(_)
            | Self::NewTarget(_)
            | Self::JSXElement(_)
            | Self::JSXFragment(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::TSNonNullExpression(_)
            | Self::TSInstantiationExpression(_)
            | Self::V8IntrinsicExpression(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => {
                CloneIn::clone_in_size(self.to_expression(), options)
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TemplateLiteral<'_> {
    type Cloned = TemplateLiteral<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TemplateLiteral {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            quasis: CloneIn::clone_in_impl(&self.quasis, options, allocator),
            expressions: CloneIn::clone_in_impl(&self.expressions, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.quasis, options)
            + CloneIn::clone_in_size(&self.expressions, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TaggedTemplateExpression<'_> {
    type Cloned = TaggedTemplateExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TaggedTemplateExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            tag: CloneIn::clone_in_impl(&self.tag, options, allocator),
            type_arguments: CloneIn::clone_in_impl(&self.type_arguments, options, allocator),
            quasi: CloneIn::clone_in_impl(&self.quasi, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.tag, options)
            + CloneIn::clone_in_size(&self.type_arguments, options)
            + CloneIn::clone_in_size(&self.quasi, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TemplateElement<'_> {
    type Cloned = TemplateElement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TemplateElement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            value: CloneIn::clone_in_impl(&self.value, options, allocator),
            tail: CloneIn::clone_in_impl(&self.tail, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.value, options)
            + CloneIn::clone_in_size(&self.tail, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TemplateElementValue<'_> {
    type Cloned = TemplateElementValue<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TemplateElementValue {
            raw: CloneIn::clone_in_impl(&self.raw, options, allocator),
            cooked: CloneIn::clone_in_impl(&self.cooked, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.raw, options) + CloneIn::clone_in_size(&self.cooked, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for MemberExpression<'_> {
    type Cloned = MemberExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::ComputedMemberExpression(it) => MemberExpression::ComputedMemberExpression(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::StaticMemberExpression(it) => MemberExpression::StaticMemberExpression(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::PrivateFieldExpression(it) => MemberExpression::PrivateFieldExpression(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::ComputedMemberExpression(it) => CloneIn::clone_in_size(it, options),
            Self::StaticMemberExpression(it) => CloneIn::clone_in_size(it, options),
            Self::PrivateFieldExpression(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ComputedMemberExpression<'_> {
    type Cloned = ComputedMemberExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ComputedMemberExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            object: CloneIn::clone_in_impl(&self.object, options, allocator),
            expression: CloneIn::clone_in_impl(&self.expression, options, allocator),
            optional: CloneIn::clone_in_impl(&self.optional, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.object, options)
            + CloneIn::clone_in_size(&self.expression, options)
            + CloneIn::clone_in_size(&self.optional, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for StaticMemberExpression<'_> {
    type Cloned = StaticMemberExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        StaticMemberExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            object: CloneIn::clone_in_impl(&self.object, options, allocator),
            property: CloneIn::clone_in_impl(&self.property, options, allocator),
            optional: CloneIn::clone_in_impl(&self.optional, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.object, options)
            + CloneIn::clone_in_size(&self.property, options)
            + CloneIn::clone_in_size(&self.optional, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for PrivateFieldExpression<'_> {
    type Cloned = PrivateFieldExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        PrivateFieldExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            object: CloneIn::clone_in_impl(&self.object, options, allocator),
            field: CloneIn::clone_in_impl(&self.field, options, allocator),
            optional: CloneIn::clone_in_impl(&self.optional, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.object, options)
            + CloneIn::clone_in_size(&self.field, options)
            + CloneIn::clone_in_size(&self.optional, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CallExpression<'_> {
    type Cloned = CallExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        CallExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            callee: CloneIn::clone_in_impl(&self.callee, options, allocator),
            type_arguments: CloneIn::clone_in_impl(&self.type_arguments, options, allocator),
            arguments: CloneIn::clone_in_impl(&self.arguments, options, allocator),
            optional: CloneIn::clone_in_impl(&self.optional, options, allocator),
            pure: CloneIn::clone_in_impl(&self.pure, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.callee, options)
            + CloneIn::clone_in_size(&self.type_arguments, options)
            + CloneIn::clone_in_size(&self.arguments, options)
            + CloneIn::clone_in_size(&self.optional, options)
            + CloneIn::clone_in_size(&self.pure, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for NewExpression<'_> {
    type Cloned = NewExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        NewExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            callee: CloneIn::clone_in_impl(&self.callee, options, allocator),
            type_arguments: CloneIn::clone_in_impl(&self.type_arguments, options, allocator),
            arguments: CloneIn::clone_in_impl(&self.arguments, options, allocator),
            pure: CloneIn::clone_in_impl(&self.pure, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.callee, options)
            + CloneIn::clone_in_size(&self.type_arguments, options)
            + CloneIn::clone_in_size(&self.arguments, options)
            + CloneIn::clone_in_size(&self.pure, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ImportMeta {
    type Cloned = ImportMeta;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ImportMeta {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for NewTarget {
    type Cloned = NewTarget;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        NewTarget {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for SpreadElement<'_> {
    type Cloned = SpreadElement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        SpreadElement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            argument: CloneIn::clone_in_impl(&self.argument, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.argument, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Argument<'_> {
    type Cloned = Argument<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::SpreadElement(it) => {
                Argument::SpreadElement(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::BooleanLiteral(_)
            | Self::NullLiteral(_)
            | Self::NumericLiteral(_)
            | Self::BigIntLiteral(_)
            | Self::RegExpLiteral(_)
            | Self::StringLiteral(_)
            | Self::TemplateLiteral(_)
            | Self::Identifier(_)
            | Self::Super(_)
            | Self::ArrayExpression(_)
            | Self::ArrowFunctionExpression(_)
            | Self::AssignmentExpression(_)
            | Self::AwaitExpression(_)
            | Self::BinaryExpression(_)
            | Self::CallExpression(_)
            | Self::ChainExpression(_)
            | Self::ClassExpression(_)
            | Self::ConditionalExpression(_)
            | Self::FunctionExpression(_)
            | Self::ImportExpression(_)
            | Self::LogicalExpression(_)
            | Self::NewExpression(_)
            | Self::ObjectExpression(_)
            | Self::ParenthesizedExpression(_)
            | Self::SequenceExpression(_)
            | Self::TaggedTemplateExpression(_)
            | Self::ThisExpression(_)
            | Self::UnaryExpression(_)
            | Self::UpdateExpression(_)
            | Self::YieldExpression(_)
            | Self::PrivateInExpression(_)
            | Self::ImportMeta(_)
            | Self::NewTarget(_)
            | Self::JSXElement(_)
            | Self::JSXFragment(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::TSNonNullExpression(_)
            | Self::TSInstantiationExpression(_)
            | Self::V8IntrinsicExpression(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => {
                Argument::from(CloneIn::clone_in_impl(self.to_expression(), options, allocator))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::SpreadElement(it) => CloneIn::clone_in_size(it, options),
            Self::BooleanLiteral(_)
            | Self::NullLiteral(_)
            | Self::NumericLiteral(_)
            | Self::BigIntLiteral(_)
            | Self::RegExpLiteral(_)
            | Self::StringLiteral(_)
            | Self::TemplateLiteral(_)
            | Self::Identifier(_)
            | Self::Super(_)
            | Self::ArrayExpression(_)
            | Self::ArrowFunctionExpression(_)
            | Self::AssignmentExpression(_)
            | Self::AwaitExpression(_)
            | Self::BinaryExpression(_)
            | Self::CallExpression(_)
            | Self::ChainExpression(_)
            | Self::ClassExpression(_)
            | Self::ConditionalExpression(_)
            | Self::FunctionExpression(_)
            | Self::ImportExpression(_)
            | Self::LogicalExpression(_)
            | Self::NewExpression(_)
            | Self::ObjectExpression(_)
            | Self::ParenthesizedExpression(_)
            | Self::SequenceExpression(_)
            | Self::TaggedTemplateExpression(_)
            | Self::ThisExpression(_)
            | Self::UnaryExpression(_)
            | Self::UpdateExpression(_)
            | Self::YieldExpression(_)
            | Self::PrivateInExpression(_)
            | Self::ImportMeta(_)
            | Self::NewTarget(_)
            | Self::JSXElement(_)
            | Self::JSXFragment(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::TSNonNullExpression(_)
            | Self::TSInstantiationExpression(_)
            | Self::V8IntrinsicExpression(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => {
                CloneIn::clone_in_size(self.to_expression(), options)
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for UpdateExpression<'_> {
    type Cloned = UpdateExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        UpdateExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            operator: CloneIn::clone_in_impl(&self.operator, options, allocator),
            prefix: CloneIn::clone_in_impl(&self.prefix, options, allocator),
            argument: CloneIn::clone_in_impl(&self.argument, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.operator, options)
            + CloneIn::clone_in_size(&self.prefix, options)
            + CloneIn::clone_in_size(&self.argument, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for UnaryExpression<'_> {
    type Cloned = UnaryExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        UnaryExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            operator: CloneIn::clone_in_impl(&self.operator, options, allocator),
            argument: CloneIn::clone_in_impl(&self.argument, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.operator, options)
            + CloneIn::clone_in_size(&self.argument, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BinaryExpression<'_> {
    type Cloned = BinaryExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        BinaryExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            left: CloneIn::clone_in_impl(&self.left, options, allocator),
            operator: CloneIn::clone_in_impl(&self.operator, options, allocator),
            right: CloneIn::clone_in_impl(&self.right, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.left, options)
            + CloneIn::clone_in_size(&self.operator, options)
            + CloneIn::clone_in_size(&self.right, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for PrivateInExpression<'_> {
    type Cloned = PrivateInExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        PrivateInExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            left: CloneIn::clone_in_impl(&self.left, options, allocator),
            right: CloneIn::clone_in_impl(&self.right, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.left, options)
            + CloneIn::clone_in_size(&self.right, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for LogicalExpression<'_> {
    type Cloned = LogicalExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        LogicalExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            left: CloneIn::clone_in_impl(&self.left, options, allocator),
            operator: CloneIn::clone_in_impl(&self.operator, options, allocator),
            right: CloneIn::clone_in_impl(&self.right, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.left, options)
            + CloneIn::clone_in_size(&self.operator, options)
            + CloneIn::clone_in_size(&self.right, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ConditionalExpression<'_> {
    type Cloned = ConditionalExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ConditionalExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            test: CloneIn::clone_in_impl(&self.test, options, allocator),
            consequent: CloneIn::clone_in_impl(&self.consequent, options, allocator),
            alternate: CloneIn::clone_in_impl(&self.alternate, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.test, options)
            + CloneIn::clone_in_size(&self.consequent, options)
            + CloneIn::clone_in_size(&self.alternate, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentExpression<'_> {
    type Cloned = AssignmentExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        AssignmentExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            operator: CloneIn::clone_in_impl(&self.operator, options, allocator),
            left: CloneIn::clone_in_impl(&self.left, options, allocator),
            right: CloneIn::clone_in_impl(&self.right, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.operator, options)
            + CloneIn::clone_in_size(&self.left, options)
            + CloneIn::clone_in_size(&self.right, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentTarget<'_> {
    type Cloned = AssignmentTarget<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::AssignmentTargetIdentifier(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSNonNullExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => AssignmentTarget::from(CloneIn::clone_in_impl(
                self.to_simple_assignment_target(),
                options,
                allocator,
            )),
            Self::ArrayAssignmentTarget(_) | Self::ObjectAssignmentTarget(_) => {
                AssignmentTarget::from(CloneIn::clone_in_impl(
                    self.to_assignment_target_pattern(),
                    options,
                    allocator,
                ))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::AssignmentTargetIdentifier(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSNonNullExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => {
                CloneIn::clone_in_size(self.to_simple_assignment_target(), options)
            }
            Self::ArrayAssignmentTarget(_) | Self::ObjectAssignmentTarget(_) => {
                CloneIn::clone_in_size(self.to_assignment_target_pattern(), options)
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for SimpleAssignmentTarget<'_> {
    type Cloned = SimpleAssignmentTarget<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::AssignmentTargetIdentifier(it) => {
                SimpleAssignmentTarget::AssignmentTargetIdentifier(CloneIn::clone_in_impl(
                    it, options, allocator,
                ))
            }
            Self::TSAsExpression(it) => SimpleAssignmentTarget::TSAsExpression(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::TSSatisfiesExpression(it) => SimpleAssignmentTarget::TSSatisfiesExpression(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::TSNonNullExpression(it) => SimpleAssignmentTarget::TSNonNullExpression(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::TSTypeAssertion(it) => SimpleAssignmentTarget::TSTypeAssertion(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => SimpleAssignmentTarget::from(
                CloneIn::clone_in_impl(self.to_member_expression(), options, allocator),
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::AssignmentTargetIdentifier(it) => CloneIn::clone_in_size(it, options),
            Self::TSAsExpression(it) => CloneIn::clone_in_size(it, options),
            Self::TSSatisfiesExpression(it) => CloneIn::clone_in_size(it, options),
            Self::TSNonNullExpression(it) => CloneIn::clone_in_size(it, options),
            Self::TSTypeAssertion(it) => CloneIn::clone_in_size(it, options),
            Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => {
                CloneIn::clone_in_size(self.to_member_expression(), options)
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentTargetPattern<'_> {
    type Cloned = AssignmentTargetPattern<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::ArrayAssignmentTarget(it) => AssignmentTargetPattern::ArrayAssignmentTarget(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::ObjectAssignmentTarget(it) => AssignmentTargetPattern::ObjectAssignmentTarget(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::ArrayAssignmentTarget(it) => CloneIn::clone_in_size(it, options),
            Self::ObjectAssignmentTarget(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ArrayAssignmentTarget<'_> {
    type Cloned = ArrayAssignmentTarget<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ArrayAssignmentTarget {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            elements: CloneIn::clone_in_impl(&self.elements, options, allocator),
            rest: CloneIn::clone_in_impl(&self.rest, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.elements, options)
            + CloneIn::clone_in_size(&self.rest, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ObjectAssignmentTarget<'_> {
    type Cloned = ObjectAssignmentTarget<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ObjectAssignmentTarget {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            properties: CloneIn::clone_in_impl(&self.properties, options, allocator),
            rest: CloneIn::clone_in_impl(&self.rest, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.properties, options)
            + CloneIn::clone_in_size(&self.rest, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentTargetRest<'_> {
    type Cloned = AssignmentTargetRest<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        AssignmentTargetRest {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            target: CloneIn::clone_in_impl(&self.target, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.target, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ArrayAssignmentTargetElement<'_> {
    type Cloned = ArrayAssignmentTargetElement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::Elision(it) => ArrayAssignmentTargetElement::Elision(CloneIn::clone_in_impl(
                it, options, allocator,
            )),
            Self::AssignmentTargetWithDefault(_)
            | Self::AssignmentTargetIdentifier(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSNonNullExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_)
            | Self::ArrayAssignmentTarget(_)
            | Self::ObjectAssignmentTarget(_) => {
                ArrayAssignmentTargetElement::from(CloneIn::clone_in_impl(
                    self.to_assignment_target_maybe_default(),
                    options,
                    allocator,
                ))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::Elision(it) => CloneIn::clone_in_size(it, options),
            Self::AssignmentTargetWithDefault(_)
            | Self::AssignmentTargetIdentifier(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSNonNullExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_)
            | Self::ArrayAssignmentTarget(_)
            | Self::ObjectAssignmentTarget(_) => {
                CloneIn::clone_in_size(self.to_assignment_target_maybe_default(), options)
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentTargetMaybeDefault<'_> {
    type Cloned = AssignmentTargetMaybeDefault<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::AssignmentTargetWithDefault(it) => {
                AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(CloneIn::clone_in_impl(
                    it, options, allocator,
                ))
            }
            Self::AssignmentTargetIdentifier(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSNonNullExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_)
            | Self::ArrayAssignmentTarget(_)
            | Self::ObjectAssignmentTarget(_) => AssignmentTargetMaybeDefault::from(
                CloneIn::clone_in_impl(self.to_assignment_target(), options, allocator),
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::AssignmentTargetWithDefault(it) => CloneIn::clone_in_size(it, options),
            Self::AssignmentTargetIdentifier(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSNonNullExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_)
            | Self::ArrayAssignmentTarget(_)
            | Self::ObjectAssignmentTarget(_) => {
                CloneIn::clone_in_size(self.to_assignment_target(), options)
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentTargetWithDefault<'_> {
    type Cloned = AssignmentTargetWithDefault<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        AssignmentTargetWithDefault {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            binding: CloneIn::clone_in_impl(&self.binding, options, allocator),
            init: CloneIn::clone_in_impl(&self.init, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.binding, options)
            + CloneIn::clone_in_size(&self.init, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentTargetProperty<'_> {
    type Cloned = AssignmentTargetProperty<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::AssignmentTargetPropertyIdentifier(it) => {
                AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(
                    CloneIn::clone_in_impl(it, options, allocator),
                )
            }
            Self::AssignmentTargetPropertyProperty(it) => {
                AssignmentTargetProperty::AssignmentTargetPropertyProperty(CloneIn::clone_in_impl(
                    it, options, allocator,
                ))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::AssignmentTargetPropertyIdentifier(it) => CloneIn::clone_in_size(it, options),
            Self::AssignmentTargetPropertyProperty(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentTargetPropertyIdentifier<'_> {
    type Cloned = AssignmentTargetPropertyIdentifier<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        AssignmentTargetPropertyIdentifier {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            binding: CloneIn::clone_in_impl(&self.binding, options, allocator),
            init: CloneIn::clone_in_impl(&self.init, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.binding, options)
            + CloneIn::clone_in_size(&self.init, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentTargetPropertyProperty<'_> {
    type Cloned = AssignmentTargetPropertyProperty<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        AssignmentTargetPropertyProperty {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            name: CloneIn::clone_in_impl(&self.name, options, allocator),
            binding: CloneIn::clone_in_impl(&self.binding, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.name, options)
            + CloneIn::clone_in_size(&self.binding, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for SequenceExpression<'_> {
    type Cloned = SequenceExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        SequenceExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            expressions: CloneIn::clone_in_impl(&self.expressions, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.expressions, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Super {
    type Cloned = Super;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Super {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AwaitExpression<'_> {
    type Cloned = AwaitExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        AwaitExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            argument: CloneIn::clone_in_impl(&self.argument, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.argument, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ChainExpression<'_> {
    type Cloned = ChainExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ChainExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            expression: CloneIn::clone_in_impl(&self.expression, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.expression, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ChainElement<'_> {
    type Cloned = ChainElement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::CallExpression(it) => {
                ChainElement::CallExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSNonNullExpression(it) => {
                ChainElement::TSNonNullExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => ChainElement::from(CloneIn::clone_in_impl(
                self.to_member_expression(),
                options,
                allocator,
            )),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::CallExpression(it) => CloneIn::clone_in_size(it, options),
            Self::TSNonNullExpression(it) => CloneIn::clone_in_size(it, options),
            Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => {
                CloneIn::clone_in_size(self.to_member_expression(), options)
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ParenthesizedExpression<'_> {
    type Cloned = ParenthesizedExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ParenthesizedExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            expression: CloneIn::clone_in_impl(&self.expression, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.expression, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Statement<'_> {
    type Cloned = Statement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::BlockStatement(it) => {
                Statement::BlockStatement(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::BreakStatement(it) => {
                Statement::BreakStatement(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ContinueStatement(it) => {
                Statement::ContinueStatement(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::DebuggerStatement(it) => {
                Statement::DebuggerStatement(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::DoWhileStatement(it) => {
                Statement::DoWhileStatement(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::EmptyStatement(it) => {
                Statement::EmptyStatement(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ExpressionStatement(it) => {
                Statement::ExpressionStatement(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ForInStatement(it) => {
                Statement::ForInStatement(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ForOfStatement(it) => {
                Statement::ForOfStatement(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ForStatement(it) => {
                Statement::ForStatement(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::IfStatement(it) => {
                Statement::IfStatement(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::LabeledStatement(it) => {
                Statement::LabeledStatement(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ReturnStatement(it) => {
                Statement::ReturnStatement(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::SwitchStatement(it) => {
                Statement::SwitchStatement(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ThrowStatement(it) => {
                Statement::ThrowStatement(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TryStatement(it) => {
                Statement::TryStatement(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::WhileStatement(it) => {
                Statement::WhileStatement(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::WithStatement(it) => {
                Statement::WithStatement(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::VariableDeclaration(_)
            | Self::FunctionDeclaration(_)
            | Self::ClassDeclaration(_)
            | Self::TSTypeAliasDeclaration(_)
            | Self::TSInterfaceDeclaration(_)
            | Self::TSEnumDeclaration(_)
            | Self::TSExternalModuleDeclaration(_)
            | Self::TSNamespaceDeclaration(_)
            | Self::TSGlobalDeclaration(_)
            | Self::TSImportEqualsDeclaration(_) => {
                Statement::from(CloneIn::clone_in_impl(self.to_declaration(), options, allocator))
            }
            Self::ImportDeclaration(_)
            | Self::ExportAllDeclaration(_)
            | Self::ExportDefaultDeclaration(_)
            | Self::ExportDeclaration(_)
            | Self::ExportNamedDeclaration(_)
            | Self::ExportFromDeclaration(_)
            | Self::TSExportAssignment(_)
            | Self::TSNamespaceExportDeclaration(_) => Statement::from(CloneIn::clone_in_impl(
                self.to_module_declaration(),
                options,
                allocator,
            )),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::BlockStatement(it) => CloneIn::clone_in_size(it, options),
            Self::BreakStatement(it) => CloneIn::clone_in_size(it, options),
            Self::ContinueStatement(it) => CloneIn::clone_in_size(it, options),
            Self::DebuggerStatement(it) => CloneIn::clone_in_size(it, options),
            Self::DoWhileStatement(it) => CloneIn::clone_in_size(it, options),
            Self::EmptyStatement(it) => CloneIn::clone_in_size(it, options),
            Self::ExpressionStatement(it) => CloneIn::clone_in_size(it, options),
            Self::ForInStatement(it) => CloneIn::clone_in_size(it, options),
            Self::ForOfStatement(it) => CloneIn::clone_in_size(it, options),
            Self::ForStatement(it) => CloneIn::clone_in_size(it, options),
            Self::IfStatement(it) => CloneIn::clone_in_size(it, options),
            Self::LabeledStatement(it) => CloneIn::clone_in_size(it, options),
            Self::ReturnStatement(it) => CloneIn::clone_in_size(it, options),
            Self::SwitchStatement(it) => CloneIn::clone_in_size(it, options),
            Self::ThrowStatement(it) => CloneIn::clone_in_size(it, options),
            Self::TryStatement(it) => CloneIn::clone_in_size(it, options),
            Self::WhileStatement(it) => CloneIn::clone_in_size(it, options),
            Self::WithStatement(it) => CloneIn::clone_in_size(it, options),
            Self::VariableDeclaration(_)
            | Self::FunctionDeclaration(_)
            | Self::ClassDeclaration(_)
            | Self::TSTypeAliasDeclaration(_)
            | Self::TSInterfaceDeclaration(_)
            | Self::TSEnumDeclaration(_)
            | Self::TSExternalModuleDeclaration(_)
            | Self::TSNamespaceDeclaration(_)
            | Self::TSGlobalDeclaration(_)
            | Self::TSImportEqualsDeclaration(_) => {
                CloneIn::clone_in_size(self.to_declaration(), options)
            }
            Self::ImportDeclaration(_)
            | Self::ExportAllDeclaration(_)
            | Self::ExportDefaultDeclaration(_)
            | Self::ExportDeclaration(_)
            | Self::ExportNamedDeclaration(_)
            | Self::ExportFromDeclaration(_)
            | Self::TSExportAssignment(_)
            | Self::TSNamespaceExportDeclaration(_) => {
                CloneIn::clone_in_size(self.to_module_declaration(), options)
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Directive<'_> {
    type Cloned = Directive<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Directive {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            expression: CloneIn::clone_in_impl(&self.expression, options, allocator),
            directive: CloneIn::clone_in_impl(&self.directive, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.expression, options)
            + CloneIn::clone_in_size(&self.directive, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Hashbang<'_> {
    type Cloned = Hashbang<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Hashbang {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            value: CloneIn::clone_in_impl(&self.value, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.value, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BlockStatement<'_> {
    type Cloned = BlockStatement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        BlockStatement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Declaration<'_> {
    type Cloned = Declaration<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::VariableDeclaration(it) => {
                Declaration::VariableDeclaration(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::FunctionDeclaration(it) => {
                Declaration::FunctionDeclaration(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ClassDeclaration(it) => {
                Declaration::ClassDeclaration(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSTypeAliasDeclaration(it) => {
                Declaration::TSTypeAliasDeclaration(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSInterfaceDeclaration(it) => {
                Declaration::TSInterfaceDeclaration(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSEnumDeclaration(it) => {
                Declaration::TSEnumDeclaration(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSExternalModuleDeclaration(it) => Declaration::TSExternalModuleDeclaration(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::TSNamespaceDeclaration(it) => {
                Declaration::TSNamespaceDeclaration(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSGlobalDeclaration(it) => {
                Declaration::TSGlobalDeclaration(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSImportEqualsDeclaration(it) => Declaration::TSImportEqualsDeclaration(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::VariableDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::FunctionDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::ClassDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::TSTypeAliasDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::TSInterfaceDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::TSEnumDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::TSExternalModuleDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::TSNamespaceDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::TSGlobalDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::TSImportEqualsDeclaration(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for VariableDeclaration<'_> {
    type Cloned = VariableDeclaration<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        VariableDeclaration {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            kind: CloneIn::clone_in_impl(&self.kind, options, allocator),
            declarations: CloneIn::clone_in_impl(&self.declarations, options, allocator),
            declare: CloneIn::clone_in_impl(&self.declare, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.kind, options)
            + CloneIn::clone_in_size(&self.declarations, options)
            + CloneIn::clone_in_size(&self.declare, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for VariableDeclarationKind {
    type Cloned = VariableDeclarationKind;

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

impl<'new_alloc> CloneIn<'new_alloc> for VariableDeclarator<'_> {
    type Cloned = VariableDeclarator<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        VariableDeclarator {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            id: CloneIn::clone_in_impl(&self.id, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
            init: CloneIn::clone_in_impl(&self.init, options, allocator),
            definite: CloneIn::clone_in_impl(&self.definite, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.id, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
            + CloneIn::clone_in_size(&self.init, options)
            + CloneIn::clone_in_size(&self.definite, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for EmptyStatement {
    type Cloned = EmptyStatement;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        EmptyStatement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ExpressionStatement<'_> {
    type Cloned = ExpressionStatement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ExpressionStatement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            expression: CloneIn::clone_in_impl(&self.expression, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.expression, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for IfStatement<'_> {
    type Cloned = IfStatement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        IfStatement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            test: CloneIn::clone_in_impl(&self.test, options, allocator),
            consequent: CloneIn::clone_in_impl(&self.consequent, options, allocator),
            alternate: CloneIn::clone_in_impl(&self.alternate, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.test, options)
            + CloneIn::clone_in_size(&self.consequent, options)
            + CloneIn::clone_in_size(&self.alternate, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for DoWhileStatement<'_> {
    type Cloned = DoWhileStatement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        DoWhileStatement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
            test: CloneIn::clone_in_impl(&self.test, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.body, options)
            + CloneIn::clone_in_size(&self.test, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for WhileStatement<'_> {
    type Cloned = WhileStatement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        WhileStatement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            test: CloneIn::clone_in_impl(&self.test, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.test, options)
            + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ForStatement<'_> {
    type Cloned = ForStatement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ForStatement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            init: CloneIn::clone_in_impl(&self.init, options, allocator),
            test: CloneIn::clone_in_impl(&self.test, options, allocator),
            update: CloneIn::clone_in_impl(&self.update, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.init, options)
            + CloneIn::clone_in_size(&self.test, options)
            + CloneIn::clone_in_size(&self.update, options)
            + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ForStatementInit<'_> {
    type Cloned = ForStatementInit<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::VariableDeclaration(it) => ForStatementInit::VariableDeclaration(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::BooleanLiteral(_)
            | Self::NullLiteral(_)
            | Self::NumericLiteral(_)
            | Self::BigIntLiteral(_)
            | Self::RegExpLiteral(_)
            | Self::StringLiteral(_)
            | Self::TemplateLiteral(_)
            | Self::Identifier(_)
            | Self::Super(_)
            | Self::ArrayExpression(_)
            | Self::ArrowFunctionExpression(_)
            | Self::AssignmentExpression(_)
            | Self::AwaitExpression(_)
            | Self::BinaryExpression(_)
            | Self::CallExpression(_)
            | Self::ChainExpression(_)
            | Self::ClassExpression(_)
            | Self::ConditionalExpression(_)
            | Self::FunctionExpression(_)
            | Self::ImportExpression(_)
            | Self::LogicalExpression(_)
            | Self::NewExpression(_)
            | Self::ObjectExpression(_)
            | Self::ParenthesizedExpression(_)
            | Self::SequenceExpression(_)
            | Self::TaggedTemplateExpression(_)
            | Self::ThisExpression(_)
            | Self::UnaryExpression(_)
            | Self::UpdateExpression(_)
            | Self::YieldExpression(_)
            | Self::PrivateInExpression(_)
            | Self::ImportMeta(_)
            | Self::NewTarget(_)
            | Self::JSXElement(_)
            | Self::JSXFragment(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::TSNonNullExpression(_)
            | Self::TSInstantiationExpression(_)
            | Self::V8IntrinsicExpression(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => ForStatementInit::from(CloneIn::clone_in_impl(
                self.to_expression(),
                options,
                allocator,
            )),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::VariableDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::BooleanLiteral(_)
            | Self::NullLiteral(_)
            | Self::NumericLiteral(_)
            | Self::BigIntLiteral(_)
            | Self::RegExpLiteral(_)
            | Self::StringLiteral(_)
            | Self::TemplateLiteral(_)
            | Self::Identifier(_)
            | Self::Super(_)
            | Self::ArrayExpression(_)
            | Self::ArrowFunctionExpression(_)
            | Self::AssignmentExpression(_)
            | Self::AwaitExpression(_)
            | Self::BinaryExpression(_)
            | Self::CallExpression(_)
            | Self::ChainExpression(_)
            | Self::ClassExpression(_)
            | Self::ConditionalExpression(_)
            | Self::FunctionExpression(_)
            | Self::ImportExpression(_)
            | Self::LogicalExpression(_)
            | Self::NewExpression(_)
            | Self::ObjectExpression(_)
            | Self::ParenthesizedExpression(_)
            | Self::SequenceExpression(_)
            | Self::TaggedTemplateExpression(_)
            | Self::ThisExpression(_)
            | Self::UnaryExpression(_)
            | Self::UpdateExpression(_)
            | Self::YieldExpression(_)
            | Self::PrivateInExpression(_)
            | Self::ImportMeta(_)
            | Self::NewTarget(_)
            | Self::JSXElement(_)
            | Self::JSXFragment(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::TSNonNullExpression(_)
            | Self::TSInstantiationExpression(_)
            | Self::V8IntrinsicExpression(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => {
                CloneIn::clone_in_size(self.to_expression(), options)
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ForInStatement<'_> {
    type Cloned = ForInStatement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ForInStatement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            left: CloneIn::clone_in_impl(&self.left, options, allocator),
            right: CloneIn::clone_in_impl(&self.right, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.left, options)
            + CloneIn::clone_in_size(&self.right, options)
            + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ForStatementLeft<'_> {
    type Cloned = ForStatementLeft<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::VariableDeclaration(it) => ForStatementLeft::VariableDeclaration(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::AssignmentTargetIdentifier(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSNonNullExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_)
            | Self::ArrayAssignmentTarget(_)
            | Self::ObjectAssignmentTarget(_) => ForStatementLeft::from(CloneIn::clone_in_impl(
                self.to_assignment_target(),
                options,
                allocator,
            )),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::VariableDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::AssignmentTargetIdentifier(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSNonNullExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_)
            | Self::ArrayAssignmentTarget(_)
            | Self::ObjectAssignmentTarget(_) => {
                CloneIn::clone_in_size(self.to_assignment_target(), options)
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ForOfStatement<'_> {
    type Cloned = ForOfStatement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ForOfStatement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            r#await: CloneIn::clone_in_impl(&self.r#await, options, allocator),
            left: CloneIn::clone_in_impl(&self.left, options, allocator),
            right: CloneIn::clone_in_impl(&self.right, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.r#await, options)
            + CloneIn::clone_in_size(&self.left, options)
            + CloneIn::clone_in_size(&self.right, options)
            + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ContinueStatement<'_> {
    type Cloned = ContinueStatement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ContinueStatement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            label: CloneIn::clone_in_impl(&self.label, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.label, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BreakStatement<'_> {
    type Cloned = BreakStatement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        BreakStatement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            label: CloneIn::clone_in_impl(&self.label, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.label, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ReturnStatement<'_> {
    type Cloned = ReturnStatement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ReturnStatement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            argument: CloneIn::clone_in_impl(&self.argument, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.argument, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for WithStatement<'_> {
    type Cloned = WithStatement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        WithStatement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            object: CloneIn::clone_in_impl(&self.object, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.object, options)
            + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for SwitchStatement<'_> {
    type Cloned = SwitchStatement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        SwitchStatement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            discriminant: CloneIn::clone_in_impl(&self.discriminant, options, allocator),
            cases: CloneIn::clone_in_impl(&self.cases, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.discriminant, options)
            + CloneIn::clone_in_size(&self.cases, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for SwitchCase<'_> {
    type Cloned = SwitchCase<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        SwitchCase {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            test: CloneIn::clone_in_impl(&self.test, options, allocator),
            consequent: CloneIn::clone_in_impl(&self.consequent, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.test, options)
            + CloneIn::clone_in_size(&self.consequent, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for LabeledStatement<'_> {
    type Cloned = LabeledStatement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        LabeledStatement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            label: CloneIn::clone_in_impl(&self.label, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.label, options)
            + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ThrowStatement<'_> {
    type Cloned = ThrowStatement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ThrowStatement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            argument: CloneIn::clone_in_impl(&self.argument, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.argument, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TryStatement<'_> {
    type Cloned = TryStatement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TryStatement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            block: CloneIn::clone_in_impl(&self.block, options, allocator),
            handler: CloneIn::clone_in_impl(&self.handler, options, allocator),
            finalizer: CloneIn::clone_in_impl(&self.finalizer, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.block, options)
            + CloneIn::clone_in_size(&self.handler, options)
            + CloneIn::clone_in_size(&self.finalizer, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CatchClause<'_> {
    type Cloned = CatchClause<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        CatchClause {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            param: CloneIn::clone_in_impl(&self.param, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.param, options)
            + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CatchParameter<'_> {
    type Cloned = CatchParameter<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        CatchParameter {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            pattern: CloneIn::clone_in_impl(&self.pattern, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.pattern, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for DebuggerStatement {
    type Cloned = DebuggerStatement;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        DebuggerStatement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BindingPattern<'_> {
    type Cloned = BindingPattern<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::BindingIdentifier(it) => {
                BindingPattern::BindingIdentifier(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ObjectPattern(it) => {
                BindingPattern::ObjectPattern(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ArrayPattern(it) => {
                BindingPattern::ArrayPattern(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::AssignmentPattern(it) => {
                BindingPattern::AssignmentPattern(CloneIn::clone_in_impl(it, options, allocator))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::BindingIdentifier(it) => CloneIn::clone_in_size(it, options),
            Self::ObjectPattern(it) => CloneIn::clone_in_size(it, options),
            Self::ArrayPattern(it) => CloneIn::clone_in_size(it, options),
            Self::AssignmentPattern(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AssignmentPattern<'_> {
    type Cloned = AssignmentPattern<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        AssignmentPattern {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            left: CloneIn::clone_in_impl(&self.left, options, allocator),
            right: CloneIn::clone_in_impl(&self.right, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.left, options)
            + CloneIn::clone_in_size(&self.right, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ObjectPattern<'_> {
    type Cloned = ObjectPattern<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ObjectPattern {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            properties: CloneIn::clone_in_impl(&self.properties, options, allocator),
            rest: CloneIn::clone_in_impl(&self.rest, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.properties, options)
            + CloneIn::clone_in_size(&self.rest, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BindingProperty<'_> {
    type Cloned = BindingProperty<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        BindingProperty {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            key: CloneIn::clone_in_impl(&self.key, options, allocator),
            value: CloneIn::clone_in_impl(&self.value, options, allocator),
            shorthand: CloneIn::clone_in_impl(&self.shorthand, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.key, options)
            + CloneIn::clone_in_size(&self.value, options)
            + CloneIn::clone_in_size(&self.shorthand, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ArrayPattern<'_> {
    type Cloned = ArrayPattern<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ArrayPattern {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            elements: CloneIn::clone_in_impl(&self.elements, options, allocator),
            rest: CloneIn::clone_in_impl(&self.rest, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.elements, options)
            + CloneIn::clone_in_size(&self.rest, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ArrayPatternElement<'_> {
    type Cloned = ArrayPatternElement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::Elision(it) => {
                ArrayPatternElement::Elision(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::BindingIdentifier(_)
            | Self::ObjectPattern(_)
            | Self::ArrayPattern(_)
            | Self::AssignmentPattern(_) => ArrayPatternElement::from(CloneIn::clone_in_impl(
                self.to_binding_pattern(),
                options,
                allocator,
            )),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::Elision(it) => CloneIn::clone_in_size(it, options),
            Self::BindingIdentifier(_)
            | Self::ObjectPattern(_)
            | Self::ArrayPattern(_)
            | Self::AssignmentPattern(_) => {
                CloneIn::clone_in_size(self.to_binding_pattern(), options)
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BindingRestElement<'_> {
    type Cloned = BindingRestElement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        BindingRestElement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            argument: CloneIn::clone_in_impl(&self.argument, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.argument, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Function<'_> {
    type Cloned = Function<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Function {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            r#type: CloneIn::clone_in_impl(&self.r#type, options, allocator),
            id: CloneIn::clone_in_impl(&self.id, options, allocator),
            generator: CloneIn::clone_in_impl(&self.generator, options, allocator),
            r#async: CloneIn::clone_in_impl(&self.r#async, options, allocator),
            declare: CloneIn::clone_in_impl(&self.declare, options, allocator),
            type_parameters: CloneIn::clone_in_impl(&self.type_parameters, options, allocator),
            this_param: CloneIn::clone_in_impl(&self.this_param, options, allocator),
            params: CloneIn::clone_in_impl(&self.params, options, allocator),
            return_type: CloneIn::clone_in_impl(&self.return_type, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
            pure: CloneIn::clone_in_impl(&self.pure, options, allocator),
            pife: CloneIn::clone_in_impl(&self.pife, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.r#type, options)
            + CloneIn::clone_in_size(&self.id, options)
            + CloneIn::clone_in_size(&self.generator, options)
            + CloneIn::clone_in_size(&self.r#async, options)
            + CloneIn::clone_in_size(&self.declare, options)
            + CloneIn::clone_in_size(&self.type_parameters, options)
            + CloneIn::clone_in_size(&self.this_param, options)
            + CloneIn::clone_in_size(&self.params, options)
            + CloneIn::clone_in_size(&self.return_type, options)
            + CloneIn::clone_in_size(&self.body, options)
            + CloneIn::clone_in_size(&self.pure, options)
            + CloneIn::clone_in_size(&self.pife, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for FunctionType {
    type Cloned = FunctionType;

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

impl<'new_alloc> CloneIn<'new_alloc> for FormalParameters<'_> {
    type Cloned = FormalParameters<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        FormalParameters {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            kind: CloneIn::clone_in_impl(&self.kind, options, allocator),
            items: CloneIn::clone_in_impl(&self.items, options, allocator),
            rest: CloneIn::clone_in_impl(&self.rest, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.kind, options)
            + CloneIn::clone_in_size(&self.items, options)
            + CloneIn::clone_in_size(&self.rest, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for FormalParameter<'_> {
    type Cloned = FormalParameter<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        FormalParameter {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            decorators: CloneIn::clone_in_impl(&self.decorators, options, allocator),
            pattern: CloneIn::clone_in_impl(&self.pattern, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
            initializer: CloneIn::clone_in_impl(&self.initializer, options, allocator),
            optional: CloneIn::clone_in_impl(&self.optional, options, allocator),
            accessibility: CloneIn::clone_in_impl(&self.accessibility, options, allocator),
            readonly: CloneIn::clone_in_impl(&self.readonly, options, allocator),
            r#override: CloneIn::clone_in_impl(&self.r#override, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.decorators, options)
            + CloneIn::clone_in_size(&self.pattern, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
            + CloneIn::clone_in_size(&self.initializer, options)
            + CloneIn::clone_in_size(&self.optional, options)
            + CloneIn::clone_in_size(&self.accessibility, options)
            + CloneIn::clone_in_size(&self.readonly, options)
            + CloneIn::clone_in_size(&self.r#override, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for FormalParameterKind {
    type Cloned = FormalParameterKind;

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

impl<'new_alloc> CloneIn<'new_alloc> for FormalParameterRest<'_> {
    type Cloned = FormalParameterRest<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        FormalParameterRest {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            decorators: CloneIn::clone_in_impl(&self.decorators, options, allocator),
            rest: CloneIn::clone_in_impl(&self.rest, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.decorators, options)
            + CloneIn::clone_in_size(&self.rest, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for FunctionBody<'_> {
    type Cloned = FunctionBody<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        FunctionBody {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            directives: CloneIn::clone_in_impl(&self.directives, options, allocator),
            statements: CloneIn::clone_in_impl(&self.statements, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.directives, options)
            + CloneIn::clone_in_size(&self.statements, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ArrowFunctionBody<'_> {
    type Cloned = ArrowFunctionBody<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::FunctionBody(it) => {
                ArrowFunctionBody::FunctionBody(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::BooleanLiteral(_)
            | Self::NullLiteral(_)
            | Self::NumericLiteral(_)
            | Self::BigIntLiteral(_)
            | Self::RegExpLiteral(_)
            | Self::StringLiteral(_)
            | Self::TemplateLiteral(_)
            | Self::Identifier(_)
            | Self::Super(_)
            | Self::ArrayExpression(_)
            | Self::ArrowFunctionExpression(_)
            | Self::AssignmentExpression(_)
            | Self::AwaitExpression(_)
            | Self::BinaryExpression(_)
            | Self::CallExpression(_)
            | Self::ChainExpression(_)
            | Self::ClassExpression(_)
            | Self::ConditionalExpression(_)
            | Self::FunctionExpression(_)
            | Self::ImportExpression(_)
            | Self::LogicalExpression(_)
            | Self::NewExpression(_)
            | Self::ObjectExpression(_)
            | Self::ParenthesizedExpression(_)
            | Self::SequenceExpression(_)
            | Self::TaggedTemplateExpression(_)
            | Self::ThisExpression(_)
            | Self::UnaryExpression(_)
            | Self::UpdateExpression(_)
            | Self::YieldExpression(_)
            | Self::PrivateInExpression(_)
            | Self::ImportMeta(_)
            | Self::NewTarget(_)
            | Self::JSXElement(_)
            | Self::JSXFragment(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::TSNonNullExpression(_)
            | Self::TSInstantiationExpression(_)
            | Self::V8IntrinsicExpression(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => ArrowFunctionBody::from(CloneIn::clone_in_impl(
                self.to_expression(),
                options,
                allocator,
            )),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::FunctionBody(it) => CloneIn::clone_in_size(it, options),
            Self::BooleanLiteral(_)
            | Self::NullLiteral(_)
            | Self::NumericLiteral(_)
            | Self::BigIntLiteral(_)
            | Self::RegExpLiteral(_)
            | Self::StringLiteral(_)
            | Self::TemplateLiteral(_)
            | Self::Identifier(_)
            | Self::Super(_)
            | Self::ArrayExpression(_)
            | Self::ArrowFunctionExpression(_)
            | Self::AssignmentExpression(_)
            | Self::AwaitExpression(_)
            | Self::BinaryExpression(_)
            | Self::CallExpression(_)
            | Self::ChainExpression(_)
            | Self::ClassExpression(_)
            | Self::ConditionalExpression(_)
            | Self::FunctionExpression(_)
            | Self::ImportExpression(_)
            | Self::LogicalExpression(_)
            | Self::NewExpression(_)
            | Self::ObjectExpression(_)
            | Self::ParenthesizedExpression(_)
            | Self::SequenceExpression(_)
            | Self::TaggedTemplateExpression(_)
            | Self::ThisExpression(_)
            | Self::UnaryExpression(_)
            | Self::UpdateExpression(_)
            | Self::YieldExpression(_)
            | Self::PrivateInExpression(_)
            | Self::ImportMeta(_)
            | Self::NewTarget(_)
            | Self::JSXElement(_)
            | Self::JSXFragment(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::TSNonNullExpression(_)
            | Self::TSInstantiationExpression(_)
            | Self::V8IntrinsicExpression(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => {
                CloneIn::clone_in_size(self.to_expression(), options)
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ArrowFunctionExpression<'_> {
    type Cloned = ArrowFunctionExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ArrowFunctionExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            r#async: CloneIn::clone_in_impl(&self.r#async, options, allocator),
            type_parameters: CloneIn::clone_in_impl(&self.type_parameters, options, allocator),
            params: CloneIn::clone_in_impl(&self.params, options, allocator),
            return_type: CloneIn::clone_in_impl(&self.return_type, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
            pure: CloneIn::clone_in_impl(&self.pure, options, allocator),
            pife: CloneIn::clone_in_impl(&self.pife, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.r#async, options)
            + CloneIn::clone_in_size(&self.type_parameters, options)
            + CloneIn::clone_in_size(&self.params, options)
            + CloneIn::clone_in_size(&self.return_type, options)
            + CloneIn::clone_in_size(&self.body, options)
            + CloneIn::clone_in_size(&self.pure, options)
            + CloneIn::clone_in_size(&self.pife, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for YieldExpression<'_> {
    type Cloned = YieldExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        YieldExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            delegate: CloneIn::clone_in_impl(&self.delegate, options, allocator),
            argument: CloneIn::clone_in_impl(&self.argument, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.delegate, options)
            + CloneIn::clone_in_size(&self.argument, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Class<'_> {
    type Cloned = Class<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Class {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            r#type: CloneIn::clone_in_impl(&self.r#type, options, allocator),
            decorators: CloneIn::clone_in_impl(&self.decorators, options, allocator),
            id: CloneIn::clone_in_impl(&self.id, options, allocator),
            type_parameters: CloneIn::clone_in_impl(&self.type_parameters, options, allocator),
            heritage: CloneIn::clone_in_impl(&self.heritage, options, allocator),
            implements: CloneIn::clone_in_impl(&self.implements, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
            r#abstract: CloneIn::clone_in_impl(&self.r#abstract, options, allocator),
            declare: CloneIn::clone_in_impl(&self.declare, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.r#type, options)
            + CloneIn::clone_in_size(&self.decorators, options)
            + CloneIn::clone_in_size(&self.id, options)
            + CloneIn::clone_in_size(&self.type_parameters, options)
            + CloneIn::clone_in_size(&self.heritage, options)
            + CloneIn::clone_in_size(&self.implements, options)
            + CloneIn::clone_in_size(&self.body, options)
            + CloneIn::clone_in_size(&self.r#abstract, options)
            + CloneIn::clone_in_size(&self.declare, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ClassHeritage<'_> {
    type Cloned = ClassHeritage<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ClassHeritage {
            expression: CloneIn::clone_in_impl(&self.expression, options, allocator),
            type_arguments: CloneIn::clone_in_impl(&self.type_arguments, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.expression, options)
            + CloneIn::clone_in_size(&self.type_arguments, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ClassType {
    type Cloned = ClassType;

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

impl<'new_alloc> CloneIn<'new_alloc> for ClassBody<'_> {
    type Cloned = ClassBody<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ClassBody {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ClassElement<'_> {
    type Cloned = ClassElement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::StaticBlock(it) => {
                ClassElement::StaticBlock(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::MethodDefinition(it) => {
                ClassElement::MethodDefinition(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::PropertyDefinition(it) => {
                ClassElement::PropertyDefinition(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::AccessorProperty(it) => {
                ClassElement::AccessorProperty(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSIndexSignature(it) => {
                ClassElement::TSIndexSignature(CloneIn::clone_in_impl(it, options, allocator))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::StaticBlock(it) => CloneIn::clone_in_size(it, options),
            Self::MethodDefinition(it) => CloneIn::clone_in_size(it, options),
            Self::PropertyDefinition(it) => CloneIn::clone_in_size(it, options),
            Self::AccessorProperty(it) => CloneIn::clone_in_size(it, options),
            Self::TSIndexSignature(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for MethodDefinition<'_> {
    type Cloned = MethodDefinition<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        MethodDefinition {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            r#type: CloneIn::clone_in_impl(&self.r#type, options, allocator),
            decorators: CloneIn::clone_in_impl(&self.decorators, options, allocator),
            key: CloneIn::clone_in_impl(&self.key, options, allocator),
            value: CloneIn::clone_in_impl(&self.value, options, allocator),
            kind: CloneIn::clone_in_impl(&self.kind, options, allocator),
            r#static: CloneIn::clone_in_impl(&self.r#static, options, allocator),
            r#override: CloneIn::clone_in_impl(&self.r#override, options, allocator),
            optional: CloneIn::clone_in_impl(&self.optional, options, allocator),
            accessibility: CloneIn::clone_in_impl(&self.accessibility, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.r#type, options)
            + CloneIn::clone_in_size(&self.decorators, options)
            + CloneIn::clone_in_size(&self.key, options)
            + CloneIn::clone_in_size(&self.value, options)
            + CloneIn::clone_in_size(&self.kind, options)
            + CloneIn::clone_in_size(&self.r#static, options)
            + CloneIn::clone_in_size(&self.r#override, options)
            + CloneIn::clone_in_size(&self.optional, options)
            + CloneIn::clone_in_size(&self.accessibility, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for MethodDefinitionType {
    type Cloned = MethodDefinitionType;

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

impl<'new_alloc> CloneIn<'new_alloc> for PropertyDefinition<'_> {
    type Cloned = PropertyDefinition<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        PropertyDefinition {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            r#type: CloneIn::clone_in_impl(&self.r#type, options, allocator),
            decorators: CloneIn::clone_in_impl(&self.decorators, options, allocator),
            key: CloneIn::clone_in_impl(&self.key, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
            value: CloneIn::clone_in_impl(&self.value, options, allocator),
            r#static: CloneIn::clone_in_impl(&self.r#static, options, allocator),
            declare: CloneIn::clone_in_impl(&self.declare, options, allocator),
            r#override: CloneIn::clone_in_impl(&self.r#override, options, allocator),
            optional: CloneIn::clone_in_impl(&self.optional, options, allocator),
            definite: CloneIn::clone_in_impl(&self.definite, options, allocator),
            readonly: CloneIn::clone_in_impl(&self.readonly, options, allocator),
            accessibility: CloneIn::clone_in_impl(&self.accessibility, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.r#type, options)
            + CloneIn::clone_in_size(&self.decorators, options)
            + CloneIn::clone_in_size(&self.key, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
            + CloneIn::clone_in_size(&self.value, options)
            + CloneIn::clone_in_size(&self.r#static, options)
            + CloneIn::clone_in_size(&self.declare, options)
            + CloneIn::clone_in_size(&self.r#override, options)
            + CloneIn::clone_in_size(&self.optional, options)
            + CloneIn::clone_in_size(&self.definite, options)
            + CloneIn::clone_in_size(&self.readonly, options)
            + CloneIn::clone_in_size(&self.accessibility, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for PropertyDefinitionType {
    type Cloned = PropertyDefinitionType;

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

impl<'new_alloc> CloneIn<'new_alloc> for MethodDefinitionKind {
    type Cloned = MethodDefinitionKind;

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

impl<'new_alloc> CloneIn<'new_alloc> for PrivateIdentifier<'_> {
    type Cloned = PrivateIdentifier<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        PrivateIdentifier {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            name: CloneIn::clone_in_impl(&self.name, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.name, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for StaticBlock<'_> {
    type Cloned = StaticBlock<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        StaticBlock {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ModuleDeclaration<'_> {
    type Cloned = ModuleDeclaration<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::ImportDeclaration(it) => {
                ModuleDeclaration::ImportDeclaration(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ExportAllDeclaration(it) => ModuleDeclaration::ExportAllDeclaration(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::ExportDefaultDeclaration(it) => ModuleDeclaration::ExportDefaultDeclaration(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::ExportDeclaration(it) => {
                ModuleDeclaration::ExportDeclaration(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ExportNamedDeclaration(it) => ModuleDeclaration::ExportNamedDeclaration(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::ExportFromDeclaration(it) => ModuleDeclaration::ExportFromDeclaration(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::TSExportAssignment(it) => ModuleDeclaration::TSExportAssignment(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::TSNamespaceExportDeclaration(it) => {
                ModuleDeclaration::TSNamespaceExportDeclaration(CloneIn::clone_in_impl(
                    it, options, allocator,
                ))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::ImportDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::ExportAllDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::ExportDefaultDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::ExportDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::ExportNamedDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::ExportFromDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::TSExportAssignment(it) => CloneIn::clone_in_size(it, options),
            Self::TSNamespaceExportDeclaration(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for AccessorPropertyType {
    type Cloned = AccessorPropertyType;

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

impl<'new_alloc> CloneIn<'new_alloc> for AccessorProperty<'_> {
    type Cloned = AccessorProperty<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        AccessorProperty {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            r#type: CloneIn::clone_in_impl(&self.r#type, options, allocator),
            decorators: CloneIn::clone_in_impl(&self.decorators, options, allocator),
            key: CloneIn::clone_in_impl(&self.key, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
            value: CloneIn::clone_in_impl(&self.value, options, allocator),
            r#static: CloneIn::clone_in_impl(&self.r#static, options, allocator),
            r#override: CloneIn::clone_in_impl(&self.r#override, options, allocator),
            definite: CloneIn::clone_in_impl(&self.definite, options, allocator),
            accessibility: CloneIn::clone_in_impl(&self.accessibility, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.r#type, options)
            + CloneIn::clone_in_size(&self.decorators, options)
            + CloneIn::clone_in_size(&self.key, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
            + CloneIn::clone_in_size(&self.value, options)
            + CloneIn::clone_in_size(&self.r#static, options)
            + CloneIn::clone_in_size(&self.r#override, options)
            + CloneIn::clone_in_size(&self.definite, options)
            + CloneIn::clone_in_size(&self.accessibility, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ImportExpression<'_> {
    type Cloned = ImportExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ImportExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            source: CloneIn::clone_in_impl(&self.source, options, allocator),
            options: CloneIn::clone_in_impl(&self.options, options, allocator),
            phase: CloneIn::clone_in_impl(&self.phase, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.source, options)
            + CloneIn::clone_in_size(&self.options, options)
            + CloneIn::clone_in_size(&self.phase, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ImportDeclaration<'_> {
    type Cloned = ImportDeclaration<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ImportDeclaration {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            specifiers: CloneIn::clone_in_impl(&self.specifiers, options, allocator),
            source: CloneIn::clone_in_impl(&self.source, options, allocator),
            phase: CloneIn::clone_in_impl(&self.phase, options, allocator),
            with_clause: CloneIn::clone_in_impl(&self.with_clause, options, allocator),
            import_kind: CloneIn::clone_in_impl(&self.import_kind, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.specifiers, options)
            + CloneIn::clone_in_size(&self.source, options)
            + CloneIn::clone_in_size(&self.phase, options)
            + CloneIn::clone_in_size(&self.with_clause, options)
            + CloneIn::clone_in_size(&self.import_kind, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ImportPhase {
    type Cloned = ImportPhase;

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

impl<'new_alloc> CloneIn<'new_alloc> for ImportDeclarationSpecifier<'_> {
    type Cloned = ImportDeclarationSpecifier<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::ImportSpecifier(it) => ImportDeclarationSpecifier::ImportSpecifier(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::ImportDefaultSpecifier(it) => ImportDeclarationSpecifier::ImportDefaultSpecifier(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::ImportNamespaceSpecifier(it) => {
                ImportDeclarationSpecifier::ImportNamespaceSpecifier(CloneIn::clone_in_impl(
                    it, options, allocator,
                ))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::ImportSpecifier(it) => CloneIn::clone_in_size(it, options),
            Self::ImportDefaultSpecifier(it) => CloneIn::clone_in_size(it, options),
            Self::ImportNamespaceSpecifier(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ImportSpecifier<'_> {
    type Cloned = ImportSpecifier<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ImportSpecifier {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            imported: CloneIn::clone_in_impl(&self.imported, options, allocator),
            local: CloneIn::clone_in_impl(&self.local, options, allocator),
            import_kind: CloneIn::clone_in_impl(&self.import_kind, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.imported, options)
            + CloneIn::clone_in_size(&self.local, options)
            + CloneIn::clone_in_size(&self.import_kind, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ImportDefaultSpecifier<'_> {
    type Cloned = ImportDefaultSpecifier<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ImportDefaultSpecifier {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            local: CloneIn::clone_in_impl(&self.local, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.local, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ImportNamespaceSpecifier<'_> {
    type Cloned = ImportNamespaceSpecifier<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ImportNamespaceSpecifier {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            local: CloneIn::clone_in_impl(&self.local, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.local, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for WithClause<'_> {
    type Cloned = WithClause<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        WithClause {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            keyword: CloneIn::clone_in_impl(&self.keyword, options, allocator),
            with_entries: CloneIn::clone_in_impl(&self.with_entries, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.keyword, options)
            + CloneIn::clone_in_size(&self.with_entries, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for WithClauseKeyword {
    type Cloned = WithClauseKeyword;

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

impl<'new_alloc> CloneIn<'new_alloc> for ImportAttribute<'_> {
    type Cloned = ImportAttribute<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ImportAttribute {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            key: CloneIn::clone_in_impl(&self.key, options, allocator),
            value: CloneIn::clone_in_impl(&self.value, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.key, options)
            + CloneIn::clone_in_size(&self.value, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ImportAttributeKey<'_> {
    type Cloned = ImportAttributeKey<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::Identifier(it) => {
                ImportAttributeKey::Identifier(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::StringLiteral(it) => {
                ImportAttributeKey::StringLiteral(CloneIn::clone_in_impl(it, options, allocator))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::Identifier(it) => CloneIn::clone_in_size(it, options),
            Self::StringLiteral(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ExportDeclaration<'_> {
    type Cloned = ExportDeclaration<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ExportDeclaration {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            declaration: CloneIn::clone_in_impl(&self.declaration, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.declaration, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ExportNamedDeclaration<'_> {
    type Cloned = ExportNamedDeclaration<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ExportNamedDeclaration {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            specifiers: CloneIn::clone_in_impl(&self.specifiers, options, allocator),
            export_kind: CloneIn::clone_in_impl(&self.export_kind, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.specifiers, options)
            + CloneIn::clone_in_size(&self.export_kind, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ExportFromDeclaration<'_> {
    type Cloned = ExportFromDeclaration<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ExportFromDeclaration {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            specifiers: CloneIn::clone_in_impl(&self.specifiers, options, allocator),
            source: CloneIn::clone_in_impl(&self.source, options, allocator),
            export_kind: CloneIn::clone_in_impl(&self.export_kind, options, allocator),
            with_clause: CloneIn::clone_in_impl(&self.with_clause, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.specifiers, options)
            + CloneIn::clone_in_size(&self.source, options)
            + CloneIn::clone_in_size(&self.export_kind, options)
            + CloneIn::clone_in_size(&self.with_clause, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ExportDefaultDeclaration<'_> {
    type Cloned = ExportDefaultDeclaration<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ExportDefaultDeclaration {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            declaration: CloneIn::clone_in_impl(&self.declaration, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.declaration, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ExportAllDeclaration<'_> {
    type Cloned = ExportAllDeclaration<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ExportAllDeclaration {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            exported: CloneIn::clone_in_impl(&self.exported, options, allocator),
            source: CloneIn::clone_in_impl(&self.source, options, allocator),
            with_clause: CloneIn::clone_in_impl(&self.with_clause, options, allocator),
            export_kind: CloneIn::clone_in_impl(&self.export_kind, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.exported, options)
            + CloneIn::clone_in_size(&self.source, options)
            + CloneIn::clone_in_size(&self.with_clause, options)
            + CloneIn::clone_in_size(&self.export_kind, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ExportSpecifier<'_> {
    type Cloned = ExportSpecifier<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        ExportSpecifier {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            local: CloneIn::clone_in_impl(&self.local, options, allocator),
            exported: CloneIn::clone_in_impl(&self.exported, options, allocator),
            export_kind: CloneIn::clone_in_impl(&self.export_kind, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.local, options)
            + CloneIn::clone_in_size(&self.exported, options)
            + CloneIn::clone_in_size(&self.export_kind, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ExportDefaultDeclarationKind<'_> {
    type Cloned = ExportDefaultDeclarationKind<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::FunctionDeclaration(it) => ExportDefaultDeclarationKind::FunctionDeclaration(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::ClassDeclaration(it) => ExportDefaultDeclarationKind::ClassDeclaration(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::TSInterfaceDeclaration(it) => {
                ExportDefaultDeclarationKind::TSInterfaceDeclaration(CloneIn::clone_in_impl(
                    it, options, allocator,
                ))
            }
            Self::BooleanLiteral(_)
            | Self::NullLiteral(_)
            | Self::NumericLiteral(_)
            | Self::BigIntLiteral(_)
            | Self::RegExpLiteral(_)
            | Self::StringLiteral(_)
            | Self::TemplateLiteral(_)
            | Self::Identifier(_)
            | Self::Super(_)
            | Self::ArrayExpression(_)
            | Self::ArrowFunctionExpression(_)
            | Self::AssignmentExpression(_)
            | Self::AwaitExpression(_)
            | Self::BinaryExpression(_)
            | Self::CallExpression(_)
            | Self::ChainExpression(_)
            | Self::ClassExpression(_)
            | Self::ConditionalExpression(_)
            | Self::FunctionExpression(_)
            | Self::ImportExpression(_)
            | Self::LogicalExpression(_)
            | Self::NewExpression(_)
            | Self::ObjectExpression(_)
            | Self::ParenthesizedExpression(_)
            | Self::SequenceExpression(_)
            | Self::TaggedTemplateExpression(_)
            | Self::ThisExpression(_)
            | Self::UnaryExpression(_)
            | Self::UpdateExpression(_)
            | Self::YieldExpression(_)
            | Self::PrivateInExpression(_)
            | Self::ImportMeta(_)
            | Self::NewTarget(_)
            | Self::JSXElement(_)
            | Self::JSXFragment(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::TSNonNullExpression(_)
            | Self::TSInstantiationExpression(_)
            | Self::V8IntrinsicExpression(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => ExportDefaultDeclarationKind::from(
                CloneIn::clone_in_impl(self.to_expression(), options, allocator),
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::FunctionDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::ClassDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::TSInterfaceDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::BooleanLiteral(_)
            | Self::NullLiteral(_)
            | Self::NumericLiteral(_)
            | Self::BigIntLiteral(_)
            | Self::RegExpLiteral(_)
            | Self::StringLiteral(_)
            | Self::TemplateLiteral(_)
            | Self::Identifier(_)
            | Self::Super(_)
            | Self::ArrayExpression(_)
            | Self::ArrowFunctionExpression(_)
            | Self::AssignmentExpression(_)
            | Self::AwaitExpression(_)
            | Self::BinaryExpression(_)
            | Self::CallExpression(_)
            | Self::ChainExpression(_)
            | Self::ClassExpression(_)
            | Self::ConditionalExpression(_)
            | Self::FunctionExpression(_)
            | Self::ImportExpression(_)
            | Self::LogicalExpression(_)
            | Self::NewExpression(_)
            | Self::ObjectExpression(_)
            | Self::ParenthesizedExpression(_)
            | Self::SequenceExpression(_)
            | Self::TaggedTemplateExpression(_)
            | Self::ThisExpression(_)
            | Self::UnaryExpression(_)
            | Self::UpdateExpression(_)
            | Self::YieldExpression(_)
            | Self::PrivateInExpression(_)
            | Self::ImportMeta(_)
            | Self::NewTarget(_)
            | Self::JSXElement(_)
            | Self::JSXFragment(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::TSNonNullExpression(_)
            | Self::TSInstantiationExpression(_)
            | Self::V8IntrinsicExpression(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => {
                CloneIn::clone_in_size(self.to_expression(), options)
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ModuleExportName<'_> {
    type Cloned = ModuleExportName<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::IdentifierName(it) => {
                ModuleExportName::IdentifierName(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::IdentifierReference(it) => ModuleExportName::IdentifierReference(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::StringLiteral(it) => {
                ModuleExportName::StringLiteral(CloneIn::clone_in_impl(it, options, allocator))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::IdentifierName(it) => CloneIn::clone_in_size(it, options),
            Self::IdentifierReference(it) => CloneIn::clone_in_size(it, options),
            Self::StringLiteral(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for V8IntrinsicExpression<'_> {
    type Cloned = V8IntrinsicExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        V8IntrinsicExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            name: CloneIn::clone_in_impl(&self.name, options, allocator),
            arguments: CloneIn::clone_in_impl(&self.arguments, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.name, options)
            + CloneIn::clone_in_size(&self.arguments, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BooleanLiteral {
    type Cloned = BooleanLiteral;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        BooleanLiteral {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            value: CloneIn::clone_in_impl(&self.value, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.value, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for NullLiteral {
    type Cloned = NullLiteral;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        NullLiteral {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for NumericLiteral<'_> {
    type Cloned = NumericLiteral<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        NumericLiteral {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            value: CloneIn::clone_in_impl(&self.value, options, allocator),
            raw: CloneIn::clone_in_impl(&self.raw, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.value, options)
            + CloneIn::clone_in_size(&self.raw, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for StringLiteral<'_> {
    type Cloned = StringLiteral<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        StringLiteral {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            value: CloneIn::clone_in_impl(&self.value, options, allocator),
            raw: CloneIn::clone_in_impl(&self.raw, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.value, options)
            + CloneIn::clone_in_size(&self.raw, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for BigIntLiteral<'_> {
    type Cloned = BigIntLiteral<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        BigIntLiteral {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            value: CloneIn::clone_in_impl(&self.value, options, allocator),
            raw: CloneIn::clone_in_impl(&self.raw, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.value, options)
            + CloneIn::clone_in_size(&self.raw, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for RegExpLiteral<'_> {
    type Cloned = RegExpLiteral<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        RegExpLiteral {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            regex: CloneIn::clone_in_impl(&self.regex, options, allocator),
            raw: CloneIn::clone_in_impl(&self.raw, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.regex, options)
            + CloneIn::clone_in_size(&self.raw, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for RegExp<'_> {
    type Cloned = RegExp<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        RegExp {
            pattern: CloneIn::clone_in_impl(&self.pattern, options, allocator),
            flags: CloneIn::clone_in_impl(&self.flags, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.pattern, options)
            + CloneIn::clone_in_size(&self.flags, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for RegExpPattern<'_> {
    type Cloned = RegExpPattern<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        RegExpPattern {
            text: CloneIn::clone_in_impl(&self.text, options, allocator),
            pattern: CloneIn::clone_in_impl(&self.pattern, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.text, options) + CloneIn::clone_in_size(&self.pattern, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for RegExpFlags {
    type Cloned = RegExpFlags;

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

impl<'new_alloc> CloneIn<'new_alloc> for JSXElement<'_> {
    type Cloned = JSXElement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        JSXElement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            opening_element: CloneIn::clone_in_impl(&self.opening_element, options, allocator),
            children: CloneIn::clone_in_impl(&self.children, options, allocator),
            closing_element: CloneIn::clone_in_impl(&self.closing_element, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.opening_element, options)
            + CloneIn::clone_in_size(&self.children, options)
            + CloneIn::clone_in_size(&self.closing_element, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXOpeningElement<'_> {
    type Cloned = JSXOpeningElement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        JSXOpeningElement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            name: CloneIn::clone_in_impl(&self.name, options, allocator),
            type_arguments: CloneIn::clone_in_impl(&self.type_arguments, options, allocator),
            attributes: CloneIn::clone_in_impl(&self.attributes, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.name, options)
            + CloneIn::clone_in_size(&self.type_arguments, options)
            + CloneIn::clone_in_size(&self.attributes, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXClosingElement<'_> {
    type Cloned = JSXClosingElement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        JSXClosingElement {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            name: CloneIn::clone_in_impl(&self.name, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.name, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXFragment<'_> {
    type Cloned = JSXFragment<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        JSXFragment {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            opening_fragment: CloneIn::clone_in_impl(&self.opening_fragment, options, allocator),
            children: CloneIn::clone_in_impl(&self.children, options, allocator),
            closing_fragment: CloneIn::clone_in_impl(&self.closing_fragment, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.opening_fragment, options)
            + CloneIn::clone_in_size(&self.children, options)
            + CloneIn::clone_in_size(&self.closing_fragment, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXOpeningFragment {
    type Cloned = JSXOpeningFragment;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        JSXOpeningFragment {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXClosingFragment {
    type Cloned = JSXClosingFragment;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        JSXClosingFragment {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXElementName<'_> {
    type Cloned = JSXElementName<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::Identifier(it) => {
                JSXElementName::Identifier(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::IdentifierReference(it) => {
                JSXElementName::IdentifierReference(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::NamespacedName(it) => {
                JSXElementName::NamespacedName(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::MemberExpression(it) => {
                JSXElementName::MemberExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ThisExpression(it) => {
                JSXElementName::ThisExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::Identifier(it) => CloneIn::clone_in_size(it, options),
            Self::IdentifierReference(it) => CloneIn::clone_in_size(it, options),
            Self::NamespacedName(it) => CloneIn::clone_in_size(it, options),
            Self::MemberExpression(it) => CloneIn::clone_in_size(it, options),
            Self::ThisExpression(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXNamespacedName<'_> {
    type Cloned = JSXNamespacedName<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        JSXNamespacedName {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            namespace: CloneIn::clone_in_impl(&self.namespace, options, allocator),
            name: CloneIn::clone_in_impl(&self.name, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.namespace, options)
            + CloneIn::clone_in_size(&self.name, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXMemberExpression<'_> {
    type Cloned = JSXMemberExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        JSXMemberExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            object: CloneIn::clone_in_impl(&self.object, options, allocator),
            property: CloneIn::clone_in_impl(&self.property, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.object, options)
            + CloneIn::clone_in_size(&self.property, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXMemberExpressionObject<'_> {
    type Cloned = JSXMemberExpressionObject<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::IdentifierReference(it) => JSXMemberExpressionObject::IdentifierReference(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::MemberExpression(it) => JSXMemberExpressionObject::MemberExpression(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::ThisExpression(it) => JSXMemberExpressionObject::ThisExpression(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::IdentifierReference(it) => CloneIn::clone_in_size(it, options),
            Self::MemberExpression(it) => CloneIn::clone_in_size(it, options),
            Self::ThisExpression(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXExpressionContainer<'_> {
    type Cloned = JSXExpressionContainer<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        JSXExpressionContainer {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            expression: CloneIn::clone_in_impl(&self.expression, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.expression, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXExpression<'_> {
    type Cloned = JSXExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::EmptyExpression(it) => {
                JSXExpression::EmptyExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::BooleanLiteral(_)
            | Self::NullLiteral(_)
            | Self::NumericLiteral(_)
            | Self::BigIntLiteral(_)
            | Self::RegExpLiteral(_)
            | Self::StringLiteral(_)
            | Self::TemplateLiteral(_)
            | Self::Identifier(_)
            | Self::Super(_)
            | Self::ArrayExpression(_)
            | Self::ArrowFunctionExpression(_)
            | Self::AssignmentExpression(_)
            | Self::AwaitExpression(_)
            | Self::BinaryExpression(_)
            | Self::CallExpression(_)
            | Self::ChainExpression(_)
            | Self::ClassExpression(_)
            | Self::ConditionalExpression(_)
            | Self::FunctionExpression(_)
            | Self::ImportExpression(_)
            | Self::LogicalExpression(_)
            | Self::NewExpression(_)
            | Self::ObjectExpression(_)
            | Self::ParenthesizedExpression(_)
            | Self::SequenceExpression(_)
            | Self::TaggedTemplateExpression(_)
            | Self::ThisExpression(_)
            | Self::UnaryExpression(_)
            | Self::UpdateExpression(_)
            | Self::YieldExpression(_)
            | Self::PrivateInExpression(_)
            | Self::ImportMeta(_)
            | Self::NewTarget(_)
            | Self::JSXElement(_)
            | Self::JSXFragment(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::TSNonNullExpression(_)
            | Self::TSInstantiationExpression(_)
            | Self::V8IntrinsicExpression(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => JSXExpression::from(CloneIn::clone_in_impl(
                self.to_expression(),
                options,
                allocator,
            )),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::EmptyExpression(it) => CloneIn::clone_in_size(it, options),
            Self::BooleanLiteral(_)
            | Self::NullLiteral(_)
            | Self::NumericLiteral(_)
            | Self::BigIntLiteral(_)
            | Self::RegExpLiteral(_)
            | Self::StringLiteral(_)
            | Self::TemplateLiteral(_)
            | Self::Identifier(_)
            | Self::Super(_)
            | Self::ArrayExpression(_)
            | Self::ArrowFunctionExpression(_)
            | Self::AssignmentExpression(_)
            | Self::AwaitExpression(_)
            | Self::BinaryExpression(_)
            | Self::CallExpression(_)
            | Self::ChainExpression(_)
            | Self::ClassExpression(_)
            | Self::ConditionalExpression(_)
            | Self::FunctionExpression(_)
            | Self::ImportExpression(_)
            | Self::LogicalExpression(_)
            | Self::NewExpression(_)
            | Self::ObjectExpression(_)
            | Self::ParenthesizedExpression(_)
            | Self::SequenceExpression(_)
            | Self::TaggedTemplateExpression(_)
            | Self::ThisExpression(_)
            | Self::UnaryExpression(_)
            | Self::UpdateExpression(_)
            | Self::YieldExpression(_)
            | Self::PrivateInExpression(_)
            | Self::ImportMeta(_)
            | Self::NewTarget(_)
            | Self::JSXElement(_)
            | Self::JSXFragment(_)
            | Self::TSAsExpression(_)
            | Self::TSSatisfiesExpression(_)
            | Self::TSTypeAssertion(_)
            | Self::TSNonNullExpression(_)
            | Self::TSInstantiationExpression(_)
            | Self::V8IntrinsicExpression(_)
            | Self::ComputedMemberExpression(_)
            | Self::StaticMemberExpression(_)
            | Self::PrivateFieldExpression(_) => {
                CloneIn::clone_in_size(self.to_expression(), options)
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXEmptyExpression {
    type Cloned = JSXEmptyExpression;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        JSXEmptyExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXAttributeItem<'_> {
    type Cloned = JSXAttributeItem<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::Attribute(it) => {
                JSXAttributeItem::Attribute(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::SpreadAttribute(it) => {
                JSXAttributeItem::SpreadAttribute(CloneIn::clone_in_impl(it, options, allocator))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::Attribute(it) => CloneIn::clone_in_size(it, options),
            Self::SpreadAttribute(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXAttribute<'_> {
    type Cloned = JSXAttribute<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        JSXAttribute {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            name: CloneIn::clone_in_impl(&self.name, options, allocator),
            value: CloneIn::clone_in_impl(&self.value, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.name, options)
            + CloneIn::clone_in_size(&self.value, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXSpreadAttribute<'_> {
    type Cloned = JSXSpreadAttribute<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        JSXSpreadAttribute {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            argument: CloneIn::clone_in_impl(&self.argument, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.argument, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXAttributeName<'_> {
    type Cloned = JSXAttributeName<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::Identifier(it) => {
                JSXAttributeName::Identifier(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::NamespacedName(it) => {
                JSXAttributeName::NamespacedName(CloneIn::clone_in_impl(it, options, allocator))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::Identifier(it) => CloneIn::clone_in_size(it, options),
            Self::NamespacedName(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXAttributeValue<'_> {
    type Cloned = JSXAttributeValue<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::StringLiteral(it) => {
                JSXAttributeValue::StringLiteral(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ExpressionContainer(it) => JSXAttributeValue::ExpressionContainer(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::Element(it) => {
                JSXAttributeValue::Element(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::Fragment(it) => {
                JSXAttributeValue::Fragment(CloneIn::clone_in_impl(it, options, allocator))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::StringLiteral(it) => CloneIn::clone_in_size(it, options),
            Self::ExpressionContainer(it) => CloneIn::clone_in_size(it, options),
            Self::Element(it) => CloneIn::clone_in_size(it, options),
            Self::Fragment(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXIdentifier<'_> {
    type Cloned = JSXIdentifier<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        JSXIdentifier {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            name: CloneIn::clone_in_impl(&self.name, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.name, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXChild<'_> {
    type Cloned = JSXChild<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::Text(it) => JSXChild::Text(CloneIn::clone_in_impl(it, options, allocator)),
            Self::Element(it) => JSXChild::Element(CloneIn::clone_in_impl(it, options, allocator)),
            Self::Fragment(it) => {
                JSXChild::Fragment(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ExpressionContainer(it) => {
                JSXChild::ExpressionContainer(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::Spread(it) => JSXChild::Spread(CloneIn::clone_in_impl(it, options, allocator)),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::Text(it) => CloneIn::clone_in_size(it, options),
            Self::Element(it) => CloneIn::clone_in_size(it, options),
            Self::Fragment(it) => CloneIn::clone_in_size(it, options),
            Self::ExpressionContainer(it) => CloneIn::clone_in_size(it, options),
            Self::Spread(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXSpreadChild<'_> {
    type Cloned = JSXSpreadChild<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        JSXSpreadChild {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            expression: CloneIn::clone_in_impl(&self.expression, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.expression, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSXText<'_> {
    type Cloned = JSXText<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        JSXText {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            value: CloneIn::clone_in_impl(&self.value, options, allocator),
            raw: CloneIn::clone_in_impl(&self.raw, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.value, options)
            + CloneIn::clone_in_size(&self.raw, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSThisParameter<'_> {
    type Cloned = TSThisParameter<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSThisParameter {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            this_span: CloneIn::clone_in_impl(&self.this_span, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.this_span, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSEnumDeclaration<'_> {
    type Cloned = TSEnumDeclaration<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSEnumDeclaration {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            id: CloneIn::clone_in_impl(&self.id, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
            r#const: CloneIn::clone_in_impl(&self.r#const, options, allocator),
            declare: CloneIn::clone_in_impl(&self.declare, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.id, options)
            + CloneIn::clone_in_size(&self.body, options)
            + CloneIn::clone_in_size(&self.r#const, options)
            + CloneIn::clone_in_size(&self.declare, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSEnumBody<'_> {
    type Cloned = TSEnumBody<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSEnumBody {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            members: CloneIn::clone_in_impl(&self.members, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.members, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSEnumMember<'_> {
    type Cloned = TSEnumMember<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSEnumMember {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            id: CloneIn::clone_in_impl(&self.id, options, allocator),
            initializer: CloneIn::clone_in_impl(&self.initializer, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.id, options)
            + CloneIn::clone_in_size(&self.initializer, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSEnumMemberName<'_> {
    type Cloned = TSEnumMemberName<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::Identifier(it) => {
                TSEnumMemberName::Identifier(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::String(it) => {
                TSEnumMemberName::String(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ComputedString(it) => {
                TSEnumMemberName::ComputedString(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ComputedTemplateString(it) => TSEnumMemberName::ComputedTemplateString(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::Identifier(it) => CloneIn::clone_in_size(it, options),
            Self::String(it) => CloneIn::clone_in_size(it, options),
            Self::ComputedString(it) => CloneIn::clone_in_size(it, options),
            Self::ComputedTemplateString(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeAnnotation<'_> {
    type Cloned = TSTypeAnnotation<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSTypeAnnotation {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSLiteralType<'_> {
    type Cloned = TSLiteralType<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSLiteralType {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            literal: CloneIn::clone_in_impl(&self.literal, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.literal, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSLiteral<'_> {
    type Cloned = TSLiteral<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::BooleanLiteral(it) => {
                TSLiteral::BooleanLiteral(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::NumericLiteral(it) => {
                TSLiteral::NumericLiteral(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::BigIntLiteral(it) => {
                TSLiteral::BigIntLiteral(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::StringLiteral(it) => {
                TSLiteral::StringLiteral(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TemplateLiteral(it) => {
                TSLiteral::TemplateLiteral(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::UnaryExpression(it) => {
                TSLiteral::UnaryExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::BooleanLiteral(it) => CloneIn::clone_in_size(it, options),
            Self::NumericLiteral(it) => CloneIn::clone_in_size(it, options),
            Self::BigIntLiteral(it) => CloneIn::clone_in_size(it, options),
            Self::StringLiteral(it) => CloneIn::clone_in_size(it, options),
            Self::TemplateLiteral(it) => CloneIn::clone_in_size(it, options),
            Self::UnaryExpression(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSType<'_> {
    type Cloned = TSType<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::TSAnyKeyword(it) => {
                TSType::TSAnyKeyword(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSBigIntKeyword(it) => {
                TSType::TSBigIntKeyword(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSBooleanKeyword(it) => {
                TSType::TSBooleanKeyword(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSIntrinsicKeyword(it) => {
                TSType::TSIntrinsicKeyword(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSNeverKeyword(it) => {
                TSType::TSNeverKeyword(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSNullKeyword(it) => {
                TSType::TSNullKeyword(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSNumberKeyword(it) => {
                TSType::TSNumberKeyword(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSObjectKeyword(it) => {
                TSType::TSObjectKeyword(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSStringKeyword(it) => {
                TSType::TSStringKeyword(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSSymbolKeyword(it) => {
                TSType::TSSymbolKeyword(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSUndefinedKeyword(it) => {
                TSType::TSUndefinedKeyword(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSUnknownKeyword(it) => {
                TSType::TSUnknownKeyword(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSVoidKeyword(it) => {
                TSType::TSVoidKeyword(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSArrayType(it) => {
                TSType::TSArrayType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSConditionalType(it) => {
                TSType::TSConditionalType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSConstructorType(it) => {
                TSType::TSConstructorType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSFunctionType(it) => {
                TSType::TSFunctionType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSImportType(it) => {
                TSType::TSImportType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSIndexedAccessType(it) => {
                TSType::TSIndexedAccessType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSInferType(it) => {
                TSType::TSInferType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSIntersectionType(it) => {
                TSType::TSIntersectionType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSLiteralType(it) => {
                TSType::TSLiteralType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSMappedType(it) => {
                TSType::TSMappedType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSNamedTupleMember(it) => {
                TSType::TSNamedTupleMember(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSTemplateLiteralType(it) => {
                TSType::TSTemplateLiteralType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSThisType(it) => {
                TSType::TSThisType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSTupleType(it) => {
                TSType::TSTupleType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSTypeLiteral(it) => {
                TSType::TSTypeLiteral(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSTypeOperatorType(it) => {
                TSType::TSTypeOperatorType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSTypePredicate(it) => {
                TSType::TSTypePredicate(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSTypeQuery(it) => {
                TSType::TSTypeQuery(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSTypeReference(it) => {
                TSType::TSTypeReference(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSUnionType(it) => {
                TSType::TSUnionType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSParenthesizedType(it) => {
                TSType::TSParenthesizedType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::JSDocNullableType(it) => {
                TSType::JSDocNullableType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::JSDocNonNullableType(it) => {
                TSType::JSDocNonNullableType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::JSDocUnknownType(it) => {
                TSType::JSDocUnknownType(CloneIn::clone_in_impl(it, options, allocator))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::TSAnyKeyword(it) => CloneIn::clone_in_size(it, options),
            Self::TSBigIntKeyword(it) => CloneIn::clone_in_size(it, options),
            Self::TSBooleanKeyword(it) => CloneIn::clone_in_size(it, options),
            Self::TSIntrinsicKeyword(it) => CloneIn::clone_in_size(it, options),
            Self::TSNeverKeyword(it) => CloneIn::clone_in_size(it, options),
            Self::TSNullKeyword(it) => CloneIn::clone_in_size(it, options),
            Self::TSNumberKeyword(it) => CloneIn::clone_in_size(it, options),
            Self::TSObjectKeyword(it) => CloneIn::clone_in_size(it, options),
            Self::TSStringKeyword(it) => CloneIn::clone_in_size(it, options),
            Self::TSSymbolKeyword(it) => CloneIn::clone_in_size(it, options),
            Self::TSUndefinedKeyword(it) => CloneIn::clone_in_size(it, options),
            Self::TSUnknownKeyword(it) => CloneIn::clone_in_size(it, options),
            Self::TSVoidKeyword(it) => CloneIn::clone_in_size(it, options),
            Self::TSArrayType(it) => CloneIn::clone_in_size(it, options),
            Self::TSConditionalType(it) => CloneIn::clone_in_size(it, options),
            Self::TSConstructorType(it) => CloneIn::clone_in_size(it, options),
            Self::TSFunctionType(it) => CloneIn::clone_in_size(it, options),
            Self::TSImportType(it) => CloneIn::clone_in_size(it, options),
            Self::TSIndexedAccessType(it) => CloneIn::clone_in_size(it, options),
            Self::TSInferType(it) => CloneIn::clone_in_size(it, options),
            Self::TSIntersectionType(it) => CloneIn::clone_in_size(it, options),
            Self::TSLiteralType(it) => CloneIn::clone_in_size(it, options),
            Self::TSMappedType(it) => CloneIn::clone_in_size(it, options),
            Self::TSNamedTupleMember(it) => CloneIn::clone_in_size(it, options),
            Self::TSTemplateLiteralType(it) => CloneIn::clone_in_size(it, options),
            Self::TSThisType(it) => CloneIn::clone_in_size(it, options),
            Self::TSTupleType(it) => CloneIn::clone_in_size(it, options),
            Self::TSTypeLiteral(it) => CloneIn::clone_in_size(it, options),
            Self::TSTypeOperatorType(it) => CloneIn::clone_in_size(it, options),
            Self::TSTypePredicate(it) => CloneIn::clone_in_size(it, options),
            Self::TSTypeQuery(it) => CloneIn::clone_in_size(it, options),
            Self::TSTypeReference(it) => CloneIn::clone_in_size(it, options),
            Self::TSUnionType(it) => CloneIn::clone_in_size(it, options),
            Self::TSParenthesizedType(it) => CloneIn::clone_in_size(it, options),
            Self::JSDocNullableType(it) => CloneIn::clone_in_size(it, options),
            Self::JSDocNonNullableType(it) => CloneIn::clone_in_size(it, options),
            Self::JSDocUnknownType(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSConditionalType<'_> {
    type Cloned = TSConditionalType<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSConditionalType {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            check_type: CloneIn::clone_in_impl(&self.check_type, options, allocator),
            extends_type: CloneIn::clone_in_impl(&self.extends_type, options, allocator),
            true_type: CloneIn::clone_in_impl(&self.true_type, options, allocator),
            false_type: CloneIn::clone_in_impl(&self.false_type, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.check_type, options)
            + CloneIn::clone_in_size(&self.extends_type, options)
            + CloneIn::clone_in_size(&self.true_type, options)
            + CloneIn::clone_in_size(&self.false_type, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSUnionType<'_> {
    type Cloned = TSUnionType<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSUnionType {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            types: CloneIn::clone_in_impl(&self.types, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.types, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSIntersectionType<'_> {
    type Cloned = TSIntersectionType<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSIntersectionType {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            types: CloneIn::clone_in_impl(&self.types, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.types, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSParenthesizedType<'_> {
    type Cloned = TSParenthesizedType<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSParenthesizedType {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeOperator<'_> {
    type Cloned = TSTypeOperator<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSTypeOperator {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            operator: CloneIn::clone_in_impl(&self.operator, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.operator, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeOperatorOperator {
    type Cloned = TSTypeOperatorOperator;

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

impl<'new_alloc> CloneIn<'new_alloc> for TSArrayType<'_> {
    type Cloned = TSArrayType<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSArrayType {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            element_type: CloneIn::clone_in_impl(&self.element_type, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.element_type, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSIndexedAccessType<'_> {
    type Cloned = TSIndexedAccessType<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSIndexedAccessType {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            object_type: CloneIn::clone_in_impl(&self.object_type, options, allocator),
            index_type: CloneIn::clone_in_impl(&self.index_type, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.object_type, options)
            + CloneIn::clone_in_size(&self.index_type, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTupleType<'_> {
    type Cloned = TSTupleType<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSTupleType {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            element_types: CloneIn::clone_in_impl(&self.element_types, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.element_types, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSNamedTupleMember<'_> {
    type Cloned = TSNamedTupleMember<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSNamedTupleMember {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            label: CloneIn::clone_in_impl(&self.label, options, allocator),
            element_type: CloneIn::clone_in_impl(&self.element_type, options, allocator),
            optional: CloneIn::clone_in_impl(&self.optional, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.label, options)
            + CloneIn::clone_in_size(&self.element_type, options)
            + CloneIn::clone_in_size(&self.optional, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSOptionalType<'_> {
    type Cloned = TSOptionalType<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSOptionalType {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSRestType<'_> {
    type Cloned = TSRestType<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSRestType {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTupleElement<'_> {
    type Cloned = TSTupleElement<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::TSOptionalType(it) => {
                TSTupleElement::TSOptionalType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSRestType(it) => {
                TSTupleElement::TSRestType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSAnyKeyword(_)
            | Self::TSBigIntKeyword(_)
            | Self::TSBooleanKeyword(_)
            | Self::TSIntrinsicKeyword(_)
            | Self::TSNeverKeyword(_)
            | Self::TSNullKeyword(_)
            | Self::TSNumberKeyword(_)
            | Self::TSObjectKeyword(_)
            | Self::TSStringKeyword(_)
            | Self::TSSymbolKeyword(_)
            | Self::TSUndefinedKeyword(_)
            | Self::TSUnknownKeyword(_)
            | Self::TSVoidKeyword(_)
            | Self::TSArrayType(_)
            | Self::TSConditionalType(_)
            | Self::TSConstructorType(_)
            | Self::TSFunctionType(_)
            | Self::TSImportType(_)
            | Self::TSIndexedAccessType(_)
            | Self::TSInferType(_)
            | Self::TSIntersectionType(_)
            | Self::TSLiteralType(_)
            | Self::TSMappedType(_)
            | Self::TSNamedTupleMember(_)
            | Self::TSTemplateLiteralType(_)
            | Self::TSThisType(_)
            | Self::TSTupleType(_)
            | Self::TSTypeLiteral(_)
            | Self::TSTypeOperatorType(_)
            | Self::TSTypePredicate(_)
            | Self::TSTypeQuery(_)
            | Self::TSTypeReference(_)
            | Self::TSUnionType(_)
            | Self::TSParenthesizedType(_)
            | Self::JSDocNullableType(_)
            | Self::JSDocNonNullableType(_)
            | Self::JSDocUnknownType(_) => {
                TSTupleElement::from(CloneIn::clone_in_impl(self.to_ts_type(), options, allocator))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::TSOptionalType(it) => CloneIn::clone_in_size(it, options),
            Self::TSRestType(it) => CloneIn::clone_in_size(it, options),
            Self::TSAnyKeyword(_)
            | Self::TSBigIntKeyword(_)
            | Self::TSBooleanKeyword(_)
            | Self::TSIntrinsicKeyword(_)
            | Self::TSNeverKeyword(_)
            | Self::TSNullKeyword(_)
            | Self::TSNumberKeyword(_)
            | Self::TSObjectKeyword(_)
            | Self::TSStringKeyword(_)
            | Self::TSSymbolKeyword(_)
            | Self::TSUndefinedKeyword(_)
            | Self::TSUnknownKeyword(_)
            | Self::TSVoidKeyword(_)
            | Self::TSArrayType(_)
            | Self::TSConditionalType(_)
            | Self::TSConstructorType(_)
            | Self::TSFunctionType(_)
            | Self::TSImportType(_)
            | Self::TSIndexedAccessType(_)
            | Self::TSInferType(_)
            | Self::TSIntersectionType(_)
            | Self::TSLiteralType(_)
            | Self::TSMappedType(_)
            | Self::TSNamedTupleMember(_)
            | Self::TSTemplateLiteralType(_)
            | Self::TSThisType(_)
            | Self::TSTupleType(_)
            | Self::TSTypeLiteral(_)
            | Self::TSTypeOperatorType(_)
            | Self::TSTypePredicate(_)
            | Self::TSTypeQuery(_)
            | Self::TSTypeReference(_)
            | Self::TSUnionType(_)
            | Self::TSParenthesizedType(_)
            | Self::JSDocNullableType(_)
            | Self::JSDocNonNullableType(_)
            | Self::JSDocUnknownType(_) => CloneIn::clone_in_size(self.to_ts_type(), options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSAnyKeyword {
    type Cloned = TSAnyKeyword;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSAnyKeyword {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSStringKeyword {
    type Cloned = TSStringKeyword;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSStringKeyword {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSBooleanKeyword {
    type Cloned = TSBooleanKeyword;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSBooleanKeyword {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSNumberKeyword {
    type Cloned = TSNumberKeyword;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSNumberKeyword {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSNeverKeyword {
    type Cloned = TSNeverKeyword;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSNeverKeyword {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSIntrinsicKeyword {
    type Cloned = TSIntrinsicKeyword;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSIntrinsicKeyword {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSUnknownKeyword {
    type Cloned = TSUnknownKeyword;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSUnknownKeyword {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSNullKeyword {
    type Cloned = TSNullKeyword;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSNullKeyword {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSUndefinedKeyword {
    type Cloned = TSUndefinedKeyword;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSUndefinedKeyword {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSVoidKeyword {
    type Cloned = TSVoidKeyword;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSVoidKeyword {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSSymbolKeyword {
    type Cloned = TSSymbolKeyword;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSSymbolKeyword {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSThisType {
    type Cloned = TSThisType;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSThisType {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSObjectKeyword {
    type Cloned = TSObjectKeyword;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSObjectKeyword {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSBigIntKeyword {
    type Cloned = TSBigIntKeyword;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSBigIntKeyword {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeReference<'_> {
    type Cloned = TSTypeReference<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSTypeReference {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            type_name: CloneIn::clone_in_impl(&self.type_name, options, allocator),
            type_arguments: CloneIn::clone_in_impl(&self.type_arguments, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.type_name, options)
            + CloneIn::clone_in_size(&self.type_arguments, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeName<'_> {
    type Cloned = TSTypeName<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::IdentifierReference(it) => {
                TSTypeName::IdentifierReference(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::QualifiedName(it) => {
                TSTypeName::QualifiedName(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ThisExpression(it) => {
                TSTypeName::ThisExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::IdentifierReference(it) => CloneIn::clone_in_size(it, options),
            Self::QualifiedName(it) => CloneIn::clone_in_size(it, options),
            Self::ThisExpression(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSQualifiedName<'_> {
    type Cloned = TSQualifiedName<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSQualifiedName {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            left: CloneIn::clone_in_impl(&self.left, options, allocator),
            right: CloneIn::clone_in_impl(&self.right, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.left, options)
            + CloneIn::clone_in_size(&self.right, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeParameterInstantiation<'_> {
    type Cloned = TSTypeParameterInstantiation<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSTypeParameterInstantiation {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            params: CloneIn::clone_in_impl(&self.params, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.params, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeParameter<'_> {
    type Cloned = TSTypeParameter<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSTypeParameter {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            name: CloneIn::clone_in_impl(&self.name, options, allocator),
            constraint: CloneIn::clone_in_impl(&self.constraint, options, allocator),
            default: CloneIn::clone_in_impl(&self.default, options, allocator),
            r#in: CloneIn::clone_in_impl(&self.r#in, options, allocator),
            out: CloneIn::clone_in_impl(&self.out, options, allocator),
            r#const: CloneIn::clone_in_impl(&self.r#const, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.name, options)
            + CloneIn::clone_in_size(&self.constraint, options)
            + CloneIn::clone_in_size(&self.default, options)
            + CloneIn::clone_in_size(&self.r#in, options)
            + CloneIn::clone_in_size(&self.out, options)
            + CloneIn::clone_in_size(&self.r#const, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeParameterDeclaration<'_> {
    type Cloned = TSTypeParameterDeclaration<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSTypeParameterDeclaration {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            params: CloneIn::clone_in_impl(&self.params, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.params, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeAliasDeclaration<'_> {
    type Cloned = TSTypeAliasDeclaration<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSTypeAliasDeclaration {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            id: CloneIn::clone_in_impl(&self.id, options, allocator),
            type_parameters: CloneIn::clone_in_impl(&self.type_parameters, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
            declare: CloneIn::clone_in_impl(&self.declare, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.id, options)
            + CloneIn::clone_in_size(&self.type_parameters, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
            + CloneIn::clone_in_size(&self.declare, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSAccessibility {
    type Cloned = TSAccessibility;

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

impl<'new_alloc> CloneIn<'new_alloc> for TSClassImplements<'_> {
    type Cloned = TSClassImplements<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSClassImplements {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            expression: CloneIn::clone_in_impl(&self.expression, options, allocator),
            type_arguments: CloneIn::clone_in_impl(&self.type_arguments, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.expression, options)
            + CloneIn::clone_in_size(&self.type_arguments, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSInterfaceDeclaration<'_> {
    type Cloned = TSInterfaceDeclaration<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSInterfaceDeclaration {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            id: CloneIn::clone_in_impl(&self.id, options, allocator),
            type_parameters: CloneIn::clone_in_impl(&self.type_parameters, options, allocator),
            extends: CloneIn::clone_in_impl(&self.extends, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
            declare: CloneIn::clone_in_impl(&self.declare, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.id, options)
            + CloneIn::clone_in_size(&self.type_parameters, options)
            + CloneIn::clone_in_size(&self.extends, options)
            + CloneIn::clone_in_size(&self.body, options)
            + CloneIn::clone_in_size(&self.declare, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSInterfaceBody<'_> {
    type Cloned = TSInterfaceBody<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSInterfaceBody {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSPropertySignature<'_> {
    type Cloned = TSPropertySignature<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSPropertySignature {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            optional: CloneIn::clone_in_impl(&self.optional, options, allocator),
            readonly: CloneIn::clone_in_impl(&self.readonly, options, allocator),
            key: CloneIn::clone_in_impl(&self.key, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.optional, options)
            + CloneIn::clone_in_size(&self.readonly, options)
            + CloneIn::clone_in_size(&self.key, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSSignature<'_> {
    type Cloned = TSSignature<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::TSIndexSignature(it) => {
                TSSignature::TSIndexSignature(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSPropertySignature(it) => {
                TSSignature::TSPropertySignature(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::TSCallSignatureDeclaration(it) => TSSignature::TSCallSignatureDeclaration(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::TSConstructSignatureDeclaration(it) => {
                TSSignature::TSConstructSignatureDeclaration(CloneIn::clone_in_impl(
                    it, options, allocator,
                ))
            }
            Self::TSMethodSignature(it) => {
                TSSignature::TSMethodSignature(CloneIn::clone_in_impl(it, options, allocator))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::TSIndexSignature(it) => CloneIn::clone_in_size(it, options),
            Self::TSPropertySignature(it) => CloneIn::clone_in_size(it, options),
            Self::TSCallSignatureDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::TSConstructSignatureDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::TSMethodSignature(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSIndexSignature<'_> {
    type Cloned = TSIndexSignature<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSIndexSignature {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            parameter: CloneIn::clone_in_impl(&self.parameter, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
            readonly: CloneIn::clone_in_impl(&self.readonly, options, allocator),
            r#static: CloneIn::clone_in_impl(&self.r#static, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.parameter, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
            + CloneIn::clone_in_size(&self.readonly, options)
            + CloneIn::clone_in_size(&self.r#static, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSCallSignatureDeclaration<'_> {
    type Cloned = TSCallSignatureDeclaration<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSCallSignatureDeclaration {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            type_parameters: CloneIn::clone_in_impl(&self.type_parameters, options, allocator),
            this_param: CloneIn::clone_in_impl(&self.this_param, options, allocator),
            params: CloneIn::clone_in_impl(&self.params, options, allocator),
            return_type: CloneIn::clone_in_impl(&self.return_type, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.type_parameters, options)
            + CloneIn::clone_in_size(&self.this_param, options)
            + CloneIn::clone_in_size(&self.params, options)
            + CloneIn::clone_in_size(&self.return_type, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSMethodSignatureKind {
    type Cloned = TSMethodSignatureKind;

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

impl<'new_alloc> CloneIn<'new_alloc> for TSMethodSignature<'_> {
    type Cloned = TSMethodSignature<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSMethodSignature {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            key: CloneIn::clone_in_impl(&self.key, options, allocator),
            optional: CloneIn::clone_in_impl(&self.optional, options, allocator),
            kind: CloneIn::clone_in_impl(&self.kind, options, allocator),
            type_parameters: CloneIn::clone_in_impl(&self.type_parameters, options, allocator),
            this_param: CloneIn::clone_in_impl(&self.this_param, options, allocator),
            params: CloneIn::clone_in_impl(&self.params, options, allocator),
            return_type: CloneIn::clone_in_impl(&self.return_type, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.key, options)
            + CloneIn::clone_in_size(&self.optional, options)
            + CloneIn::clone_in_size(&self.kind, options)
            + CloneIn::clone_in_size(&self.type_parameters, options)
            + CloneIn::clone_in_size(&self.this_param, options)
            + CloneIn::clone_in_size(&self.params, options)
            + CloneIn::clone_in_size(&self.return_type, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSConstructSignatureDeclaration<'_> {
    type Cloned = TSConstructSignatureDeclaration<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSConstructSignatureDeclaration {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            type_parameters: CloneIn::clone_in_impl(&self.type_parameters, options, allocator),
            params: CloneIn::clone_in_impl(&self.params, options, allocator),
            return_type: CloneIn::clone_in_impl(&self.return_type, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.type_parameters, options)
            + CloneIn::clone_in_size(&self.params, options)
            + CloneIn::clone_in_size(&self.return_type, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSIndexSignatureName<'_> {
    type Cloned = TSIndexSignatureName<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSIndexSignatureName {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            name: CloneIn::clone_in_impl(&self.name, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.name, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSInterfaceHeritage<'_> {
    type Cloned = TSInterfaceHeritage<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSInterfaceHeritage {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            type_name: CloneIn::clone_in_impl(&self.type_name, options, allocator),
            type_arguments: CloneIn::clone_in_impl(&self.type_arguments, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.type_name, options)
            + CloneIn::clone_in_size(&self.type_arguments, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypePredicate<'_> {
    type Cloned = TSTypePredicate<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSTypePredicate {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            parameter_name: CloneIn::clone_in_impl(&self.parameter_name, options, allocator),
            asserts: CloneIn::clone_in_impl(&self.asserts, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.parameter_name, options)
            + CloneIn::clone_in_size(&self.asserts, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypePredicateName<'_> {
    type Cloned = TSTypePredicateName<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::Identifier(it) => {
                TSTypePredicateName::Identifier(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::This(it) => {
                TSTypePredicateName::This(CloneIn::clone_in_impl(it, options, allocator))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::Identifier(it) => CloneIn::clone_in_size(it, options),
            Self::This(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSExternalModuleDeclaration<'_> {
    type Cloned = TSExternalModuleDeclaration<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSExternalModuleDeclaration {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            id: CloneIn::clone_in_impl(&self.id, options, allocator),
            attributes: CloneIn::clone_in_impl(&self.attributes, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
            declare: CloneIn::clone_in_impl(&self.declare, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.id, options)
            + CloneIn::clone_in_size(&self.attributes, options)
            + CloneIn::clone_in_size(&self.body, options)
            + CloneIn::clone_in_size(&self.declare, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSNamespaceDeclaration<'_> {
    type Cloned = TSNamespaceDeclaration<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSNamespaceDeclaration {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            id: CloneIn::clone_in_impl(&self.id, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
            kind: CloneIn::clone_in_impl(&self.kind, options, allocator),
            declare: CloneIn::clone_in_impl(&self.declare, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.id, options)
            + CloneIn::clone_in_size(&self.body, options)
            + CloneIn::clone_in_size(&self.kind, options)
            + CloneIn::clone_in_size(&self.declare, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSNamespaceDeclarationKind {
    type Cloned = TSNamespaceDeclarationKind;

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

impl<'new_alloc> CloneIn<'new_alloc> for TSNamespaceDeclarationBody<'_> {
    type Cloned = TSNamespaceDeclarationBody<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::TSNamespaceDeclaration(it) => TSNamespaceDeclarationBody::TSNamespaceDeclaration(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::TSModuleBlock(it) => TSNamespaceDeclarationBody::TSModuleBlock(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::TSNamespaceDeclaration(it) => CloneIn::clone_in_size(it, options),
            Self::TSModuleBlock(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSGlobalDeclaration<'_> {
    type Cloned = TSGlobalDeclaration<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSGlobalDeclaration {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            global_span: CloneIn::clone_in_impl(&self.global_span, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
            declare: CloneIn::clone_in_impl(&self.declare, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.global_span, options)
            + CloneIn::clone_in_size(&self.body, options)
            + CloneIn::clone_in_size(&self.declare, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSModuleBlock<'_> {
    type Cloned = TSModuleBlock<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSModuleBlock {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            directives: CloneIn::clone_in_impl(&self.directives, options, allocator),
            body: CloneIn::clone_in_impl(&self.body, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.directives, options)
            + CloneIn::clone_in_size(&self.body, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeLiteral<'_> {
    type Cloned = TSTypeLiteral<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSTypeLiteral {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            members: CloneIn::clone_in_impl(&self.members, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.members, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSInferType<'_> {
    type Cloned = TSInferType<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSInferType {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            type_parameter: CloneIn::clone_in_impl(&self.type_parameter, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.type_parameter, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeQuery<'_> {
    type Cloned = TSTypeQuery<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSTypeQuery {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            expr_name: CloneIn::clone_in_impl(&self.expr_name, options, allocator),
            type_arguments: CloneIn::clone_in_impl(&self.type_arguments, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.expr_name, options)
            + CloneIn::clone_in_size(&self.type_arguments, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeQueryExprName<'_> {
    type Cloned = TSTypeQueryExprName<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::TSImportType(it) => {
                TSTypeQueryExprName::TSImportType(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::IdentifierReference(_) | Self::QualifiedName(_) | Self::ThisExpression(_) => {
                TSTypeQueryExprName::from(CloneIn::clone_in_impl(
                    self.to_ts_type_query_name(),
                    options,
                    allocator,
                ))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::TSImportType(it) => CloneIn::clone_in_size(it, options),
            Self::IdentifierReference(_) | Self::QualifiedName(_) | Self::ThisExpression(_) => {
                CloneIn::clone_in_size(self.to_ts_type_query_name(), options)
            }
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeQueryName<'_> {
    type Cloned = TSTypeQueryName<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::IdentifierReference(it) => {
                TSTypeQueryName::IdentifierReference(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::QualifiedName(it) => {
                TSTypeQueryName::QualifiedName(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::ThisExpression(it) => {
                TSTypeQueryName::ThisExpression(CloneIn::clone_in_impl(it, options, allocator))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::IdentifierReference(it) => CloneIn::clone_in_size(it, options),
            Self::QualifiedName(it) => CloneIn::clone_in_size(it, options),
            Self::ThisExpression(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeQueryQualifiedName<'_> {
    type Cloned = TSTypeQueryQualifiedName<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSTypeQueryQualifiedName {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            left: CloneIn::clone_in_impl(&self.left, options, allocator),
            right: CloneIn::clone_in_impl(&self.right, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.left, options)
            + CloneIn::clone_in_size(&self.right, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeQueryQualifiedNameRight<'_> {
    type Cloned = TSTypeQueryQualifiedNameRight<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::IdentifierName(it) => TSTypeQueryQualifiedNameRight::IdentifierName(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::PrivateIdentifier(it) => TSTypeQueryQualifiedNameRight::PrivateIdentifier(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::IdentifierName(it) => CloneIn::clone_in_size(it, options),
            Self::PrivateIdentifier(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSImportType<'_> {
    type Cloned = TSImportType<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSImportType {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            source: CloneIn::clone_in_impl(&self.source, options, allocator),
            options: CloneIn::clone_in_impl(&self.options, options, allocator),
            qualifier: CloneIn::clone_in_impl(&self.qualifier, options, allocator),
            type_arguments: CloneIn::clone_in_impl(&self.type_arguments, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.source, options)
            + CloneIn::clone_in_size(&self.options, options)
            + CloneIn::clone_in_size(&self.qualifier, options)
            + CloneIn::clone_in_size(&self.type_arguments, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSImportTypeQualifier<'_> {
    type Cloned = TSImportTypeQualifier<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::Identifier(it) => {
                TSImportTypeQualifier::Identifier(CloneIn::clone_in_impl(it, options, allocator))
            }
            Self::QualifiedName(it) => {
                TSImportTypeQualifier::QualifiedName(CloneIn::clone_in_impl(it, options, allocator))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::Identifier(it) => CloneIn::clone_in_size(it, options),
            Self::QualifiedName(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSImportTypeQualifiedName<'_> {
    type Cloned = TSImportTypeQualifiedName<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSImportTypeQualifiedName {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            left: CloneIn::clone_in_impl(&self.left, options, allocator),
            right: CloneIn::clone_in_impl(&self.right, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.left, options)
            + CloneIn::clone_in_size(&self.right, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSFunctionType<'_> {
    type Cloned = TSFunctionType<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSFunctionType {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            type_parameters: CloneIn::clone_in_impl(&self.type_parameters, options, allocator),
            this_param: CloneIn::clone_in_impl(&self.this_param, options, allocator),
            params: CloneIn::clone_in_impl(&self.params, options, allocator),
            return_type: CloneIn::clone_in_impl(&self.return_type, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.type_parameters, options)
            + CloneIn::clone_in_size(&self.this_param, options)
            + CloneIn::clone_in_size(&self.params, options)
            + CloneIn::clone_in_size(&self.return_type, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSConstructorType<'_> {
    type Cloned = TSConstructorType<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSConstructorType {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            r#abstract: CloneIn::clone_in_impl(&self.r#abstract, options, allocator),
            type_parameters: CloneIn::clone_in_impl(&self.type_parameters, options, allocator),
            params: CloneIn::clone_in_impl(&self.params, options, allocator),
            return_type: CloneIn::clone_in_impl(&self.return_type, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.r#abstract, options)
            + CloneIn::clone_in_size(&self.type_parameters, options)
            + CloneIn::clone_in_size(&self.params, options)
            + CloneIn::clone_in_size(&self.return_type, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSMappedType<'_> {
    type Cloned = TSMappedType<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSMappedType {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            key: CloneIn::clone_in_impl(&self.key, options, allocator),
            constraint: CloneIn::clone_in_impl(&self.constraint, options, allocator),
            name_type: CloneIn::clone_in_impl(&self.name_type, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
            optional: CloneIn::clone_in_impl(&self.optional, options, allocator),
            readonly: CloneIn::clone_in_impl(&self.readonly, options, allocator),
            scope_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.scope_id,
                options.semantic_ids,
            ),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.key, options)
            + CloneIn::clone_in_size(&self.constraint, options)
            + CloneIn::clone_in_size(&self.name_type, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
            + CloneIn::clone_in_size(&self.optional, options)
            + CloneIn::clone_in_size(&self.readonly, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSMappedTypeModifierOperator {
    type Cloned = TSMappedTypeModifierOperator;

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

impl<'new_alloc> CloneIn<'new_alloc> for TSTemplateLiteralType<'_> {
    type Cloned = TSTemplateLiteralType<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSTemplateLiteralType {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            quasis: CloneIn::clone_in_impl(&self.quasis, options, allocator),
            types: CloneIn::clone_in_impl(&self.types, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.quasis, options)
            + CloneIn::clone_in_size(&self.types, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSAsExpression<'_> {
    type Cloned = TSAsExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSAsExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            expression: CloneIn::clone_in_impl(&self.expression, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.expression, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSSatisfiesExpression<'_> {
    type Cloned = TSSatisfiesExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSSatisfiesExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            expression: CloneIn::clone_in_impl(&self.expression, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.expression, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSTypeAssertion<'_> {
    type Cloned = TSTypeAssertion<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSTypeAssertion {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
            expression: CloneIn::clone_in_impl(&self.expression, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
            + CloneIn::clone_in_size(&self.expression, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSImportEqualsDeclaration<'_> {
    type Cloned = TSImportEqualsDeclaration<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSImportEqualsDeclaration {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            id: CloneIn::clone_in_impl(&self.id, options, allocator),
            module_reference: CloneIn::clone_in_impl(&self.module_reference, options, allocator),
            import_kind: CloneIn::clone_in_impl(&self.import_kind, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.id, options)
            + CloneIn::clone_in_size(&self.module_reference, options)
            + CloneIn::clone_in_size(&self.import_kind, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSModuleReference<'_> {
    type Cloned = TSModuleReference<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        match self {
            Self::ExternalModuleReference(it) => TSModuleReference::ExternalModuleReference(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::IdentifierReference(it) => TSModuleReference::IdentifierReference(
                CloneIn::clone_in_impl(it, options, allocator),
            ),
            Self::QualifiedName(it) => {
                TSModuleReference::QualifiedName(CloneIn::clone_in_impl(it, options, allocator))
            }
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        match self {
            Self::ExternalModuleReference(it) => CloneIn::clone_in_size(it, options),
            Self::IdentifierReference(it) => CloneIn::clone_in_size(it, options),
            Self::QualifiedName(it) => CloneIn::clone_in_size(it, options),
        }
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSExternalModuleReference<'_> {
    type Cloned = TSExternalModuleReference<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSExternalModuleReference {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            expression: CloneIn::clone_in_impl(&self.expression, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.expression, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSNonNullExpression<'_> {
    type Cloned = TSNonNullExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSNonNullExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            expression: CloneIn::clone_in_impl(&self.expression, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.expression, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for Decorator<'_> {
    type Cloned = Decorator<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Decorator {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            expression: CloneIn::clone_in_impl(&self.expression, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.expression, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSExportAssignment<'_> {
    type Cloned = TSExportAssignment<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSExportAssignment {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            expression: CloneIn::clone_in_impl(&self.expression, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.expression, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSNamespaceExportDeclaration<'_> {
    type Cloned = TSNamespaceExportDeclaration<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSNamespaceExportDeclaration {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            id: CloneIn::clone_in_impl(&self.id, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.id, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for TSInstantiationExpression<'_> {
    type Cloned = TSInstantiationExpression<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        TSInstantiationExpression {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            expression: CloneIn::clone_in_impl(&self.expression, options, allocator),
            type_arguments: CloneIn::clone_in_impl(&self.type_arguments, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.expression, options)
            + CloneIn::clone_in_size(&self.type_arguments, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for ImportOrExportKind {
    type Cloned = ImportOrExportKind;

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

impl<'new_alloc> CloneIn<'new_alloc> for JSDocNullableType<'_> {
    type Cloned = JSDocNullableType<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        JSDocNullableType {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
            postfix: CloneIn::clone_in_impl(&self.postfix, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
            + CloneIn::clone_in_size(&self.postfix, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSDocNonNullableType<'_> {
    type Cloned = JSDocNonNullableType<'new_alloc>;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        JSDocNonNullableType {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            type_annotation: CloneIn::clone_in_impl(&self.type_annotation, options, allocator),
            postfix: CloneIn::clone_in_impl(&self.postfix, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options)
            + CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.type_annotation, options)
            + CloneIn::clone_in_size(&self.postfix, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for JSDocUnknownType {
    type Cloned = JSDocUnknownType;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        JSDocUnknownType {
            node_id: CloneIn::clone_in_impl(&self.node_id, options, allocator),
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.node_id, options) + CloneIn::clone_in_size(&self.span, options)
    }
}

impl<'new_alloc> CloneIn<'new_alloc> for CommentKind {
    type Cloned = CommentKind;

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

impl<'new_alloc> CloneIn<'new_alloc> for CommentPosition {
    type Cloned = CommentPosition;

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

impl<'new_alloc> CloneIn<'new_alloc> for CommentContent {
    type Cloned = CommentContent;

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

impl<'new_alloc> CloneIn<'new_alloc> for CommentNewlines {
    type Cloned = CommentNewlines;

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

impl<'new_alloc> CloneIn<'new_alloc> for CommentPlacement {
    type Cloned = CommentPlacement;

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

impl<'new_alloc> CloneIn<'new_alloc> for Comment {
    type Cloned = Comment;

    fn clone_in_impl(
        &self,
        options: &CloneInOptions<'new_alloc, '_>,
        allocator: &'new_alloc Allocator,
    ) -> Self::Cloned {
        Comment {
            span: CloneIn::clone_in_impl(&self.span, options, allocator),
            attached_to: CloneIn::clone_in_impl(&self.attached_to, options, allocator),
            node_id: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(
                &self.node_id,
                options.semantic_ids,
            ),
            placement: CloneIn::clone_in_impl(&self.placement, options, allocator),
            kind: CloneIn::clone_in_impl(&self.kind, options, allocator),
            position: CloneIn::clone_in_impl(&self.position, options, allocator),
            newlines: CloneIn::clone_in_impl(&self.newlines, options, allocator),
            content: CloneIn::clone_in_impl(&self.content, options, allocator),
        }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        CloneIn::clone_in_size(&self.span, options)
            + CloneIn::clone_in_size(&self.attached_to, options)
            + CloneIn::clone_in_size(&self.placement, options)
            + CloneIn::clone_in_size(&self.kind, options)
            + CloneIn::clone_in_size(&self.position, options)
            + CloneIn::clone_in_size(&self.newlines, options)
            + CloneIn::clone_in_size(&self.content, options)
    }
}
