// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/derives/get_span.rs`.

#![expect(clippy::match_same_arms)]

use oxc_span::{GetSpan, Span};

use crate::ast::comment::*;
use crate::ast::js::*;
use crate::ast::jsx::*;
use crate::ast::literal::*;
use crate::ast::ts::*;

impl GetSpan for Program<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for Expression<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::BooleanLiteral(it) => GetSpan::span_in(it, rows),
            Self::NullLiteral(it) => GetSpan::span_in(it, rows),
            Self::NumericLiteral(it) => GetSpan::span_in(it, rows),
            Self::BigIntLiteral(it) => GetSpan::span_in(it, rows),
            Self::RegExpLiteral(it) => GetSpan::span_in(it, rows),
            Self::StringLiteral(it) => GetSpan::span_in(it, rows),
            Self::TemplateLiteral(it) => GetSpan::span_in(it, rows),
            Self::Identifier(it) => GetSpan::span_in(it, rows),
            Self::Super(it) => GetSpan::span_in(it, rows),
            Self::ArrayExpression(it) => GetSpan::span_in(it, rows),
            Self::ArrowFunctionExpression(it) => GetSpan::span_in(it, rows),
            Self::AssignmentExpression(it) => GetSpan::span_in(it, rows),
            Self::AwaitExpression(it) => GetSpan::span_in(it, rows),
            Self::BinaryExpression(it) => GetSpan::span_in(it, rows),
            Self::CallExpression(it) => GetSpan::span_in(it, rows),
            Self::ChainExpression(it) => GetSpan::span_in(it, rows),
            Self::ClassExpression(it) => GetSpan::span_in(it, rows),
            Self::ConditionalExpression(it) => GetSpan::span_in(it, rows),
            Self::FunctionExpression(it) => GetSpan::span_in(it, rows),
            Self::ImportExpression(it) => GetSpan::span_in(it, rows),
            Self::LogicalExpression(it) => GetSpan::span_in(it, rows),
            Self::NewExpression(it) => GetSpan::span_in(it, rows),
            Self::ObjectExpression(it) => GetSpan::span_in(it, rows),
            Self::ParenthesizedExpression(it) => GetSpan::span_in(it, rows),
            Self::SequenceExpression(it) => GetSpan::span_in(it, rows),
            Self::TaggedTemplateExpression(it) => GetSpan::span_in(it, rows),
            Self::ThisExpression(it) => GetSpan::span_in(it, rows),
            Self::UnaryExpression(it) => GetSpan::span_in(it, rows),
            Self::UpdateExpression(it) => GetSpan::span_in(it, rows),
            Self::YieldExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateInExpression(it) => GetSpan::span_in(it, rows),
            Self::ImportMeta(it) => GetSpan::span_in(it, rows),
            Self::NewTarget(it) => GetSpan::span_in(it, rows),
            Self::JSXElement(it) => GetSpan::span_in(it, rows),
            Self::JSXFragment(it) => GetSpan::span_in(it, rows),
            Self::TSAsExpression(it) => GetSpan::span_in(it, rows),
            Self::TSSatisfiesExpression(it) => GetSpan::span_in(it, rows),
            Self::TSTypeAssertion(it) => GetSpan::span_in(it, rows),
            Self::TSNonNullExpression(it) => GetSpan::span_in(it, rows),
            Self::TSInstantiationExpression(it) => GetSpan::span_in(it, rows),
            Self::V8IntrinsicExpression(it) => GetSpan::span_in(it, rows),
            Self::ComputedMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::StaticMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateFieldExpression(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for IdentifierName<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for IdentifierReference<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for BindingIdentifier<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for LabelIdentifier<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ThisExpression {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ArrayExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        GetSpan::span(&self.span)
    }
    #[inline]
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        GetSpan::span_in(&self.span, rows)
    }
}

impl GetSpan for ArrayExpressionElement<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::SpreadElement(it) => GetSpan::span_in(it, rows),
            Self::Elision(it) => GetSpan::span_in(it, rows),
            Self::BooleanLiteral(it) => GetSpan::span_in(it, rows),
            Self::NullLiteral(it) => GetSpan::span_in(it, rows),
            Self::NumericLiteral(it) => GetSpan::span_in(it, rows),
            Self::BigIntLiteral(it) => GetSpan::span_in(it, rows),
            Self::RegExpLiteral(it) => GetSpan::span_in(it, rows),
            Self::StringLiteral(it) => GetSpan::span_in(it, rows),
            Self::TemplateLiteral(it) => GetSpan::span_in(it, rows),
            Self::Identifier(it) => GetSpan::span_in(it, rows),
            Self::Super(it) => GetSpan::span_in(it, rows),
            Self::ArrayExpression(it) => GetSpan::span_in(it, rows),
            Self::ArrowFunctionExpression(it) => GetSpan::span_in(it, rows),
            Self::AssignmentExpression(it) => GetSpan::span_in(it, rows),
            Self::AwaitExpression(it) => GetSpan::span_in(it, rows),
            Self::BinaryExpression(it) => GetSpan::span_in(it, rows),
            Self::CallExpression(it) => GetSpan::span_in(it, rows),
            Self::ChainExpression(it) => GetSpan::span_in(it, rows),
            Self::ClassExpression(it) => GetSpan::span_in(it, rows),
            Self::ConditionalExpression(it) => GetSpan::span_in(it, rows),
            Self::FunctionExpression(it) => GetSpan::span_in(it, rows),
            Self::ImportExpression(it) => GetSpan::span_in(it, rows),
            Self::LogicalExpression(it) => GetSpan::span_in(it, rows),
            Self::NewExpression(it) => GetSpan::span_in(it, rows),
            Self::ObjectExpression(it) => GetSpan::span_in(it, rows),
            Self::ParenthesizedExpression(it) => GetSpan::span_in(it, rows),
            Self::SequenceExpression(it) => GetSpan::span_in(it, rows),
            Self::TaggedTemplateExpression(it) => GetSpan::span_in(it, rows),
            Self::ThisExpression(it) => GetSpan::span_in(it, rows),
            Self::UnaryExpression(it) => GetSpan::span_in(it, rows),
            Self::UpdateExpression(it) => GetSpan::span_in(it, rows),
            Self::YieldExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateInExpression(it) => GetSpan::span_in(it, rows),
            Self::ImportMeta(it) => GetSpan::span_in(it, rows),
            Self::NewTarget(it) => GetSpan::span_in(it, rows),
            Self::JSXElement(it) => GetSpan::span_in(it, rows),
            Self::JSXFragment(it) => GetSpan::span_in(it, rows),
            Self::TSAsExpression(it) => GetSpan::span_in(it, rows),
            Self::TSSatisfiesExpression(it) => GetSpan::span_in(it, rows),
            Self::TSTypeAssertion(it) => GetSpan::span_in(it, rows),
            Self::TSNonNullExpression(it) => GetSpan::span_in(it, rows),
            Self::TSInstantiationExpression(it) => GetSpan::span_in(it, rows),
            Self::V8IntrinsicExpression(it) => GetSpan::span_in(it, rows),
            Self::ComputedMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::StaticMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateFieldExpression(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for Elision {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ObjectExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        GetSpan::span(&self.span)
    }
    #[inline]
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        GetSpan::span_in(&self.span, rows)
    }
}

