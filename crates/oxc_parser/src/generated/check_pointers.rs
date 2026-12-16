// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/generators/check_pointers.rs`.

#![expect(clippy::match_same_arms)]

use oxc_ast::ast::*;
#[cfg(feature = "regular_expression")]
use oxc_regular_expression::ast::*;
use oxc_syntax::module_record::*;

use crate::check_pointers::{CheckPointers, PointerChecker};

impl CheckPointers for Program<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.source_text.check_pointers(checker);
        self.comments.check_pointers(checker);
        self.hashbang.check_pointers(checker);
        self.directives.check_pointers(checker);
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for Expression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::BooleanLiteral(it) => it.check_pointers(checker),
            Self::NullLiteral(it) => it.check_pointers(checker),
            Self::NumericLiteral(it) => it.check_pointers(checker),
            Self::BigIntLiteral(it) => it.check_pointers(checker),
            Self::RegExpLiteral(it) => it.check_pointers(checker),
            Self::StringLiteral(it) => it.check_pointers(checker),
            Self::TemplateLiteral(it) => it.check_pointers(checker),
            Self::Identifier(it) => it.check_pointers(checker),
            Self::Super(it) => it.check_pointers(checker),
            Self::ArrayExpression(it) => it.check_pointers(checker),
            Self::ArrowFunctionExpression(it) => it.check_pointers(checker),
            Self::AssignmentExpression(it) => it.check_pointers(checker),
            Self::AwaitExpression(it) => it.check_pointers(checker),
            Self::BinaryExpression(it) => it.check_pointers(checker),
            Self::CallExpression(it) => it.check_pointers(checker),
            Self::ChainExpression(it) => it.check_pointers(checker),
            Self::ClassExpression(it) => it.check_pointers(checker),
            Self::ConditionalExpression(it) => it.check_pointers(checker),
            Self::FunctionExpression(it) => it.check_pointers(checker),
            Self::ImportExpression(it) => it.check_pointers(checker),
            Self::LogicalExpression(it) => it.check_pointers(checker),
            Self::NewExpression(it) => it.check_pointers(checker),
            Self::ObjectExpression(it) => it.check_pointers(checker),
            Self::ParenthesizedExpression(it) => it.check_pointers(checker),
            Self::SequenceExpression(it) => it.check_pointers(checker),
            Self::TaggedTemplateExpression(it) => it.check_pointers(checker),
            Self::ThisExpression(it) => it.check_pointers(checker),
            Self::UnaryExpression(it) => it.check_pointers(checker),
            Self::UpdateExpression(it) => it.check_pointers(checker),
            Self::YieldExpression(it) => it.check_pointers(checker),
            Self::PrivateInExpression(it) => it.check_pointers(checker),
            Self::ImportMeta(it) => it.check_pointers(checker),
            Self::NewTarget(it) => it.check_pointers(checker),
            Self::JSXElement(it) => it.check_pointers(checker),
            Self::JSXFragment(it) => it.check_pointers(checker),
            Self::TSAsExpression(it) => it.check_pointers(checker),
            Self::TSSatisfiesExpression(it) => it.check_pointers(checker),
            Self::TSTypeAssertion(it) => it.check_pointers(checker),
            Self::TSNonNullExpression(it) => it.check_pointers(checker),
            Self::TSInstantiationExpression(it) => it.check_pointers(checker),
            Self::V8IntrinsicExpression(it) => it.check_pointers(checker),
            Self::ComputedMemberExpression(it) => it.check_pointers(checker),
            Self::StaticMemberExpression(it) => it.check_pointers(checker),
            Self::PrivateFieldExpression(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for IdentifierName<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.name.check_pointers(checker);
    }
}

impl CheckPointers for IdentifierReference<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.name.check_pointers(checker);
    }
}

impl CheckPointers for BindingIdentifier<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.name.check_pointers(checker);
    }
}

impl CheckPointers for LabelIdentifier<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.name.check_pointers(checker);
    }
}

impl CheckPointers for ThisExpression {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for ArrayExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.elements.check_pointers(checker);
    }
}

impl CheckPointers for ArrayExpressionElement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::SpreadElement(it) => it.check_pointers(checker),
            Self::Elision(it) => it.check_pointers(checker),
            Self::BooleanLiteral(it) => it.check_pointers(checker),
            Self::NullLiteral(it) => it.check_pointers(checker),
            Self::NumericLiteral(it) => it.check_pointers(checker),
            Self::BigIntLiteral(it) => it.check_pointers(checker),
            Self::RegExpLiteral(it) => it.check_pointers(checker),
            Self::StringLiteral(it) => it.check_pointers(checker),
            Self::TemplateLiteral(it) => it.check_pointers(checker),
            Self::Identifier(it) => it.check_pointers(checker),
            Self::Super(it) => it.check_pointers(checker),
            Self::ArrayExpression(it) => it.check_pointers(checker),
            Self::ArrowFunctionExpression(it) => it.check_pointers(checker),
            Self::AssignmentExpression(it) => it.check_pointers(checker),
            Self::AwaitExpression(it) => it.check_pointers(checker),
            Self::BinaryExpression(it) => it.check_pointers(checker),
            Self::CallExpression(it) => it.check_pointers(checker),
            Self::ChainExpression(it) => it.check_pointers(checker),
            Self::ClassExpression(it) => it.check_pointers(checker),
            Self::ConditionalExpression(it) => it.check_pointers(checker),
            Self::FunctionExpression(it) => it.check_pointers(checker),
            Self::ImportExpression(it) => it.check_pointers(checker),
            Self::LogicalExpression(it) => it.check_pointers(checker),
            Self::NewExpression(it) => it.check_pointers(checker),
            Self::ObjectExpression(it) => it.check_pointers(checker),
            Self::ParenthesizedExpression(it) => it.check_pointers(checker),
            Self::SequenceExpression(it) => it.check_pointers(checker),
            Self::TaggedTemplateExpression(it) => it.check_pointers(checker),
            Self::ThisExpression(it) => it.check_pointers(checker),
            Self::UnaryExpression(it) => it.check_pointers(checker),
            Self::UpdateExpression(it) => it.check_pointers(checker),
            Self::YieldExpression(it) => it.check_pointers(checker),
            Self::PrivateInExpression(it) => it.check_pointers(checker),
            Self::ImportMeta(it) => it.check_pointers(checker),
            Self::NewTarget(it) => it.check_pointers(checker),
            Self::JSXElement(it) => it.check_pointers(checker),
            Self::JSXFragment(it) => it.check_pointers(checker),
            Self::TSAsExpression(it) => it.check_pointers(checker),
            Self::TSSatisfiesExpression(it) => it.check_pointers(checker),
            Self::TSTypeAssertion(it) => it.check_pointers(checker),
            Self::TSNonNullExpression(it) => it.check_pointers(checker),
            Self::TSInstantiationExpression(it) => it.check_pointers(checker),
            Self::V8IntrinsicExpression(it) => it.check_pointers(checker),
            Self::ComputedMemberExpression(it) => it.check_pointers(checker),
            Self::StaticMemberExpression(it) => it.check_pointers(checker),
            Self::PrivateFieldExpression(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for Elision {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for ObjectExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.properties.check_pointers(checker);
    }
}

impl CheckPointers for ObjectPropertyKind<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::ObjectProperty(it) => it.check_pointers(checker),
            Self::MethodProperty(it) => it.check_pointers(checker),
            Self::SpreadProperty(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for ObjectProperty<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.key.check_pointers(checker);
        self.value.check_pointers(checker);
    }
}

impl CheckPointers for ObjectMethodProperty<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.key.check_pointers(checker);
        self.value.check_pointers(checker);
    }
}

