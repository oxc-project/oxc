// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/derives/get_node_id.rs`.

use oxc_syntax::{GetNodeId, node::NodeId};

use crate::ast::js::*;
use crate::ast::jsx::*;
use crate::ast::literal::*;
use crate::ast::ts::*;

impl GetNodeId for Program<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for Expression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::BooleanLiteral(row) => rows.read(row).node_id(),
            Self::NullLiteral(row) => rows.read(row).node_id(),
            Self::NumericLiteral(row) => rows.read(row).node_id(),
            Self::BigIntLiteral(row) => rows.read(row).node_id(),
            Self::RegExpLiteral(row) => rows.read(row).node_id(),
            Self::StringLiteral(row) => rows.read(row).node_id(),
            Self::TemplateLiteral(row) => rows.read(row).node_id(),
            Self::Identifier(row) => rows.read(row).node_id(),
            Self::Super(row) => rows.read(row).node_id(),
            Self::ArrayExpression(row) => rows.read(row).node_id(),
            Self::ArrowFunctionExpression(row) => rows.read(row).node_id(),
            Self::AssignmentExpression(row) => rows.read(row).node_id(),
            Self::AwaitExpression(row) => rows.read(row).node_id(),
            Self::BinaryExpression(row) => rows.read(row).node_id(),
            Self::CallExpression(row) => rows.read(row).node_id(),
            Self::ChainExpression(row) => rows.read(row).node_id(),
            Self::ClassExpression(row) => rows.read(row).node_id(),
            Self::ConditionalExpression(row) => rows.read(row).node_id(),
            Self::FunctionExpression(row) => rows.read(row).node_id(),
            Self::ImportExpression(row) => rows.read(row).node_id(),
            Self::LogicalExpression(row) => rows.read(row).node_id(),
            Self::NewExpression(row) => rows.read(row).node_id(),
            Self::ObjectExpression(row) => rows.read(row).node_id(),
            Self::ParenthesizedExpression(row) => rows.read(row).node_id(),
            Self::SequenceExpression(row) => rows.read(row).node_id(),
            Self::TaggedTemplateExpression(row) => rows.read(row).node_id(),
            Self::ThisExpression(row) => rows.read(row).node_id(),
            Self::UnaryExpression(row) => rows.read(row).node_id(),
            Self::UpdateExpression(row) => rows.read(row).node_id(),
            Self::YieldExpression(row) => rows.read(row).node_id(),
            Self::PrivateInExpression(row) => rows.read(row).node_id(),
            Self::ImportMeta(row) => rows.read(row).node_id(),
            Self::NewTarget(row) => rows.read(row).node_id(),
            Self::JSXElement(row) => rows.read(row).node_id(),
            Self::JSXFragment(row) => rows.read(row).node_id(),
            Self::TSAsExpression(row) => rows.read(row).node_id(),
            Self::TSSatisfiesExpression(row) => rows.read(row).node_id(),
            Self::TSTypeAssertion(row) => rows.read(row).node_id(),
            Self::TSNonNullExpression(row) => rows.read(row).node_id(),
            Self::TSInstantiationExpression(row) => rows.read(row).node_id(),
            Self::V8IntrinsicExpression(row) => rows.read(row).node_id(),
            Self::ComputedMemberExpression(row) => rows.read(row).node_id(),
            Self::StaticMemberExpression(row) => rows.read(row).node_id(),
            Self::PrivateFieldExpression(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for IdentifierName<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for IdentifierReference<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for BindingIdentifier<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for LabelIdentifier<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ThisExpression {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ArrayExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ArrayExpressionElement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::SpreadElement(row) => rows.read(row).node_id(),
            Self::Elision(row) => rows.read(row).node_id(),
            Self::BooleanLiteral(row) => rows.read(row).node_id(),
            Self::NullLiteral(row) => rows.read(row).node_id(),
            Self::NumericLiteral(row) => rows.read(row).node_id(),
            Self::BigIntLiteral(row) => rows.read(row).node_id(),
            Self::RegExpLiteral(row) => rows.read(row).node_id(),
            Self::StringLiteral(row) => rows.read(row).node_id(),
            Self::TemplateLiteral(row) => rows.read(row).node_id(),
            Self::Identifier(row) => rows.read(row).node_id(),
            Self::Super(row) => rows.read(row).node_id(),
            Self::ArrayExpression(row) => rows.read(row).node_id(),
            Self::ArrowFunctionExpression(row) => rows.read(row).node_id(),
            Self::AssignmentExpression(row) => rows.read(row).node_id(),
            Self::AwaitExpression(row) => rows.read(row).node_id(),
            Self::BinaryExpression(row) => rows.read(row).node_id(),
            Self::CallExpression(row) => rows.read(row).node_id(),
            Self::ChainExpression(row) => rows.read(row).node_id(),
            Self::ClassExpression(row) => rows.read(row).node_id(),
            Self::ConditionalExpression(row) => rows.read(row).node_id(),
            Self::FunctionExpression(row) => rows.read(row).node_id(),
            Self::ImportExpression(row) => rows.read(row).node_id(),
            Self::LogicalExpression(row) => rows.read(row).node_id(),
            Self::NewExpression(row) => rows.read(row).node_id(),
            Self::ObjectExpression(row) => rows.read(row).node_id(),
            Self::ParenthesizedExpression(row) => rows.read(row).node_id(),
            Self::SequenceExpression(row) => rows.read(row).node_id(),
            Self::TaggedTemplateExpression(row) => rows.read(row).node_id(),
            Self::ThisExpression(row) => rows.read(row).node_id(),
            Self::UnaryExpression(row) => rows.read(row).node_id(),
            Self::UpdateExpression(row) => rows.read(row).node_id(),
            Self::YieldExpression(row) => rows.read(row).node_id(),
            Self::PrivateInExpression(row) => rows.read(row).node_id(),
            Self::ImportMeta(row) => rows.read(row).node_id(),
            Self::NewTarget(row) => rows.read(row).node_id(),
            Self::JSXElement(row) => rows.read(row).node_id(),
            Self::JSXFragment(row) => rows.read(row).node_id(),
            Self::TSAsExpression(row) => rows.read(row).node_id(),
            Self::TSSatisfiesExpression(row) => rows.read(row).node_id(),
            Self::TSTypeAssertion(row) => rows.read(row).node_id(),
            Self::TSNonNullExpression(row) => rows.read(row).node_id(),
            Self::TSInstantiationExpression(row) => rows.read(row).node_id(),
            Self::V8IntrinsicExpression(row) => rows.read(row).node_id(),
            Self::ComputedMemberExpression(row) => rows.read(row).node_id(),
            Self::StaticMemberExpression(row) => rows.read(row).node_id(),
            Self::PrivateFieldExpression(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for Elision {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ObjectExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ObjectPropertyKind<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::ObjectProperty(row) => rows.read(row).node_id(),
            Self::MethodProperty(row) => rows.read(row).node_id(),
            Self::SpreadProperty(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for ObjectProperty<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ObjectMethodProperty<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for PropertyKey<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::StaticIdentifier(row) => rows.read(row).node_id(),
            Self::StaticStringLiteral(row) => rows.read(row).node_id(),
            Self::StaticNumericLiteral(row) => rows.read(row).node_id(),
            Self::StaticBigIntLiteral(row) => rows.read(row).node_id(),
            Self::PrivateIdentifier(row) => rows.read(row).node_id(),
            Self::BooleanLiteral(row) => rows.read(row).node_id(),
            Self::NullLiteral(row) => rows.read(row).node_id(),
            Self::NumericLiteral(row) => rows.read(row).node_id(),
            Self::BigIntLiteral(row) => rows.read(row).node_id(),
            Self::RegExpLiteral(row) => rows.read(row).node_id(),
            Self::StringLiteral(row) => rows.read(row).node_id(),
            Self::TemplateLiteral(row) => rows.read(row).node_id(),
            Self::Identifier(row) => rows.read(row).node_id(),
            Self::Super(row) => rows.read(row).node_id(),
            Self::ArrayExpression(row) => rows.read(row).node_id(),
            Self::ArrowFunctionExpression(row) => rows.read(row).node_id(),
            Self::AssignmentExpression(row) => rows.read(row).node_id(),
            Self::AwaitExpression(row) => rows.read(row).node_id(),
            Self::BinaryExpression(row) => rows.read(row).node_id(),
            Self::CallExpression(row) => rows.read(row).node_id(),
            Self::ChainExpression(row) => rows.read(row).node_id(),
            Self::ClassExpression(row) => rows.read(row).node_id(),
            Self::ConditionalExpression(row) => rows.read(row).node_id(),
            Self::FunctionExpression(row) => rows.read(row).node_id(),
            Self::ImportExpression(row) => rows.read(row).node_id(),
            Self::LogicalExpression(row) => rows.read(row).node_id(),
            Self::NewExpression(row) => rows.read(row).node_id(),
            Self::ObjectExpression(row) => rows.read(row).node_id(),
            Self::ParenthesizedExpression(row) => rows.read(row).node_id(),
            Self::SequenceExpression(row) => rows.read(row).node_id(),
            Self::TaggedTemplateExpression(row) => rows.read(row).node_id(),
            Self::ThisExpression(row) => rows.read(row).node_id(),
            Self::UnaryExpression(row) => rows.read(row).node_id(),
            Self::UpdateExpression(row) => rows.read(row).node_id(),
            Self::YieldExpression(row) => rows.read(row).node_id(),
            Self::PrivateInExpression(row) => rows.read(row).node_id(),
            Self::ImportMeta(row) => rows.read(row).node_id(),
            Self::NewTarget(row) => rows.read(row).node_id(),
            Self::JSXElement(row) => rows.read(row).node_id(),
            Self::JSXFragment(row) => rows.read(row).node_id(),
            Self::TSAsExpression(row) => rows.read(row).node_id(),
            Self::TSSatisfiesExpression(row) => rows.read(row).node_id(),
            Self::TSTypeAssertion(row) => rows.read(row).node_id(),
            Self::TSNonNullExpression(row) => rows.read(row).node_id(),
            Self::TSInstantiationExpression(row) => rows.read(row).node_id(),
            Self::V8IntrinsicExpression(row) => rows.read(row).node_id(),
            Self::ComputedMemberExpression(row) => rows.read(row).node_id(),
            Self::StaticMemberExpression(row) => rows.read(row).node_id(),
            Self::PrivateFieldExpression(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for TemplateLiteral<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TaggedTemplateExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TemplateElement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for MemberExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::ComputedMemberExpression(row) => rows.read(row).node_id(),
            Self::StaticMemberExpression(row) => rows.read(row).node_id(),
            Self::PrivateFieldExpression(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for ComputedMemberExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for StaticMemberExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for PrivateFieldExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for CallExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for NewExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ImportMeta {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for NewTarget {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for SpreadElement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for Argument<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::SpreadElement(row) => rows.read(row).node_id(),
            Self::BooleanLiteral(row) => rows.read(row).node_id(),
            Self::NullLiteral(row) => rows.read(row).node_id(),
            Self::NumericLiteral(row) => rows.read(row).node_id(),
            Self::BigIntLiteral(row) => rows.read(row).node_id(),
            Self::RegExpLiteral(row) => rows.read(row).node_id(),
            Self::StringLiteral(row) => rows.read(row).node_id(),
            Self::TemplateLiteral(row) => rows.read(row).node_id(),
            Self::Identifier(row) => rows.read(row).node_id(),
            Self::Super(row) => rows.read(row).node_id(),
            Self::ArrayExpression(row) => rows.read(row).node_id(),
            Self::ArrowFunctionExpression(row) => rows.read(row).node_id(),
            Self::AssignmentExpression(row) => rows.read(row).node_id(),
            Self::AwaitExpression(row) => rows.read(row).node_id(),
            Self::BinaryExpression(row) => rows.read(row).node_id(),
            Self::CallExpression(row) => rows.read(row).node_id(),
            Self::ChainExpression(row) => rows.read(row).node_id(),
            Self::ClassExpression(row) => rows.read(row).node_id(),
            Self::ConditionalExpression(row) => rows.read(row).node_id(),
            Self::FunctionExpression(row) => rows.read(row).node_id(),
            Self::ImportExpression(row) => rows.read(row).node_id(),
            Self::LogicalExpression(row) => rows.read(row).node_id(),
            Self::NewExpression(row) => rows.read(row).node_id(),
            Self::ObjectExpression(row) => rows.read(row).node_id(),
            Self::ParenthesizedExpression(row) => rows.read(row).node_id(),
            Self::SequenceExpression(row) => rows.read(row).node_id(),
            Self::TaggedTemplateExpression(row) => rows.read(row).node_id(),
            Self::ThisExpression(row) => rows.read(row).node_id(),
            Self::UnaryExpression(row) => rows.read(row).node_id(),
            Self::UpdateExpression(row) => rows.read(row).node_id(),
            Self::YieldExpression(row) => rows.read(row).node_id(),
            Self::PrivateInExpression(row) => rows.read(row).node_id(),
            Self::ImportMeta(row) => rows.read(row).node_id(),
            Self::NewTarget(row) => rows.read(row).node_id(),
            Self::JSXElement(row) => rows.read(row).node_id(),
            Self::JSXFragment(row) => rows.read(row).node_id(),
            Self::TSAsExpression(row) => rows.read(row).node_id(),
            Self::TSSatisfiesExpression(row) => rows.read(row).node_id(),
            Self::TSTypeAssertion(row) => rows.read(row).node_id(),
            Self::TSNonNullExpression(row) => rows.read(row).node_id(),
            Self::TSInstantiationExpression(row) => rows.read(row).node_id(),
            Self::V8IntrinsicExpression(row) => rows.read(row).node_id(),
            Self::ComputedMemberExpression(row) => rows.read(row).node_id(),
            Self::StaticMemberExpression(row) => rows.read(row).node_id(),
            Self::PrivateFieldExpression(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for UpdateExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for UnaryExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for BinaryExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for PrivateInExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for LogicalExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ConditionalExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for AssignmentExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for AssignmentTarget<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::AssignmentTargetIdentifier(row) => rows.read(row).node_id(),
            Self::TSAsExpression(row) => rows.read(row).node_id(),
            Self::TSSatisfiesExpression(row) => rows.read(row).node_id(),
            Self::TSNonNullExpression(row) => rows.read(row).node_id(),
            Self::TSTypeAssertion(row) => rows.read(row).node_id(),
            Self::ComputedMemberExpression(row) => rows.read(row).node_id(),
            Self::StaticMemberExpression(row) => rows.read(row).node_id(),
            Self::PrivateFieldExpression(row) => rows.read(row).node_id(),
            Self::ArrayAssignmentTarget(row) => rows.read(row).node_id(),
            Self::ObjectAssignmentTarget(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for SimpleAssignmentTarget<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::AssignmentTargetIdentifier(row) => rows.read(row).node_id(),
            Self::TSAsExpression(row) => rows.read(row).node_id(),
            Self::TSSatisfiesExpression(row) => rows.read(row).node_id(),
            Self::TSNonNullExpression(row) => rows.read(row).node_id(),
            Self::TSTypeAssertion(row) => rows.read(row).node_id(),
            Self::ComputedMemberExpression(row) => rows.read(row).node_id(),
            Self::StaticMemberExpression(row) => rows.read(row).node_id(),
            Self::PrivateFieldExpression(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for AssignmentTargetPattern<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::ArrayAssignmentTarget(row) => rows.read(row).node_id(),
            Self::ObjectAssignmentTarget(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for ArrayAssignmentTarget<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ObjectAssignmentTarget<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for AssignmentTargetRest<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ArrayAssignmentTargetElement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::Elision(row) => rows.read(row).node_id(),
            Self::AssignmentTargetWithDefault(row) => rows.read(row).node_id(),
            Self::AssignmentTargetIdentifier(row) => rows.read(row).node_id(),
            Self::TSAsExpression(row) => rows.read(row).node_id(),
            Self::TSSatisfiesExpression(row) => rows.read(row).node_id(),
            Self::TSNonNullExpression(row) => rows.read(row).node_id(),
            Self::TSTypeAssertion(row) => rows.read(row).node_id(),
            Self::ComputedMemberExpression(row) => rows.read(row).node_id(),
            Self::StaticMemberExpression(row) => rows.read(row).node_id(),
            Self::PrivateFieldExpression(row) => rows.read(row).node_id(),
            Self::ArrayAssignmentTarget(row) => rows.read(row).node_id(),
            Self::ObjectAssignmentTarget(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for AssignmentTargetMaybeDefault<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::AssignmentTargetWithDefault(row) => rows.read(row).node_id(),
            Self::AssignmentTargetIdentifier(row) => rows.read(row).node_id(),
            Self::TSAsExpression(row) => rows.read(row).node_id(),
            Self::TSSatisfiesExpression(row) => rows.read(row).node_id(),
            Self::TSNonNullExpression(row) => rows.read(row).node_id(),
            Self::TSTypeAssertion(row) => rows.read(row).node_id(),
            Self::ComputedMemberExpression(row) => rows.read(row).node_id(),
            Self::StaticMemberExpression(row) => rows.read(row).node_id(),
            Self::PrivateFieldExpression(row) => rows.read(row).node_id(),
            Self::ArrayAssignmentTarget(row) => rows.read(row).node_id(),
            Self::ObjectAssignmentTarget(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for AssignmentTargetWithDefault<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for AssignmentTargetProperty<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::AssignmentTargetPropertyIdentifier(row) => rows.read(row).node_id(),
            Self::AssignmentTargetPropertyProperty(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for AssignmentTargetPropertyIdentifier<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for AssignmentTargetPropertyProperty<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for SequenceExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for Super {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for AwaitExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ChainExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ChainElement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::CallExpression(row) => rows.read(row).node_id(),
            Self::TSNonNullExpression(row) => rows.read(row).node_id(),
            Self::ComputedMemberExpression(row) => rows.read(row).node_id(),
            Self::StaticMemberExpression(row) => rows.read(row).node_id(),
            Self::PrivateFieldExpression(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for ParenthesizedExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for Statement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::BlockStatement(row) => rows.read(row).node_id(),
            Self::BreakStatement(row) => rows.read(row).node_id(),
            Self::ContinueStatement(row) => rows.read(row).node_id(),
            Self::DebuggerStatement(row) => rows.read(row).node_id(),
            Self::DoWhileStatement(row) => rows.read(row).node_id(),
            Self::EmptyStatement(row) => rows.read(row).node_id(),
            Self::ExpressionStatement(row) => rows.read(row).node_id(),
            Self::ForInStatement(row) => rows.read(row).node_id(),
            Self::ForOfStatement(row) => rows.read(row).node_id(),
            Self::ForStatement(row) => rows.read(row).node_id(),
            Self::IfStatement(row) => rows.read(row).node_id(),
            Self::LabeledStatement(row) => rows.read(row).node_id(),
            Self::ReturnStatement(row) => rows.read(row).node_id(),
            Self::SwitchStatement(row) => rows.read(row).node_id(),
            Self::ThrowStatement(row) => rows.read(row).node_id(),
            Self::TryStatement(row) => rows.read(row).node_id(),
            Self::WhileStatement(row) => rows.read(row).node_id(),
            Self::WithStatement(row) => rows.read(row).node_id(),
            Self::VariableDeclaration(row) => rows.read(row).node_id(),
            Self::FunctionDeclaration(row) => rows.read(row).node_id(),
            Self::ClassDeclaration(row) => rows.read(row).node_id(),
            Self::TSTypeAliasDeclaration(row) => rows.read(row).node_id(),
            Self::TSInterfaceDeclaration(row) => rows.read(row).node_id(),
            Self::TSEnumDeclaration(row) => rows.read(row).node_id(),
            Self::TSExternalModuleDeclaration(row) => rows.read(row).node_id(),
            Self::TSNamespaceDeclaration(row) => rows.read(row).node_id(),
            Self::TSGlobalDeclaration(row) => rows.read(row).node_id(),
            Self::TSImportEqualsDeclaration(row) => rows.read(row).node_id(),
            Self::ImportDeclaration(row) => rows.read(row).node_id(),
            Self::ExportAllDeclaration(row) => rows.read(row).node_id(),
            Self::ExportDefaultDeclaration(row) => rows.read(row).node_id(),
            Self::ExportDeclaration(row) => rows.read(row).node_id(),
            Self::ExportNamedDeclaration(row) => rows.read(row).node_id(),
            Self::ExportFromDeclaration(row) => rows.read(row).node_id(),
            Self::TSExportAssignment(row) => rows.read(row).node_id(),
            Self::TSNamespaceExportDeclaration(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for Directive<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for Hashbang<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for BlockStatement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for Declaration<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::VariableDeclaration(row) => rows.read(row).node_id(),
            Self::FunctionDeclaration(row) => rows.read(row).node_id(),
            Self::ClassDeclaration(row) => rows.read(row).node_id(),
            Self::TSTypeAliasDeclaration(row) => rows.read(row).node_id(),
            Self::TSInterfaceDeclaration(row) => rows.read(row).node_id(),
            Self::TSEnumDeclaration(row) => rows.read(row).node_id(),
            Self::TSExternalModuleDeclaration(row) => rows.read(row).node_id(),
            Self::TSNamespaceDeclaration(row) => rows.read(row).node_id(),
            Self::TSGlobalDeclaration(row) => rows.read(row).node_id(),
            Self::TSImportEqualsDeclaration(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for VariableDeclaration<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for VariableDeclarator<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for EmptyStatement {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ExpressionStatement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for IfStatement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for DoWhileStatement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for WhileStatement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ForStatement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ForStatementInit<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::VariableDeclaration(row) => rows.read(row).node_id(),
            Self::BooleanLiteral(row) => rows.read(row).node_id(),
            Self::NullLiteral(row) => rows.read(row).node_id(),
            Self::NumericLiteral(row) => rows.read(row).node_id(),
            Self::BigIntLiteral(row) => rows.read(row).node_id(),
            Self::RegExpLiteral(row) => rows.read(row).node_id(),
            Self::StringLiteral(row) => rows.read(row).node_id(),
            Self::TemplateLiteral(row) => rows.read(row).node_id(),
            Self::Identifier(row) => rows.read(row).node_id(),
            Self::Super(row) => rows.read(row).node_id(),
            Self::ArrayExpression(row) => rows.read(row).node_id(),
            Self::ArrowFunctionExpression(row) => rows.read(row).node_id(),
            Self::AssignmentExpression(row) => rows.read(row).node_id(),
            Self::AwaitExpression(row) => rows.read(row).node_id(),
            Self::BinaryExpression(row) => rows.read(row).node_id(),
            Self::CallExpression(row) => rows.read(row).node_id(),
            Self::ChainExpression(row) => rows.read(row).node_id(),
            Self::ClassExpression(row) => rows.read(row).node_id(),
            Self::ConditionalExpression(row) => rows.read(row).node_id(),
            Self::FunctionExpression(row) => rows.read(row).node_id(),
            Self::ImportExpression(row) => rows.read(row).node_id(),
            Self::LogicalExpression(row) => rows.read(row).node_id(),
            Self::NewExpression(row) => rows.read(row).node_id(),
            Self::ObjectExpression(row) => rows.read(row).node_id(),
            Self::ParenthesizedExpression(row) => rows.read(row).node_id(),
            Self::SequenceExpression(row) => rows.read(row).node_id(),
            Self::TaggedTemplateExpression(row) => rows.read(row).node_id(),
            Self::ThisExpression(row) => rows.read(row).node_id(),
            Self::UnaryExpression(row) => rows.read(row).node_id(),
            Self::UpdateExpression(row) => rows.read(row).node_id(),
            Self::YieldExpression(row) => rows.read(row).node_id(),
            Self::PrivateInExpression(row) => rows.read(row).node_id(),
            Self::ImportMeta(row) => rows.read(row).node_id(),
            Self::NewTarget(row) => rows.read(row).node_id(),
            Self::JSXElement(row) => rows.read(row).node_id(),
            Self::JSXFragment(row) => rows.read(row).node_id(),
            Self::TSAsExpression(row) => rows.read(row).node_id(),
            Self::TSSatisfiesExpression(row) => rows.read(row).node_id(),
            Self::TSTypeAssertion(row) => rows.read(row).node_id(),
            Self::TSNonNullExpression(row) => rows.read(row).node_id(),
            Self::TSInstantiationExpression(row) => rows.read(row).node_id(),
            Self::V8IntrinsicExpression(row) => rows.read(row).node_id(),
            Self::ComputedMemberExpression(row) => rows.read(row).node_id(),
            Self::StaticMemberExpression(row) => rows.read(row).node_id(),
            Self::PrivateFieldExpression(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for ForInStatement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ForStatementLeft<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::VariableDeclaration(row) => rows.read(row).node_id(),
            Self::AssignmentTargetIdentifier(row) => rows.read(row).node_id(),
            Self::TSAsExpression(row) => rows.read(row).node_id(),
            Self::TSSatisfiesExpression(row) => rows.read(row).node_id(),
            Self::TSNonNullExpression(row) => rows.read(row).node_id(),
            Self::TSTypeAssertion(row) => rows.read(row).node_id(),
            Self::ComputedMemberExpression(row) => rows.read(row).node_id(),
            Self::StaticMemberExpression(row) => rows.read(row).node_id(),
            Self::PrivateFieldExpression(row) => rows.read(row).node_id(),
            Self::ArrayAssignmentTarget(row) => rows.read(row).node_id(),
            Self::ObjectAssignmentTarget(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for ForOfStatement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ContinueStatement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for BreakStatement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ReturnStatement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for WithStatement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for SwitchStatement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for SwitchCase<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for LabeledStatement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ThrowStatement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TryStatement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for CatchClause<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for CatchParameter<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for DebuggerStatement {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for BindingPattern<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::BindingIdentifier(row) => rows.read(row).node_id(),
            Self::ObjectPattern(row) => rows.read(row).node_id(),
            Self::ArrayPattern(row) => rows.read(row).node_id(),
            Self::AssignmentPattern(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for AssignmentPattern<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ObjectPattern<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for BindingProperty<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ArrayPattern<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ArrayPatternElement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::Elision(row) => rows.read(row).node_id(),
            Self::BindingIdentifier(row) => rows.read(row).node_id(),
            Self::ObjectPattern(row) => rows.read(row).node_id(),
            Self::ArrayPattern(row) => rows.read(row).node_id(),
            Self::AssignmentPattern(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for BindingRestElement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for Function<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for FormalParameters<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for FormalParameter<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for FormalParameterRest<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for FunctionBody<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ArrowFunctionBody<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::FunctionBody(row) => rows.read(row).node_id(),
            Self::BooleanLiteral(row) => rows.read(row).node_id(),
            Self::NullLiteral(row) => rows.read(row).node_id(),
            Self::NumericLiteral(row) => rows.read(row).node_id(),
            Self::BigIntLiteral(row) => rows.read(row).node_id(),
            Self::RegExpLiteral(row) => rows.read(row).node_id(),
            Self::StringLiteral(row) => rows.read(row).node_id(),
            Self::TemplateLiteral(row) => rows.read(row).node_id(),
            Self::Identifier(row) => rows.read(row).node_id(),
            Self::Super(row) => rows.read(row).node_id(),
            Self::ArrayExpression(row) => rows.read(row).node_id(),
            Self::ArrowFunctionExpression(row) => rows.read(row).node_id(),
            Self::AssignmentExpression(row) => rows.read(row).node_id(),
            Self::AwaitExpression(row) => rows.read(row).node_id(),
            Self::BinaryExpression(row) => rows.read(row).node_id(),
            Self::CallExpression(row) => rows.read(row).node_id(),
            Self::ChainExpression(row) => rows.read(row).node_id(),
            Self::ClassExpression(row) => rows.read(row).node_id(),
            Self::ConditionalExpression(row) => rows.read(row).node_id(),
            Self::FunctionExpression(row) => rows.read(row).node_id(),
            Self::ImportExpression(row) => rows.read(row).node_id(),
            Self::LogicalExpression(row) => rows.read(row).node_id(),
            Self::NewExpression(row) => rows.read(row).node_id(),
            Self::ObjectExpression(row) => rows.read(row).node_id(),
            Self::ParenthesizedExpression(row) => rows.read(row).node_id(),
            Self::SequenceExpression(row) => rows.read(row).node_id(),
            Self::TaggedTemplateExpression(row) => rows.read(row).node_id(),
            Self::ThisExpression(row) => rows.read(row).node_id(),
            Self::UnaryExpression(row) => rows.read(row).node_id(),
            Self::UpdateExpression(row) => rows.read(row).node_id(),
            Self::YieldExpression(row) => rows.read(row).node_id(),
            Self::PrivateInExpression(row) => rows.read(row).node_id(),
            Self::ImportMeta(row) => rows.read(row).node_id(),
            Self::NewTarget(row) => rows.read(row).node_id(),
            Self::JSXElement(row) => rows.read(row).node_id(),
            Self::JSXFragment(row) => rows.read(row).node_id(),
            Self::TSAsExpression(row) => rows.read(row).node_id(),
            Self::TSSatisfiesExpression(row) => rows.read(row).node_id(),
            Self::TSTypeAssertion(row) => rows.read(row).node_id(),
            Self::TSNonNullExpression(row) => rows.read(row).node_id(),
            Self::TSInstantiationExpression(row) => rows.read(row).node_id(),
            Self::V8IntrinsicExpression(row) => rows.read(row).node_id(),
            Self::ComputedMemberExpression(row) => rows.read(row).node_id(),
            Self::StaticMemberExpression(row) => rows.read(row).node_id(),
            Self::PrivateFieldExpression(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for ArrowFunctionExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for YieldExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for Class<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ClassBody<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ClassElement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::StaticBlock(row) => rows.read(row).node_id(),
            Self::MethodDefinition(row) => rows.read(row).node_id(),
            Self::PropertyDefinition(row) => rows.read(row).node_id(),
            Self::AccessorProperty(row) => rows.read(row).node_id(),
            Self::TSIndexSignature(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for MethodDefinition<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for PropertyDefinition<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for PrivateIdentifier<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for StaticBlock<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ModuleDeclaration<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::ImportDeclaration(row) => rows.read(row).node_id(),
            Self::ExportAllDeclaration(row) => rows.read(row).node_id(),
            Self::ExportDefaultDeclaration(row) => rows.read(row).node_id(),
            Self::ExportDeclaration(row) => rows.read(row).node_id(),
            Self::ExportNamedDeclaration(row) => rows.read(row).node_id(),
            Self::ExportFromDeclaration(row) => rows.read(row).node_id(),
            Self::TSExportAssignment(row) => rows.read(row).node_id(),
            Self::TSNamespaceExportDeclaration(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for AccessorProperty<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ImportExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ImportDeclaration<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ImportDeclarationSpecifier<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::ImportSpecifier(row) => rows.read(row).node_id(),
            Self::ImportDefaultSpecifier(row) => rows.read(row).node_id(),
            Self::ImportNamespaceSpecifier(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for ImportSpecifier<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ImportDefaultSpecifier<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ImportNamespaceSpecifier<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for WithClause<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ImportAttribute<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ImportAttributeKey<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ExportDeclaration<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ExportNamedDeclaration<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ExportFromDeclaration<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ExportDefaultDeclaration<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ExportAllDeclaration<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ExportSpecifier<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for ExportDefaultDeclarationKind<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::FunctionDeclaration(row) => rows.read(row).node_id(),
            Self::ClassDeclaration(row) => rows.read(row).node_id(),
            Self::TSInterfaceDeclaration(row) => rows.read(row).node_id(),
            Self::BooleanLiteral(row) => rows.read(row).node_id(),
            Self::NullLiteral(row) => rows.read(row).node_id(),
            Self::NumericLiteral(row) => rows.read(row).node_id(),
            Self::BigIntLiteral(row) => rows.read(row).node_id(),
            Self::RegExpLiteral(row) => rows.read(row).node_id(),
            Self::StringLiteral(row) => rows.read(row).node_id(),
            Self::TemplateLiteral(row) => rows.read(row).node_id(),
            Self::Identifier(row) => rows.read(row).node_id(),
            Self::Super(row) => rows.read(row).node_id(),
            Self::ArrayExpression(row) => rows.read(row).node_id(),
            Self::ArrowFunctionExpression(row) => rows.read(row).node_id(),
            Self::AssignmentExpression(row) => rows.read(row).node_id(),
            Self::AwaitExpression(row) => rows.read(row).node_id(),
            Self::BinaryExpression(row) => rows.read(row).node_id(),
            Self::CallExpression(row) => rows.read(row).node_id(),
            Self::ChainExpression(row) => rows.read(row).node_id(),
            Self::ClassExpression(row) => rows.read(row).node_id(),
            Self::ConditionalExpression(row) => rows.read(row).node_id(),
            Self::FunctionExpression(row) => rows.read(row).node_id(),
            Self::ImportExpression(row) => rows.read(row).node_id(),
            Self::LogicalExpression(row) => rows.read(row).node_id(),
            Self::NewExpression(row) => rows.read(row).node_id(),
            Self::ObjectExpression(row) => rows.read(row).node_id(),
            Self::ParenthesizedExpression(row) => rows.read(row).node_id(),
            Self::SequenceExpression(row) => rows.read(row).node_id(),
            Self::TaggedTemplateExpression(row) => rows.read(row).node_id(),
            Self::ThisExpression(row) => rows.read(row).node_id(),
            Self::UnaryExpression(row) => rows.read(row).node_id(),
            Self::UpdateExpression(row) => rows.read(row).node_id(),
            Self::YieldExpression(row) => rows.read(row).node_id(),
            Self::PrivateInExpression(row) => rows.read(row).node_id(),
            Self::ImportMeta(row) => rows.read(row).node_id(),
            Self::NewTarget(row) => rows.read(row).node_id(),
            Self::JSXElement(row) => rows.read(row).node_id(),
            Self::JSXFragment(row) => rows.read(row).node_id(),
            Self::TSAsExpression(row) => rows.read(row).node_id(),
            Self::TSSatisfiesExpression(row) => rows.read(row).node_id(),
            Self::TSTypeAssertion(row) => rows.read(row).node_id(),
            Self::TSNonNullExpression(row) => rows.read(row).node_id(),
            Self::TSInstantiationExpression(row) => rows.read(row).node_id(),
            Self::V8IntrinsicExpression(row) => rows.read(row).node_id(),
            Self::ComputedMemberExpression(row) => rows.read(row).node_id(),
            Self::StaticMemberExpression(row) => rows.read(row).node_id(),
            Self::PrivateFieldExpression(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for ModuleExportName<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for V8IntrinsicExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for BooleanLiteral {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for NullLiteral {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for NumericLiteral<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for StringLiteral<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for BigIntLiteral<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for RegExpLiteral<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for JSXElement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for JSXOpeningElement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for JSXClosingElement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for JSXFragment<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for JSXOpeningFragment {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for JSXClosingFragment {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for JSXElementName<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::Identifier(row) => rows.read(row).node_id(),
            Self::IdentifierReference(row) => rows.read(row).node_id(),
            Self::NamespacedName(row) => rows.read(row).node_id(),
            Self::MemberExpression(row) => rows.read(row).node_id(),
            Self::ThisExpression(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for JSXNamespacedName<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for JSXMemberExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for JSXMemberExpressionObject<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::IdentifierReference(row) => rows.read(row).node_id(),
            Self::MemberExpression(row) => rows.read(row).node_id(),
            Self::ThisExpression(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for JSXExpressionContainer<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for JSXExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::EmptyExpression(row) => rows.read(row).node_id(),
            Self::BooleanLiteral(row) => rows.read(row).node_id(),
            Self::NullLiteral(row) => rows.read(row).node_id(),
            Self::NumericLiteral(row) => rows.read(row).node_id(),
            Self::BigIntLiteral(row) => rows.read(row).node_id(),
            Self::RegExpLiteral(row) => rows.read(row).node_id(),
            Self::StringLiteral(row) => rows.read(row).node_id(),
            Self::TemplateLiteral(row) => rows.read(row).node_id(),
            Self::Identifier(row) => rows.read(row).node_id(),
            Self::Super(row) => rows.read(row).node_id(),
            Self::ArrayExpression(row) => rows.read(row).node_id(),
            Self::ArrowFunctionExpression(row) => rows.read(row).node_id(),
            Self::AssignmentExpression(row) => rows.read(row).node_id(),
            Self::AwaitExpression(row) => rows.read(row).node_id(),
            Self::BinaryExpression(row) => rows.read(row).node_id(),
            Self::CallExpression(row) => rows.read(row).node_id(),
            Self::ChainExpression(row) => rows.read(row).node_id(),
            Self::ClassExpression(row) => rows.read(row).node_id(),
            Self::ConditionalExpression(row) => rows.read(row).node_id(),
            Self::FunctionExpression(row) => rows.read(row).node_id(),
            Self::ImportExpression(row) => rows.read(row).node_id(),
            Self::LogicalExpression(row) => rows.read(row).node_id(),
            Self::NewExpression(row) => rows.read(row).node_id(),
            Self::ObjectExpression(row) => rows.read(row).node_id(),
            Self::ParenthesizedExpression(row) => rows.read(row).node_id(),
            Self::SequenceExpression(row) => rows.read(row).node_id(),
            Self::TaggedTemplateExpression(row) => rows.read(row).node_id(),
            Self::ThisExpression(row) => rows.read(row).node_id(),
            Self::UnaryExpression(row) => rows.read(row).node_id(),
            Self::UpdateExpression(row) => rows.read(row).node_id(),
            Self::YieldExpression(row) => rows.read(row).node_id(),
            Self::PrivateInExpression(row) => rows.read(row).node_id(),
            Self::ImportMeta(row) => rows.read(row).node_id(),
            Self::NewTarget(row) => rows.read(row).node_id(),
            Self::JSXElement(row) => rows.read(row).node_id(),
            Self::JSXFragment(row) => rows.read(row).node_id(),
            Self::TSAsExpression(row) => rows.read(row).node_id(),
            Self::TSSatisfiesExpression(row) => rows.read(row).node_id(),
            Self::TSTypeAssertion(row) => rows.read(row).node_id(),
            Self::TSNonNullExpression(row) => rows.read(row).node_id(),
            Self::TSInstantiationExpression(row) => rows.read(row).node_id(),
            Self::V8IntrinsicExpression(row) => rows.read(row).node_id(),
            Self::ComputedMemberExpression(row) => rows.read(row).node_id(),
            Self::StaticMemberExpression(row) => rows.read(row).node_id(),
            Self::PrivateFieldExpression(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for JSXEmptyExpression {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for JSXAttributeItem<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::Attribute(row) => rows.read(row).node_id(),
            Self::SpreadAttribute(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for JSXAttribute<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for JSXSpreadAttribute<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for JSXAttributeName<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::Identifier(row) => rows.read(row).node_id(),
            Self::NamespacedName(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for JSXAttributeValue<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::StringLiteral(row) => rows.read(row).node_id(),
            Self::ExpressionContainer(row) => rows.read(row).node_id(),
            Self::Element(row) => rows.read(row).node_id(),
            Self::Fragment(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for JSXIdentifier<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for JSXChild<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::Text(row) => rows.read(row).node_id(),
            Self::Element(row) => rows.read(row).node_id(),
            Self::Fragment(row) => rows.read(row).node_id(),
            Self::ExpressionContainer(row) => rows.read(row).node_id(),
            Self::Spread(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for JSXSpreadChild<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for JSXText<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSThisParameter<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSEnumDeclaration<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSEnumBody<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSEnumMember<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSEnumMemberName<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::Identifier(row) => rows.read(row).node_id(),
            Self::String(row) => rows.read(row).node_id(),
            Self::ComputedString(row) => rows.read(row).node_id(),
            Self::ComputedTemplateString(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for TSTypeAnnotation<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSLiteralType<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSLiteral<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::BooleanLiteral(row) => rows.read(row).node_id(),
            Self::NumericLiteral(row) => rows.read(row).node_id(),
            Self::BigIntLiteral(row) => rows.read(row).node_id(),
            Self::StringLiteral(row) => rows.read(row).node_id(),
            Self::TemplateLiteral(row) => rows.read(row).node_id(),
            Self::UnaryExpression(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for TSType<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::TSAnyKeyword(row) => rows.read(row).node_id(),
            Self::TSBigIntKeyword(row) => rows.read(row).node_id(),
            Self::TSBooleanKeyword(row) => rows.read(row).node_id(),
            Self::TSIntrinsicKeyword(row) => rows.read(row).node_id(),
            Self::TSNeverKeyword(row) => rows.read(row).node_id(),
            Self::TSNullKeyword(row) => rows.read(row).node_id(),
            Self::TSNumberKeyword(row) => rows.read(row).node_id(),
            Self::TSObjectKeyword(row) => rows.read(row).node_id(),
            Self::TSStringKeyword(row) => rows.read(row).node_id(),
            Self::TSSymbolKeyword(row) => rows.read(row).node_id(),
            Self::TSUndefinedKeyword(row) => rows.read(row).node_id(),
            Self::TSUnknownKeyword(row) => rows.read(row).node_id(),
            Self::TSVoidKeyword(row) => rows.read(row).node_id(),
            Self::TSArrayType(row) => rows.read(row).node_id(),
            Self::TSConditionalType(row) => rows.read(row).node_id(),
            Self::TSConstructorType(row) => rows.read(row).node_id(),
            Self::TSFunctionType(row) => rows.read(row).node_id(),
            Self::TSImportType(row) => rows.read(row).node_id(),
            Self::TSIndexedAccessType(row) => rows.read(row).node_id(),
            Self::TSInferType(row) => rows.read(row).node_id(),
            Self::TSIntersectionType(row) => rows.read(row).node_id(),
            Self::TSLiteralType(row) => rows.read(row).node_id(),
            Self::TSMappedType(row) => rows.read(row).node_id(),
            Self::TSNamedTupleMember(row) => rows.read(row).node_id(),
            Self::TSTemplateLiteralType(row) => rows.read(row).node_id(),
            Self::TSThisType(row) => rows.read(row).node_id(),
            Self::TSTupleType(row) => rows.read(row).node_id(),
            Self::TSTypeLiteral(row) => rows.read(row).node_id(),
            Self::TSTypeOperatorType(row) => rows.read(row).node_id(),
            Self::TSTypePredicate(row) => rows.read(row).node_id(),
            Self::TSTypeQuery(row) => rows.read(row).node_id(),
            Self::TSTypeReference(row) => rows.read(row).node_id(),
            Self::TSUnionType(row) => rows.read(row).node_id(),
            Self::TSParenthesizedType(row) => rows.read(row).node_id(),
            Self::JSDocNullableType(row) => rows.read(row).node_id(),
            Self::JSDocNonNullableType(row) => rows.read(row).node_id(),
            Self::JSDocUnknownType(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for TSConditionalType<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSUnionType<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSIntersectionType<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSParenthesizedType<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSTypeOperator<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSArrayType<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSIndexedAccessType<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSTupleType<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSNamedTupleMember<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSOptionalType<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSRestType<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSTupleElement<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::TSOptionalType(row) => rows.read(row).node_id(),
            Self::TSRestType(row) => rows.read(row).node_id(),
            Self::TSAnyKeyword(row) => rows.read(row).node_id(),
            Self::TSBigIntKeyword(row) => rows.read(row).node_id(),
            Self::TSBooleanKeyword(row) => rows.read(row).node_id(),
            Self::TSIntrinsicKeyword(row) => rows.read(row).node_id(),
            Self::TSNeverKeyword(row) => rows.read(row).node_id(),
            Self::TSNullKeyword(row) => rows.read(row).node_id(),
            Self::TSNumberKeyword(row) => rows.read(row).node_id(),
            Self::TSObjectKeyword(row) => rows.read(row).node_id(),
            Self::TSStringKeyword(row) => rows.read(row).node_id(),
            Self::TSSymbolKeyword(row) => rows.read(row).node_id(),
            Self::TSUndefinedKeyword(row) => rows.read(row).node_id(),
            Self::TSUnknownKeyword(row) => rows.read(row).node_id(),
            Self::TSVoidKeyword(row) => rows.read(row).node_id(),
            Self::TSArrayType(row) => rows.read(row).node_id(),
            Self::TSConditionalType(row) => rows.read(row).node_id(),
            Self::TSConstructorType(row) => rows.read(row).node_id(),
            Self::TSFunctionType(row) => rows.read(row).node_id(),
            Self::TSImportType(row) => rows.read(row).node_id(),
            Self::TSIndexedAccessType(row) => rows.read(row).node_id(),
            Self::TSInferType(row) => rows.read(row).node_id(),
            Self::TSIntersectionType(row) => rows.read(row).node_id(),
            Self::TSLiteralType(row) => rows.read(row).node_id(),
            Self::TSMappedType(row) => rows.read(row).node_id(),
            Self::TSNamedTupleMember(row) => rows.read(row).node_id(),
            Self::TSTemplateLiteralType(row) => rows.read(row).node_id(),
            Self::TSThisType(row) => rows.read(row).node_id(),
            Self::TSTupleType(row) => rows.read(row).node_id(),
            Self::TSTypeLiteral(row) => rows.read(row).node_id(),
            Self::TSTypeOperatorType(row) => rows.read(row).node_id(),
            Self::TSTypePredicate(row) => rows.read(row).node_id(),
            Self::TSTypeQuery(row) => rows.read(row).node_id(),
            Self::TSTypeReference(row) => rows.read(row).node_id(),
            Self::TSUnionType(row) => rows.read(row).node_id(),
            Self::TSParenthesizedType(row) => rows.read(row).node_id(),
            Self::JSDocNullableType(row) => rows.read(row).node_id(),
            Self::JSDocNonNullableType(row) => rows.read(row).node_id(),
            Self::JSDocUnknownType(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for TSAnyKeyword {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSStringKeyword {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSBooleanKeyword {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSNumberKeyword {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSNeverKeyword {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSIntrinsicKeyword {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSUnknownKeyword {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSNullKeyword {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSUndefinedKeyword {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSVoidKeyword {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSSymbolKeyword {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSThisType {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSObjectKeyword {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSBigIntKeyword {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSTypeReference<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSTypeName<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::IdentifierReference(row) => rows.read(row).node_id(),
            Self::QualifiedName(row) => rows.read(row).node_id(),
            Self::ThisExpression(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for TSQualifiedName<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSTypeParameterInstantiation<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSTypeParameter<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSTypeParameterDeclaration<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSTypeAliasDeclaration<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSClassImplements<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSInterfaceDeclaration<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSInterfaceBody<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSPropertySignature<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSSignature<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::TSIndexSignature(row) => rows.read(row).node_id(),
            Self::TSPropertySignature(row) => rows.read(row).node_id(),
            Self::TSCallSignatureDeclaration(row) => rows.read(row).node_id(),
            Self::TSConstructSignatureDeclaration(row) => rows.read(row).node_id(),
            Self::TSMethodSignature(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for TSIndexSignature<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSCallSignatureDeclaration<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSMethodSignature<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSConstructSignatureDeclaration<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSIndexSignatureName<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSInterfaceHeritage<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSTypePredicate<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSTypePredicateName<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::Identifier(row) => rows.read(row).node_id(),
            Self::This(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for TSExternalModuleDeclaration<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSNamespaceDeclaration<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSNamespaceDeclarationBody<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::TSNamespaceDeclaration(row) => rows.read(row).node_id(),
            Self::TSModuleBlock(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for TSGlobalDeclaration<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSModuleBlock<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSTypeLiteral<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSInferType<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSTypeQuery<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSTypeQueryExprName<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::TSImportType(row) => rows.read(row).node_id(),
            Self::IdentifierReference(row) => rows.read(row).node_id(),
            Self::QualifiedName(row) => rows.read(row).node_id(),
            Self::ThisExpression(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for TSImportType<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSImportTypeQualifier<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::Identifier(row) => rows.read(row).node_id(),
            Self::QualifiedName(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for TSImportTypeQualifiedName<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSFunctionType<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSConstructorType<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSMappedType<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSTemplateLiteralType<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSAsExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSSatisfiesExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSTypeAssertion<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSImportEqualsDeclaration<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSModuleReference<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
    #[inline]
    fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
        match self {
            Self::ExternalModuleReference(row) => rows.read(row).node_id(),
            Self::IdentifierReference(row) => rows.read(row).node_id(),
            Self::QualifiedName(row) => rows.read(row).node_id(),
        }
    }
}

impl GetNodeId for TSExternalModuleReference<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSNonNullExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for Decorator<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSExportAssignment<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSNamespaceExportDeclaration<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for TSInstantiationExpression<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for JSDocNullableType<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for JSDocNonNullableType<'_> {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}

impl GetNodeId for JSDocUnknownType {
    #[inline]
    fn node_id(&self) -> NodeId {
        self.node_id()
    }
}