impl GetSpan for ObjectPropertyKind<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::ObjectProperty(it) => GetSpan::span_in(it, rows),
            Self::MethodProperty(it) => GetSpan::span_in(it, rows),
            Self::SpreadProperty(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for ObjectProperty<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ObjectMethodProperty<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for PropertyKey<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::StaticIdentifier(it) => GetSpan::span_in(it, rows),
            Self::StaticStringLiteral(it) => GetSpan::span_in(it, rows),
            Self::StaticNumericLiteral(it) => GetSpan::span_in(it, rows),
            Self::StaticBigIntLiteral(it) => GetSpan::span_in(it, rows),
            Self::PrivateIdentifier(it) => GetSpan::span_in(it, rows),
            Self::BooleanLiteral(it) => GetSpan::span_in(it, rows),
            Self::NullLiteral(it) => GetSpan::span_in(it, rows),
            Self::NumericLiteral(it) => GetSpan::span_in(it, rows),
            Self::BigIntLiteral(it) => GetSpan::span_in(it, rows),
            Self::RegExpLiteral(it) => GetSpan::span_in(it, rows),
            Self::StringLiteral(it) => GetSpan::span_in(it, rows),
            Self::TemplateLiteral(it) => GetSpan::span_in(it, rows),
            Self::Identifier(it) => GetSpan::span_in(it, rows),
            Self::Super(it) => GetSpan::span_in(it, rows),
            Self::ArrayExpression(it) => GetSpan::span_in(it, rows),
            Self::ArrowFunctionExpression(it) => GetSpan::span_in(it, rows),
            Self::AssignmentExpression(it) => GetSpan::span_in(it, rows),
            Self::AwaitExpression(it) => GetSpan::span_in(it, rows),
            Self::BinaryExpression(it) => GetSpan::span_in(it, rows),
            Self::CallExpression(it) => GetSpan::span_in(it, rows),
            Self::ChainExpression(it) => GetSpan::span_in(it, rows),
            Self::ClassExpression(it) => GetSpan::span_in(it, rows),
            Self::ConditionalExpression(it) => GetSpan::span_in(it, rows),
            Self::FunctionExpression(it) => GetSpan::span_in(it, rows),
            Self::ImportExpression(it) => GetSpan::span_in(it, rows),
            Self::LogicalExpression(it) => GetSpan::span_in(it, rows),
            Self::NewExpression(it) => GetSpan::span_in(it, rows),
            Self::ObjectExpression(it) => GetSpan::span_in(it, rows),
            Self::ParenthesizedExpression(it) => GetSpan::span_in(it, rows),
            Self::SequenceExpression(it) => GetSpan::span_in(it, rows),
            Self::TaggedTemplateExpression(it) => GetSpan::span_in(it, rows),
            Self::ThisExpression(it) => GetSpan::span_in(it, rows),
            Self::UnaryExpression(it) => GetSpan::span_in(it, rows),
            Self::UpdateExpression(it) => GetSpan::span_in(it, rows),
            Self::YieldExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateInExpression(it) => GetSpan::span_in(it, rows),
            Self::ImportMeta(it) => GetSpan::span_in(it, rows),
            Self::NewTarget(it) => GetSpan::span_in(it, rows),
            Self::JSXElement(it) => GetSpan::span_in(it, rows),
            Self::JSXFragment(it) => GetSpan::span_in(it, rows),
            Self::TSAsExpression(it) => GetSpan::span_in(it, rows),
            Self::TSSatisfiesExpression(it) => GetSpan::span_in(it, rows),
            Self::TSTypeAssertion(it) => GetSpan::span_in(it, rows),
            Self::TSNonNullExpression(it) => GetSpan::span_in(it, rows),
            Self::TSInstantiationExpression(it) => GetSpan::span_in(it, rows),
            Self::V8IntrinsicExpression(it) => GetSpan::span_in(it, rows),
            Self::ComputedMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::StaticMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateFieldExpression(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for TemplateLiteral<'_> {
    #[inline]
    fn span(&self) -> Span {
        GetSpan::span(&self.span)
    }
    #[inline]
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        GetSpan::span_in(&self.span, rows)
    }
}