impl CheckPointers for PropertyKey<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::StaticIdentifier(it) => it.check_pointers(checker),
            Self::StaticStringLiteral(it) => it.check_pointers(checker),
            Self::StaticNumericLiteral(it) => it.check_pointers(checker),
            Self::StaticBigIntLiteral(it) => it.check_pointers(checker),
            Self::PrivateIdentifier(it) => it.check_pointers(checker),
            Self::BooleanLiteral(it) => it.check_pointers(checker),
            Self::NullLiteral(it) => it.check_pointers(checker),
            Self::NumericLiteral(it) => it.check_pointers(checker),
            Self::BigIntLiteral(it) => it.check_pointers(checker),
            Self::RegExpLiteral(it) => it.check_pointers(checker),
            Self::StringLiteral(it) => it.check_pointers(checker),
            Self::TemplateLiteral(it) => it.check_pointers(checker),
            Self::Identifier(it) => it.check_pointers(checker),
            Self::Super(it) => it.check_pointers(checker),
            Self::ArrayExpression(it) => it.check_pointers(checker),
            Self::ArrowFunctionExpression(it) => it.check_pointers(checker),
            Self::AssignmentExpression(it) => it.check_pointers(checker),
            Self::AwaitExpression(it) => it.check_pointers(checker),
            Self::BinaryExpression(it) => it.check_pointers(checker),
            Self::CallExpression(it) => it.check_pointers(checker),
            Self::ChainExpression(it) => it.check_pointers(checker),
            Self::ClassExpression(it) => it.check_pointers(checker),
            Self::ConditionalExpression(it) => it.check_pointers(checker),
            Self::FunctionExpression(it) => it.check_pointers(checker),
            Self::ImportExpression(it) => it.check_pointers(checker),
            Self::LogicalExpression(it) => it.check_pointers(checker),
            Self::NewExpression(it) => it.check_pointers(checker),
            Self::ObjectExpression(it) => it.check_pointers(checker),
            Self::ParenthesizedExpression(it) => it.check_pointers(checker),
            Self::SequenceExpression(it) => it.check_pointers(checker),
            Self::TaggedTemplateExpression(it) => it.check_pointers(checker),
            Self::ThisExpression(it) => it.check_pointers(checker),
            Self::UnaryExpression(it) => it.check_pointers(checker),
            Self::UpdateExpression(it) => it.check_pointers(checker),
            Self::YieldExpression(it) => it.check_pointers(checker),
            Self::PrivateInExpression(it) => it.check_pointers(checker),
            Self::ImportMeta(it) => it.check_pointers(checker),
            Self::NewTarget(it) => it.check_pointers(checker),
            Self::JSXElement(it) => it.check_pointers(checker),
            Self::JSXFragment(it) => it.check_pointers(checker),
            Self::TSAsExpression(it) => it.check_pointers(checker),
            Self::TSSatisfiesExpression(it) => it.check_pointers(checker),
            Self::TSTypeAssertion(it) => it.check_pointers(checker),
            Self::TSNonNullExpression(it) => it.check_pointers(checker),
            Self::TSInstantiationExpression(it) => it.check_pointers(checker),
            Self::V8IntrinsicExpression(it) => it.check_pointers(checker),
            Self::ComputedMemberExpression(it) => it.check_pointers(checker),
            Self::StaticMemberExpression(it) => it.check_pointers(checker),
            Self::PrivateFieldExpression(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for TemplateLiteral<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.quasis.check_pointers(checker);
        self.expressions.check_pointers(checker);
    }
}

impl CheckPointers for TaggedTemplateExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.tag.check_pointers(checker);
        self.type_arguments.check_pointers(checker);
        self.quasi.check_pointers(checker);
    }
}

impl CheckPointers for TemplateElement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.value.check_pointers(checker);
    }
}

impl CheckPointers for TemplateElementValue<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.raw.check_pointers(checker);
        self.cooked.check_pointers(checker);
    }
}

impl CheckPointers for ComputedMemberExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.object.check_pointers(checker);
        self.expression.check_pointers(checker);
    }
}

impl CheckPointers for StaticMemberExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.object.check_pointers(checker);
        self.property.check_pointers(checker);
    }
}

impl CheckPointers for PrivateFieldExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.object.check_pointers(checker);
        self.field.check_pointers(checker);
    }
}

impl CheckPointers for CallExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.callee.check_pointers(checker);
        self.type_arguments.check_pointers(checker);
        self.arguments.check_pointers(checker);
    }
}

impl CheckPointers for NewExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.callee.check_pointers(checker);
        self.type_arguments.check_pointers(checker);
        self.arguments.check_pointers(checker);
    }
}

impl CheckPointers for ImportMeta {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for NewTarget {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for SpreadElement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.argument.check_pointers(checker);
    }
}

impl CheckPointers for Argument<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::SpreadElement(it) => it.check_pointers(checker),
            Self::BooleanLiteral(it) => it.check_pointers(checker),
            Self::NullLiteral(it) => it.check_pointers(checker),
            Self::NumericLiteral(it) => it.check_pointers(checker),
            Self::BigIntLiteral(it) => it.check_pointers(checker),
            Self::RegExpLiteral(it) => it.check_pointers(checker),
            Self::StringLiteral(it) => it.check_pointers(checker),
            Self::TemplateLiteral(it) => it.check_pointers(checker),
            Self::Identifier(it) => it.check_pointers(checker),
            Self::Super(it) => it.check_pointers(checker),
            Self::ArrayExpression(it) => it.check_pointers(checker),
            Self::ArrowFunctionExpression(it) => it.check_pointers(checker),
            Self::AssignmentExpression(it) => it.check_pointers(checker),
            Self::AwaitExpression(it) => it.check_pointers(checker),
            Self::BinaryExpression(it) => it.check_pointers(checker),
            Self::CallExpression(it) => it.check_pointers(checker),
            Self::ChainExpression(it) => it.check_pointers(checker),
            Self::ClassExpression(it) => it.check_pointers(checker),
            Self::ConditionalExpression(it) => it.check_pointers(checker),
            Self::FunctionExpression(it) => it.check_pointers(checker),
            Self::ImportExpression(it) => it.check_pointers(checker),
            Self::LogicalExpression(it) => it.check_pointers(checker),
            Self::NewExpression(it) => it.check_pointers(checker),
            Self::ObjectExpression(it) => it.check_pointers(checker),
            Self::ParenthesizedExpression(it) => it.check_pointers(checker),
            Self::SequenceExpression(it) => it.check_pointers(checker),
            Self::TaggedTemplateExpression(it) => it.check_pointers(checker),
            Self::ThisExpression(it) => it.check_pointers(checker),
            Self::UnaryExpression(it) => it.check_pointers(checker),
            Self::UpdateExpression(it) => it.check_pointers(checker),
            Self::YieldExpression(it) => it.check_pointers(checker),
            Self::PrivateInExpression(it) => it.check_pointers(checker),
            Self::ImportMeta(it) => it.check_pointers(checker),
            Self::NewTarget(it) => it.check_pointers(checker),
            Self::JSXElement(it) => it.check_pointers(checker),
            Self::JSXFragment(it) => it.check_pointers(checker),
            Self::TSAsExpression(it) => it.check_pointers(checker),
            Self::TSSatisfiesExpression(it) => it.check_pointers(checker),
            Self::TSTypeAssertion(it) => it.check_pointers(checker),
            Self::TSNonNullExpression(it) => it.check_pointers(checker),
            Self::TSInstantiationExpression(it) => it.check_pointers(checker),
            Self::V8IntrinsicExpression(it) => it.check_pointers(checker),
            Self::ComputedMemberExpression(it) => it.check_pointers(checker),
            Self::StaticMemberExpression(it) => it.check_pointers(checker),
            Self::PrivateFieldExpression(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for UpdateExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.argument.check_pointers(checker);
    }
}

impl CheckPointers for UnaryExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.argument.check_pointers(checker);
    }
}

impl CheckPointers for BinaryExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        checker.check_binary_chain(&self.left);
        self.right.check_pointers(checker);
    }
}

impl CheckPointers for PrivateInExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.left.check_pointers(checker);
        self.right.check_pointers(checker);
    }
}

impl CheckPointers for LogicalExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        checker.check_binary_chain(&self.left);
        self.right.check_pointers(checker);
    }
}

impl CheckPointers for ConditionalExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.test.check_pointers(checker);
        self.consequent.check_pointers(checker);
        self.alternate.check_pointers(checker);
    }
}

impl CheckPointers for AssignmentExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.left.check_pointers(checker);
        self.right.check_pointers(checker);
    }
}

impl CheckPointers for AssignmentTarget<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::AssignmentTargetIdentifier(it) => it.check_pointers(checker),
            Self::TSAsExpression(it) => it.check_pointers(checker),
            Self::TSSatisfiesExpression(it) => it.check_pointers(checker),
            Self::TSNonNullExpression(it) => it.check_pointers(checker),
            Self::TSTypeAssertion(it) => it.check_pointers(checker),
            Self::ComputedMemberExpression(it) => it.check_pointers(checker),
            Self::StaticMemberExpression(it) => it.check_pointers(checker),
            Self::PrivateFieldExpression(it) => it.check_pointers(checker),
            Self::ArrayAssignmentTarget(it) => it.check_pointers(checker),
            Self::ObjectAssignmentTarget(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for SimpleAssignmentTarget<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::AssignmentTargetIdentifier(it) => it.check_pointers(checker),
            Self::TSAsExpression(it) => it.check_pointers(checker),
            Self::TSSatisfiesExpression(it) => it.check_pointers(checker),
            Self::TSNonNullExpression(it) => it.check_pointers(checker),
            Self::TSTypeAssertion(it) => it.check_pointers(checker),
            Self::ComputedMemberExpression(it) => it.check_pointers(checker),
            Self::StaticMemberExpression(it) => it.check_pointers(checker),
            Self::PrivateFieldExpression(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for ArrayAssignmentTarget<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.elements.check_pointers(checker);
        self.rest.check_pointers(checker);
    }
}

impl CheckPointers for ObjectAssignmentTarget<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.properties.check_pointers(checker);
        self.rest.check_pointers(checker);
    }
}

impl CheckPointers for AssignmentTargetRest<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.target.check_pointers(checker);
    }
}

impl CheckPointers for ArrayAssignmentTargetElement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::Elision(it) => it.check_pointers(checker),
            Self::AssignmentTargetWithDefault(it) => it.check_pointers(checker),
            Self::AssignmentTargetIdentifier(it) => it.check_pointers(checker),
            Self::TSAsExpression(it) => it.check_pointers(checker),
            Self::TSSatisfiesExpression(it) => it.check_pointers(checker),
            Self::TSNonNullExpression(it) => it.check_pointers(checker),
            Self::TSTypeAssertion(it) => it.check_pointers(checker),
            Self::ComputedMemberExpression(it) => it.check_pointers(checker),
            Self::StaticMemberExpression(it) => it.check_pointers(checker),
            Self::PrivateFieldExpression(it) => it.check_pointers(checker),
            Self::ArrayAssignmentTarget(it) => it.check_pointers(checker),
            Self::ObjectAssignmentTarget(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for AssignmentTargetMaybeDefault<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::AssignmentTargetWithDefault(it) => it.check_pointers(checker),
            Self::AssignmentTargetIdentifier(it) => it.check_pointers(checker),
            Self::TSAsExpression(it) => it.check_pointers(checker),
            Self::TSSatisfiesExpression(it) => it.check_pointers(checker),
            Self::TSNonNullExpression(it) => it.check_pointers(checker),
            Self::TSTypeAssertion(it) => it.check_pointers(checker),
            Self::ComputedMemberExpression(it) => it.check_pointers(checker),
            Self::StaticMemberExpression(it) => it.check_pointers(checker),
            Self::PrivateFieldExpression(it) => it.check_pointers(checker),
            Self::ArrayAssignmentTarget(it) => it.check_pointers(checker),
            Self::ObjectAssignmentTarget(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for AssignmentTargetWithDefault<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.binding.check_pointers(checker);
        self.init.check_pointers(checker);
    }
}

impl CheckPointers for AssignmentTargetProperty<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::AssignmentTargetPropertyIdentifier(it) => it.check_pointers(checker),
            Self::AssignmentTargetPropertyProperty(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for AssignmentTargetPropertyIdentifier<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.binding.check_pointers(checker);
        self.init.check_pointers(checker);
    }
}

impl CheckPointers for AssignmentTargetPropertyProperty<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.name.check_pointers(checker);
        self.binding.check_pointers(checker);
    }
}

impl CheckPointers for SequenceExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.expressions.check_pointers(checker);
    }
}

impl CheckPointers for Super {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for AwaitExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.argument.check_pointers(checker);
    }
}

impl CheckPointers for ChainExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.expression.check_pointers(checker);
    }
}

impl CheckPointers for ChainElement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::CallExpression(it) => it.check_pointers(checker),
            Self::TSNonNullExpression(it) => it.check_pointers(checker),
            Self::ComputedMemberExpression(it) => it.check_pointers(checker),
            Self::StaticMemberExpression(it) => it.check_pointers(checker),
            Self::PrivateFieldExpression(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for ParenthesizedExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.expression.check_pointers(checker);
    }
}

impl CheckPointers for Statement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::BlockStatement(it) => it.check_pointers(checker),
            Self::BreakStatement(it) => it.check_pointers(checker),
            Self::ContinueStatement(it) => it.check_pointers(checker),
            Self::DebuggerStatement(it) => it.check_pointers(checker),
            Self::DoWhileStatement(it) => it.check_pointers(checker),
            Self::EmptyStatement(it) => it.check_pointers(checker),
            Self::ExpressionStatement(it) => it.check_pointers(checker),
            Self::ForInStatement(it) => it.check_pointers(checker),
            Self::ForOfStatement(it) => it.check_pointers(checker),
            Self::ForStatement(it) => it.check_pointers(checker),
            Self::IfStatement(it) => it.check_pointers(checker),
            Self::LabeledStatement(it) => it.check_pointers(checker),
            Self::ReturnStatement(it) => it.check_pointers(checker),
            Self::SwitchStatement(it) => it.check_pointers(checker),
            Self::ThrowStatement(it) => it.check_pointers(checker),
            Self::TryStatement(it) => it.check_pointers(checker),
            Self::WhileStatement(it) => it.check_pointers(checker),
            Self::WithStatement(it) => it.check_pointers(checker),
            Self::VariableDeclaration(it) => it.check_pointers(checker),
            Self::FunctionDeclaration(it) => it.check_pointers(checker),
            Self::ClassDeclaration(it) => it.check_pointers(checker),
            Self::TSTypeAliasDeclaration(it) => it.check_pointers(checker),
            Self::TSInterfaceDeclaration(it) => it.check_pointers(checker),
            Self::TSEnumDeclaration(it) => it.check_pointers(checker),
            Self::TSExternalModuleDeclaration(it) => it.check_pointers(checker),
            Self::TSNamespaceDeclaration(it) => it.check_pointers(checker),
            Self::TSGlobalDeclaration(it) => it.check_pointers(checker),
            Self::TSImportEqualsDeclaration(it) => it.check_pointers(checker),
            Self::ImportDeclaration(it) => it.check_pointers(checker),
            Self::ExportAllDeclaration(it) => it.check_pointers(checker),
            Self::ExportDefaultDeclaration(it) => it.check_pointers(checker),
            Self::ExportDeclaration(it) => it.check_pointers(checker),
            Self::ExportNamedDeclaration(it) => it.check_pointers(checker),
            Self::ExportFromDeclaration(it) => it.check_pointers(checker),
            Self::TSExportAssignment(it) => it.check_pointers(checker),
            Self::TSNamespaceExportDeclaration(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for Directive<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.expression.check_pointers(checker);
        self.directive.check_pointers(checker);
    }
}

impl CheckPointers for Hashbang<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.value.check_pointers(checker);
    }
}

impl CheckPointers for BlockStatement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for Declaration<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::VariableDeclaration(it) => it.check_pointers(checker),
            Self::FunctionDeclaration(it) => it.check_pointers(checker),
            Self::ClassDeclaration(it) => it.check_pointers(checker),
            Self::TSTypeAliasDeclaration(it) => it.check_pointers(checker),
            Self::TSInterfaceDeclaration(it) => it.check_pointers(checker),
            Self::TSEnumDeclaration(it) => it.check_pointers(checker),
            Self::TSExternalModuleDeclaration(it) => it.check_pointers(checker),
            Self::TSNamespaceDeclaration(it) => it.check_pointers(checker),
            Self::TSGlobalDeclaration(it) => it.check_pointers(checker),
            Self::TSImportEqualsDeclaration(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for VariableDeclaration<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.declarations.check_pointers(checker);
    }
}

impl CheckPointers for VariableDeclarator<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.id.check_pointers(checker);
        self.type_annotation.check_pointers(checker);
        self.init.check_pointers(checker);
    }
}

impl CheckPointers for EmptyStatement {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for ExpressionStatement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.expression.check_pointers(checker);
    }
}

impl CheckPointers for IfStatement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.test.check_pointers(checker);
        self.consequent.check_pointers(checker);
        self.alternate.check_pointers(checker);
    }
}

impl CheckPointers for DoWhileStatement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.body.check_pointers(checker);
        self.test.check_pointers(checker);
    }
}