impl GetSpan for TaggedTemplateExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TemplateElement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for MemberExpression<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::ComputedMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::StaticMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateFieldExpression(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for ComputedMemberExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for StaticMemberExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for PrivateFieldExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for CallExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for NewExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ImportMeta {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for NewTarget {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for SpreadElement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for Argument<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::SpreadElement(it) => GetSpan::span_in(it, rows),
            Self::BooleanLiteral(it) => GetSpan::span_in(it, rows),
            Self::NullLiteral(it) => GetSpan::span_in(it, rows),
            Self::NumericLiteral(it) => GetSpan::span_in(it, rows),
            Self::BigIntLiteral(it) => GetSpan::span_in(it, rows),
            Self::RegExpLiteral(it) => GetSpan::span_in(it, rows),
            Self::StringLiteral(it) => GetSpan::span_in(it, rows),
            Self::TemplateLiteral(it) => GetSpan::span_in(it, rows),
            Self::Identifier(it) => GetSpan::span_in(it, rows),
            Self::Super(it) => GetSpan::span_in(it, rows),
            Self::ArrayExpression(it) => GetSpan::span_in(it, rows),
            Self::ArrowFunctionExpression(it) => GetSpan::span_in(it, rows),
            Self::AssignmentExpression(it) => GetSpan::span_in(it, rows),
            Self::AwaitExpression(it) => GetSpan::span_in(it, rows),
            Self::BinaryExpression(it) => GetSpan::span_in(it, rows),
            Self::CallExpression(it) => GetSpan::span_in(it, rows),
            Self::ChainExpression(it) => GetSpan::span_in(it, rows),
            Self::ClassExpression(it) => GetSpan::span_in(it, rows),
            Self::ConditionalExpression(it) => GetSpan::span_in(it, rows),
            Self::FunctionExpression(it) => GetSpan::span_in(it, rows),
            Self::ImportExpression(it) => GetSpan::span_in(it, rows),
            Self::LogicalExpression(it) => GetSpan::span_in(it, rows),
            Self::NewExpression(it) => GetSpan::span_in(it, rows),
            Self::ObjectExpression(it) => GetSpan::span_in(it, rows),
            Self::ParenthesizedExpression(it) => GetSpan::span_in(it, rows),
            Self::SequenceExpression(it) => GetSpan::span_in(it, rows),
            Self::TaggedTemplateExpression(it) => GetSpan::span_in(it, rows),
            Self::ThisExpression(it) => GetSpan::span_in(it, rows),
            Self::UnaryExpression(it) => GetSpan::span_in(it, rows),
            Self::UpdateExpression(it) => GetSpan::span_in(it, rows),
            Self::YieldExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateInExpression(it) => GetSpan::span_in(it, rows),
            Self::ImportMeta(it) => GetSpan::span_in(it, rows),
            Self::NewTarget(it) => GetSpan::span_in(it, rows),
            Self::JSXElement(it) => GetSpan::span_in(it, rows),
            Self::JSXFragment(it) => GetSpan::span_in(it, rows),
            Self::TSAsExpression(it) => GetSpan::span_in(it, rows),
            Self::TSSatisfiesExpression(it) => GetSpan::span_in(it, rows),
            Self::TSTypeAssertion(it) => GetSpan::span_in(it, rows),
            Self::TSNonNullExpression(it) => GetSpan::span_in(it, rows),
            Self::TSInstantiationExpression(it) => GetSpan::span_in(it, rows),
            Self::V8IntrinsicExpression(it) => GetSpan::span_in(it, rows),
            Self::ComputedMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::StaticMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateFieldExpression(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for UpdateExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for UnaryExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for BinaryExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for PrivateInExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for LogicalExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ConditionalExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for AssignmentExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for AssignmentTarget<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::AssignmentTargetIdentifier(it) => GetSpan::span_in(it, rows),
            Self::TSAsExpression(it) => GetSpan::span_in(it, rows),
            Self::TSSatisfiesExpression(it) => GetSpan::span_in(it, rows),
            Self::TSNonNullExpression(it) => GetSpan::span_in(it, rows),
            Self::TSTypeAssertion(it) => GetSpan::span_in(it, rows),
            Self::ComputedMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::StaticMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateFieldExpression(it) => GetSpan::span_in(it, rows),
            Self::ArrayAssignmentTarget(it) => GetSpan::span_in(it, rows),
            Self::ObjectAssignmentTarget(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for SimpleAssignmentTarget<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::AssignmentTargetIdentifier(it) => GetSpan::span_in(it, rows),
            Self::TSAsExpression(it) => GetSpan::span_in(it, rows),
            Self::TSSatisfiesExpression(it) => GetSpan::span_in(it, rows),
            Self::TSNonNullExpression(it) => GetSpan::span_in(it, rows),
            Self::TSTypeAssertion(it) => GetSpan::span_in(it, rows),
            Self::ComputedMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::StaticMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateFieldExpression(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for AssignmentTargetPattern<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::ArrayAssignmentTarget(it) => GetSpan::span_in(it, rows),
            Self::ObjectAssignmentTarget(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for ArrayAssignmentTarget<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ObjectAssignmentTarget<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for AssignmentTargetRest<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ArrayAssignmentTargetElement<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::Elision(it) => GetSpan::span_in(it, rows),
            Self::AssignmentTargetWithDefault(it) => GetSpan::span_in(it, rows),
            Self::AssignmentTargetIdentifier(it) => GetSpan::span_in(it, rows),
            Self::TSAsExpression(it) => GetSpan::span_in(it, rows),
            Self::TSSatisfiesExpression(it) => GetSpan::span_in(it, rows),
            Self::TSNonNullExpression(it) => GetSpan::span_in(it, rows),
            Self::TSTypeAssertion(it) => GetSpan::span_in(it, rows),
            Self::ComputedMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::StaticMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateFieldExpression(it) => GetSpan::span_in(it, rows),
            Self::ArrayAssignmentTarget(it) => GetSpan::span_in(it, rows),
            Self::ObjectAssignmentTarget(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for AssignmentTargetMaybeDefault<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::AssignmentTargetWithDefault(it) => GetSpan::span_in(it, rows),
            Self::AssignmentTargetIdentifier(it) => GetSpan::span_in(it, rows),
            Self::TSAsExpression(it) => GetSpan::span_in(it, rows),
            Self::TSSatisfiesExpression(it) => GetSpan::span_in(it, rows),
            Self::TSNonNullExpression(it) => GetSpan::span_in(it, rows),
            Self::TSTypeAssertion(it) => GetSpan::span_in(it, rows),
            Self::ComputedMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::StaticMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateFieldExpression(it) => GetSpan::span_in(it, rows),
            Self::ArrayAssignmentTarget(it) => GetSpan::span_in(it, rows),
            Self::ObjectAssignmentTarget(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for AssignmentTargetWithDefault<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for AssignmentTargetProperty<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::AssignmentTargetPropertyIdentifier(it) => GetSpan::span_in(it, rows),
            Self::AssignmentTargetPropertyProperty(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for AssignmentTargetPropertyIdentifier<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for AssignmentTargetPropertyProperty<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for SequenceExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        GetSpan::span(&self.span)
    }
    #[inline]
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        GetSpan::span_in(&self.span, rows)
    }
}

impl GetSpan for Super {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for AwaitExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ChainExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ChainElement<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::CallExpression(it) => GetSpan::span_in(it, rows),
            Self::TSNonNullExpression(it) => GetSpan::span_in(it, rows),
            Self::ComputedMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::StaticMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateFieldExpression(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for ParenthesizedExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for Statement<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::BlockStatement(it) => GetSpan::span_in(it, rows),
            Self::BreakStatement(it) => GetSpan::span_in(it, rows),
            Self::ContinueStatement(it) => GetSpan::span_in(it, rows),
            Self::DebuggerStatement(it) => GetSpan::span_in(it, rows),
            Self::DoWhileStatement(it) => GetSpan::span_in(it, rows),
            Self::EmptyStatement(it) => GetSpan::span_in(it, rows),
            Self::ExpressionStatement(it) => GetSpan::span_in(it, rows),
            Self::ForInStatement(it) => GetSpan::span_in(it, rows),
            Self::ForOfStatement(it) => GetSpan::span_in(it, rows),
            Self::ForStatement(it) => GetSpan::span_in(it, rows),
            Self::IfStatement(it) => GetSpan::span_in(it, rows),
            Self::LabeledStatement(it) => GetSpan::span_in(it, rows),
            Self::ReturnStatement(it) => GetSpan::span_in(it, rows),
            Self::SwitchStatement(it) => GetSpan::span_in(it, rows),
            Self::ThrowStatement(it) => GetSpan::span_in(it, rows),
            Self::TryStatement(it) => GetSpan::span_in(it, rows),
            Self::WhileStatement(it) => GetSpan::span_in(it, rows),
            Self::WithStatement(it) => GetSpan::span_in(it, rows),
            Self::VariableDeclaration(it) => GetSpan::span_in(it, rows),
            Self::FunctionDeclaration(it) => GetSpan::span_in(it, rows),
            Self::ClassDeclaration(it) => GetSpan::span_in(it, rows),
            Self::TSTypeAliasDeclaration(it) => GetSpan::span_in(it, rows),
            Self::TSInterfaceDeclaration(it) => GetSpan::span_in(it, rows),
            Self::TSEnumDeclaration(it) => GetSpan::span_in(it, rows),
            Self::TSExternalModuleDeclaration(it) => GetSpan::span_in(it, rows),
            Self::TSNamespaceDeclaration(it) => GetSpan::span_in(it, rows),
            Self::TSGlobalDeclaration(it) => GetSpan::span_in(it, rows),
            Self::TSImportEqualsDeclaration(it) => GetSpan::span_in(it, rows),
            Self::ImportDeclaration(it) => GetSpan::span_in(it, rows),
            Self::ExportAllDeclaration(it) => GetSpan::span_in(it, rows),
            Self::ExportDefaultDeclaration(it) => GetSpan::span_in(it, rows),
            Self::ExportDeclaration(it) => GetSpan::span_in(it, rows),
            Self::ExportNamedDeclaration(it) => GetSpan::span_in(it, rows),
            Self::ExportFromDeclaration(it) => GetSpan::span_in(it, rows),
            Self::TSExportAssignment(it) => GetSpan::span_in(it, rows),
            Self::TSNamespaceExportDeclaration(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for Directive<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for Hashbang<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for BlockStatement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for Declaration<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::VariableDeclaration(it) => GetSpan::span_in(it, rows),
            Self::FunctionDeclaration(it) => GetSpan::span_in(it, rows),
            Self::ClassDeclaration(it) => GetSpan::span_in(it, rows),
            Self::TSTypeAliasDeclaration(it) => GetSpan::span_in(it, rows),
            Self::TSInterfaceDeclaration(it) => GetSpan::span_in(it, rows),
            Self::TSEnumDeclaration(it) => GetSpan::span_in(it, rows),
            Self::TSExternalModuleDeclaration(it) => GetSpan::span_in(it, rows),
            Self::TSNamespaceDeclaration(it) => GetSpan::span_in(it, rows),
            Self::TSGlobalDeclaration(it) => GetSpan::span_in(it, rows),
            Self::TSImportEqualsDeclaration(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for VariableDeclaration<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for VariableDeclarator<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for EmptyStatement {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ExpressionStatement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for IfStatement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for DoWhileStatement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for WhileStatement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ForStatement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ForStatementInit<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::VariableDeclaration(it) => GetSpan::span_in(it, rows),
            Self::BooleanLiteral(it) => GetSpan::span_in(it, rows),
            Self::NullLiteral(it) => GetSpan::span_in(it, rows),
            Self::NumericLiteral(it) => GetSpan::span_in(it, rows),
            Self::BigIntLiteral(it) => GetSpan::span_in(it, rows),
            Self::RegExpLiteral(it) => GetSpan::span_in(it, rows),
            Self::StringLiteral(it) => GetSpan::span_in(it, rows),
            Self::TemplateLiteral(it) => GetSpan::span_in(it, rows),
            Self::Identifier(it) => GetSpan::span_in(it, rows),
            Self::Super(it) => GetSpan::span_in(it, rows),
            Self::ArrayExpression(it) => GetSpan::span_in(it, rows),
            Self::ArrowFunctionExpression(it) => GetSpan::span_in(it, rows),
            Self::AssignmentExpression(it) => GetSpan::span_in(it, rows),
            Self::AwaitExpression(it) => GetSpan::span_in(it, rows),
            Self::BinaryExpression(it) => GetSpan::span_in(it, rows),
            Self::CallExpression(it) => GetSpan::span_in(it, rows),
            Self::ChainExpression(it) => GetSpan::span_in(it, rows),
            Self::ClassExpression(it) => GetSpan::span_in(it, rows),
            Self::ConditionalExpression(it) => GetSpan::span_in(it, rows),
            Self::FunctionExpression(it) => GetSpan::span_in(it, rows),
            Self::ImportExpression(it) => GetSpan::span_in(it, rows),
            Self::LogicalExpression(it) => GetSpan::span_in(it, rows),
            Self::NewExpression(it) => GetSpan::span_in(it, rows),
            Self::ObjectExpression(it) => GetSpan::span_in(it, rows),
            Self::ParenthesizedExpression(it) => GetSpan::span_in(it, rows),
            Self::SequenceExpression(it) => GetSpan::span_in(it, rows),
            Self::TaggedTemplateExpression(it) => GetSpan::span_in(it, rows),
            Self::ThisExpression(it) => GetSpan::span_in(it, rows),
            Self::UnaryExpression(it) => GetSpan::span_in(it, rows),
            Self::UpdateExpression(it) => GetSpan::span_in(it, rows),
            Self::YieldExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateInExpression(it) => GetSpan::span_in(it, rows),
            Self::ImportMeta(it) => GetSpan::span_in(it, rows),
            Self::NewTarget(it) => GetSpan::span_in(it, rows),
            Self::JSXElement(it) => GetSpan::span_in(it, rows),
            Self::JSXFragment(it) => GetSpan::span_in(it, rows),
            Self::TSAsExpression(it) => GetSpan::span_in(it, rows),
            Self::TSSatisfiesExpression(it) => GetSpan::span_in(it, rows),
            Self::TSTypeAssertion(it) => GetSpan::span_in(it, rows),
            Self::TSNonNullExpression(it) => GetSpan::span_in(it, rows),
            Self::TSInstantiationExpression(it) => GetSpan::span_in(it, rows),
            Self::V8IntrinsicExpression(it) => GetSpan::span_in(it, rows),
            Self::ComputedMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::StaticMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateFieldExpression(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for ForInStatement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ForStatementLeft<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::VariableDeclaration(it) => GetSpan::span_in(it, rows),
            Self::AssignmentTargetIdentifier(it) => GetSpan::span_in(it, rows),
            Self::TSAsExpression(it) => GetSpan::span_in(it, rows),
            Self::TSSatisfiesExpression(it) => GetSpan::span_in(it, rows),
            Self::TSNonNullExpression(it) => GetSpan::span_in(it, rows),
            Self::TSTypeAssertion(it) => GetSpan::span_in(it, rows),
            Self::ComputedMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::StaticMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateFieldExpression(it) => GetSpan::span_in(it, rows),
            Self::ArrayAssignmentTarget(it) => GetSpan::span_in(it, rows),
            Self::ObjectAssignmentTarget(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for ForOfStatement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ContinueStatement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for BreakStatement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ReturnStatement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for WithStatement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for SwitchStatement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for SwitchCase<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for LabeledStatement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ThrowStatement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TryStatement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for CatchClause<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for CatchParameter<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for DebuggerStatement {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for BindingPattern<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::BindingIdentifier(it) => GetSpan::span_in(it, rows),
            Self::ObjectPattern(it) => GetSpan::span_in(it, rows),
            Self::ArrayPattern(it) => GetSpan::span_in(it, rows),
            Self::AssignmentPattern(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for AssignmentPattern<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ObjectPattern<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for BindingProperty<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ArrayPattern<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ArrayPatternElement<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::Elision(it) => GetSpan::span_in(it, rows),
            Self::BindingIdentifier(it) => GetSpan::span_in(it, rows),
            Self::ObjectPattern(it) => GetSpan::span_in(it, rows),
            Self::ArrayPattern(it) => GetSpan::span_in(it, rows),
            Self::AssignmentPattern(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for BindingRestElement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for Function<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for FormalParameters<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for FormalParameter<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for FormalParameterRest<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for FunctionBody<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ArrowFunctionBody<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::FunctionBody(it) => GetSpan::span_in(it, rows),
            Self::BooleanLiteral(it) => GetSpan::span_in(it, rows),
            Self::NullLiteral(it) => GetSpan::span_in(it, rows),
            Self::NumericLiteral(it) => GetSpan::span_in(it, rows),
            Self::BigIntLiteral(it) => GetSpan::span_in(it, rows),
            Self::RegExpLiteral(it) => GetSpan::span_in(it, rows),
            Self::StringLiteral(it) => GetSpan::span_in(it, rows),
            Self::TemplateLiteral(it) => GetSpan::span_in(it, rows),
            Self::Identifier(it) => GetSpan::span_in(it, rows),
            Self::Super(it) => GetSpan::span_in(it, rows),
            Self::ArrayExpression(it) => GetSpan::span_in(it, rows),
            Self::ArrowFunctionExpression(it) => GetSpan::span_in(it, rows),
            Self::AssignmentExpression(it) => GetSpan::span_in(it, rows),
            Self::AwaitExpression(it) => GetSpan::span_in(it, rows),
            Self::BinaryExpression(it) => GetSpan::span_in(it, rows),
            Self::CallExpression(it) => GetSpan::span_in(it, rows),
            Self::ChainExpression(it) => GetSpan::span_in(it, rows),
            Self::ClassExpression(it) => GetSpan::span_in(it, rows),
            Self::ConditionalExpression(it) => GetSpan::span_in(it, rows),
            Self::FunctionExpression(it) => GetSpan::span_in(it, rows),
            Self::ImportExpression(it) => GetSpan::span_in(it, rows),
            Self::LogicalExpression(it) => GetSpan::span_in(it, rows),
            Self::NewExpression(it) => GetSpan::span_in(it, rows),
            Self::ObjectExpression(it) => GetSpan::span_in(it, rows),
            Self::ParenthesizedExpression(it) => GetSpan::span_in(it, rows),
            Self::SequenceExpression(it) => GetSpan::span_in(it, rows),
            Self::TaggedTemplateExpression(it) => GetSpan::span_in(it, rows),
            Self::ThisExpression(it) => GetSpan::span_in(it, rows),
            Self::UnaryExpression(it) => GetSpan::span_in(it, rows),
            Self::UpdateExpression(it) => GetSpan::span_in(it, rows),
            Self::YieldExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateInExpression(it) => GetSpan::span_in(it, rows),
            Self::ImportMeta(it) => GetSpan::span_in(it, rows),
            Self::NewTarget(it) => GetSpan::span_in(it, rows),
            Self::JSXElement(it) => GetSpan::span_in(it, rows),
            Self::JSXFragment(it) => GetSpan::span_in(it, rows),
            Self::TSAsExpression(it) => GetSpan::span_in(it, rows),
            Self::TSSatisfiesExpression(it) => GetSpan::span_in(it, rows),
            Self::TSTypeAssertion(it) => GetSpan::span_in(it, rows),
            Self::TSNonNullExpression(it) => GetSpan::span_in(it, rows),
            Self::TSInstantiationExpression(it) => GetSpan::span_in(it, rows),
            Self::V8IntrinsicExpression(it) => GetSpan::span_in(it, rows),
            Self::ComputedMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::StaticMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateFieldExpression(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for ArrowFunctionExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for YieldExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for Class<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ClassBody<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ClassElement<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::StaticBlock(it) => GetSpan::span_in(it, rows),
            Self::MethodDefinition(it) => GetSpan::span_in(it, rows),
            Self::PropertyDefinition(it) => GetSpan::span_in(it, rows),
            Self::AccessorProperty(it) => GetSpan::span_in(it, rows),
            Self::TSIndexSignature(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for MethodDefinition<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for PropertyDefinition<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for PrivateIdentifier<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for StaticBlock<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ModuleDeclaration<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::ImportDeclaration(it) => GetSpan::span_in(it, rows),
            Self::ExportAllDeclaration(it) => GetSpan::span_in(it, rows),
            Self::ExportDefaultDeclaration(it) => GetSpan::span_in(it, rows),
            Self::ExportDeclaration(it) => GetSpan::span_in(it, rows),
            Self::ExportNamedDeclaration(it) => GetSpan::span_in(it, rows),
            Self::ExportFromDeclaration(it) => GetSpan::span_in(it, rows),
            Self::TSExportAssignment(it) => GetSpan::span_in(it, rows),
            Self::TSNamespaceExportDeclaration(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for AccessorProperty<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ImportExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ImportDeclaration<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ImportDeclarationSpecifier<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::ImportSpecifier(it) => GetSpan::span_in(it, rows),
            Self::ImportDefaultSpecifier(it) => GetSpan::span_in(it, rows),
            Self::ImportNamespaceSpecifier(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for ImportSpecifier<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ImportDefaultSpecifier<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ImportNamespaceSpecifier<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for WithClause<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ImportAttribute<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ImportAttributeKey<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::Identifier(it) => GetSpan::span_in(it, rows),
            Self::StringLiteral(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for ExportDeclaration<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ExportNamedDeclaration<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ExportFromDeclaration<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ExportDefaultDeclaration<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ExportAllDeclaration<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ExportSpecifier<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for ExportDefaultDeclarationKind<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::FunctionDeclaration(it) => GetSpan::span_in(it, rows),
            Self::ClassDeclaration(it) => GetSpan::span_in(it, rows),
            Self::TSInterfaceDeclaration(it) => GetSpan::span_in(it, rows),
            Self::BooleanLiteral(it) => GetSpan::span_in(it, rows),
            Self::NullLiteral(it) => GetSpan::span_in(it, rows),
            Self::NumericLiteral(it) => GetSpan::span_in(it, rows),
            Self::BigIntLiteral(it) => GetSpan::span_in(it, rows),
            Self::RegExpLiteral(it) => GetSpan::span_in(it, rows),
            Self::StringLiteral(it) => GetSpan::span_in(it, rows),
            Self::TemplateLiteral(it) => GetSpan::span_in(it, rows),
            Self::Identifier(it) => GetSpan::span_in(it, rows),
            Self::Super(it) => GetSpan::span_in(it, rows),
            Self::ArrayExpression(it) => GetSpan::span_in(it, rows),
            Self::ArrowFunctionExpression(it) => GetSpan::span_in(it, rows),
            Self::AssignmentExpression(it) => GetSpan::span_in(it, rows),
            Self::AwaitExpression(it) => GetSpan::span_in(it, rows),
            Self::BinaryExpression(it) => GetSpan::span_in(it, rows),
            Self::CallExpression(it) => GetSpan::span_in(it, rows),
            Self::ChainExpression(it) => GetSpan::span_in(it, rows),
            Self::ClassExpression(it) => GetSpan::span_in(it, rows),
            Self::ConditionalExpression(it) => GetSpan::span_in(it, rows),
            Self::FunctionExpression(it) => GetSpan::span_in(it, rows),
            Self::ImportExpression(it) => GetSpan::span_in(it, rows),
            Self::LogicalExpression(it) => GetSpan::span_in(it, rows),
            Self::NewExpression(it) => GetSpan::span_in(it, rows),
            Self::ObjectExpression(it) => GetSpan::span_in(it, rows),
            Self::ParenthesizedExpression(it) => GetSpan::span_in(it, rows),
            Self::SequenceExpression(it) => GetSpan::span_in(it, rows),
            Self::TaggedTemplateExpression(it) => GetSpan::span_in(it, rows),
            Self::ThisExpression(it) => GetSpan::span_in(it, rows),
            Self::UnaryExpression(it) => GetSpan::span_in(it, rows),
            Self::UpdateExpression(it) => GetSpan::span_in(it, rows),
            Self::YieldExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateInExpression(it) => GetSpan::span_in(it, rows),
            Self::ImportMeta(it) => GetSpan::span_in(it, rows),
            Self::NewTarget(it) => GetSpan::span_in(it, rows),
            Self::JSXElement(it) => GetSpan::span_in(it, rows),
            Self::JSXFragment(it) => GetSpan::span_in(it, rows),
            Self::TSAsExpression(it) => GetSpan::span_in(it, rows),
            Self::TSSatisfiesExpression(it) => GetSpan::span_in(it, rows),
            Self::TSTypeAssertion(it) => GetSpan::span_in(it, rows),
            Self::TSNonNullExpression(it) => GetSpan::span_in(it, rows),
            Self::TSInstantiationExpression(it) => GetSpan::span_in(it, rows),
            Self::V8IntrinsicExpression(it) => GetSpan::span_in(it, rows),
            Self::ComputedMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::StaticMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateFieldExpression(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for ModuleExportName<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::IdentifierName(it) => GetSpan::span_in(it, rows),
            Self::IdentifierReference(it) => GetSpan::span_in(it, rows),
            Self::StringLiteral(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for V8IntrinsicExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for BooleanLiteral {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for NullLiteral {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for NumericLiteral<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for StringLiteral<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for BigIntLiteral<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for RegExpLiteral<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for JSXElement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for JSXOpeningElement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for JSXClosingElement<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for JSXFragment<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for JSXOpeningFragment {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for JSXClosingFragment {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for JSXElementName<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::Identifier(it) => GetSpan::span_in(it, rows),
            Self::IdentifierReference(it) => GetSpan::span_in(it, rows),
            Self::NamespacedName(it) => GetSpan::span_in(it, rows),
            Self::MemberExpression(it) => GetSpan::span_in(it, rows),
            Self::ThisExpression(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for JSXNamespacedName<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for JSXMemberExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for JSXMemberExpressionObject<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::IdentifierReference(it) => GetSpan::span_in(it, rows),
            Self::MemberExpression(it) => GetSpan::span_in(it, rows),
            Self::ThisExpression(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for JSXExpressionContainer<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for JSXExpression<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::EmptyExpression(it) => GetSpan::span_in(it, rows),
            Self::BooleanLiteral(it) => GetSpan::span_in(it, rows),
            Self::NullLiteral(it) => GetSpan::span_in(it, rows),
            Self::NumericLiteral(it) => GetSpan::span_in(it, rows),
            Self::BigIntLiteral(it) => GetSpan::span_in(it, rows),
            Self::RegExpLiteral(it) => GetSpan::span_in(it, rows),
            Self::StringLiteral(it) => GetSpan::span_in(it, rows),
            Self::TemplateLiteral(it) => GetSpan::span_in(it, rows),
            Self::Identifier(it) => GetSpan::span_in(it, rows),
            Self::Super(it) => GetSpan::span_in(it, rows),
            Self::ArrayExpression(it) => GetSpan::span_in(it, rows),
            Self::ArrowFunctionExpression(it) => GetSpan::span_in(it, rows),
            Self::AssignmentExpression(it) => GetSpan::span_in(it, rows),
            Self::AwaitExpression(it) => GetSpan::span_in(it, rows),
            Self::BinaryExpression(it) => GetSpan::span_in(it, rows),
            Self::CallExpression(it) => GetSpan::span_in(it, rows),
            Self::ChainExpression(it) => GetSpan::span_in(it, rows),
            Self::ClassExpression(it) => GetSpan::span_in(it, rows),
            Self::ConditionalExpression(it) => GetSpan::span_in(it, rows),
            Self::FunctionExpression(it) => GetSpan::span_in(it, rows),
            Self::ImportExpression(it) => GetSpan::span_in(it, rows),
            Self::LogicalExpression(it) => GetSpan::span_in(it, rows),
            Self::NewExpression(it) => GetSpan::span_in(it, rows),
            Self::ObjectExpression(it) => GetSpan::span_in(it, rows),
            Self::ParenthesizedExpression(it) => GetSpan::span_in(it, rows),
            Self::SequenceExpression(it) => GetSpan::span_in(it, rows),
            Self::TaggedTemplateExpression(it) => GetSpan::span_in(it, rows),
            Self::ThisExpression(it) => GetSpan::span_in(it, rows),
            Self::UnaryExpression(it) => GetSpan::span_in(it, rows),
            Self::UpdateExpression(it) => GetSpan::span_in(it, rows),
            Self::YieldExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateInExpression(it) => GetSpan::span_in(it, rows),
            Self::ImportMeta(it) => GetSpan::span_in(it, rows),
            Self::NewTarget(it) => GetSpan::span_in(it, rows),
            Self::JSXElement(it) => GetSpan::span_in(it, rows),
            Self::JSXFragment(it) => GetSpan::span_in(it, rows),
            Self::TSAsExpression(it) => GetSpan::span_in(it, rows),
            Self::TSSatisfiesExpression(it) => GetSpan::span_in(it, rows),
            Self::TSTypeAssertion(it) => GetSpan::span_in(it, rows),
            Self::TSNonNullExpression(it) => GetSpan::span_in(it, rows),
            Self::TSInstantiationExpression(it) => GetSpan::span_in(it, rows),
            Self::V8IntrinsicExpression(it) => GetSpan::span_in(it, rows),
            Self::ComputedMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::StaticMemberExpression(it) => GetSpan::span_in(it, rows),
            Self::PrivateFieldExpression(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for JSXEmptyExpression {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for JSXAttributeItem<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::Attribute(it) => GetSpan::span_in(it, rows),
            Self::SpreadAttribute(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for JSXAttribute<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for JSXSpreadAttribute<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for JSXAttributeName<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::Identifier(it) => GetSpan::span_in(it, rows),
            Self::NamespacedName(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for JSXAttributeValue<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::StringLiteral(it) => GetSpan::span_in(it, rows),
            Self::ExpressionContainer(it) => GetSpan::span_in(it, rows),
            Self::Element(it) => GetSpan::span_in(it, rows),
            Self::Fragment(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for JSXIdentifier<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for JSXChild<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::Text(it) => GetSpan::span_in(it, rows),
            Self::Element(it) => GetSpan::span_in(it, rows),
            Self::Fragment(it) => GetSpan::span_in(it, rows),
            Self::ExpressionContainer(it) => GetSpan::span_in(it, rows),
            Self::Spread(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for JSXSpreadChild<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for JSXText<'_> {
    #[inline]
    fn span(&self) -> Span {
        GetSpan::span(&self.span)
    }
    #[inline]
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        GetSpan::span_in(&self.span, rows)
    }
}

impl GetSpan for TSThisParameter<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSEnumDeclaration<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSEnumBody<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSEnumMember<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSEnumMemberName<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::Identifier(it) => GetSpan::span_in(it, rows),
            Self::String(it) => GetSpan::span_in(it, rows),
            Self::ComputedString(it) => GetSpan::span_in(it, rows),
            Self::ComputedTemplateString(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for TSTypeAnnotation<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSLiteralType<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSLiteral<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::BooleanLiteral(it) => GetSpan::span_in(it, rows),
            Self::NumericLiteral(it) => GetSpan::span_in(it, rows),
            Self::BigIntLiteral(it) => GetSpan::span_in(it, rows),
            Self::StringLiteral(it) => GetSpan::span_in(it, rows),
            Self::TemplateLiteral(it) => GetSpan::span_in(it, rows),
            Self::UnaryExpression(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for TSType<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::TSAnyKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSBigIntKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSBooleanKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSIntrinsicKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSNeverKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSNullKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSNumberKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSObjectKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSStringKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSSymbolKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSUndefinedKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSUnknownKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSVoidKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSArrayType(it) => GetSpan::span_in(it, rows),
            Self::TSConditionalType(it) => GetSpan::span_in(it, rows),
            Self::TSConstructorType(it) => GetSpan::span_in(it, rows),
            Self::TSFunctionType(it) => GetSpan::span_in(it, rows),
            Self::TSImportType(it) => GetSpan::span_in(it, rows),
            Self::TSIndexedAccessType(it) => GetSpan::span_in(it, rows),
            Self::TSInferType(it) => GetSpan::span_in(it, rows),
            Self::TSIntersectionType(it) => GetSpan::span_in(it, rows),
            Self::TSLiteralType(it) => GetSpan::span_in(it, rows),
            Self::TSMappedType(it) => GetSpan::span_in(it, rows),
            Self::TSNamedTupleMember(it) => GetSpan::span_in(it, rows),
            Self::TSTemplateLiteralType(it) => GetSpan::span_in(it, rows),
            Self::TSThisType(it) => GetSpan::span_in(it, rows),
            Self::TSTupleType(it) => GetSpan::span_in(it, rows),
            Self::TSTypeLiteral(it) => GetSpan::span_in(it, rows),
            Self::TSTypeOperatorType(it) => GetSpan::span_in(it, rows),
            Self::TSTypePredicate(it) => GetSpan::span_in(it, rows),
            Self::TSTypeQuery(it) => GetSpan::span_in(it, rows),
            Self::TSTypeReference(it) => GetSpan::span_in(it, rows),
            Self::TSUnionType(it) => GetSpan::span_in(it, rows),
            Self::TSParenthesizedType(it) => GetSpan::span_in(it, rows),
            Self::JSDocNullableType(it) => GetSpan::span_in(it, rows),
            Self::JSDocNonNullableType(it) => GetSpan::span_in(it, rows),
            Self::JSDocUnknownType(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for TSConditionalType<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSUnionType<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSIntersectionType<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSParenthesizedType<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSTypeOperator<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSArrayType<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSIndexedAccessType<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSTupleType<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSNamedTupleMember<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSOptionalType<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSRestType<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSTupleElement<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::TSOptionalType(it) => GetSpan::span_in(it, rows),
            Self::TSRestType(it) => GetSpan::span_in(it, rows),
            Self::TSAnyKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSBigIntKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSBooleanKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSIntrinsicKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSNeverKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSNullKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSNumberKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSObjectKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSStringKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSSymbolKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSUndefinedKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSUnknownKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSVoidKeyword(it) => GetSpan::span_in(it, rows),
            Self::TSArrayType(it) => GetSpan::span_in(it, rows),
            Self::TSConditionalType(it) => GetSpan::span_in(it, rows),
            Self::TSConstructorType(it) => GetSpan::span_in(it, rows),
            Self::TSFunctionType(it) => GetSpan::span_in(it, rows),
            Self::TSImportType(it) => GetSpan::span_in(it, rows),
            Self::TSIndexedAccessType(it) => GetSpan::span_in(it, rows),
            Self::TSInferType(it) => GetSpan::span_in(it, rows),
            Self::TSIntersectionType(it) => GetSpan::span_in(it, rows),
            Self::TSLiteralType(it) => GetSpan::span_in(it, rows),
            Self::TSMappedType(it) => GetSpan::span_in(it, rows),
            Self::TSNamedTupleMember(it) => GetSpan::span_in(it, rows),
            Self::TSTemplateLiteralType(it) => GetSpan::span_in(it, rows),
            Self::TSThisType(it) => GetSpan::span_in(it, rows),
            Self::TSTupleType(it) => GetSpan::span_in(it, rows),
            Self::TSTypeLiteral(it) => GetSpan::span_in(it, rows),
            Self::TSTypeOperatorType(it) => GetSpan::span_in(it, rows),
            Self::TSTypePredicate(it) => GetSpan::span_in(it, rows),
            Self::TSTypeQuery(it) => GetSpan::span_in(it, rows),
            Self::TSTypeReference(it) => GetSpan::span_in(it, rows),
            Self::TSUnionType(it) => GetSpan::span_in(it, rows),
            Self::TSParenthesizedType(it) => GetSpan::span_in(it, rows),
            Self::JSDocNullableType(it) => GetSpan::span_in(it, rows),
            Self::JSDocNonNullableType(it) => GetSpan::span_in(it, rows),
            Self::JSDocUnknownType(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for TSAnyKeyword {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSStringKeyword {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSBooleanKeyword {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSNumberKeyword {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSNeverKeyword {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSIntrinsicKeyword {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSUnknownKeyword {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSNullKeyword {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSUndefinedKeyword {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSVoidKeyword {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSSymbolKeyword {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSThisType {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSObjectKeyword {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSBigIntKeyword {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSTypeReference<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSTypeName<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::IdentifierReference(it) => GetSpan::span_in(it, rows),
            Self::QualifiedName(it) => GetSpan::span_in(it, rows),
            Self::ThisExpression(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for TSQualifiedName<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSTypeParameterInstantiation<'_> {
    #[inline]
    fn span(&self) -> Span {
        GetSpan::span(&self.span)
    }
    #[inline]
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        GetSpan::span_in(&self.span, rows)
    }
}

impl GetSpan for TSTypeParameter<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSTypeParameterDeclaration<'_> {
    #[inline]
    fn span(&self) -> Span {
        GetSpan::span(&self.span)
    }
    #[inline]
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        GetSpan::span_in(&self.span, rows)
    }
}

impl GetSpan for TSTypeAliasDeclaration<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSClassImplements<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSInterfaceDeclaration<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSInterfaceBody<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSPropertySignature<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSSignature<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::TSIndexSignature(it) => GetSpan::span_in(it, rows),
            Self::TSPropertySignature(it) => GetSpan::span_in(it, rows),
            Self::TSCallSignatureDeclaration(it) => GetSpan::span_in(it, rows),
            Self::TSConstructSignatureDeclaration(it) => GetSpan::span_in(it, rows),
            Self::TSMethodSignature(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for TSIndexSignature<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSCallSignatureDeclaration<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSMethodSignature<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSConstructSignatureDeclaration<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSIndexSignatureName<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSInterfaceHeritage<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSTypePredicate<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSTypePredicateName<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::Identifier(it) => GetSpan::span_in(it, rows),
            Self::This(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for TSExternalModuleDeclaration<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSNamespaceDeclaration<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSNamespaceDeclarationBody<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::TSNamespaceDeclaration(it) => GetSpan::span_in(it, rows),
            Self::TSModuleBlock(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for TSGlobalDeclaration<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSModuleBlock<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSTypeLiteral<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSInferType<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSTypeQuery<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSTypeQueryExprName<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::TSImportType(it) => GetSpan::span_in(it, rows),
            Self::IdentifierReference(it) => GetSpan::span_in(it, rows),
            Self::QualifiedName(it) => GetSpan::span_in(it, rows),
            Self::ThisExpression(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for TSImportType<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSImportTypeQualifier<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::Identifier(it) => GetSpan::span_in(it, rows),
            Self::QualifiedName(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for TSImportTypeQualifiedName<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSFunctionType<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSConstructorType<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSMappedType<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSTemplateLiteralType<'_> {
    #[inline]
    fn span(&self) -> Span {
        GetSpan::span(&self.span)
    }
    #[inline]
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        GetSpan::span_in(&self.span, rows)
    }
}

impl GetSpan for TSAsExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSSatisfiesExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSTypeAssertion<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSImportEqualsDeclaration<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSModuleReference<'_> {
    fn span(&self) -> Span {
        self.span_in(oxc_allocator::RowContext::default())
    }
    fn span_in(&self, rows: oxc_allocator::RowContext<'_>) -> Span {
        match self {
            Self::ExternalModuleReference(it) => GetSpan::span_in(it, rows),
            Self::IdentifierReference(it) => GetSpan::span_in(it, rows),
            Self::QualifiedName(it) => GetSpan::span_in(it, rows),
        }
    }
}

impl GetSpan for TSExternalModuleReference<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSNonNullExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for Decorator<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSExportAssignment<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSNamespaceExportDeclaration<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for TSInstantiationExpression<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for JSDocNullableType<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for JSDocNonNullableType<'_> {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for JSDocUnknownType {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}

impl GetSpan for Comment {
    #[inline]
    fn span(&self) -> Span {
        self.span
    }
}