impl CheckPointers for WhileStatement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.test.check_pointers(checker);
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for ForStatement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.init.check_pointers(checker);
        self.test.check_pointers(checker);
        self.update.check_pointers(checker);
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for ForStatementInit<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::VariableDeclaration(it) => it.check_pointers(checker),
            Self::BooleanLiteral(it) => it.check_pointers(checker),
            Self::NullLiteral(it) => it.check_pointers(checker),
            Self::NumericLiteral(it) => it.check_pointers(checker),
            Self::BigIntLiteral(it) => it.check_pointers(checker),
            Self::RegExpLiteral(it) => it.check_pointers(checker),
            Self::StringLiteral(it) => it.check_pointers(checker),
            Self::TemplateLiteral(it) => it.check_pointers(checker),
            Self::Identifier(it) => it.check_pointers(checker),
            Self::Super(it) => it.check_pointers(checker),
            Self::ArrayExpression(it) => it.check_pointers(checker),
            Self::ArrowFunctionExpression(it) => it.check_pointers(checker),
            Self::AssignmentExpression(it) => it.check_pointers(checker),
            Self::AwaitExpression(it) => it.check_pointers(checker),
            Self::BinaryExpression(it) => it.check_pointers(checker),
            Self::CallExpression(it) => it.check_pointers(checker),
            Self::ChainExpression(it) => it.check_pointers(checker),
            Self::ClassExpression(it) => it.check_pointers(checker),
            Self::ConditionalExpression(it) => it.check_pointers(checker),
            Self::FunctionExpression(it) => it.check_pointers(checker),
            Self::ImportExpression(it) => it.check_pointers(checker),
            Self::LogicalExpression(it) => it.check_pointers(checker),
            Self::NewExpression(it) => it.check_pointers(checker),
            Self::ObjectExpression(it) => it.check_pointers(checker),
            Self::ParenthesizedExpression(it) => it.check_pointers(checker),
            Self::SequenceExpression(it) => it.check_pointers(checker),
            Self::TaggedTemplateExpression(it) => it.check_pointers(checker),
            Self::ThisExpression(it) => it.check_pointers(checker),
            Self::UnaryExpression(it) => it.check_pointers(checker),
            Self::UpdateExpression(it) => it.check_pointers(checker),
            Self::YieldExpression(it) => it.check_pointers(checker),
            Self::PrivateInExpression(it) => it.check_pointers(checker),
            Self::ImportMeta(it) => it.check_pointers(checker),
            Self::NewTarget(it) => it.check_pointers(checker),
            Self::JSXElement(it) => it.check_pointers(checker),
            Self::JSXFragment(it) => it.check_pointers(checker),
            Self::TSAsExpression(it) => it.check_pointers(checker),
            Self::TSSatisfiesExpression(it) => it.check_pointers(checker),
            Self::TSTypeAssertion(it) => it.check_pointers(checker),
            Self::TSNonNullExpression(it) => it.check_pointers(checker),
            Self::TSInstantiationExpression(it) => it.check_pointers(checker),
            Self::V8IntrinsicExpression(it) => it.check_pointers(checker),
            Self::ComputedMemberExpression(it) => it.check_pointers(checker),
            Self::StaticMemberExpression(it) => it.check_pointers(checker),
            Self::PrivateFieldExpression(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for ForInStatement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.left.check_pointers(checker);
        self.right.check_pointers(checker);
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for ForStatementLeft<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::VariableDeclaration(it) => it.check_pointers(checker),
            Self::AssignmentTargetIdentifier(it) => it.check_pointers(checker),
            Self::TSAsExpression(it) => it.check_pointers(checker),
            Self::TSSatisfiesExpression(it) => it.check_pointers(checker),
            Self::TSNonNullExpression(it) => it.check_pointers(checker),
            Self::TSTypeAssertion(it) => it.check_pointers(checker),
            Self::ComputedMemberExpression(it) => it.check_pointers(checker),
            Self::StaticMemberExpression(it) => it.check_pointers(checker),
            Self::PrivateFieldExpression(it) => it.check_pointers(checker),
            Self::ArrayAssignmentTarget(it) => it.check_pointers(checker),
            Self::ObjectAssignmentTarget(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for ForOfStatement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.left.check_pointers(checker);
        self.right.check_pointers(checker);
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for ContinueStatement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.label.check_pointers(checker);
    }
}

impl CheckPointers for BreakStatement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.label.check_pointers(checker);
    }
}

impl CheckPointers for ReturnStatement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.argument.check_pointers(checker);
    }
}

impl CheckPointers for WithStatement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.object.check_pointers(checker);
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for SwitchStatement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.discriminant.check_pointers(checker);
        self.cases.check_pointers(checker);
    }
}

impl CheckPointers for SwitchCase<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.test.check_pointers(checker);
        self.consequent.check_pointers(checker);
    }
}

impl CheckPointers for LabeledStatement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.label.check_pointers(checker);
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for ThrowStatement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.argument.check_pointers(checker);
    }
}

impl CheckPointers for TryStatement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.block.check_pointers(checker);
        self.handler.check_pointers(checker);
        self.finalizer.check_pointers(checker);
    }
}

impl CheckPointers for CatchClause<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.param.check_pointers(checker);
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for CatchParameter<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.pattern.check_pointers(checker);
        self.type_annotation.check_pointers(checker);
    }
}

impl CheckPointers for DebuggerStatement {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for BindingPattern<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::BindingIdentifier(it) => it.check_pointers(checker),
            Self::ObjectPattern(it) => it.check_pointers(checker),
            Self::ArrayPattern(it) => it.check_pointers(checker),
            Self::AssignmentPattern(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for AssignmentPattern<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.left.check_pointers(checker);
        self.right.check_pointers(checker);
    }
}

impl CheckPointers for ObjectPattern<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.properties.check_pointers(checker);
        self.rest.check_pointers(checker);
    }
}

impl CheckPointers for BindingProperty<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.key.check_pointers(checker);
        self.value.check_pointers(checker);
    }
}

impl CheckPointers for ArrayPattern<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.elements.check_pointers(checker);
        self.rest.check_pointers(checker);
    }
}

impl CheckPointers for ArrayPatternElement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::Elision(it) => it.check_pointers(checker),
            Self::BindingIdentifier(it) => it.check_pointers(checker),
            Self::ObjectPattern(it) => it.check_pointers(checker),
            Self::ArrayPattern(it) => it.check_pointers(checker),
            Self::AssignmentPattern(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for BindingRestElement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.argument.check_pointers(checker);
    }
}

impl CheckPointers for Function<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.id.check_pointers(checker);
        self.type_parameters.check_pointers(checker);
        self.this_param.check_pointers(checker);
        self.params.check_pointers(checker);
        self.return_type.check_pointers(checker);
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for FormalParameters<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.items.check_pointers(checker);
        self.rest.check_pointers(checker);
    }
}

impl CheckPointers for FormalParameter<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.decorators.check_pointers(checker);
        self.pattern.check_pointers(checker);
        self.type_annotation.check_pointers(checker);
        self.initializer.check_pointers(checker);
    }
}

impl CheckPointers for FormalParameterRest<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.decorators.check_pointers(checker);
        self.rest.check_pointers(checker);
        self.type_annotation.check_pointers(checker);
    }
}

impl CheckPointers for FunctionBody<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.directives.check_pointers(checker);
        self.statements.check_pointers(checker);
    }
}

impl CheckPointers for ArrowFunctionBody<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::FunctionBody(it) => it.check_pointers(checker),
            Self::BooleanLiteral(it) => it.check_pointers(checker),
            Self::NullLiteral(it) => it.check_pointers(checker),
            Self::NumericLiteral(it) => it.check_pointers(checker),
            Self::BigIntLiteral(it) => it.check_pointers(checker),
            Self::RegExpLiteral(it) => it.check_pointers(checker),
            Self::StringLiteral(it) => it.check_pointers(checker),
            Self::TemplateLiteral(it) => it.check_pointers(checker),
            Self::Identifier(it) => it.check_pointers(checker),
            Self::Super(it) => it.check_pointers(checker),
            Self::ArrayExpression(it) => it.check_pointers(checker),
            Self::ArrowFunctionExpression(it) => it.check_pointers(checker),
            Self::AssignmentExpression(it) => it.check_pointers(checker),
            Self::AwaitExpression(it) => it.check_pointers(checker),
            Self::BinaryExpression(it) => it.check_pointers(checker),
            Self::CallExpression(it) => it.check_pointers(checker),
            Self::ChainExpression(it) => it.check_pointers(checker),
            Self::ClassExpression(it) => it.check_pointers(checker),
            Self::ConditionalExpression(it) => it.check_pointers(checker),
            Self::FunctionExpression(it) => it.check_pointers(checker),
            Self::ImportExpression(it) => it.check_pointers(checker),
            Self::LogicalExpression(it) => it.check_pointers(checker),
            Self::NewExpression(it) => it.check_pointers(checker),
            Self::ObjectExpression(it) => it.check_pointers(checker),
            Self::ParenthesizedExpression(it) => it.check_pointers(checker),
            Self::SequenceExpression(it) => it.check_pointers(checker),
            Self::TaggedTemplateExpression(it) => it.check_pointers(checker),
            Self::ThisExpression(it) => it.check_pointers(checker),
            Self::UnaryExpression(it) => it.check_pointers(checker),
            Self::UpdateExpression(it) => it.check_pointers(checker),
            Self::YieldExpression(it) => it.check_pointers(checker),
            Self::PrivateInExpression(it) => it.check_pointers(checker),
            Self::ImportMeta(it) => it.check_pointers(checker),
            Self::NewTarget(it) => it.check_pointers(checker),
            Self::JSXElement(it) => it.check_pointers(checker),
            Self::JSXFragment(it) => it.check_pointers(checker),
            Self::TSAsExpression(it) => it.check_pointers(checker),
            Self::TSSatisfiesExpression(it) => it.check_pointers(checker),
            Self::TSTypeAssertion(it) => it.check_pointers(checker),
            Self::TSNonNullExpression(it) => it.check_pointers(checker),
            Self::TSInstantiationExpression(it) => it.check_pointers(checker),
            Self::V8IntrinsicExpression(it) => it.check_pointers(checker),
            Self::ComputedMemberExpression(it) => it.check_pointers(checker),
            Self::StaticMemberExpression(it) => it.check_pointers(checker),
            Self::PrivateFieldExpression(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for ArrowFunctionExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.type_parameters.check_pointers(checker);
        self.params.check_pointers(checker);
        self.return_type.check_pointers(checker);
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for YieldExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.argument.check_pointers(checker);
    }
}

impl CheckPointers for Class<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.decorators.check_pointers(checker);
        self.id.check_pointers(checker);
        self.type_parameters.check_pointers(checker);
        self.heritage.check_pointers(checker);
        self.implements.check_pointers(checker);
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for ClassHeritage<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.expression.check_pointers(checker);
        self.type_arguments.check_pointers(checker);
    }
}

impl CheckPointers for ClassBody<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for ClassElement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::StaticBlock(it) => it.check_pointers(checker),
            Self::MethodDefinition(it) => it.check_pointers(checker),
            Self::PropertyDefinition(it) => it.check_pointers(checker),
            Self::AccessorProperty(it) => it.check_pointers(checker),
            Self::TSIndexSignature(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for MethodDefinition<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.decorators.check_pointers(checker);
        self.key.check_pointers(checker);
        self.value.check_pointers(checker);
    }
}

impl CheckPointers for PropertyDefinition<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.decorators.check_pointers(checker);
        self.key.check_pointers(checker);
        self.type_annotation.check_pointers(checker);
        self.value.check_pointers(checker);
    }
}

impl CheckPointers for PrivateIdentifier<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.name.check_pointers(checker);
    }
}

impl CheckPointers for StaticBlock<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for AccessorProperty<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.decorators.check_pointers(checker);
        self.key.check_pointers(checker);
        self.type_annotation.check_pointers(checker);
        self.value.check_pointers(checker);
    }
}

impl CheckPointers for ImportExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.source.check_pointers(checker);
        self.options.check_pointers(checker);
    }
}

impl CheckPointers for ImportDeclaration<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.specifiers.check_pointers(checker);
        self.source.check_pointers(checker);
        self.with_clause.check_pointers(checker);
    }
}

impl CheckPointers for ImportDeclarationSpecifier<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::ImportSpecifier(it) => it.check_pointers(checker),
            Self::ImportDefaultSpecifier(it) => it.check_pointers(checker),
            Self::ImportNamespaceSpecifier(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for ImportSpecifier<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.imported.check_pointers(checker);
        self.local.check_pointers(checker);
    }
}

impl CheckPointers for ImportDefaultSpecifier<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.local.check_pointers(checker);
    }
}

impl CheckPointers for ImportNamespaceSpecifier<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.local.check_pointers(checker);
    }
}

impl CheckPointers for WithClause<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.with_entries.check_pointers(checker);
    }
}

impl CheckPointers for ImportAttribute<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.key.check_pointers(checker);
        self.value.check_pointers(checker);
    }
}

impl CheckPointers for ImportAttributeKey<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::Identifier(it) => it.check_pointers(checker),
            Self::StringLiteral(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for ExportDeclaration<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.declaration.check_pointers(checker);
    }
}

impl CheckPointers for ExportNamedDeclaration<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.specifiers.check_pointers(checker);
    }
}

impl CheckPointers for ExportFromDeclaration<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.specifiers.check_pointers(checker);
        self.source.check_pointers(checker);
        self.with_clause.check_pointers(checker);
    }
}

impl CheckPointers for ExportDefaultDeclaration<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.declaration.check_pointers(checker);
    }
}

impl CheckPointers for ExportAllDeclaration<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.exported.check_pointers(checker);
        self.source.check_pointers(checker);
        self.with_clause.check_pointers(checker);
    }
}

impl CheckPointers for ExportSpecifier<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.local.check_pointers(checker);
        self.exported.check_pointers(checker);
    }
}

impl CheckPointers for ExportDefaultDeclarationKind<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::FunctionDeclaration(it) => it.check_pointers(checker),
            Self::ClassDeclaration(it) => it.check_pointers(checker),
            Self::TSInterfaceDeclaration(it) => it.check_pointers(checker),
            Self::BooleanLiteral(it) => it.check_pointers(checker),
            Self::NullLiteral(it) => it.check_pointers(checker),
            Self::NumericLiteral(it) => it.check_pointers(checker),
            Self::BigIntLiteral(it) => it.check_pointers(checker),
            Self::RegExpLiteral(it) => it.check_pointers(checker),
            Self::StringLiteral(it) => it.check_pointers(checker),
            Self::TemplateLiteral(it) => it.check_pointers(checker),
            Self::Identifier(it) => it.check_pointers(checker),
            Self::Super(it) => it.check_pointers(checker),
            Self::ArrayExpression(it) => it.check_pointers(checker),
            Self::ArrowFunctionExpression(it) => it.check_pointers(checker),
            Self::AssignmentExpression(it) => it.check_pointers(checker),
            Self::AwaitExpression(it) => it.check_pointers(checker),
            Self::BinaryExpression(it) => it.check_pointers(checker),
            Self::CallExpression(it) => it.check_pointers(checker),
            Self::ChainExpression(it) => it.check_pointers(checker),
            Self::ClassExpression(it) => it.check_pointers(checker),
            Self::ConditionalExpression(it) => it.check_pointers(checker),
            Self::FunctionExpression(it) => it.check_pointers(checker),
            Self::ImportExpression(it) => it.check_pointers(checker),
            Self::LogicalExpression(it) => it.check_pointers(checker),
            Self::NewExpression(it) => it.check_pointers(checker),
            Self::ObjectExpression(it) => it.check_pointers(checker),
            Self::ParenthesizedExpression(it) => it.check_pointers(checker),
            Self::SequenceExpression(it) => it.check_pointers(checker),
            Self::TaggedTemplateExpression(it) => it.check_pointers(checker),
            Self::ThisExpression(it) => it.check_pointers(checker),
            Self::UnaryExpression(it) => it.check_pointers(checker),
            Self::UpdateExpression(it) => it.check_pointers(checker),
            Self::YieldExpression(it) => it.check_pointers(checker),
            Self::PrivateInExpression(it) => it.check_pointers(checker),
            Self::ImportMeta(it) => it.check_pointers(checker),
            Self::NewTarget(it) => it.check_pointers(checker),
            Self::JSXElement(it) => it.check_pointers(checker),
            Self::JSXFragment(it) => it.check_pointers(checker),
            Self::TSAsExpression(it) => it.check_pointers(checker),
            Self::TSSatisfiesExpression(it) => it.check_pointers(checker),
            Self::TSTypeAssertion(it) => it.check_pointers(checker),
            Self::TSNonNullExpression(it) => it.check_pointers(checker),
            Self::TSInstantiationExpression(it) => it.check_pointers(checker),
            Self::V8IntrinsicExpression(it) => it.check_pointers(checker),
            Self::ComputedMemberExpression(it) => it.check_pointers(checker),
            Self::StaticMemberExpression(it) => it.check_pointers(checker),
            Self::PrivateFieldExpression(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for ModuleExportName<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::IdentifierName(it) => it.check_pointers(checker),
            Self::IdentifierReference(it) => it.check_pointers(checker),
            Self::StringLiteral(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for V8IntrinsicExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.name.check_pointers(checker);
        self.arguments.check_pointers(checker);
    }
}

impl CheckPointers for BooleanLiteral {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for NullLiteral {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for NumericLiteral<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.raw.check_pointers(checker);
    }
}

impl CheckPointers for StringLiteral<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.value.check_pointers(checker);
        self.raw.check_pointers(checker);
    }
}

impl CheckPointers for BigIntLiteral<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.value.check_pointers(checker);
        self.raw.check_pointers(checker);
    }
}

impl CheckPointers for RegExpLiteral<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.regex.check_pointers(checker);
        self.raw.check_pointers(checker);
    }
}

impl CheckPointers for RegExp<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.pattern.check_pointers(checker);
    }
}

impl CheckPointers for RegExpPattern<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.text.check_pointers(checker);
        #[cfg(feature = "regular_expression")]
        self.pattern.check_pointers(checker);
    }
}

impl CheckPointers for JSXElement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.opening_element.check_pointers(checker);
        self.children.check_pointers(checker);
        self.closing_element.check_pointers(checker);
    }
}

impl CheckPointers for JSXOpeningElement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.name.check_pointers(checker);
        self.type_arguments.check_pointers(checker);
        self.attributes.check_pointers(checker);
    }
}

impl CheckPointers for JSXClosingElement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.name.check_pointers(checker);
    }
}

impl CheckPointers for JSXFragment<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.children.check_pointers(checker);
    }
}

impl CheckPointers for JSXElementName<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::Identifier(it) => it.check_pointers(checker),
            Self::IdentifierReference(it) => it.check_pointers(checker),
            Self::NamespacedName(it) => it.check_pointers(checker),
            Self::MemberExpression(it) => it.check_pointers(checker),
            Self::ThisExpression(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for JSXNamespacedName<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.namespace.check_pointers(checker);
        self.name.check_pointers(checker);
    }
}

impl CheckPointers for JSXMemberExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.object.check_pointers(checker);
        self.property.check_pointers(checker);
    }
}

impl CheckPointers for JSXMemberExpressionObject<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::IdentifierReference(it) => it.check_pointers(checker),
            Self::MemberExpression(it) => it.check_pointers(checker),
            Self::ThisExpression(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for JSXExpressionContainer<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.expression.check_pointers(checker);
    }
}

impl CheckPointers for JSXExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::EmptyExpression(it) => it.check_pointers(checker),
            Self::BooleanLiteral(it) => it.check_pointers(checker),
            Self::NullLiteral(it) => it.check_pointers(checker),
            Self::NumericLiteral(it) => it.check_pointers(checker),
            Self::BigIntLiteral(it) => it.check_pointers(checker),
            Self::RegExpLiteral(it) => it.check_pointers(checker),
            Self::StringLiteral(it) => it.check_pointers(checker),
            Self::TemplateLiteral(it) => it.check_pointers(checker),
            Self::Identifier(it) => it.check_pointers(checker),
            Self::Super(it) => it.check_pointers(checker),
            Self::ArrayExpression(it) => it.check_pointers(checker),
            Self::ArrowFunctionExpression(it) => it.check_pointers(checker),
            Self::AssignmentExpression(it) => it.check_pointers(checker),
            Self::AwaitExpression(it) => it.check_pointers(checker),
            Self::BinaryExpression(it) => it.check_pointers(checker),
            Self::CallExpression(it) => it.check_pointers(checker),
            Self::ChainExpression(it) => it.check_pointers(checker),
            Self::ClassExpression(it) => it.check_pointers(checker),
            Self::ConditionalExpression(it) => it.check_pointers(checker),
            Self::FunctionExpression(it) => it.check_pointers(checker),
            Self::ImportExpression(it) => it.check_pointers(checker),
            Self::LogicalExpression(it) => it.check_pointers(checker),
            Self::NewExpression(it) => it.check_pointers(checker),
            Self::ObjectExpression(it) => it.check_pointers(checker),
            Self::ParenthesizedExpression(it) => it.check_pointers(checker),
            Self::SequenceExpression(it) => it.check_pointers(checker),
            Self::TaggedTemplateExpression(it) => it.check_pointers(checker),
            Self::ThisExpression(it) => it.check_pointers(checker),
            Self::UnaryExpression(it) => it.check_pointers(checker),
            Self::UpdateExpression(it) => it.check_pointers(checker),
            Self::YieldExpression(it) => it.check_pointers(checker),
            Self::PrivateInExpression(it) => it.check_pointers(checker),
            Self::ImportMeta(it) => it.check_pointers(checker),
            Self::NewTarget(it) => it.check_pointers(checker),
            Self::JSXElement(it) => it.check_pointers(checker),
            Self::JSXFragment(it) => it.check_pointers(checker),
            Self::TSAsExpression(it) => it.check_pointers(checker),
            Self::TSSatisfiesExpression(it) => it.check_pointers(checker),
            Self::TSTypeAssertion(it) => it.check_pointers(checker),
            Self::TSNonNullExpression(it) => it.check_pointers(checker),
            Self::TSInstantiationExpression(it) => it.check_pointers(checker),
            Self::V8IntrinsicExpression(it) => it.check_pointers(checker),
            Self::ComputedMemberExpression(it) => it.check_pointers(checker),
            Self::StaticMemberExpression(it) => it.check_pointers(checker),
            Self::PrivateFieldExpression(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for JSXEmptyExpression {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for JSXAttributeItem<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::Attribute(it) => it.check_pointers(checker),
            Self::SpreadAttribute(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for JSXAttribute<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.name.check_pointers(checker);
        self.value.check_pointers(checker);
    }
}

impl CheckPointers for JSXSpreadAttribute<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.argument.check_pointers(checker);
    }
}

impl CheckPointers for JSXAttributeName<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::Identifier(it) => it.check_pointers(checker),
            Self::NamespacedName(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for JSXAttributeValue<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::StringLiteral(it) => it.check_pointers(checker),
            Self::ExpressionContainer(it) => it.check_pointers(checker),
            Self::Element(it) => it.check_pointers(checker),
            Self::Fragment(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for JSXIdentifier<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.name.check_pointers(checker);
    }
}

impl CheckPointers for JSXChild<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::Text(it) => it.check_pointers(checker),
            Self::Element(it) => it.check_pointers(checker),
            Self::Fragment(it) => it.check_pointers(checker),
            Self::ExpressionContainer(it) => it.check_pointers(checker),
            Self::Spread(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for JSXSpreadChild<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.expression.check_pointers(checker);
    }
}

impl CheckPointers for JSXText<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.value.check_pointers(checker);
        self.raw.check_pointers(checker);
    }
}

impl CheckPointers for TSThisParameter<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.type_annotation.check_pointers(checker);
    }
}

impl CheckPointers for TSEnumDeclaration<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.id.check_pointers(checker);
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for TSEnumBody<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.members.check_pointers(checker);
    }
}

impl CheckPointers for TSEnumMember<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.id.check_pointers(checker);
        self.initializer.check_pointers(checker);
    }
}

impl CheckPointers for TSEnumMemberName<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::Identifier(it) => it.check_pointers(checker),
            Self::String(it) => it.check_pointers(checker),
            Self::ComputedString(it) => it.check_pointers(checker),
            Self::ComputedTemplateString(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for TSTypeAnnotation<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.type_annotation.check_pointers(checker);
    }
}

impl CheckPointers for TSLiteralType<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.literal.check_pointers(checker);
    }
}

impl CheckPointers for TSLiteral<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::BooleanLiteral(it) => it.check_pointers(checker),
            Self::NumericLiteral(it) => it.check_pointers(checker),
            Self::BigIntLiteral(it) => it.check_pointers(checker),
            Self::StringLiteral(it) => it.check_pointers(checker),
            Self::TemplateLiteral(it) => it.check_pointers(checker),
            Self::UnaryExpression(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for TSType<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::TSAnyKeyword(it) => it.check_pointers(checker),
            Self::TSBigIntKeyword(it) => it.check_pointers(checker),
            Self::TSBooleanKeyword(it) => it.check_pointers(checker),
            Self::TSIntrinsicKeyword(it) => it.check_pointers(checker),
            Self::TSNeverKeyword(it) => it.check_pointers(checker),
            Self::TSNullKeyword(it) => it.check_pointers(checker),
            Self::TSNumberKeyword(it) => it.check_pointers(checker),
            Self::TSObjectKeyword(it) => it.check_pointers(checker),
            Self::TSStringKeyword(it) => it.check_pointers(checker),
            Self::TSSymbolKeyword(it) => it.check_pointers(checker),
            Self::TSUndefinedKeyword(it) => it.check_pointers(checker),
            Self::TSUnknownKeyword(it) => it.check_pointers(checker),
            Self::TSVoidKeyword(it) => it.check_pointers(checker),
            Self::TSArrayType(it) => it.check_pointers(checker),
            Self::TSConditionalType(it) => it.check_pointers(checker),
            Self::TSConstructorType(it) => it.check_pointers(checker),
            Self::TSFunctionType(it) => it.check_pointers(checker),
            Self::TSImportType(it) => it.check_pointers(checker),
            Self::TSIndexedAccessType(it) => it.check_pointers(checker),
            Self::TSInferType(it) => it.check_pointers(checker),
            Self::TSIntersectionType(it) => it.check_pointers(checker),
            Self::TSLiteralType(it) => it.check_pointers(checker),
            Self::TSMappedType(it) => it.check_pointers(checker),
            Self::TSNamedTupleMember(it) => it.check_pointers(checker),
            Self::TSTemplateLiteralType(it) => it.check_pointers(checker),
            Self::TSThisType(it) => it.check_pointers(checker),
            Self::TSTupleType(it) => it.check_pointers(checker),
            Self::TSTypeLiteral(it) => it.check_pointers(checker),
            Self::TSTypeOperatorType(it) => it.check_pointers(checker),
            Self::TSTypePredicate(it) => it.check_pointers(checker),
            Self::TSTypeQuery(it) => it.check_pointers(checker),
            Self::TSTypeReference(it) => it.check_pointers(checker),
            Self::TSUnionType(it) => it.check_pointers(checker),
            Self::TSParenthesizedType(it) => it.check_pointers(checker),
            Self::JSDocNullableType(it) => it.check_pointers(checker),
            Self::JSDocNonNullableType(it) => it.check_pointers(checker),
            Self::JSDocUnknownType(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for TSConditionalType<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.check_type.check_pointers(checker);
        self.extends_type.check_pointers(checker);
        self.true_type.check_pointers(checker);
        self.false_type.check_pointers(checker);
    }
}

impl CheckPointers for TSUnionType<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.types.check_pointers(checker);
    }
}

impl CheckPointers for TSIntersectionType<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.types.check_pointers(checker);
    }
}

impl CheckPointers for TSParenthesizedType<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.type_annotation.check_pointers(checker);
    }
}

impl CheckPointers for TSTypeOperator<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.type_annotation.check_pointers(checker);
    }
}

impl CheckPointers for TSArrayType<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.element_type.check_pointers(checker);
    }
}

impl CheckPointers for TSIndexedAccessType<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.object_type.check_pointers(checker);
        self.index_type.check_pointers(checker);
    }
}

impl CheckPointers for TSTupleType<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.element_types.check_pointers(checker);
    }
}

impl CheckPointers for TSNamedTupleMember<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.label.check_pointers(checker);
        self.element_type.check_pointers(checker);
    }
}

impl CheckPointers for TSOptionalType<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.type_annotation.check_pointers(checker);
    }
}

impl CheckPointers for TSRestType<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.type_annotation.check_pointers(checker);
    }
}

impl CheckPointers for TSTupleElement<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::TSOptionalType(it) => it.check_pointers(checker),
            Self::TSRestType(it) => it.check_pointers(checker),
            Self::TSAnyKeyword(it) => it.check_pointers(checker),
            Self::TSBigIntKeyword(it) => it.check_pointers(checker),
            Self::TSBooleanKeyword(it) => it.check_pointers(checker),
            Self::TSIntrinsicKeyword(it) => it.check_pointers(checker),
            Self::TSNeverKeyword(it) => it.check_pointers(checker),
            Self::TSNullKeyword(it) => it.check_pointers(checker),
            Self::TSNumberKeyword(it) => it.check_pointers(checker),
            Self::TSObjectKeyword(it) => it.check_pointers(checker),
            Self::TSStringKeyword(it) => it.check_pointers(checker),
            Self::TSSymbolKeyword(it) => it.check_pointers(checker),
            Self::TSUndefinedKeyword(it) => it.check_pointers(checker),
            Self::TSUnknownKeyword(it) => it.check_pointers(checker),
            Self::TSVoidKeyword(it) => it.check_pointers(checker),
            Self::TSArrayType(it) => it.check_pointers(checker),
            Self::TSConditionalType(it) => it.check_pointers(checker),
            Self::TSConstructorType(it) => it.check_pointers(checker),
            Self::TSFunctionType(it) => it.check_pointers(checker),
            Self::TSImportType(it) => it.check_pointers(checker),
            Self::TSIndexedAccessType(it) => it.check_pointers(checker),
            Self::TSInferType(it) => it.check_pointers(checker),
            Self::TSIntersectionType(it) => it.check_pointers(checker),
            Self::TSLiteralType(it) => it.check_pointers(checker),
            Self::TSMappedType(it) => it.check_pointers(checker),
            Self::TSNamedTupleMember(it) => it.check_pointers(checker),
            Self::TSTemplateLiteralType(it) => it.check_pointers(checker),
            Self::TSThisType(it) => it.check_pointers(checker),
            Self::TSTupleType(it) => it.check_pointers(checker),
            Self::TSTypeLiteral(it) => it.check_pointers(checker),
            Self::TSTypeOperatorType(it) => it.check_pointers(checker),
            Self::TSTypePredicate(it) => it.check_pointers(checker),
            Self::TSTypeQuery(it) => it.check_pointers(checker),
            Self::TSTypeReference(it) => it.check_pointers(checker),
            Self::TSUnionType(it) => it.check_pointers(checker),
            Self::TSParenthesizedType(it) => it.check_pointers(checker),
            Self::JSDocNullableType(it) => it.check_pointers(checker),
            Self::JSDocNonNullableType(it) => it.check_pointers(checker),
            Self::JSDocUnknownType(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for TSAnyKeyword {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for TSStringKeyword {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for TSBooleanKeyword {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for TSNumberKeyword {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for TSNeverKeyword {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for TSIntrinsicKeyword {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for TSUnknownKeyword {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for TSNullKeyword {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for TSUndefinedKeyword {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for TSVoidKeyword {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for TSSymbolKeyword {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for TSThisType {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for TSObjectKeyword {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for TSBigIntKeyword {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for TSTypeReference<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.type_name.check_pointers(checker);
        self.type_arguments.check_pointers(checker);
    }
}

impl CheckPointers for TSTypeName<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::IdentifierReference(it) => it.check_pointers(checker),
            Self::QualifiedName(it) => it.check_pointers(checker),
            Self::ThisExpression(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for TSQualifiedName<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.left.check_pointers(checker);
        self.right.check_pointers(checker);
    }
}

impl CheckPointers for TSTypeParameterInstantiation<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.params.check_pointers(checker);
    }
}

impl CheckPointers for TSTypeParameter<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.name.check_pointers(checker);
        self.constraint.check_pointers(checker);
        self.default.check_pointers(checker);
    }
}

impl CheckPointers for TSTypeParameterDeclaration<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.params.check_pointers(checker);
    }
}

impl CheckPointers for TSTypeAliasDeclaration<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.id.check_pointers(checker);
        self.type_parameters.check_pointers(checker);
        self.type_annotation.check_pointers(checker);
    }
}

impl CheckPointers for TSClassImplements<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.expression.check_pointers(checker);
        self.type_arguments.check_pointers(checker);
    }
}

impl CheckPointers for TSInterfaceDeclaration<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.id.check_pointers(checker);
        self.type_parameters.check_pointers(checker);
        self.extends.check_pointers(checker);
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for TSInterfaceBody<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for TSPropertySignature<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.key.check_pointers(checker);
        self.type_annotation.check_pointers(checker);
    }
}

impl CheckPointers for TSSignature<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::TSIndexSignature(it) => it.check_pointers(checker),
            Self::TSPropertySignature(it) => it.check_pointers(checker),
            Self::TSCallSignatureDeclaration(it) => it.check_pointers(checker),
            Self::TSConstructSignatureDeclaration(it) => it.check_pointers(checker),
            Self::TSMethodSignature(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for TSIndexSignature<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.parameter.check_pointers(checker);
        self.type_annotation.check_pointers(checker);
    }
}

impl CheckPointers for TSCallSignatureDeclaration<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.type_parameters.check_pointers(checker);
        self.this_param.check_pointers(checker);
        self.params.check_pointers(checker);
        self.return_type.check_pointers(checker);
    }
}

impl CheckPointers for TSMethodSignature<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.key.check_pointers(checker);
        self.type_parameters.check_pointers(checker);
        self.this_param.check_pointers(checker);
        self.params.check_pointers(checker);
        self.return_type.check_pointers(checker);
    }
}

impl CheckPointers for TSConstructSignatureDeclaration<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.type_parameters.check_pointers(checker);
        self.params.check_pointers(checker);
        self.return_type.check_pointers(checker);
    }
}

impl CheckPointers for TSIndexSignatureName<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.name.check_pointers(checker);
        self.type_annotation.check_pointers(checker);
    }
}

impl CheckPointers for TSInterfaceHeritage<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.type_name.check_pointers(checker);
        self.type_arguments.check_pointers(checker);
    }
}

impl CheckPointers for TSTypePredicate<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.parameter_name.check_pointers(checker);
        self.type_annotation.check_pointers(checker);
    }
}

impl CheckPointers for TSTypePredicateName<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::Identifier(it) => it.check_pointers(checker),
            Self::This(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for TSExternalModuleDeclaration<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.id.check_pointers(checker);
        self.attributes.check_pointers(checker);
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for TSNamespaceDeclaration<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.id.check_pointers(checker);
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for TSNamespaceDeclarationBody<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::TSNamespaceDeclaration(it) => it.check_pointers(checker),
            Self::TSModuleBlock(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for TSGlobalDeclaration<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for TSModuleBlock<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.directives.check_pointers(checker);
        self.body.check_pointers(checker);
    }
}

impl CheckPointers for TSTypeLiteral<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.members.check_pointers(checker);
    }
}

impl CheckPointers for TSInferType<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.type_parameter.check_pointers(checker);
    }
}

impl CheckPointers for TSTypeQuery<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.expr_name.check_pointers(checker);
        self.type_arguments.check_pointers(checker);
    }
}

impl CheckPointers for TSTypeQueryExprName<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::TSImportType(it) => it.check_pointers(checker),
            Self::IdentifierReference(it) => it.check_pointers(checker),
            Self::QualifiedName(it) => it.check_pointers(checker),
            Self::ThisExpression(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for TSTypeQueryName<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::IdentifierReference(it) => it.check_pointers(checker),
            Self::QualifiedName(it) => it.check_pointers(checker),
            Self::ThisExpression(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for TSTypeQueryQualifiedName<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.left.check_pointers(checker);
        self.right.check_pointers(checker);
    }
}

impl CheckPointers for TSTypeQueryQualifiedNameRight<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::IdentifierName(it) => it.check_pointers(checker),
            Self::PrivateIdentifier(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for TSImportType<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.source.check_pointers(checker);
        self.options.check_pointers(checker);
        self.qualifier.check_pointers(checker);
        self.type_arguments.check_pointers(checker);
    }
}

impl CheckPointers for TSImportTypeQualifier<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::Identifier(it) => it.check_pointers(checker),
            Self::QualifiedName(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for TSImportTypeQualifiedName<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.left.check_pointers(checker);
        self.right.check_pointers(checker);
    }
}

impl CheckPointers for TSFunctionType<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.type_parameters.check_pointers(checker);
        self.this_param.check_pointers(checker);
        self.params.check_pointers(checker);
        self.return_type.check_pointers(checker);
    }
}

impl CheckPointers for TSConstructorType<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.type_parameters.check_pointers(checker);
        self.params.check_pointers(checker);
        self.return_type.check_pointers(checker);
    }
}

impl CheckPointers for TSMappedType<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.key.check_pointers(checker);
        self.constraint.check_pointers(checker);
        self.name_type.check_pointers(checker);
        self.type_annotation.check_pointers(checker);
    }
}

impl CheckPointers for TSTemplateLiteralType<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.quasis.check_pointers(checker);
        self.types.check_pointers(checker);
    }
}

impl CheckPointers for TSAsExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.expression.check_pointers(checker);
        self.type_annotation.check_pointers(checker);
    }
}

impl CheckPointers for TSSatisfiesExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.expression.check_pointers(checker);
        self.type_annotation.check_pointers(checker);
    }
}

impl CheckPointers for TSTypeAssertion<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.type_annotation.check_pointers(checker);
        self.expression.check_pointers(checker);
    }
}

impl CheckPointers for TSImportEqualsDeclaration<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.id.check_pointers(checker);
        self.module_reference.check_pointers(checker);
    }
}

impl CheckPointers for TSModuleReference<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::ExternalModuleReference(it) => it.check_pointers(checker),
            Self::IdentifierReference(it) => it.check_pointers(checker),
            Self::QualifiedName(it) => it.check_pointers(checker),
        }
    }
}

impl CheckPointers for TSExternalModuleReference<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.expression.check_pointers(checker);
    }
}

impl CheckPointers for TSNonNullExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.expression.check_pointers(checker);
    }
}

impl CheckPointers for Decorator<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.expression.check_pointers(checker);
    }
}

impl CheckPointers for TSExportAssignment<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.expression.check_pointers(checker);
    }
}

impl CheckPointers for TSNamespaceExportDeclaration<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.id.check_pointers(checker);
    }
}

impl CheckPointers for TSInstantiationExpression<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.expression.check_pointers(checker);
        self.type_arguments.check_pointers(checker);
    }
}

impl CheckPointers for JSDocNullableType<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.type_annotation.check_pointers(checker);
    }
}

impl CheckPointers for JSDocNonNullableType<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.type_annotation.check_pointers(checker);
    }
}

impl CheckPointers for JSDocUnknownType {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for Comment {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

#[cfg(feature = "regular_expression")]
impl CheckPointers for Pattern<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.body.check_pointers(checker);
    }
}

#[cfg(feature = "regular_expression")]
impl CheckPointers for Disjunction<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.body.check_pointers(checker);
    }
}

#[cfg(feature = "regular_expression")]
impl CheckPointers for Alternative<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.body.check_pointers(checker);
    }
}

#[cfg(feature = "regular_expression")]
impl CheckPointers for Term<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::BoundaryAssertion(it) => it.check_pointers(checker),
            Self::LookAroundAssertion(it) => it.check_pointers(checker),
            Self::Quantifier(it) => it.check_pointers(checker),
            Self::Character(it) => it.check_pointers(checker),
            Self::CharacterClassEscape(it) => it.check_pointers(checker),
            Self::UnicodePropertyEscape(it) => it.check_pointers(checker),
            Self::CharacterClass(it) => it.check_pointers(checker),
            Self::CapturingGroup(it) => it.check_pointers(checker),
            Self::IgnoreGroup(it) => it.check_pointers(checker),
            Self::IndexedReference(it) => it.check_pointers(checker),
            Self::NamedReference(it) => it.check_pointers(checker),
            Self::Dot(_) => {}
        }
    }
}

#[cfg(feature = "regular_expression")]
impl CheckPointers for BoundaryAssertion {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

#[cfg(feature = "regular_expression")]
impl CheckPointers for LookAroundAssertion<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.body.check_pointers(checker);
    }
}

#[cfg(feature = "regular_expression")]
impl CheckPointers for Quantifier<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.body.check_pointers(checker);
    }
}

#[cfg(feature = "regular_expression")]
impl CheckPointers for Character {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

#[cfg(feature = "regular_expression")]
impl CheckPointers for CharacterClassEscape {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

#[cfg(feature = "regular_expression")]
impl CheckPointers for UnicodePropertyEscape<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.name.check_pointers(checker);
        self.value.check_pointers(checker);
    }
}

#[cfg(feature = "regular_expression")]
impl CheckPointers for CharacterClass<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.body.check_pointers(checker);
    }
}

#[cfg(feature = "regular_expression")]
impl CheckPointers for CharacterClassContents<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::CharacterClassRange(it) => it.check_pointers(checker),
            Self::CharacterClassEscape(it) => it.check_pointers(checker),
            Self::UnicodePropertyEscape(it) => it.check_pointers(checker),
            Self::Character(it) => it.check_pointers(checker),
            Self::NestedCharacterClass(it) => it.check_pointers(checker),
            Self::ClassStringDisjunction(it) => it.check_pointers(checker),
        }
    }
}

#[cfg(feature = "regular_expression")]
impl CheckPointers for CharacterClassRange {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

#[cfg(feature = "regular_expression")]
impl CheckPointers for ClassStringDisjunction<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.body.check_pointers(checker);
    }
}

#[cfg(feature = "regular_expression")]
impl CheckPointers for ClassString<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.body.check_pointers(checker);
    }
}

#[cfg(feature = "regular_expression")]
impl CheckPointers for CapturingGroup<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.name.check_pointers(checker);
        self.body.check_pointers(checker);
    }
}

#[cfg(feature = "regular_expression")]
impl CheckPointers for IgnoreGroup<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.body.check_pointers(checker);
    }
}

#[cfg(feature = "regular_expression")]
impl CheckPointers for IndexedReference {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

#[cfg(feature = "regular_expression")]
impl CheckPointers for NamedReference<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.name.check_pointers(checker);
    }
}

impl CheckPointers for Span {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}

impl CheckPointers for NameSpan<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.name.check_pointers(checker);
    }
}

impl CheckPointers for ImportEntry<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.module_request.check_pointers(checker);
        self.import_name.check_pointers(checker);
        self.local_name.check_pointers(checker);
    }
}

impl CheckPointers for ImportImportName<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        if let Self::Name(it) = self {
            it.check_pointers(checker);
        }
    }
}

impl CheckPointers for ExportEntry<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        self.module_request.check_pointers(checker);
        self.import_name.check_pointers(checker);
        self.export_name.check_pointers(checker);
        self.local_name.check_pointers(checker);
    }
}

impl CheckPointers for ExportImportName<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        if let Self::Name(it) = self {
            it.check_pointers(checker);
        }
    }
}

impl CheckPointers for ExportExportName<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        if let Self::Name(it) = self {
            it.check_pointers(checker);
        }
    }
}

impl CheckPointers for ExportLocalName<'_> {
    fn check_pointers(&self, checker: &PointerChecker) {
        match self {
            Self::Name(it) => it.check_pointers(checker),
            Self::Default(it) => it.check_pointers(checker),
            Self::Null => {}
        }
    }
}

impl CheckPointers for DynamicImport {
    fn check_pointers(&self, _checker: &PointerChecker) {}
}
