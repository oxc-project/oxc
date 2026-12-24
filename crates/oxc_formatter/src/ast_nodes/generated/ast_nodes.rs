// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/generators/formatter/ast_nodes.rs`.

#![expect(clippy::match_same_arms, clippy::elidable_lifetime_names)]

use oxc_allocator::{ArenaRow, ArenaVec};
use oxc_ast::ast::*;
use oxc_formatter_core::Format;
use oxc_span::GetSpan;
use oxc_str::{Ident, JSStr};
use oxc_syntax::node::NodeId;

use crate::ast_nodes::AstNode;
use crate::formatter::{
    JsFormatter,
    trivia::{format_leading_comments, format_trailing_comments},
};

/// A reference to the parent node of an [`AstNode`].
#[derive(Clone, Copy)]
pub enum AstNodes<'parent, 'a> {
    Dummy(),
    Program(&'parent AstNode<'parent, 'a, Program<'a>>),
    IdentifierName(&'parent AstNode<'parent, 'a, IdentifierName<'a>>),
    IdentifierReference(&'parent AstNode<'parent, 'a, IdentifierReference<'a>>),
    BindingIdentifier(&'parent AstNode<'parent, 'a, BindingIdentifier<'a>>),
    LabelIdentifier(&'parent AstNode<'parent, 'a, LabelIdentifier<'a>>),
    ThisExpression(&'parent AstNode<'parent, 'a, ThisExpression>),
    ArrayExpression(&'parent AstNode<'parent, 'a, ArrayExpression<'a>>),
    Elision(&'parent AstNode<'parent, 'a, Elision>),
    ObjectExpression(&'parent AstNode<'parent, 'a, ObjectExpression<'a>>),
    ObjectProperty(&'parent AstNode<'parent, 'a, ObjectProperty<'a>>),
    ObjectMethodProperty(&'parent AstNode<'parent, 'a, ObjectMethodProperty<'a>>),
    TemplateLiteral(&'parent AstNode<'parent, 'a, TemplateLiteral<'a>>),
    TaggedTemplateExpression(&'parent AstNode<'parent, 'a, TaggedTemplateExpression<'a>>),
    TemplateElement(&'parent AstNode<'parent, 'a, TemplateElement<'a>>),
    ComputedMemberExpression(&'parent AstNode<'parent, 'a, ComputedMemberExpression<'a>>),
    StaticMemberExpression(&'parent AstNode<'parent, 'a, StaticMemberExpression<'a>>),
    PrivateFieldExpression(&'parent AstNode<'parent, 'a, PrivateFieldExpression<'a>>),
    CallExpression(&'parent AstNode<'parent, 'a, CallExpression<'a>>),
    NewExpression(&'parent AstNode<'parent, 'a, NewExpression<'a>>),
    ImportMeta(&'parent AstNode<'parent, 'a, ImportMeta>),
    NewTarget(&'parent AstNode<'parent, 'a, NewTarget>),
    SpreadElement(&'parent AstNode<'parent, 'a, SpreadElement<'a>>),
    UpdateExpression(&'parent AstNode<'parent, 'a, UpdateExpression<'a>>),
    UnaryExpression(&'parent AstNode<'parent, 'a, UnaryExpression<'a>>),
    BinaryExpression(&'parent AstNode<'parent, 'a, BinaryExpression<'a>>),
    PrivateInExpression(&'parent AstNode<'parent, 'a, PrivateInExpression<'a>>),
    LogicalExpression(&'parent AstNode<'parent, 'a, LogicalExpression<'a>>),
    ConditionalExpression(&'parent AstNode<'parent, 'a, ConditionalExpression<'a>>),
    AssignmentExpression(&'parent AstNode<'parent, 'a, AssignmentExpression<'a>>),
    ArrayAssignmentTarget(&'parent AstNode<'parent, 'a, ArrayAssignmentTarget<'a>>),
    ObjectAssignmentTarget(&'parent AstNode<'parent, 'a, ObjectAssignmentTarget<'a>>),
    AssignmentTargetRest(&'parent AstNode<'parent, 'a, AssignmentTargetRest<'a>>),
    AssignmentTargetWithDefault(&'parent AstNode<'parent, 'a, AssignmentTargetWithDefault<'a>>),
    AssignmentTargetPropertyIdentifier(
        &'parent AstNode<'parent, 'a, AssignmentTargetPropertyIdentifier<'a>>,
    ),
    AssignmentTargetPropertyProperty(
        &'parent AstNode<'parent, 'a, AssignmentTargetPropertyProperty<'a>>,
    ),
    SequenceExpression(&'parent AstNode<'parent, 'a, SequenceExpression<'a>>),
    Super(&'parent AstNode<'parent, 'a, Super>),
    AwaitExpression(&'parent AstNode<'parent, 'a, AwaitExpression<'a>>),
    ChainExpression(&'parent AstNode<'parent, 'a, ChainExpression<'a>>),
    ParenthesizedExpression(&'parent AstNode<'parent, 'a, ParenthesizedExpression<'a>>),
    Directive(&'parent AstNode<'parent, 'a, Directive<'a>>),
    Hashbang(&'parent AstNode<'parent, 'a, Hashbang<'a>>),
    BlockStatement(&'parent AstNode<'parent, 'a, BlockStatement<'a>>),
    VariableDeclaration(&'parent AstNode<'parent, 'a, VariableDeclaration<'a>>),
    VariableDeclarator(&'parent AstNode<'parent, 'a, VariableDeclarator<'a>>),
    EmptyStatement(&'parent AstNode<'parent, 'a, EmptyStatement>),
    ExpressionStatement(&'parent AstNode<'parent, 'a, ExpressionStatement<'a>>),
    IfStatement(&'parent AstNode<'parent, 'a, IfStatement<'a>>),
    DoWhileStatement(&'parent AstNode<'parent, 'a, DoWhileStatement<'a>>),
    WhileStatement(&'parent AstNode<'parent, 'a, WhileStatement<'a>>),
    ForStatement(&'parent AstNode<'parent, 'a, ForStatement<'a>>),
    ForInStatement(&'parent AstNode<'parent, 'a, ForInStatement<'a>>),
    ForOfStatement(&'parent AstNode<'parent, 'a, ForOfStatement<'a>>),
    ContinueStatement(&'parent AstNode<'parent, 'a, ContinueStatement<'a>>),
    BreakStatement(&'parent AstNode<'parent, 'a, BreakStatement<'a>>),
    ReturnStatement(&'parent AstNode<'parent, 'a, ReturnStatement<'a>>),
    WithStatement(&'parent AstNode<'parent, 'a, WithStatement<'a>>),
    SwitchStatement(&'parent AstNode<'parent, 'a, SwitchStatement<'a>>),
    SwitchCase(&'parent AstNode<'parent, 'a, SwitchCase<'a>>),
    LabeledStatement(&'parent AstNode<'parent, 'a, LabeledStatement<'a>>),
    ThrowStatement(&'parent AstNode<'parent, 'a, ThrowStatement<'a>>),
    TryStatement(&'parent AstNode<'parent, 'a, TryStatement<'a>>),
    CatchClause(&'parent AstNode<'parent, 'a, CatchClause<'a>>),
    CatchParameter(&'parent AstNode<'parent, 'a, CatchParameter<'a>>),
    DebuggerStatement(&'parent AstNode<'parent, 'a, DebuggerStatement>),
    AssignmentPattern(&'parent AstNode<'parent, 'a, AssignmentPattern<'a>>),
    ObjectPattern(&'parent AstNode<'parent, 'a, ObjectPattern<'a>>),
    BindingProperty(&'parent AstNode<'parent, 'a, BindingProperty<'a>>),
    ArrayPattern(&'parent AstNode<'parent, 'a, ArrayPattern<'a>>),
    BindingRestElement(&'parent AstNode<'parent, 'a, BindingRestElement<'a>>),
    Function(&'parent AstNode<'parent, 'a, Function<'a>>),
    FormalParameters(&'parent AstNode<'parent, 'a, FormalParameters<'a>>),
    FormalParameter(&'parent AstNode<'parent, 'a, FormalParameter<'a>>),
    FormalParameterRest(&'parent AstNode<'parent, 'a, FormalParameterRest<'a>>),
    FunctionBody(&'parent AstNode<'parent, 'a, FunctionBody<'a>>),
    ArrowFunctionExpression(&'parent AstNode<'parent, 'a, ArrowFunctionExpression<'a>>),
    YieldExpression(&'parent AstNode<'parent, 'a, YieldExpression<'a>>),
    Class(&'parent AstNode<'parent, 'a, Class<'a>>),
    ClassBody(&'parent AstNode<'parent, 'a, ClassBody<'a>>),
    MethodDefinition(&'parent AstNode<'parent, 'a, MethodDefinition<'a>>),
    PropertyDefinition(&'parent AstNode<'parent, 'a, PropertyDefinition<'a>>),
    PrivateIdentifier(&'parent AstNode<'parent, 'a, PrivateIdentifier<'a>>),
    StaticBlock(&'parent AstNode<'parent, 'a, StaticBlock<'a>>),
    AccessorProperty(&'parent AstNode<'parent, 'a, AccessorProperty<'a>>),
    ImportExpression(&'parent AstNode<'parent, 'a, ImportExpression<'a>>),
    ImportDeclaration(&'parent AstNode<'parent, 'a, ImportDeclaration<'a>>),
    ImportSpecifier(&'parent AstNode<'parent, 'a, ImportSpecifier<'a>>),
    ImportDefaultSpecifier(&'parent AstNode<'parent, 'a, ImportDefaultSpecifier<'a>>),
    ImportNamespaceSpecifier(&'parent AstNode<'parent, 'a, ImportNamespaceSpecifier<'a>>),
    WithClause(&'parent AstNode<'parent, 'a, WithClause<'a>>),
    ImportAttribute(&'parent AstNode<'parent, 'a, ImportAttribute<'a>>),
    ExportDeclaration(&'parent AstNode<'parent, 'a, ExportDeclaration<'a>>),
    ExportNamedDeclaration(&'parent AstNode<'parent, 'a, ExportNamedDeclaration<'a>>),
    ExportFromDeclaration(&'parent AstNode<'parent, 'a, ExportFromDeclaration<'a>>),
    ExportDefaultDeclaration(&'parent AstNode<'parent, 'a, ExportDefaultDeclaration<'a>>),
    ExportAllDeclaration(&'parent AstNode<'parent, 'a, ExportAllDeclaration<'a>>),
    ExportSpecifier(&'parent AstNode<'parent, 'a, ExportSpecifier<'a>>),
    V8IntrinsicExpression(&'parent AstNode<'parent, 'a, V8IntrinsicExpression<'a>>),
    BooleanLiteral(&'parent AstNode<'parent, 'a, BooleanLiteral>),
    NullLiteral(&'parent AstNode<'parent, 'a, NullLiteral>),
    NumericLiteral(&'parent AstNode<'parent, 'a, NumericLiteral<'a>>),
    StringLiteral(&'parent AstNode<'parent, 'a, StringLiteral<'a>>),
    BigIntLiteral(&'parent AstNode<'parent, 'a, BigIntLiteral<'a>>),
    RegExpLiteral(&'parent AstNode<'parent, 'a, RegExpLiteral<'a>>),
    JSXElement(&'parent AstNode<'parent, 'a, JSXElement<'a>>),
    JSXOpeningElement(&'parent AstNode<'parent, 'a, JSXOpeningElement<'a>>),
    JSXClosingElement(&'parent AstNode<'parent, 'a, JSXClosingElement<'a>>),
    JSXFragment(&'parent AstNode<'parent, 'a, JSXFragment<'a>>),
    JSXOpeningFragment(&'parent AstNode<'parent, 'a, JSXOpeningFragment>),
    JSXClosingFragment(&'parent AstNode<'parent, 'a, JSXClosingFragment>),
    JSXNamespacedName(&'parent AstNode<'parent, 'a, JSXNamespacedName<'a>>),
    JSXMemberExpression(&'parent AstNode<'parent, 'a, JSXMemberExpression<'a>>),
    JSXExpressionContainer(&'parent AstNode<'parent, 'a, JSXExpressionContainer<'a>>),
    JSXEmptyExpression(&'parent AstNode<'parent, 'a, JSXEmptyExpression>),
    JSXAttribute(&'parent AstNode<'parent, 'a, JSXAttribute<'a>>),
    JSXSpreadAttribute(&'parent AstNode<'parent, 'a, JSXSpreadAttribute<'a>>),
    JSXIdentifier(&'parent AstNode<'parent, 'a, JSXIdentifier<'a>>),
    JSXSpreadChild(&'parent AstNode<'parent, 'a, JSXSpreadChild<'a>>),
    JSXText(&'parent AstNode<'parent, 'a, JSXText<'a>>),
    TSThisParameter(&'parent AstNode<'parent, 'a, TSThisParameter<'a>>),
    TSEnumDeclaration(&'parent AstNode<'parent, 'a, TSEnumDeclaration<'a>>),
    TSEnumBody(&'parent AstNode<'parent, 'a, TSEnumBody<'a>>),
    TSEnumMember(&'parent AstNode<'parent, 'a, TSEnumMember<'a>>),
    TSTypeAnnotation(&'parent AstNode<'parent, 'a, TSTypeAnnotation<'a>>),
    TSLiteralType(&'parent AstNode<'parent, 'a, TSLiteralType<'a>>),
    TSConditionalType(&'parent AstNode<'parent, 'a, TSConditionalType<'a>>),
    TSUnionType(&'parent AstNode<'parent, 'a, TSUnionType<'a>>),
    TSIntersectionType(&'parent AstNode<'parent, 'a, TSIntersectionType<'a>>),
    TSParenthesizedType(&'parent AstNode<'parent, 'a, TSParenthesizedType<'a>>),
    TSTypeOperator(&'parent AstNode<'parent, 'a, TSTypeOperator<'a>>),
    TSArrayType(&'parent AstNode<'parent, 'a, TSArrayType<'a>>),
    TSIndexedAccessType(&'parent AstNode<'parent, 'a, TSIndexedAccessType<'a>>),
    TSTupleType(&'parent AstNode<'parent, 'a, TSTupleType<'a>>),
    TSNamedTupleMember(&'parent AstNode<'parent, 'a, TSNamedTupleMember<'a>>),
    TSOptionalType(&'parent AstNode<'parent, 'a, TSOptionalType<'a>>),
    TSRestType(&'parent AstNode<'parent, 'a, TSRestType<'a>>),
    TSAnyKeyword(&'parent AstNode<'parent, 'a, TSAnyKeyword>),
    TSStringKeyword(&'parent AstNode<'parent, 'a, TSStringKeyword>),
    TSBooleanKeyword(&'parent AstNode<'parent, 'a, TSBooleanKeyword>),
    TSNumberKeyword(&'parent AstNode<'parent, 'a, TSNumberKeyword>),
    TSNeverKeyword(&'parent AstNode<'parent, 'a, TSNeverKeyword>),
    TSIntrinsicKeyword(&'parent AstNode<'parent, 'a, TSIntrinsicKeyword>),
    TSUnknownKeyword(&'parent AstNode<'parent, 'a, TSUnknownKeyword>),
    TSNullKeyword(&'parent AstNode<'parent, 'a, TSNullKeyword>),
    TSUndefinedKeyword(&'parent AstNode<'parent, 'a, TSUndefinedKeyword>),
    TSVoidKeyword(&'parent AstNode<'parent, 'a, TSVoidKeyword>),
    TSSymbolKeyword(&'parent AstNode<'parent, 'a, TSSymbolKeyword>),
    TSThisType(&'parent AstNode<'parent, 'a, TSThisType>),
    TSObjectKeyword(&'parent AstNode<'parent, 'a, TSObjectKeyword>),
    TSBigIntKeyword(&'parent AstNode<'parent, 'a, TSBigIntKeyword>),
    TSTypeReference(&'parent AstNode<'parent, 'a, TSTypeReference<'a>>),
    TSQualifiedName(&'parent AstNode<'parent, 'a, TSQualifiedName<'a>>),
    TSTypeParameterInstantiation(&'parent AstNode<'parent, 'a, TSTypeParameterInstantiation<'a>>),
    TSTypeParameter(&'parent AstNode<'parent, 'a, TSTypeParameter<'a>>),
    TSTypeParameterDeclaration(&'parent AstNode<'parent, 'a, TSTypeParameterDeclaration<'a>>),
    TSTypeAliasDeclaration(&'parent AstNode<'parent, 'a, TSTypeAliasDeclaration<'a>>),
    TSClassImplements(&'parent AstNode<'parent, 'a, TSClassImplements<'a>>),
    TSInterfaceDeclaration(&'parent AstNode<'parent, 'a, TSInterfaceDeclaration<'a>>),
    TSInterfaceBody(&'parent AstNode<'parent, 'a, TSInterfaceBody<'a>>),
    TSPropertySignature(&'parent AstNode<'parent, 'a, TSPropertySignature<'a>>),
    TSIndexSignature(&'parent AstNode<'parent, 'a, TSIndexSignature<'a>>),
    TSCallSignatureDeclaration(&'parent AstNode<'parent, 'a, TSCallSignatureDeclaration<'a>>),
    TSMethodSignature(&'parent AstNode<'parent, 'a, TSMethodSignature<'a>>),
    TSConstructSignatureDeclaration(
        &'parent AstNode<'parent, 'a, TSConstructSignatureDeclaration<'a>>,
    ),
    TSIndexSignatureName(&'parent AstNode<'parent, 'a, TSIndexSignatureName<'a>>),
    TSInterfaceHeritage(&'parent AstNode<'parent, 'a, TSInterfaceHeritage<'a>>),
    TSTypePredicate(&'parent AstNode<'parent, 'a, TSTypePredicate<'a>>),
    TSExternalModuleDeclaration(&'parent AstNode<'parent, 'a, TSExternalModuleDeclaration<'a>>),
    TSNamespaceDeclaration(&'parent AstNode<'parent, 'a, TSNamespaceDeclaration<'a>>),
    TSGlobalDeclaration(&'parent AstNode<'parent, 'a, TSGlobalDeclaration<'a>>),
    TSModuleBlock(&'parent AstNode<'parent, 'a, TSModuleBlock<'a>>),
    TSTypeLiteral(&'parent AstNode<'parent, 'a, TSTypeLiteral<'a>>),
    TSInferType(&'parent AstNode<'parent, 'a, TSInferType<'a>>),
    TSTypeQuery(&'parent AstNode<'parent, 'a, TSTypeQuery<'a>>),
    TSImportType(&'parent AstNode<'parent, 'a, TSImportType<'a>>),
    TSImportTypeQualifiedName(&'parent AstNode<'parent, 'a, TSImportTypeQualifiedName<'a>>),
    TSFunctionType(&'parent AstNode<'parent, 'a, TSFunctionType<'a>>),
    TSConstructorType(&'parent AstNode<'parent, 'a, TSConstructorType<'a>>),
    TSMappedType(&'parent AstNode<'parent, 'a, TSMappedType<'a>>),
    TSTemplateLiteralType(&'parent AstNode<'parent, 'a, TSTemplateLiteralType<'a>>),
    TSAsExpression(&'parent AstNode<'parent, 'a, TSAsExpression<'a>>),
    TSSatisfiesExpression(&'parent AstNode<'parent, 'a, TSSatisfiesExpression<'a>>),
    TSTypeAssertion(&'parent AstNode<'parent, 'a, TSTypeAssertion<'a>>),
    TSImportEqualsDeclaration(&'parent AstNode<'parent, 'a, TSImportEqualsDeclaration<'a>>),
    TSExternalModuleReference(&'parent AstNode<'parent, 'a, TSExternalModuleReference<'a>>),
    TSNonNullExpression(&'parent AstNode<'parent, 'a, TSNonNullExpression<'a>>),
    Decorator(&'parent AstNode<'parent, 'a, Decorator<'a>>),
    TSExportAssignment(&'parent AstNode<'parent, 'a, TSExportAssignment<'a>>),
    TSNamespaceExportDeclaration(&'parent AstNode<'parent, 'a, TSNamespaceExportDeclaration<'a>>),
    TSInstantiationExpression(&'parent AstNode<'parent, 'a, TSInstantiationExpression<'a>>),
    JSDocNullableType(&'parent AstNode<'parent, 'a, JSDocNullableType<'a>>),
    JSDocNonNullableType(&'parent AstNode<'parent, 'a, JSDocNonNullableType<'a>>),
    JSDocUnknownType(&'parent AstNode<'parent, 'a, JSDocUnknownType>),
}

/// An [`AstNode`] of an enum (e.g. `Expression`) resolved to its variant, see `as_kind`.
///
/// Unlike [`AstNodes`], it owns the node, so it can be created on the stack;
/// a child of the variant then refers to it as its parent.
#[derive(Clone, Copy)]
pub enum AstNodeKind<'parent, 'a> {
    Program(AstNode<'parent, 'a, Program<'a>>),
    IdentifierName(AstNode<'parent, 'a, IdentifierName<'a>>),
    IdentifierReference(AstNode<'parent, 'a, IdentifierReference<'a>>),
    BindingIdentifier(AstNode<'parent, 'a, BindingIdentifier<'a>>),
    LabelIdentifier(AstNode<'parent, 'a, LabelIdentifier<'a>>),
    ThisExpression(AstNode<'parent, 'a, ThisExpression>),
    ArrayExpression(AstNode<'parent, 'a, ArrayExpression<'a>>),
    Elision(AstNode<'parent, 'a, Elision>),
    ObjectExpression(AstNode<'parent, 'a, ObjectExpression<'a>>),
    ObjectProperty(AstNode<'parent, 'a, ObjectProperty<'a>>),
    ObjectMethodProperty(AstNode<'parent, 'a, ObjectMethodProperty<'a>>),
    TemplateLiteral(AstNode<'parent, 'a, TemplateLiteral<'a>>),
    TaggedTemplateExpression(AstNode<'parent, 'a, TaggedTemplateExpression<'a>>),
    TemplateElement(AstNode<'parent, 'a, TemplateElement<'a>>),
    ComputedMemberExpression(AstNode<'parent, 'a, ComputedMemberExpression<'a>>),
    StaticMemberExpression(AstNode<'parent, 'a, StaticMemberExpression<'a>>),
    PrivateFieldExpression(AstNode<'parent, 'a, PrivateFieldExpression<'a>>),
    CallExpression(AstNode<'parent, 'a, CallExpression<'a>>),
    NewExpression(AstNode<'parent, 'a, NewExpression<'a>>),
    ImportMeta(AstNode<'parent, 'a, ImportMeta>),
    NewTarget(AstNode<'parent, 'a, NewTarget>),
    SpreadElement(AstNode<'parent, 'a, SpreadElement<'a>>),
    UpdateExpression(AstNode<'parent, 'a, UpdateExpression<'a>>),
    UnaryExpression(AstNode<'parent, 'a, UnaryExpression<'a>>),
    BinaryExpression(AstNode<'parent, 'a, BinaryExpression<'a>>),
    PrivateInExpression(AstNode<'parent, 'a, PrivateInExpression<'a>>),
    LogicalExpression(AstNode<'parent, 'a, LogicalExpression<'a>>),
    ConditionalExpression(AstNode<'parent, 'a, ConditionalExpression<'a>>),
    AssignmentExpression(AstNode<'parent, 'a, AssignmentExpression<'a>>),
    ArrayAssignmentTarget(AstNode<'parent, 'a, ArrayAssignmentTarget<'a>>),
    ObjectAssignmentTarget(AstNode<'parent, 'a, ObjectAssignmentTarget<'a>>),
    AssignmentTargetRest(AstNode<'parent, 'a, AssignmentTargetRest<'a>>),
    AssignmentTargetWithDefault(AstNode<'parent, 'a, AssignmentTargetWithDefault<'a>>),
    AssignmentTargetPropertyIdentifier(
        AstNode<'parent, 'a, AssignmentTargetPropertyIdentifier<'a>>,
    ),
    AssignmentTargetPropertyProperty(AstNode<'parent, 'a, AssignmentTargetPropertyProperty<'a>>),
    SequenceExpression(AstNode<'parent, 'a, SequenceExpression<'a>>),
    Super(AstNode<'parent, 'a, Super>),
    AwaitExpression(AstNode<'parent, 'a, AwaitExpression<'a>>),
    ChainExpression(AstNode<'parent, 'a, ChainExpression<'a>>),
    ParenthesizedExpression(AstNode<'parent, 'a, ParenthesizedExpression<'a>>),
    Directive(AstNode<'parent, 'a, Directive<'a>>),
    Hashbang(AstNode<'parent, 'a, Hashbang<'a>>),
    BlockStatement(AstNode<'parent, 'a, BlockStatement<'a>>),
    VariableDeclaration(AstNode<'parent, 'a, VariableDeclaration<'a>>),
    VariableDeclarator(AstNode<'parent, 'a, VariableDeclarator<'a>>),
    EmptyStatement(AstNode<'parent, 'a, EmptyStatement>),
    ExpressionStatement(AstNode<'parent, 'a, ExpressionStatement<'a>>),
    IfStatement(AstNode<'parent, 'a, IfStatement<'a>>),
    DoWhileStatement(AstNode<'parent, 'a, DoWhileStatement<'a>>),
    WhileStatement(AstNode<'parent, 'a, WhileStatement<'a>>),
    ForStatement(AstNode<'parent, 'a, ForStatement<'a>>),
    ForInStatement(AstNode<'parent, 'a, ForInStatement<'a>>),
    ForOfStatement(AstNode<'parent, 'a, ForOfStatement<'a>>),
    ContinueStatement(AstNode<'parent, 'a, ContinueStatement<'a>>),
    BreakStatement(AstNode<'parent, 'a, BreakStatement<'a>>),
    ReturnStatement(AstNode<'parent, 'a, ReturnStatement<'a>>),
    WithStatement(AstNode<'parent, 'a, WithStatement<'a>>),
    SwitchStatement(AstNode<'parent, 'a, SwitchStatement<'a>>),
    SwitchCase(AstNode<'parent, 'a, SwitchCase<'a>>),
    LabeledStatement(AstNode<'parent, 'a, LabeledStatement<'a>>),
    ThrowStatement(AstNode<'parent, 'a, ThrowStatement<'a>>),
    TryStatement(AstNode<'parent, 'a, TryStatement<'a>>),
    CatchClause(AstNode<'parent, 'a, CatchClause<'a>>),
    CatchParameter(AstNode<'parent, 'a, CatchParameter<'a>>),
    DebuggerStatement(AstNode<'parent, 'a, DebuggerStatement>),
    AssignmentPattern(AstNode<'parent, 'a, AssignmentPattern<'a>>),
    ObjectPattern(AstNode<'parent, 'a, ObjectPattern<'a>>),
    BindingProperty(AstNode<'parent, 'a, BindingProperty<'a>>),
    ArrayPattern(AstNode<'parent, 'a, ArrayPattern<'a>>),
    BindingRestElement(AstNode<'parent, 'a, BindingRestElement<'a>>),
    Function(AstNode<'parent, 'a, Function<'a>>),
    FormalParameters(AstNode<'parent, 'a, FormalParameters<'a>>),
    FormalParameter(AstNode<'parent, 'a, FormalParameter<'a>>),
    FormalParameterRest(AstNode<'parent, 'a, FormalParameterRest<'a>>),
    FunctionBody(AstNode<'parent, 'a, FunctionBody<'a>>),
    ArrowFunctionExpression(AstNode<'parent, 'a, ArrowFunctionExpression<'a>>),
    YieldExpression(AstNode<'parent, 'a, YieldExpression<'a>>),
    Class(AstNode<'parent, 'a, Class<'a>>),
    ClassBody(AstNode<'parent, 'a, ClassBody<'a>>),
    MethodDefinition(AstNode<'parent, 'a, MethodDefinition<'a>>),
    PropertyDefinition(AstNode<'parent, 'a, PropertyDefinition<'a>>),
    PrivateIdentifier(AstNode<'parent, 'a, PrivateIdentifier<'a>>),
    StaticBlock(AstNode<'parent, 'a, StaticBlock<'a>>),
    AccessorProperty(AstNode<'parent, 'a, AccessorProperty<'a>>),
    ImportExpression(AstNode<'parent, 'a, ImportExpression<'a>>),
    ImportDeclaration(AstNode<'parent, 'a, ImportDeclaration<'a>>),
    ImportSpecifier(AstNode<'parent, 'a, ImportSpecifier<'a>>),
    ImportDefaultSpecifier(AstNode<'parent, 'a, ImportDefaultSpecifier<'a>>),
    ImportNamespaceSpecifier(AstNode<'parent, 'a, ImportNamespaceSpecifier<'a>>),
    WithClause(AstNode<'parent, 'a, WithClause<'a>>),
    ImportAttribute(AstNode<'parent, 'a, ImportAttribute<'a>>),
    ExportDeclaration(AstNode<'parent, 'a, ExportDeclaration<'a>>),
    ExportNamedDeclaration(AstNode<'parent, 'a, ExportNamedDeclaration<'a>>),
    ExportFromDeclaration(AstNode<'parent, 'a, ExportFromDeclaration<'a>>),
    ExportDefaultDeclaration(AstNode<'parent, 'a, ExportDefaultDeclaration<'a>>),
    ExportAllDeclaration(AstNode<'parent, 'a, ExportAllDeclaration<'a>>),
    ExportSpecifier(AstNode<'parent, 'a, ExportSpecifier<'a>>),
    V8IntrinsicExpression(AstNode<'parent, 'a, V8IntrinsicExpression<'a>>),
    BooleanLiteral(AstNode<'parent, 'a, BooleanLiteral>),
    NullLiteral(AstNode<'parent, 'a, NullLiteral>),
    NumericLiteral(AstNode<'parent, 'a, NumericLiteral<'a>>),
    StringLiteral(AstNode<'parent, 'a, StringLiteral<'a>>),
    BigIntLiteral(AstNode<'parent, 'a, BigIntLiteral<'a>>),
    RegExpLiteral(AstNode<'parent, 'a, RegExpLiteral<'a>>),
    JSXElement(AstNode<'parent, 'a, JSXElement<'a>>),
    JSXOpeningElement(AstNode<'parent, 'a, JSXOpeningElement<'a>>),
    JSXClosingElement(AstNode<'parent, 'a, JSXClosingElement<'a>>),
    JSXFragment(AstNode<'parent, 'a, JSXFragment<'a>>),
    JSXOpeningFragment(AstNode<'parent, 'a, JSXOpeningFragment>),
    JSXClosingFragment(AstNode<'parent, 'a, JSXClosingFragment>),
    JSXNamespacedName(AstNode<'parent, 'a, JSXNamespacedName<'a>>),
    JSXMemberExpression(AstNode<'parent, 'a, JSXMemberExpression<'a>>),
    JSXExpressionContainer(AstNode<'parent, 'a, JSXExpressionContainer<'a>>),
    JSXEmptyExpression(AstNode<'parent, 'a, JSXEmptyExpression>),
    JSXAttribute(AstNode<'parent, 'a, JSXAttribute<'a>>),
    JSXSpreadAttribute(AstNode<'parent, 'a, JSXSpreadAttribute<'a>>),
    JSXIdentifier(AstNode<'parent, 'a, JSXIdentifier<'a>>),
    JSXSpreadChild(AstNode<'parent, 'a, JSXSpreadChild<'a>>),
    JSXText(AstNode<'parent, 'a, JSXText<'a>>),
    TSThisParameter(AstNode<'parent, 'a, TSThisParameter<'a>>),
    TSEnumDeclaration(AstNode<'parent, 'a, TSEnumDeclaration<'a>>),
    TSEnumBody(AstNode<'parent, 'a, TSEnumBody<'a>>),
    TSEnumMember(AstNode<'parent, 'a, TSEnumMember<'a>>),
    TSTypeAnnotation(AstNode<'parent, 'a, TSTypeAnnotation<'a>>),
    TSLiteralType(AstNode<'parent, 'a, TSLiteralType<'a>>),
    TSConditionalType(AstNode<'parent, 'a, TSConditionalType<'a>>),
    TSUnionType(AstNode<'parent, 'a, TSUnionType<'a>>),
    TSIntersectionType(AstNode<'parent, 'a, TSIntersectionType<'a>>),
    TSParenthesizedType(AstNode<'parent, 'a, TSParenthesizedType<'a>>),
    TSTypeOperator(AstNode<'parent, 'a, TSTypeOperator<'a>>),
    TSArrayType(AstNode<'parent, 'a, TSArrayType<'a>>),
    TSIndexedAccessType(AstNode<'parent, 'a, TSIndexedAccessType<'a>>),
    TSTupleType(AstNode<'parent, 'a, TSTupleType<'a>>),
    TSNamedTupleMember(AstNode<'parent, 'a, TSNamedTupleMember<'a>>),
    TSOptionalType(AstNode<'parent, 'a, TSOptionalType<'a>>),
    TSRestType(AstNode<'parent, 'a, TSRestType<'a>>),
    TSAnyKeyword(AstNode<'parent, 'a, TSAnyKeyword>),
    TSStringKeyword(AstNode<'parent, 'a, TSStringKeyword>),
    TSBooleanKeyword(AstNode<'parent, 'a, TSBooleanKeyword>),
    TSNumberKeyword(AstNode<'parent, 'a, TSNumberKeyword>),
    TSNeverKeyword(AstNode<'parent, 'a, TSNeverKeyword>),
    TSIntrinsicKeyword(AstNode<'parent, 'a, TSIntrinsicKeyword>),
    TSUnknownKeyword(AstNode<'parent, 'a, TSUnknownKeyword>),
    TSNullKeyword(AstNode<'parent, 'a, TSNullKeyword>),
    TSUndefinedKeyword(AstNode<'parent, 'a, TSUndefinedKeyword>),
    TSVoidKeyword(AstNode<'parent, 'a, TSVoidKeyword>),
    TSSymbolKeyword(AstNode<'parent, 'a, TSSymbolKeyword>),
    TSThisType(AstNode<'parent, 'a, TSThisType>),
    TSObjectKeyword(AstNode<'parent, 'a, TSObjectKeyword>),
    TSBigIntKeyword(AstNode<'parent, 'a, TSBigIntKeyword>),
    TSTypeReference(AstNode<'parent, 'a, TSTypeReference<'a>>),
    TSQualifiedName(AstNode<'parent, 'a, TSQualifiedName<'a>>),
    TSTypeParameterInstantiation(AstNode<'parent, 'a, TSTypeParameterInstantiation<'a>>),
    TSTypeParameter(AstNode<'parent, 'a, TSTypeParameter<'a>>),
    TSTypeParameterDeclaration(AstNode<'parent, 'a, TSTypeParameterDeclaration<'a>>),
    TSTypeAliasDeclaration(AstNode<'parent, 'a, TSTypeAliasDeclaration<'a>>),
    TSClassImplements(AstNode<'parent, 'a, TSClassImplements<'a>>),
    TSInterfaceDeclaration(AstNode<'parent, 'a, TSInterfaceDeclaration<'a>>),
    TSInterfaceBody(AstNode<'parent, 'a, TSInterfaceBody<'a>>),
    TSPropertySignature(AstNode<'parent, 'a, TSPropertySignature<'a>>),
    TSIndexSignature(AstNode<'parent, 'a, TSIndexSignature<'a>>),
    TSCallSignatureDeclaration(AstNode<'parent, 'a, TSCallSignatureDeclaration<'a>>),
    TSMethodSignature(AstNode<'parent, 'a, TSMethodSignature<'a>>),
    TSConstructSignatureDeclaration(AstNode<'parent, 'a, TSConstructSignatureDeclaration<'a>>),
    TSIndexSignatureName(AstNode<'parent, 'a, TSIndexSignatureName<'a>>),
    TSInterfaceHeritage(AstNode<'parent, 'a, TSInterfaceHeritage<'a>>),
    TSTypePredicate(AstNode<'parent, 'a, TSTypePredicate<'a>>),
    TSExternalModuleDeclaration(AstNode<'parent, 'a, TSExternalModuleDeclaration<'a>>),
    TSNamespaceDeclaration(AstNode<'parent, 'a, TSNamespaceDeclaration<'a>>),
    TSGlobalDeclaration(AstNode<'parent, 'a, TSGlobalDeclaration<'a>>),
    TSModuleBlock(AstNode<'parent, 'a, TSModuleBlock<'a>>),
    TSTypeLiteral(AstNode<'parent, 'a, TSTypeLiteral<'a>>),
    TSInferType(AstNode<'parent, 'a, TSInferType<'a>>),
    TSTypeQuery(AstNode<'parent, 'a, TSTypeQuery<'a>>),
    TSImportType(AstNode<'parent, 'a, TSImportType<'a>>),
    TSImportTypeQualifiedName(AstNode<'parent, 'a, TSImportTypeQualifiedName<'a>>),
    TSFunctionType(AstNode<'parent, 'a, TSFunctionType<'a>>),
    TSConstructorType(AstNode<'parent, 'a, TSConstructorType<'a>>),
    TSMappedType(AstNode<'parent, 'a, TSMappedType<'a>>),
    TSTemplateLiteralType(AstNode<'parent, 'a, TSTemplateLiteralType<'a>>),
    TSAsExpression(AstNode<'parent, 'a, TSAsExpression<'a>>),
    TSSatisfiesExpression(AstNode<'parent, 'a, TSSatisfiesExpression<'a>>),
    TSTypeAssertion(AstNode<'parent, 'a, TSTypeAssertion<'a>>),
    TSImportEqualsDeclaration(AstNode<'parent, 'a, TSImportEqualsDeclaration<'a>>),
    TSExternalModuleReference(AstNode<'parent, 'a, TSExternalModuleReference<'a>>),
    TSNonNullExpression(AstNode<'parent, 'a, TSNonNullExpression<'a>>),
    Decorator(AstNode<'parent, 'a, Decorator<'a>>),
    TSExportAssignment(AstNode<'parent, 'a, TSExportAssignment<'a>>),
    TSNamespaceExportDeclaration(AstNode<'parent, 'a, TSNamespaceExportDeclaration<'a>>),
    TSInstantiationExpression(AstNode<'parent, 'a, TSInstantiationExpression<'a>>),
    JSDocNullableType(AstNode<'parent, 'a, JSDocNullableType<'a>>),
    JSDocNonNullableType(AstNode<'parent, 'a, JSDocNonNullableType<'a>>),
    JSDocUnknownType(AstNode<'parent, 'a, JSDocUnknownType>),
}

impl<'a> AstNodeKind<'_, 'a> {
    /// Returns the node as a parent reference.
    #[inline]
    pub fn as_ast_nodes(&self) -> AstNodes<'_, 'a> {
        match self {
            Self::Program(n) => AstNodes::Program(n),
            Self::IdentifierName(n) => AstNodes::IdentifierName(n),
            Self::IdentifierReference(n) => AstNodes::IdentifierReference(n),
            Self::BindingIdentifier(n) => AstNodes::BindingIdentifier(n),
            Self::LabelIdentifier(n) => AstNodes::LabelIdentifier(n),
            Self::ThisExpression(n) => AstNodes::ThisExpression(n),
            Self::ArrayExpression(n) => AstNodes::ArrayExpression(n),
            Self::Elision(n) => AstNodes::Elision(n),
            Self::ObjectExpression(n) => AstNodes::ObjectExpression(n),
            Self::ObjectProperty(n) => AstNodes::ObjectProperty(n),
            Self::ObjectMethodProperty(n) => AstNodes::ObjectMethodProperty(n),
            Self::TemplateLiteral(n) => AstNodes::TemplateLiteral(n),
            Self::TaggedTemplateExpression(n) => AstNodes::TaggedTemplateExpression(n),
            Self::TemplateElement(n) => AstNodes::TemplateElement(n),
            Self::ComputedMemberExpression(n) => AstNodes::ComputedMemberExpression(n),
            Self::StaticMemberExpression(n) => AstNodes::StaticMemberExpression(n),
            Self::PrivateFieldExpression(n) => AstNodes::PrivateFieldExpression(n),
            Self::CallExpression(n) => AstNodes::CallExpression(n),
            Self::NewExpression(n) => AstNodes::NewExpression(n),
            Self::ImportMeta(n) => AstNodes::ImportMeta(n),
            Self::NewTarget(n) => AstNodes::NewTarget(n),
            Self::SpreadElement(n) => AstNodes::SpreadElement(n),
            Self::UpdateExpression(n) => AstNodes::UpdateExpression(n),
            Self::UnaryExpression(n) => AstNodes::UnaryExpression(n),
            Self::BinaryExpression(n) => AstNodes::BinaryExpression(n),
            Self::PrivateInExpression(n) => AstNodes::PrivateInExpression(n),
            Self::LogicalExpression(n) => AstNodes::LogicalExpression(n),
            Self::ConditionalExpression(n) => AstNodes::ConditionalExpression(n),
            Self::AssignmentExpression(n) => AstNodes::AssignmentExpression(n),
            Self::ArrayAssignmentTarget(n) => AstNodes::ArrayAssignmentTarget(n),
            Self::ObjectAssignmentTarget(n) => AstNodes::ObjectAssignmentTarget(n),
            Self::AssignmentTargetRest(n) => AstNodes::AssignmentTargetRest(n),
            Self::AssignmentTargetWithDefault(n) => AstNodes::AssignmentTargetWithDefault(n),
            Self::AssignmentTargetPropertyIdentifier(n) => {
                AstNodes::AssignmentTargetPropertyIdentifier(n)
            }
            Self::AssignmentTargetPropertyProperty(n) => {
                AstNodes::AssignmentTargetPropertyProperty(n)
            }
            Self::SequenceExpression(n) => AstNodes::SequenceExpression(n),
            Self::Super(n) => AstNodes::Super(n),
            Self::AwaitExpression(n) => AstNodes::AwaitExpression(n),
            Self::ChainExpression(n) => AstNodes::ChainExpression(n),
            Self::ParenthesizedExpression(n) => AstNodes::ParenthesizedExpression(n),
            Self::Directive(n) => AstNodes::Directive(n),
            Self::Hashbang(n) => AstNodes::Hashbang(n),
            Self::BlockStatement(n) => AstNodes::BlockStatement(n),
            Self::VariableDeclaration(n) => AstNodes::VariableDeclaration(n),
            Self::VariableDeclarator(n) => AstNodes::VariableDeclarator(n),
            Self::EmptyStatement(n) => AstNodes::EmptyStatement(n),
            Self::ExpressionStatement(n) => AstNodes::ExpressionStatement(n),
            Self::IfStatement(n) => AstNodes::IfStatement(n),
            Self::DoWhileStatement(n) => AstNodes::DoWhileStatement(n),
            Self::WhileStatement(n) => AstNodes::WhileStatement(n),
            Self::ForStatement(n) => AstNodes::ForStatement(n),
            Self::ForInStatement(n) => AstNodes::ForInStatement(n),
            Self::ForOfStatement(n) => AstNodes::ForOfStatement(n),
            Self::ContinueStatement(n) => AstNodes::ContinueStatement(n),
            Self::BreakStatement(n) => AstNodes::BreakStatement(n),
            Self::ReturnStatement(n) => AstNodes::ReturnStatement(n),
            Self::WithStatement(n) => AstNodes::WithStatement(n),
            Self::SwitchStatement(n) => AstNodes::SwitchStatement(n),
            Self::SwitchCase(n) => AstNodes::SwitchCase(n),
            Self::LabeledStatement(n) => AstNodes::LabeledStatement(n),
            Self::ThrowStatement(n) => AstNodes::ThrowStatement(n),
            Self::TryStatement(n) => AstNodes::TryStatement(n),
            Self::CatchClause(n) => AstNodes::CatchClause(n),
            Self::CatchParameter(n) => AstNodes::CatchParameter(n),
            Self::DebuggerStatement(n) => AstNodes::DebuggerStatement(n),
            Self::AssignmentPattern(n) => AstNodes::AssignmentPattern(n),
            Self::ObjectPattern(n) => AstNodes::ObjectPattern(n),
            Self::BindingProperty(n) => AstNodes::BindingProperty(n),
            Self::ArrayPattern(n) => AstNodes::ArrayPattern(n),
            Self::BindingRestElement(n) => AstNodes::BindingRestElement(n),
            Self::Function(n) => AstNodes::Function(n),
            Self::FormalParameters(n) => AstNodes::FormalParameters(n),
            Self::FormalParameter(n) => AstNodes::FormalParameter(n),
            Self::FormalParameterRest(n) => AstNodes::FormalParameterRest(n),
            Self::FunctionBody(n) => AstNodes::FunctionBody(n),
            Self::ArrowFunctionExpression(n) => AstNodes::ArrowFunctionExpression(n),
            Self::YieldExpression(n) => AstNodes::YieldExpression(n),
            Self::Class(n) => AstNodes::Class(n),
            Self::ClassBody(n) => AstNodes::ClassBody(n),
            Self::MethodDefinition(n) => AstNodes::MethodDefinition(n),
            Self::PropertyDefinition(n) => AstNodes::PropertyDefinition(n),
            Self::PrivateIdentifier(n) => AstNodes::PrivateIdentifier(n),
            Self::StaticBlock(n) => AstNodes::StaticBlock(n),
            Self::AccessorProperty(n) => AstNodes::AccessorProperty(n),
            Self::ImportExpression(n) => AstNodes::ImportExpression(n),
            Self::ImportDeclaration(n) => AstNodes::ImportDeclaration(n),
            Self::ImportSpecifier(n) => AstNodes::ImportSpecifier(n),
            Self::ImportDefaultSpecifier(n) => AstNodes::ImportDefaultSpecifier(n),
            Self::ImportNamespaceSpecifier(n) => AstNodes::ImportNamespaceSpecifier(n),
            Self::WithClause(n) => AstNodes::WithClause(n),
            Self::ImportAttribute(n) => AstNodes::ImportAttribute(n),
            Self::ExportDeclaration(n) => AstNodes::ExportDeclaration(n),
            Self::ExportNamedDeclaration(n) => AstNodes::ExportNamedDeclaration(n),
            Self::ExportFromDeclaration(n) => AstNodes::ExportFromDeclaration(n),
            Self::ExportDefaultDeclaration(n) => AstNodes::ExportDefaultDeclaration(n),
            Self::ExportAllDeclaration(n) => AstNodes::ExportAllDeclaration(n),
            Self::ExportSpecifier(n) => AstNodes::ExportSpecifier(n),
            Self::V8IntrinsicExpression(n) => AstNodes::V8IntrinsicExpression(n),
            Self::BooleanLiteral(n) => AstNodes::BooleanLiteral(n),
            Self::NullLiteral(n) => AstNodes::NullLiteral(n),
            Self::NumericLiteral(n) => AstNodes::NumericLiteral(n),
            Self::StringLiteral(n) => AstNodes::StringLiteral(n),
            Self::BigIntLiteral(n) => AstNodes::BigIntLiteral(n),
            Self::RegExpLiteral(n) => AstNodes::RegExpLiteral(n),
            Self::JSXElement(n) => AstNodes::JSXElement(n),
            Self::JSXOpeningElement(n) => AstNodes::JSXOpeningElement(n),
            Self::JSXClosingElement(n) => AstNodes::JSXClosingElement(n),
            Self::JSXFragment(n) => AstNodes::JSXFragment(n),
            Self::JSXOpeningFragment(n) => AstNodes::JSXOpeningFragment(n),
            Self::JSXClosingFragment(n) => AstNodes::JSXClosingFragment(n),
            Self::JSXNamespacedName(n) => AstNodes::JSXNamespacedName(n),
            Self::JSXMemberExpression(n) => AstNodes::JSXMemberExpression(n),
            Self::JSXExpressionContainer(n) => AstNodes::JSXExpressionContainer(n),
            Self::JSXEmptyExpression(n) => AstNodes::JSXEmptyExpression(n),
            Self::JSXAttribute(n) => AstNodes::JSXAttribute(n),
            Self::JSXSpreadAttribute(n) => AstNodes::JSXSpreadAttribute(n),
            Self::JSXIdentifier(n) => AstNodes::JSXIdentifier(n),
            Self::JSXSpreadChild(n) => AstNodes::JSXSpreadChild(n),
            Self::JSXText(n) => AstNodes::JSXText(n),
            Self::TSThisParameter(n) => AstNodes::TSThisParameter(n),
            Self::TSEnumDeclaration(n) => AstNodes::TSEnumDeclaration(n),
            Self::TSEnumBody(n) => AstNodes::TSEnumBody(n),
            Self::TSEnumMember(n) => AstNodes::TSEnumMember(n),
            Self::TSTypeAnnotation(n) => AstNodes::TSTypeAnnotation(n),
            Self::TSLiteralType(n) => AstNodes::TSLiteralType(n),
            Self::TSConditionalType(n) => AstNodes::TSConditionalType(n),
            Self::TSUnionType(n) => AstNodes::TSUnionType(n),
            Self::TSIntersectionType(n) => AstNodes::TSIntersectionType(n),
            Self::TSParenthesizedType(n) => AstNodes::TSParenthesizedType(n),
            Self::TSTypeOperator(n) => AstNodes::TSTypeOperator(n),
            Self::TSArrayType(n) => AstNodes::TSArrayType(n),
            Self::TSIndexedAccessType(n) => AstNodes::TSIndexedAccessType(n),
            Self::TSTupleType(n) => AstNodes::TSTupleType(n),
            Self::TSNamedTupleMember(n) => AstNodes::TSNamedTupleMember(n),
            Self::TSOptionalType(n) => AstNodes::TSOptionalType(n),
            Self::TSRestType(n) => AstNodes::TSRestType(n),
            Self::TSAnyKeyword(n) => AstNodes::TSAnyKeyword(n),
            Self::TSStringKeyword(n) => AstNodes::TSStringKeyword(n),
            Self::TSBooleanKeyword(n) => AstNodes::TSBooleanKeyword(n),
            Self::TSNumberKeyword(n) => AstNodes::TSNumberKeyword(n),
            Self::TSNeverKeyword(n) => AstNodes::TSNeverKeyword(n),
            Self::TSIntrinsicKeyword(n) => AstNodes::TSIntrinsicKeyword(n),
            Self::TSUnknownKeyword(n) => AstNodes::TSUnknownKeyword(n),
            Self::TSNullKeyword(n) => AstNodes::TSNullKeyword(n),
            Self::TSUndefinedKeyword(n) => AstNodes::TSUndefinedKeyword(n),
            Self::TSVoidKeyword(n) => AstNodes::TSVoidKeyword(n),
            Self::TSSymbolKeyword(n) => AstNodes::TSSymbolKeyword(n),
            Self::TSThisType(n) => AstNodes::TSThisType(n),
            Self::TSObjectKeyword(n) => AstNodes::TSObjectKeyword(n),
            Self::TSBigIntKeyword(n) => AstNodes::TSBigIntKeyword(n),
            Self::TSTypeReference(n) => AstNodes::TSTypeReference(n),
            Self::TSQualifiedName(n) => AstNodes::TSQualifiedName(n),
            Self::TSTypeParameterInstantiation(n) => AstNodes::TSTypeParameterInstantiation(n),
            Self::TSTypeParameter(n) => AstNodes::TSTypeParameter(n),
            Self::TSTypeParameterDeclaration(n) => AstNodes::TSTypeParameterDeclaration(n),
            Self::TSTypeAliasDeclaration(n) => AstNodes::TSTypeAliasDeclaration(n),
            Self::TSClassImplements(n) => AstNodes::TSClassImplements(n),
            Self::TSInterfaceDeclaration(n) => AstNodes::TSInterfaceDeclaration(n),
            Self::TSInterfaceBody(n) => AstNodes::TSInterfaceBody(n),
            Self::TSPropertySignature(n) => AstNodes::TSPropertySignature(n),
            Self::TSIndexSignature(n) => AstNodes::TSIndexSignature(n),
            Self::TSCallSignatureDeclaration(n) => AstNodes::TSCallSignatureDeclaration(n),
            Self::TSMethodSignature(n) => AstNodes::TSMethodSignature(n),
            Self::TSConstructSignatureDeclaration(n) => {
                AstNodes::TSConstructSignatureDeclaration(n)
            }
            Self::TSIndexSignatureName(n) => AstNodes::TSIndexSignatureName(n),
            Self::TSInterfaceHeritage(n) => AstNodes::TSInterfaceHeritage(n),
            Self::TSTypePredicate(n) => AstNodes::TSTypePredicate(n),
            Self::TSExternalModuleDeclaration(n) => AstNodes::TSExternalModuleDeclaration(n),
            Self::TSNamespaceDeclaration(n) => AstNodes::TSNamespaceDeclaration(n),
            Self::TSGlobalDeclaration(n) => AstNodes::TSGlobalDeclaration(n),
            Self::TSModuleBlock(n) => AstNodes::TSModuleBlock(n),
            Self::TSTypeLiteral(n) => AstNodes::TSTypeLiteral(n),
            Self::TSInferType(n) => AstNodes::TSInferType(n),
            Self::TSTypeQuery(n) => AstNodes::TSTypeQuery(n),
            Self::TSImportType(n) => AstNodes::TSImportType(n),
            Self::TSImportTypeQualifiedName(n) => AstNodes::TSImportTypeQualifiedName(n),
            Self::TSFunctionType(n) => AstNodes::TSFunctionType(n),
            Self::TSConstructorType(n) => AstNodes::TSConstructorType(n),
            Self::TSMappedType(n) => AstNodes::TSMappedType(n),
            Self::TSTemplateLiteralType(n) => AstNodes::TSTemplateLiteralType(n),
            Self::TSAsExpression(n) => AstNodes::TSAsExpression(n),
            Self::TSSatisfiesExpression(n) => AstNodes::TSSatisfiesExpression(n),
            Self::TSTypeAssertion(n) => AstNodes::TSTypeAssertion(n),
            Self::TSImportEqualsDeclaration(n) => AstNodes::TSImportEqualsDeclaration(n),
            Self::TSExternalModuleReference(n) => AstNodes::TSExternalModuleReference(n),
            Self::TSNonNullExpression(n) => AstNodes::TSNonNullExpression(n),
            Self::Decorator(n) => AstNodes::Decorator(n),
            Self::TSExportAssignment(n) => AstNodes::TSExportAssignment(n),
            Self::TSNamespaceExportDeclaration(n) => AstNodes::TSNamespaceExportDeclaration(n),
            Self::TSInstantiationExpression(n) => AstNodes::TSInstantiationExpression(n),
            Self::JSDocNullableType(n) => AstNodes::JSDocNullableType(n),
            Self::JSDocNonNullableType(n) => AstNodes::JSDocNonNullableType(n),
            Self::JSDocUnknownType(n) => AstNodes::JSDocUnknownType(n),
        }
    }
}

impl GetSpan for AstNodeKind<'_, '_> {
    #[inline]
    fn span(&self) -> Span {
        match self {
            Self::Program(n) => n.span(),
            Self::IdentifierName(n) => n.span(),
            Self::IdentifierReference(n) => n.span(),
            Self::BindingIdentifier(n) => n.span(),
            Self::LabelIdentifier(n) => n.span(),
            Self::ThisExpression(n) => n.span(),
            Self::ArrayExpression(n) => n.span(),
            Self::Elision(n) => n.span(),
            Self::ObjectExpression(n) => n.span(),
            Self::ObjectProperty(n) => n.span(),
            Self::ObjectMethodProperty(n) => n.span(),
            Self::TemplateLiteral(n) => n.span(),
            Self::TaggedTemplateExpression(n) => n.span(),
            Self::TemplateElement(n) => n.span(),
            Self::ComputedMemberExpression(n) => n.span(),
            Self::StaticMemberExpression(n) => n.span(),
            Self::PrivateFieldExpression(n) => n.span(),
            Self::CallExpression(n) => n.span(),
            Self::NewExpression(n) => n.span(),
            Self::ImportMeta(n) => n.span(),
            Self::NewTarget(n) => n.span(),
            Self::SpreadElement(n) => n.span(),
            Self::UpdateExpression(n) => n.span(),
            Self::UnaryExpression(n) => n.span(),
            Self::BinaryExpression(n) => n.span(),
            Self::PrivateInExpression(n) => n.span(),
            Self::LogicalExpression(n) => n.span(),
            Self::ConditionalExpression(n) => n.span(),
            Self::AssignmentExpression(n) => n.span(),
            Self::ArrayAssignmentTarget(n) => n.span(),
            Self::ObjectAssignmentTarget(n) => n.span(),
            Self::AssignmentTargetRest(n) => n.span(),
            Self::AssignmentTargetWithDefault(n) => n.span(),
            Self::AssignmentTargetPropertyIdentifier(n) => n.span(),
            Self::AssignmentTargetPropertyProperty(n) => n.span(),
            Self::SequenceExpression(n) => n.span(),
            Self::Super(n) => n.span(),
            Self::AwaitExpression(n) => n.span(),
            Self::ChainExpression(n) => n.span(),
            Self::ParenthesizedExpression(n) => n.span(),
            Self::Directive(n) => n.span(),
            Self::Hashbang(n) => n.span(),
            Self::BlockStatement(n) => n.span(),
            Self::VariableDeclaration(n) => n.span(),
            Self::VariableDeclarator(n) => n.span(),
            Self::EmptyStatement(n) => n.span(),
            Self::ExpressionStatement(n) => n.span(),
            Self::IfStatement(n) => n.span(),
            Self::DoWhileStatement(n) => n.span(),
            Self::WhileStatement(n) => n.span(),
            Self::ForStatement(n) => n.span(),
            Self::ForInStatement(n) => n.span(),
            Self::ForOfStatement(n) => n.span(),
            Self::ContinueStatement(n) => n.span(),
            Self::BreakStatement(n) => n.span(),
            Self::ReturnStatement(n) => n.span(),
            Self::WithStatement(n) => n.span(),
            Self::SwitchStatement(n) => n.span(),
            Self::SwitchCase(n) => n.span(),
            Self::LabeledStatement(n) => n.span(),
            Self::ThrowStatement(n) => n.span(),
            Self::TryStatement(n) => n.span(),
            Self::CatchClause(n) => n.span(),
            Self::CatchParameter(n) => n.span(),
            Self::DebuggerStatement(n) => n.span(),
            Self::AssignmentPattern(n) => n.span(),
            Self::ObjectPattern(n) => n.span(),
            Self::BindingProperty(n) => n.span(),
            Self::ArrayPattern(n) => n.span(),
            Self::BindingRestElement(n) => n.span(),
            Self::Function(n) => n.span(),
            Self::FormalParameters(n) => n.span(),
            Self::FormalParameter(n) => n.span(),
            Self::FormalParameterRest(n) => n.span(),
            Self::FunctionBody(n) => n.span(),
            Self::ArrowFunctionExpression(n) => n.span(),
            Self::YieldExpression(n) => n.span(),
            Self::Class(n) => n.span(),
            Self::ClassBody(n) => n.span(),
            Self::MethodDefinition(n) => n.span(),
            Self::PropertyDefinition(n) => n.span(),
            Self::PrivateIdentifier(n) => n.span(),
            Self::StaticBlock(n) => n.span(),
            Self::AccessorProperty(n) => n.span(),
            Self::ImportExpression(n) => n.span(),
            Self::ImportDeclaration(n) => n.span(),
            Self::ImportSpecifier(n) => n.span(),
            Self::ImportDefaultSpecifier(n) => n.span(),
            Self::ImportNamespaceSpecifier(n) => n.span(),
            Self::WithClause(n) => n.span(),
            Self::ImportAttribute(n) => n.span(),
            Self::ExportDeclaration(n) => n.span(),
            Self::ExportNamedDeclaration(n) => n.span(),
            Self::ExportFromDeclaration(n) => n.span(),
            Self::ExportDefaultDeclaration(n) => n.span(),
            Self::ExportAllDeclaration(n) => n.span(),
            Self::ExportSpecifier(n) => n.span(),
            Self::V8IntrinsicExpression(n) => n.span(),
            Self::BooleanLiteral(n) => n.span(),
            Self::NullLiteral(n) => n.span(),
            Self::NumericLiteral(n) => n.span(),
            Self::StringLiteral(n) => n.span(),
            Self::BigIntLiteral(n) => n.span(),
            Self::RegExpLiteral(n) => n.span(),
            Self::JSXElement(n) => n.span(),
            Self::JSXOpeningElement(n) => n.span(),
            Self::JSXClosingElement(n) => n.span(),
            Self::JSXFragment(n) => n.span(),
            Self::JSXOpeningFragment(n) => n.span(),
            Self::JSXClosingFragment(n) => n.span(),
            Self::JSXNamespacedName(n) => n.span(),
            Self::JSXMemberExpression(n) => n.span(),
            Self::JSXExpressionContainer(n) => n.span(),
            Self::JSXEmptyExpression(n) => n.span(),
            Self::JSXAttribute(n) => n.span(),
            Self::JSXSpreadAttribute(n) => n.span(),
            Self::JSXIdentifier(n) => n.span(),
            Self::JSXSpreadChild(n) => n.span(),
            Self::JSXText(n) => n.span(),
            Self::TSThisParameter(n) => n.span(),
            Self::TSEnumDeclaration(n) => n.span(),
            Self::TSEnumBody(n) => n.span(),
            Self::TSEnumMember(n) => n.span(),
            Self::TSTypeAnnotation(n) => n.span(),
            Self::TSLiteralType(n) => n.span(),
            Self::TSConditionalType(n) => n.span(),
            Self::TSUnionType(n) => n.span(),
            Self::TSIntersectionType(n) => n.span(),
            Self::TSParenthesizedType(n) => n.span(),
            Self::TSTypeOperator(n) => n.span(),
            Self::TSArrayType(n) => n.span(),
            Self::TSIndexedAccessType(n) => n.span(),
            Self::TSTupleType(n) => n.span(),
            Self::TSNamedTupleMember(n) => n.span(),
            Self::TSOptionalType(n) => n.span(),
            Self::TSRestType(n) => n.span(),
            Self::TSAnyKeyword(n) => n.span(),
            Self::TSStringKeyword(n) => n.span(),
            Self::TSBooleanKeyword(n) => n.span(),
            Self::TSNumberKeyword(n) => n.span(),
            Self::TSNeverKeyword(n) => n.span(),
            Self::TSIntrinsicKeyword(n) => n.span(),
            Self::TSUnknownKeyword(n) => n.span(),
            Self::TSNullKeyword(n) => n.span(),
            Self::TSUndefinedKeyword(n) => n.span(),
            Self::TSVoidKeyword(n) => n.span(),
            Self::TSSymbolKeyword(n) => n.span(),
            Self::TSThisType(n) => n.span(),
            Self::TSObjectKeyword(n) => n.span(),
            Self::TSBigIntKeyword(n) => n.span(),
            Self::TSTypeReference(n) => n.span(),
            Self::TSQualifiedName(n) => n.span(),
            Self::TSTypeParameterInstantiation(n) => n.span(),
            Self::TSTypeParameter(n) => n.span(),
            Self::TSTypeParameterDeclaration(n) => n.span(),
            Self::TSTypeAliasDeclaration(n) => n.span(),
            Self::TSClassImplements(n) => n.span(),
            Self::TSInterfaceDeclaration(n) => n.span(),
            Self::TSInterfaceBody(n) => n.span(),
            Self::TSPropertySignature(n) => n.span(),
            Self::TSIndexSignature(n) => n.span(),
            Self::TSCallSignatureDeclaration(n) => n.span(),
            Self::TSMethodSignature(n) => n.span(),
            Self::TSConstructSignatureDeclaration(n) => n.span(),
            Self::TSIndexSignatureName(n) => n.span(),
            Self::TSInterfaceHeritage(n) => n.span(),
            Self::TSTypePredicate(n) => n.span(),
            Self::TSExternalModuleDeclaration(n) => n.span(),
            Self::TSNamespaceDeclaration(n) => n.span(),
            Self::TSGlobalDeclaration(n) => n.span(),
            Self::TSModuleBlock(n) => n.span(),
            Self::TSTypeLiteral(n) => n.span(),
            Self::TSInferType(n) => n.span(),
            Self::TSTypeQuery(n) => n.span(),
            Self::TSImportType(n) => n.span(),
            Self::TSImportTypeQualifiedName(n) => n.span(),
            Self::TSFunctionType(n) => n.span(),
            Self::TSConstructorType(n) => n.span(),
            Self::TSMappedType(n) => n.span(),
            Self::TSTemplateLiteralType(n) => n.span(),
            Self::TSAsExpression(n) => n.span(),
            Self::TSSatisfiesExpression(n) => n.span(),
            Self::TSTypeAssertion(n) => n.span(),
            Self::TSImportEqualsDeclaration(n) => n.span(),
            Self::TSExternalModuleReference(n) => n.span(),
            Self::TSNonNullExpression(n) => n.span(),
            Self::Decorator(n) => n.span(),
            Self::TSExportAssignment(n) => n.span(),
            Self::TSNamespaceExportDeclaration(n) => n.span(),
            Self::TSInstantiationExpression(n) => n.span(),
            Self::JSDocNullableType(n) => n.span(),
            Self::JSDocNonNullableType(n) => n.span(),
            Self::JSDocUnknownType(n) => n.span(),
        }
    }
}

impl<'parent, 'a> AstNodes<'parent, 'a> {
    /// Returns the span of this AST node.
    ///
    /// # Panics
    ///
    /// Panics when called on a `Dummy` node, which should never appear in a real AST.
    #[inline]
    pub fn span(&self) -> Span {
        match self {
            Self::Dummy() => panic!("Should never be called on a dummy node"),
            Self::Program(n) => n.span(),
            Self::IdentifierName(n) => n.span(),
            Self::IdentifierReference(n) => n.span(),
            Self::BindingIdentifier(n) => n.span(),
            Self::LabelIdentifier(n) => n.span(),
            Self::ThisExpression(n) => n.span(),
            Self::ArrayExpression(n) => n.span(),
            Self::Elision(n) => n.span(),
            Self::ObjectExpression(n) => n.span(),
            Self::ObjectProperty(n) => n.span(),
            Self::ObjectMethodProperty(n) => n.span(),
            Self::TemplateLiteral(n) => n.span(),
            Self::TaggedTemplateExpression(n) => n.span(),
            Self::TemplateElement(n) => n.span(),
            Self::ComputedMemberExpression(n) => n.span(),
            Self::StaticMemberExpression(n) => n.span(),
            Self::PrivateFieldExpression(n) => n.span(),
            Self::CallExpression(n) => n.span(),
            Self::NewExpression(n) => n.span(),
            Self::ImportMeta(n) => n.span(),
            Self::NewTarget(n) => n.span(),
            Self::SpreadElement(n) => n.span(),
            Self::UpdateExpression(n) => n.span(),
            Self::UnaryExpression(n) => n.span(),
            Self::BinaryExpression(n) => n.span(),
            Self::PrivateInExpression(n) => n.span(),
            Self::LogicalExpression(n) => n.span(),
            Self::ConditionalExpression(n) => n.span(),
            Self::AssignmentExpression(n) => n.span(),
            Self::ArrayAssignmentTarget(n) => n.span(),
            Self::ObjectAssignmentTarget(n) => n.span(),
            Self::AssignmentTargetRest(n) => n.span(),
            Self::AssignmentTargetWithDefault(n) => n.span(),
            Self::AssignmentTargetPropertyIdentifier(n) => n.span(),
            Self::AssignmentTargetPropertyProperty(n) => n.span(),
            Self::SequenceExpression(n) => n.span(),
            Self::Super(n) => n.span(),
            Self::AwaitExpression(n) => n.span(),
            Self::ChainExpression(n) => n.span(),
            Self::ParenthesizedExpression(n) => n.span(),
            Self::Directive(n) => n.span(),
            Self::Hashbang(n) => n.span(),
            Self::BlockStatement(n) => n.span(),
            Self::VariableDeclaration(n) => n.span(),
            Self::VariableDeclarator(n) => n.span(),
            Self::EmptyStatement(n) => n.span(),
            Self::ExpressionStatement(n) => n.span(),
            Self::IfStatement(n) => n.span(),
            Self::DoWhileStatement(n) => n.span(),
            Self::WhileStatement(n) => n.span(),
            Self::ForStatement(n) => n.span(),
            Self::ForInStatement(n) => n.span(),
            Self::ForOfStatement(n) => n.span(),
            Self::ContinueStatement(n) => n.span(),
            Self::BreakStatement(n) => n.span(),
            Self::ReturnStatement(n) => n.span(),
            Self::WithStatement(n) => n.span(),
            Self::SwitchStatement(n) => n.span(),
            Self::SwitchCase(n) => n.span(),
            Self::LabeledStatement(n) => n.span(),
            Self::ThrowStatement(n) => n.span(),
            Self::TryStatement(n) => n.span(),
            Self::CatchClause(n) => n.span(),
            Self::CatchParameter(n) => n.span(),
            Self::DebuggerStatement(n) => n.span(),
            Self::AssignmentPattern(n) => n.span(),
            Self::ObjectPattern(n) => n.span(),
            Self::BindingProperty(n) => n.span(),
            Self::ArrayPattern(n) => n.span(),
            Self::BindingRestElement(n) => n.span(),
            Self::Function(n) => n.span(),
            Self::FormalParameters(n) => n.span(),
            Self::FormalParameter(n) => n.span(),
            Self::FormalParameterRest(n) => n.span(),
            Self::FunctionBody(n) => n.span(),
            Self::ArrowFunctionExpression(n) => n.span(),
            Self::YieldExpression(n) => n.span(),
            Self::Class(n) => n.span(),
            Self::ClassBody(n) => n.span(),
            Self::MethodDefinition(n) => n.span(),
            Self::PropertyDefinition(n) => n.span(),
            Self::PrivateIdentifier(n) => n.span(),
            Self::StaticBlock(n) => n.span(),
            Self::AccessorProperty(n) => n.span(),
            Self::ImportExpression(n) => n.span(),
            Self::ImportDeclaration(n) => n.span(),
            Self::ImportSpecifier(n) => n.span(),
            Self::ImportDefaultSpecifier(n) => n.span(),
            Self::ImportNamespaceSpecifier(n) => n.span(),
            Self::WithClause(n) => n.span(),
            Self::ImportAttribute(n) => n.span(),
            Self::ExportDeclaration(n) => n.span(),
            Self::ExportNamedDeclaration(n) => n.span(),
            Self::ExportFromDeclaration(n) => n.span(),
            Self::ExportDefaultDeclaration(n) => n.span(),
            Self::ExportAllDeclaration(n) => n.span(),
            Self::ExportSpecifier(n) => n.span(),
            Self::V8IntrinsicExpression(n) => n.span(),
            Self::BooleanLiteral(n) => n.span(),
            Self::NullLiteral(n) => n.span(),
            Self::NumericLiteral(n) => n.span(),
            Self::StringLiteral(n) => n.span(),
            Self::BigIntLiteral(n) => n.span(),
            Self::RegExpLiteral(n) => n.span(),
            Self::JSXElement(n) => n.span(),
            Self::JSXOpeningElement(n) => n.span(),
            Self::JSXClosingElement(n) => n.span(),
            Self::JSXFragment(n) => n.span(),
            Self::JSXOpeningFragment(n) => n.span(),
            Self::JSXClosingFragment(n) => n.span(),
            Self::JSXNamespacedName(n) => n.span(),
            Self::JSXMemberExpression(n) => n.span(),
            Self::JSXExpressionContainer(n) => n.span(),
            Self::JSXEmptyExpression(n) => n.span(),
            Self::JSXAttribute(n) => n.span(),
            Self::JSXSpreadAttribute(n) => n.span(),
            Self::JSXIdentifier(n) => n.span(),
            Self::JSXSpreadChild(n) => n.span(),
            Self::JSXText(n) => n.span(),
            Self::TSThisParameter(n) => n.span(),
            Self::TSEnumDeclaration(n) => n.span(),
            Self::TSEnumBody(n) => n.span(),
            Self::TSEnumMember(n) => n.span(),
            Self::TSTypeAnnotation(n) => n.span(),
            Self::TSLiteralType(n) => n.span(),
            Self::TSConditionalType(n) => n.span(),
            Self::TSUnionType(n) => n.span(),
            Self::TSIntersectionType(n) => n.span(),
            Self::TSParenthesizedType(n) => n.span(),
            Self::TSTypeOperator(n) => n.span(),
            Self::TSArrayType(n) => n.span(),
            Self::TSIndexedAccessType(n) => n.span(),
            Self::TSTupleType(n) => n.span(),
            Self::TSNamedTupleMember(n) => n.span(),
            Self::TSOptionalType(n) => n.span(),
            Self::TSRestType(n) => n.span(),
            Self::TSAnyKeyword(n) => n.span(),
            Self::TSStringKeyword(n) => n.span(),
            Self::TSBooleanKeyword(n) => n.span(),
            Self::TSNumberKeyword(n) => n.span(),
            Self::TSNeverKeyword(n) => n.span(),
            Self::TSIntrinsicKeyword(n) => n.span(),
            Self::TSUnknownKeyword(n) => n.span(),
            Self::TSNullKeyword(n) => n.span(),
            Self::TSUndefinedKeyword(n) => n.span(),
            Self::TSVoidKeyword(n) => n.span(),
            Self::TSSymbolKeyword(n) => n.span(),
            Self::TSThisType(n) => n.span(),
            Self::TSObjectKeyword(n) => n.span(),
            Self::TSBigIntKeyword(n) => n.span(),
            Self::TSTypeReference(n) => n.span(),
            Self::TSQualifiedName(n) => n.span(),
            Self::TSTypeParameterInstantiation(n) => n.span(),
            Self::TSTypeParameter(n) => n.span(),
            Self::TSTypeParameterDeclaration(n) => n.span(),
            Self::TSTypeAliasDeclaration(n) => n.span(),
            Self::TSClassImplements(n) => n.span(),
            Self::TSInterfaceDeclaration(n) => n.span(),
            Self::TSInterfaceBody(n) => n.span(),
            Self::TSPropertySignature(n) => n.span(),
            Self::TSIndexSignature(n) => n.span(),
            Self::TSCallSignatureDeclaration(n) => n.span(),
            Self::TSMethodSignature(n) => n.span(),
            Self::TSConstructSignatureDeclaration(n) => n.span(),
            Self::TSIndexSignatureName(n) => n.span(),
            Self::TSInterfaceHeritage(n) => n.span(),
            Self::TSTypePredicate(n) => n.span(),
            Self::TSExternalModuleDeclaration(n) => n.span(),
            Self::TSNamespaceDeclaration(n) => n.span(),
            Self::TSGlobalDeclaration(n) => n.span(),
            Self::TSModuleBlock(n) => n.span(),
            Self::TSTypeLiteral(n) => n.span(),
            Self::TSInferType(n) => n.span(),
            Self::TSTypeQuery(n) => n.span(),
            Self::TSImportType(n) => n.span(),
            Self::TSImportTypeQualifiedName(n) => n.span(),
            Self::TSFunctionType(n) => n.span(),
            Self::TSConstructorType(n) => n.span(),
            Self::TSMappedType(n) => n.span(),
            Self::TSTemplateLiteralType(n) => n.span(),
            Self::TSAsExpression(n) => n.span(),
            Self::TSSatisfiesExpression(n) => n.span(),
            Self::TSTypeAssertion(n) => n.span(),
            Self::TSImportEqualsDeclaration(n) => n.span(),
            Self::TSExternalModuleReference(n) => n.span(),
            Self::TSNonNullExpression(n) => n.span(),
            Self::Decorator(n) => n.span(),
            Self::TSExportAssignment(n) => n.span(),
            Self::TSNamespaceExportDeclaration(n) => n.span(),
            Self::TSInstantiationExpression(n) => n.span(),
            Self::JSDocNullableType(n) => n.span(),
            Self::JSDocNonNullableType(n) => n.span(),
            Self::JSDocUnknownType(n) => n.span(),
        }
    }
    /// Returns the parent of this AST node.
    ///
    /// # Panics
    ///
    /// Panics when called on a `Dummy` node, which should never appear in a real AST.
    #[inline]
    pub fn parent(&self) -> &AstNodes<'parent, 'a> {
        match self {
            Self::Dummy() => panic!("Should never be called on a dummy node"),
            Self::Program(n) => n.parent(),
            Self::IdentifierName(n) => n.parent(),
            Self::IdentifierReference(n) => n.parent(),
            Self::BindingIdentifier(n) => n.parent(),
            Self::LabelIdentifier(n) => n.parent(),
            Self::ThisExpression(n) => n.parent(),
            Self::ArrayExpression(n) => n.parent(),
            Self::Elision(n) => n.parent(),
            Self::ObjectExpression(n) => n.parent(),
            Self::ObjectProperty(n) => n.parent(),
            Self::ObjectMethodProperty(n) => n.parent(),
            Self::TemplateLiteral(n) => n.parent(),
            Self::TaggedTemplateExpression(n) => n.parent(),
            Self::TemplateElement(n) => n.parent(),
            Self::ComputedMemberExpression(n) => n.parent(),
            Self::StaticMemberExpression(n) => n.parent(),
            Self::PrivateFieldExpression(n) => n.parent(),
            Self::CallExpression(n) => n.parent(),
            Self::NewExpression(n) => n.parent(),
            Self::ImportMeta(n) => n.parent(),
            Self::NewTarget(n) => n.parent(),
            Self::SpreadElement(n) => n.parent(),
            Self::UpdateExpression(n) => n.parent(),
            Self::UnaryExpression(n) => n.parent(),
            Self::BinaryExpression(n) => n.parent(),
            Self::PrivateInExpression(n) => n.parent(),
            Self::LogicalExpression(n) => n.parent(),
            Self::ConditionalExpression(n) => n.parent(),
            Self::AssignmentExpression(n) => n.parent(),
            Self::ArrayAssignmentTarget(n) => n.parent(),
            Self::ObjectAssignmentTarget(n) => n.parent(),
            Self::AssignmentTargetRest(n) => n.parent(),
            Self::AssignmentTargetWithDefault(n) => n.parent(),
            Self::AssignmentTargetPropertyIdentifier(n) => n.parent(),
            Self::AssignmentTargetPropertyProperty(n) => n.parent(),
            Self::SequenceExpression(n) => n.parent(),
            Self::Super(n) => n.parent(),
            Self::AwaitExpression(n) => n.parent(),
            Self::ChainExpression(n) => n.parent(),
            Self::ParenthesizedExpression(n) => n.parent(),
            Self::Directive(n) => n.parent(),
            Self::Hashbang(n) => n.parent(),
            Self::BlockStatement(n) => n.parent(),
            Self::VariableDeclaration(n) => n.parent(),
            Self::VariableDeclarator(n) => n.parent(),
            Self::EmptyStatement(n) => n.parent(),
            Self::ExpressionStatement(n) => n.parent(),
            Self::IfStatement(n) => n.parent(),
            Self::DoWhileStatement(n) => n.parent(),
            Self::WhileStatement(n) => n.parent(),
            Self::ForStatement(n) => n.parent(),
            Self::ForInStatement(n) => n.parent(),
            Self::ForOfStatement(n) => n.parent(),
            Self::ContinueStatement(n) => n.parent(),
            Self::BreakStatement(n) => n.parent(),
            Self::ReturnStatement(n) => n.parent(),
            Self::WithStatement(n) => n.parent(),
            Self::SwitchStatement(n) => n.parent(),
            Self::SwitchCase(n) => n.parent(),
            Self::LabeledStatement(n) => n.parent(),
            Self::ThrowStatement(n) => n.parent(),
            Self::TryStatement(n) => n.parent(),
            Self::CatchClause(n) => n.parent(),
            Self::CatchParameter(n) => n.parent(),
            Self::DebuggerStatement(n) => n.parent(),
            Self::AssignmentPattern(n) => n.parent(),
            Self::ObjectPattern(n) => n.parent(),
            Self::BindingProperty(n) => n.parent(),
            Self::ArrayPattern(n) => n.parent(),
            Self::BindingRestElement(n) => n.parent(),
            Self::Function(n) => n.parent(),
            Self::FormalParameters(n) => n.parent(),
            Self::FormalParameter(n) => n.parent(),
            Self::FormalParameterRest(n) => n.parent(),
            Self::FunctionBody(n) => n.parent(),
            Self::ArrowFunctionExpression(n) => n.parent(),
            Self::YieldExpression(n) => n.parent(),
            Self::Class(n) => n.parent(),
            Self::ClassBody(n) => n.parent(),
            Self::MethodDefinition(n) => n.parent(),
            Self::PropertyDefinition(n) => n.parent(),
            Self::PrivateIdentifier(n) => n.parent(),
            Self::StaticBlock(n) => n.parent(),
            Self::AccessorProperty(n) => n.parent(),
            Self::ImportExpression(n) => n.parent(),
            Self::ImportDeclaration(n) => n.parent(),
            Self::ImportSpecifier(n) => n.parent(),
            Self::ImportDefaultSpecifier(n) => n.parent(),
            Self::ImportNamespaceSpecifier(n) => n.parent(),
            Self::WithClause(n) => n.parent(),
            Self::ImportAttribute(n) => n.parent(),
            Self::ExportDeclaration(n) => n.parent(),
            Self::ExportNamedDeclaration(n) => n.parent(),
            Self::ExportFromDeclaration(n) => n.parent(),
            Self::ExportDefaultDeclaration(n) => n.parent(),
            Self::ExportAllDeclaration(n) => n.parent(),
            Self::ExportSpecifier(n) => n.parent(),
            Self::V8IntrinsicExpression(n) => n.parent(),
            Self::BooleanLiteral(n) => n.parent(),
            Self::NullLiteral(n) => n.parent(),
            Self::NumericLiteral(n) => n.parent(),
            Self::StringLiteral(n) => n.parent(),
            Self::BigIntLiteral(n) => n.parent(),
            Self::RegExpLiteral(n) => n.parent(),
            Self::JSXElement(n) => n.parent(),
            Self::JSXOpeningElement(n) => n.parent(),
            Self::JSXClosingElement(n) => n.parent(),
            Self::JSXFragment(n) => n.parent(),
            Self::JSXOpeningFragment(n) => n.parent(),
            Self::JSXClosingFragment(n) => n.parent(),
            Self::JSXNamespacedName(n) => n.parent(),
            Self::JSXMemberExpression(n) => n.parent(),
            Self::JSXExpressionContainer(n) => n.parent(),
            Self::JSXEmptyExpression(n) => n.parent(),
            Self::JSXAttribute(n) => n.parent(),
            Self::JSXSpreadAttribute(n) => n.parent(),
            Self::JSXIdentifier(n) => n.parent(),
            Self::JSXSpreadChild(n) => n.parent(),
            Self::JSXText(n) => n.parent(),
            Self::TSThisParameter(n) => n.parent(),
            Self::TSEnumDeclaration(n) => n.parent(),
            Self::TSEnumBody(n) => n.parent(),
            Self::TSEnumMember(n) => n.parent(),
            Self::TSTypeAnnotation(n) => n.parent(),
            Self::TSLiteralType(n) => n.parent(),
            Self::TSConditionalType(n) => n.parent(),
            Self::TSUnionType(n) => n.parent(),
            Self::TSIntersectionType(n) => n.parent(),
            Self::TSParenthesizedType(n) => n.parent(),
            Self::TSTypeOperator(n) => n.parent(),
            Self::TSArrayType(n) => n.parent(),
            Self::TSIndexedAccessType(n) => n.parent(),
            Self::TSTupleType(n) => n.parent(),
            Self::TSNamedTupleMember(n) => n.parent(),
            Self::TSOptionalType(n) => n.parent(),
            Self::TSRestType(n) => n.parent(),
            Self::TSAnyKeyword(n) => n.parent(),
            Self::TSStringKeyword(n) => n.parent(),
            Self::TSBooleanKeyword(n) => n.parent(),
            Self::TSNumberKeyword(n) => n.parent(),
            Self::TSNeverKeyword(n) => n.parent(),
            Self::TSIntrinsicKeyword(n) => n.parent(),
            Self::TSUnknownKeyword(n) => n.parent(),
            Self::TSNullKeyword(n) => n.parent(),
            Self::TSUndefinedKeyword(n) => n.parent(),
            Self::TSVoidKeyword(n) => n.parent(),
            Self::TSSymbolKeyword(n) => n.parent(),
            Self::TSThisType(n) => n.parent(),
            Self::TSObjectKeyword(n) => n.parent(),
            Self::TSBigIntKeyword(n) => n.parent(),
            Self::TSTypeReference(n) => n.parent(),
            Self::TSQualifiedName(n) => n.parent(),
            Self::TSTypeParameterInstantiation(n) => n.parent(),
            Self::TSTypeParameter(n) => n.parent(),
            Self::TSTypeParameterDeclaration(n) => n.parent(),
            Self::TSTypeAliasDeclaration(n) => n.parent(),
            Self::TSClassImplements(n) => n.parent(),
            Self::TSInterfaceDeclaration(n) => n.parent(),
            Self::TSInterfaceBody(n) => n.parent(),
            Self::TSPropertySignature(n) => n.parent(),
            Self::TSIndexSignature(n) => n.parent(),
            Self::TSCallSignatureDeclaration(n) => n.parent(),
            Self::TSMethodSignature(n) => n.parent(),
            Self::TSConstructSignatureDeclaration(n) => n.parent(),
            Self::TSIndexSignatureName(n) => n.parent(),
            Self::TSInterfaceHeritage(n) => n.parent(),
            Self::TSTypePredicate(n) => n.parent(),
            Self::TSExternalModuleDeclaration(n) => n.parent(),
            Self::TSNamespaceDeclaration(n) => n.parent(),
            Self::TSGlobalDeclaration(n) => n.parent(),
            Self::TSModuleBlock(n) => n.parent(),
            Self::TSTypeLiteral(n) => n.parent(),
            Self::TSInferType(n) => n.parent(),
            Self::TSTypeQuery(n) => n.parent(),
            Self::TSImportType(n) => n.parent(),
            Self::TSImportTypeQualifiedName(n) => n.parent(),
            Self::TSFunctionType(n) => n.parent(),
            Self::TSConstructorType(n) => n.parent(),
            Self::TSMappedType(n) => n.parent(),
            Self::TSTemplateLiteralType(n) => n.parent(),
            Self::TSAsExpression(n) => n.parent(),
            Self::TSSatisfiesExpression(n) => n.parent(),
            Self::TSTypeAssertion(n) => n.parent(),
            Self::TSImportEqualsDeclaration(n) => n.parent(),
            Self::TSExternalModuleReference(n) => n.parent(),
            Self::TSNonNullExpression(n) => n.parent(),
            Self::Decorator(n) => n.parent(),
            Self::TSExportAssignment(n) => n.parent(),
            Self::TSNamespaceExportDeclaration(n) => n.parent(),
            Self::TSInstantiationExpression(n) => n.parent(),
            Self::JSDocNullableType(n) => n.parent(),
            Self::JSDocNonNullableType(n) => n.parent(),
            Self::JSDocUnknownType(n) => n.parent(),
        }
    }
    #[inline]
    pub fn debug_name(&self) -> &'static str {
        match self {
            Self::Dummy() => "Dummy",
            Self::Program(_) => "Program",
            Self::IdentifierName(_) => "IdentifierName",
            Self::IdentifierReference(_) => "IdentifierReference",
            Self::BindingIdentifier(_) => "BindingIdentifier",
            Self::LabelIdentifier(_) => "LabelIdentifier",
            Self::ThisExpression(_) => "ThisExpression",
            Self::ArrayExpression(_) => "ArrayExpression",
            Self::Elision(_) => "Elision",
            Self::ObjectExpression(_) => "ObjectExpression",
            Self::ObjectProperty(_) => "ObjectProperty",
            Self::ObjectMethodProperty(_) => "ObjectMethodProperty",
            Self::TemplateLiteral(_) => "TemplateLiteral",
            Self::TaggedTemplateExpression(_) => "TaggedTemplateExpression",
            Self::TemplateElement(_) => "TemplateElement",
            Self::ComputedMemberExpression(_) => "ComputedMemberExpression",
            Self::StaticMemberExpression(_) => "StaticMemberExpression",
            Self::PrivateFieldExpression(_) => "PrivateFieldExpression",
            Self::CallExpression(_) => "CallExpression",
            Self::NewExpression(_) => "NewExpression",
            Self::ImportMeta(_) => "ImportMeta",
            Self::NewTarget(_) => "NewTarget",
            Self::SpreadElement(_) => "SpreadElement",
            Self::UpdateExpression(_) => "UpdateExpression",
            Self::UnaryExpression(_) => "UnaryExpression",
            Self::BinaryExpression(_) => "BinaryExpression",
            Self::PrivateInExpression(_) => "PrivateInExpression",
            Self::LogicalExpression(_) => "LogicalExpression",
            Self::ConditionalExpression(_) => "ConditionalExpression",
            Self::AssignmentExpression(_) => "AssignmentExpression",
            Self::ArrayAssignmentTarget(_) => "ArrayAssignmentTarget",
            Self::ObjectAssignmentTarget(_) => "ObjectAssignmentTarget",
            Self::AssignmentTargetRest(_) => "AssignmentTargetRest",
            Self::AssignmentTargetWithDefault(_) => "AssignmentTargetWithDefault",
            Self::AssignmentTargetPropertyIdentifier(_) => "AssignmentTargetPropertyIdentifier",
            Self::AssignmentTargetPropertyProperty(_) => "AssignmentTargetPropertyProperty",
            Self::SequenceExpression(_) => "SequenceExpression",
            Self::Super(_) => "Super",
            Self::AwaitExpression(_) => "AwaitExpression",
            Self::ChainExpression(_) => "ChainExpression",
            Self::ParenthesizedExpression(_) => "ParenthesizedExpression",
            Self::Directive(_) => "Directive",
            Self::Hashbang(_) => "Hashbang",
            Self::BlockStatement(_) => "BlockStatement",
            Self::VariableDeclaration(_) => "VariableDeclaration",
            Self::VariableDeclarator(_) => "VariableDeclarator",
            Self::EmptyStatement(_) => "EmptyStatement",
            Self::ExpressionStatement(_) => "ExpressionStatement",
            Self::IfStatement(_) => "IfStatement",
            Self::DoWhileStatement(_) => "DoWhileStatement",
            Self::WhileStatement(_) => "WhileStatement",
            Self::ForStatement(_) => "ForStatement",
            Self::ForInStatement(_) => "ForInStatement",
            Self::ForOfStatement(_) => "ForOfStatement",
            Self::ContinueStatement(_) => "ContinueStatement",
            Self::BreakStatement(_) => "BreakStatement",
            Self::ReturnStatement(_) => "ReturnStatement",
            Self::WithStatement(_) => "WithStatement",
            Self::SwitchStatement(_) => "SwitchStatement",
            Self::SwitchCase(_) => "SwitchCase",
            Self::LabeledStatement(_) => "LabeledStatement",
            Self::ThrowStatement(_) => "ThrowStatement",
            Self::TryStatement(_) => "TryStatement",
            Self::CatchClause(_) => "CatchClause",
            Self::CatchParameter(_) => "CatchParameter",
            Self::DebuggerStatement(_) => "DebuggerStatement",
            Self::AssignmentPattern(_) => "AssignmentPattern",
            Self::ObjectPattern(_) => "ObjectPattern",
            Self::BindingProperty(_) => "BindingProperty",
            Self::ArrayPattern(_) => "ArrayPattern",
            Self::BindingRestElement(_) => "BindingRestElement",
            Self::Function(_) => "Function",
            Self::FormalParameters(_) => "FormalParameters",
            Self::FormalParameter(_) => "FormalParameter",
            Self::FormalParameterRest(_) => "FormalParameterRest",
            Self::FunctionBody(_) => "FunctionBody",
            Self::ArrowFunctionExpression(_) => "ArrowFunctionExpression",
            Self::YieldExpression(_) => "YieldExpression",
            Self::Class(_) => "Class",
            Self::ClassBody(_) => "ClassBody",
            Self::MethodDefinition(_) => "MethodDefinition",
            Self::PropertyDefinition(_) => "PropertyDefinition",
            Self::PrivateIdentifier(_) => "PrivateIdentifier",
            Self::StaticBlock(_) => "StaticBlock",
            Self::AccessorProperty(_) => "AccessorProperty",
            Self::ImportExpression(_) => "ImportExpression",
            Self::ImportDeclaration(_) => "ImportDeclaration",
            Self::ImportSpecifier(_) => "ImportSpecifier",
            Self::ImportDefaultSpecifier(_) => "ImportDefaultSpecifier",
            Self::ImportNamespaceSpecifier(_) => "ImportNamespaceSpecifier",
            Self::WithClause(_) => "WithClause",
            Self::ImportAttribute(_) => "ImportAttribute",
            Self::ExportDeclaration(_) => "ExportDeclaration",
            Self::ExportNamedDeclaration(_) => "ExportNamedDeclaration",
            Self::ExportFromDeclaration(_) => "ExportFromDeclaration",
            Self::ExportDefaultDeclaration(_) => "ExportDefaultDeclaration",
            Self::ExportAllDeclaration(_) => "ExportAllDeclaration",
            Self::ExportSpecifier(_) => "ExportSpecifier",
            Self::V8IntrinsicExpression(_) => "V8IntrinsicExpression",
            Self::BooleanLiteral(_) => "BooleanLiteral",
            Self::NullLiteral(_) => "NullLiteral",
            Self::NumericLiteral(_) => "NumericLiteral",
            Self::StringLiteral(_) => "StringLiteral",
            Self::BigIntLiteral(_) => "BigIntLiteral",
            Self::RegExpLiteral(_) => "RegExpLiteral",
            Self::JSXElement(_) => "JSXElement",
            Self::JSXOpeningElement(_) => "JSXOpeningElement",
            Self::JSXClosingElement(_) => "JSXClosingElement",
            Self::JSXFragment(_) => "JSXFragment",
            Self::JSXOpeningFragment(_) => "JSXOpeningFragment",
            Self::JSXClosingFragment(_) => "JSXClosingFragment",
            Self::JSXNamespacedName(_) => "JSXNamespacedName",
            Self::JSXMemberExpression(_) => "JSXMemberExpression",
            Self::JSXExpressionContainer(_) => "JSXExpressionContainer",
            Self::JSXEmptyExpression(_) => "JSXEmptyExpression",
            Self::JSXAttribute(_) => "JSXAttribute",
            Self::JSXSpreadAttribute(_) => "JSXSpreadAttribute",
            Self::JSXIdentifier(_) => "JSXIdentifier",
            Self::JSXSpreadChild(_) => "JSXSpreadChild",
            Self::JSXText(_) => "JSXText",
            Self::TSThisParameter(_) => "TSThisParameter",
            Self::TSEnumDeclaration(_) => "TSEnumDeclaration",
            Self::TSEnumBody(_) => "TSEnumBody",
            Self::TSEnumMember(_) => "TSEnumMember",
            Self::TSTypeAnnotation(_) => "TSTypeAnnotation",
            Self::TSLiteralType(_) => "TSLiteralType",
            Self::TSConditionalType(_) => "TSConditionalType",
            Self::TSUnionType(_) => "TSUnionType",
            Self::TSIntersectionType(_) => "TSIntersectionType",
            Self::TSParenthesizedType(_) => "TSParenthesizedType",
            Self::TSTypeOperator(_) => "TSTypeOperator",
            Self::TSArrayType(_) => "TSArrayType",
            Self::TSIndexedAccessType(_) => "TSIndexedAccessType",
            Self::TSTupleType(_) => "TSTupleType",
            Self::TSNamedTupleMember(_) => "TSNamedTupleMember",
            Self::TSOptionalType(_) => "TSOptionalType",
            Self::TSRestType(_) => "TSRestType",
            Self::TSAnyKeyword(_) => "TSAnyKeyword",
            Self::TSStringKeyword(_) => "TSStringKeyword",
            Self::TSBooleanKeyword(_) => "TSBooleanKeyword",
            Self::TSNumberKeyword(_) => "TSNumberKeyword",
            Self::TSNeverKeyword(_) => "TSNeverKeyword",
            Self::TSIntrinsicKeyword(_) => "TSIntrinsicKeyword",
            Self::TSUnknownKeyword(_) => "TSUnknownKeyword",
            Self::TSNullKeyword(_) => "TSNullKeyword",
            Self::TSUndefinedKeyword(_) => "TSUndefinedKeyword",
            Self::TSVoidKeyword(_) => "TSVoidKeyword",
            Self::TSSymbolKeyword(_) => "TSSymbolKeyword",
            Self::TSThisType(_) => "TSThisType",
            Self::TSObjectKeyword(_) => "TSObjectKeyword",
            Self::TSBigIntKeyword(_) => "TSBigIntKeyword",
            Self::TSTypeReference(_) => "TSTypeReference",
            Self::TSQualifiedName(_) => "TSQualifiedName",
            Self::TSTypeParameterInstantiation(_) => "TSTypeParameterInstantiation",
            Self::TSTypeParameter(_) => "TSTypeParameter",
            Self::TSTypeParameterDeclaration(_) => "TSTypeParameterDeclaration",
            Self::TSTypeAliasDeclaration(_) => "TSTypeAliasDeclaration",
            Self::TSClassImplements(_) => "TSClassImplements",
            Self::TSInterfaceDeclaration(_) => "TSInterfaceDeclaration",
            Self::TSInterfaceBody(_) => "TSInterfaceBody",
            Self::TSPropertySignature(_) => "TSPropertySignature",
            Self::TSIndexSignature(_) => "TSIndexSignature",
            Self::TSCallSignatureDeclaration(_) => "TSCallSignatureDeclaration",
            Self::TSMethodSignature(_) => "TSMethodSignature",
            Self::TSConstructSignatureDeclaration(_) => "TSConstructSignatureDeclaration",
            Self::TSIndexSignatureName(_) => "TSIndexSignatureName",
            Self::TSInterfaceHeritage(_) => "TSInterfaceHeritage",
            Self::TSTypePredicate(_) => "TSTypePredicate",
            Self::TSExternalModuleDeclaration(_) => "TSExternalModuleDeclaration",
            Self::TSNamespaceDeclaration(_) => "TSNamespaceDeclaration",
            Self::TSGlobalDeclaration(_) => "TSGlobalDeclaration",
            Self::TSModuleBlock(_) => "TSModuleBlock",
            Self::TSTypeLiteral(_) => "TSTypeLiteral",
            Self::TSInferType(_) => "TSInferType",
            Self::TSTypeQuery(_) => "TSTypeQuery",
            Self::TSImportType(_) => "TSImportType",
            Self::TSImportTypeQualifiedName(_) => "TSImportTypeQualifiedName",
            Self::TSFunctionType(_) => "TSFunctionType",
            Self::TSConstructorType(_) => "TSConstructorType",
            Self::TSMappedType(_) => "TSMappedType",
            Self::TSTemplateLiteralType(_) => "TSTemplateLiteralType",
            Self::TSAsExpression(_) => "TSAsExpression",
            Self::TSSatisfiesExpression(_) => "TSSatisfiesExpression",
            Self::TSTypeAssertion(_) => "TSTypeAssertion",
            Self::TSImportEqualsDeclaration(_) => "TSImportEqualsDeclaration",
            Self::TSExternalModuleReference(_) => "TSExternalModuleReference",
            Self::TSNonNullExpression(_) => "TSNonNullExpression",
            Self::Decorator(_) => "Decorator",
            Self::TSExportAssignment(_) => "TSExportAssignment",
            Self::TSNamespaceExportDeclaration(_) => "TSNamespaceExportDeclaration",
            Self::TSInstantiationExpression(_) => "TSInstantiationExpression",
            Self::JSDocNullableType(_) => "JSDocNullableType",
            Self::JSDocNonNullableType(_) => "JSDocNonNullableType",
            Self::JSDocUnknownType(_) => "JSDocUnknownType",
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, Program<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn source_type(&self) -> SourceType {
        self.inner.source_type
    }

    #[inline]
    pub fn source_text(&self) -> &'a str {
        self.inner.source_text
    }

    #[inline]
    pub fn comments(&self) -> &ArenaVec<'a, Comment> {
        &self.inner.comments
    }

    #[inline]
    pub fn hashbang(&self) -> Option<AstNode<'_, 'a, Hashbang<'a>>> {
        let following_span_start = self
            .inner
            .directives
            .first()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.body.first().map(|n| n.span_in(self.rows).start))
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        self.inner.hashbang.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::Program(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn directives(&self) -> AstNode<'_, 'a, ArenaVec<'a, Directive<'a>>> {
        let following_span_start = self
            .inner
            .body
            .first()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.directives,
            parent: AstNodes::Program(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn body(&self) -> AstNode<'_, 'a, ArenaVec<'a, Statement<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.body,
            parent: AstNodes::Program(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn next_node_id(&self) -> NodeIdCounter<'a> {
        self.inner.next_node_id
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, Expression<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            Expression::BooleanLiteral(s) => AstNodeKind::BooleanLiteral(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::NullLiteral(s) => AstNodeKind::NullLiteral(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::NumericLiteral(s) => AstNodeKind::NumericLiteral(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::BigIntLiteral(s) => AstNodeKind::BigIntLiteral(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::RegExpLiteral(s) => AstNodeKind::RegExpLiteral(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::StringLiteral(s) => AstNodeKind::StringLiteral(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::TemplateLiteral(s) => AstNodeKind::TemplateLiteral(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::Identifier(s) => AstNodeKind::IdentifierReference(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::Super(s) => AstNodeKind::Super(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::ArrayExpression(s) => AstNodeKind::ArrayExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::ArrowFunctionExpression(s) => {
                AstNodeKind::ArrowFunctionExpression(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            Expression::AssignmentExpression(s) => AstNodeKind::AssignmentExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::AwaitExpression(s) => AstNodeKind::AwaitExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::BinaryExpression(s) => AstNodeKind::BinaryExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::CallExpression(s) => AstNodeKind::CallExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::ChainExpression(s) => AstNodeKind::ChainExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::ClassExpression(s) => AstNodeKind::Class(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::ConditionalExpression(s) => AstNodeKind::ConditionalExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::FunctionExpression(s) => AstNodeKind::Function(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::ImportExpression(s) => AstNodeKind::ImportExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::LogicalExpression(s) => AstNodeKind::LogicalExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::NewExpression(s) => AstNodeKind::NewExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::ObjectExpression(s) => AstNodeKind::ObjectExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::ParenthesizedExpression(s) => {
                AstNodeKind::ParenthesizedExpression(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            Expression::SequenceExpression(s) => AstNodeKind::SequenceExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::TaggedTemplateExpression(s) => {
                AstNodeKind::TaggedTemplateExpression(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            Expression::ThisExpression(s) => AstNodeKind::ThisExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::UnaryExpression(s) => AstNodeKind::UnaryExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::UpdateExpression(s) => AstNodeKind::UpdateExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::YieldExpression(s) => AstNodeKind::YieldExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::PrivateInExpression(s) => AstNodeKind::PrivateInExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::ImportMeta(s) => AstNodeKind::ImportMeta(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::NewTarget(s) => AstNodeKind::NewTarget(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::JSXElement(s) => AstNodeKind::JSXElement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::JSXFragment(s) => AstNodeKind::JSXFragment(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::TSAsExpression(s) => AstNodeKind::TSAsExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::TSSatisfiesExpression(s) => AstNodeKind::TSSatisfiesExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::TSTypeAssertion(s) => AstNodeKind::TSTypeAssertion(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::TSNonNullExpression(s) => AstNodeKind::TSNonNullExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Expression::TSInstantiationExpression(s) => {
                AstNodeKind::TSInstantiationExpression(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            Expression::V8IntrinsicExpression(s) => AstNodeKind::V8IntrinsicExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            it @ match_member_expression!(Expression) => AstNode {
                inner: it.to_member_expression(),
                parent,
                rows: self.rows,
                following_span_start,
            }
            .as_kind(),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, IdentifierName<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn name(&self) -> Ident<'a> {
        self.inner.name
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, IdentifierReference<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn name(&self) -> Ident<'a> {
        self.inner.name
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, BindingIdentifier<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn name(&self) -> Ident<'a> {
        self.inner.name
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, LabelIdentifier<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn name(&self) -> Ident<'a> {
        self.inner.name
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ThisExpression> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ArrayExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn elements(&self) -> AstNode<'_, 'a, ArenaVec<'a, ArrayExpressionElement<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.elements,
            parent: AstNodes::ArrayExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ArrayExpressionElement<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            ArrayExpressionElement::SpreadElement(s) => AstNodeKind::SpreadElement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            ArrayExpressionElement::Elision(s) => AstNodeKind::Elision(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            it @ match_expression!(ArrayExpressionElement) => {
                AstNode { inner: it.to_expression(), parent, rows: self.rows, following_span_start }
                    .as_kind()
            }
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, Elision> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ObjectExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn properties(&self) -> AstNode<'_, 'a, ArenaVec<'a, ObjectPropertyKind<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.properties,
            parent: AstNodes::ObjectExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ObjectPropertyKind<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            ObjectPropertyKind::ObjectProperty(s) => AstNodeKind::ObjectProperty(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            ObjectPropertyKind::MethodProperty(s) => AstNodeKind::ObjectMethodProperty(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            ObjectPropertyKind::SpreadProperty(s) => AstNodeKind::SpreadElement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ObjectProperty<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn key(&self) -> AstNode<'_, 'a, PropertyKey<'a>> {
        let following_span_start = self.inner.value.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.key,
            parent: AstNodes::ObjectProperty(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn value(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.value,
            parent: AstNodes::ObjectProperty(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn shorthand(&self) -> bool {
        self.inner.shorthand
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ObjectMethodProperty<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn kind(&self) -> ObjectMethodKind {
        self.inner.kind
    }

    #[inline]
    pub fn key(&self) -> AstNode<'_, 'a, PropertyKey<'a>> {
        let following_span_start = self.inner.value.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.key,
            parent: AstNodes::ObjectMethodProperty(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn value(&self) -> AstNode<'_, 'a, Function<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: self.rows.read(&self.inner.value),
            parent: AstNodes::ObjectMethodProperty(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, PropertyKey<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            PropertyKey::StaticIdentifier(s) => AstNodeKind::IdentifierName(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            PropertyKey::StaticStringLiteral(s) => AstNodeKind::StringLiteral(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            PropertyKey::StaticNumericLiteral(s) => AstNodeKind::NumericLiteral(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            PropertyKey::StaticBigIntLiteral(s) => AstNodeKind::BigIntLiteral(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            PropertyKey::PrivateIdentifier(s) => AstNodeKind::PrivateIdentifier(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            it @ match_expression!(PropertyKey) => {
                AstNode { inner: it.to_expression(), parent, rows: self.rows, following_span_start }
                    .as_kind()
            }
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TemplateLiteral<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn quasis(&self) -> AstNode<'_, 'a, ArenaVec<'a, ArenaRow<'a, TemplateElement<'a>>>> {
        let following_span_start = self
            .inner
            .expressions
            .first()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.quasis,
            parent: AstNodes::TemplateLiteral(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn expressions(&self) -> AstNode<'_, 'a, ArenaVec<'a, Expression<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.expressions,
            parent: AstNodes::TemplateLiteral(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TaggedTemplateExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn tag(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self
            .inner
            .type_arguments
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| Some(self.inner.quasi.span_in(self.rows).start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.tag,
            parent: AstNodes::TaggedTemplateExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_arguments(&self) -> Option<AstNode<'_, 'a, TSTypeParameterInstantiation<'a>>> {
        let following_span_start = self.inner.quasi.span_in(self.rows).start;
        self.inner.type_arguments.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TaggedTemplateExpression(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn quasi(&self) -> AstNode<'_, 'a, TemplateLiteral<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.quasi,
            parent: AstNodes::TaggedTemplateExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TemplateElement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn value(&self) -> &TemplateElementValue<'a> {
        &self.inner.value
    }

    #[inline]
    pub fn tail(&self) -> bool {
        self.inner.tail
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, MemberExpression<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            MemberExpression::ComputedMemberExpression(s) => {
                AstNodeKind::ComputedMemberExpression(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            MemberExpression::StaticMemberExpression(s) => {
                AstNodeKind::StaticMemberExpression(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            MemberExpression::PrivateFieldExpression(s) => {
                AstNodeKind::PrivateFieldExpression(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ComputedMemberExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn object(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.inner.expression.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.object,
            parent: AstNodes::ComputedMemberExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn expression(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.expression,
            parent: AstNodes::ComputedMemberExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn optional(&self) -> bool {
        self.inner.optional
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, StaticMemberExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn object(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.inner.property.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.object,
            parent: AstNodes::StaticMemberExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn property(&self) -> AstNode<'_, 'a, IdentifierName<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.property,
            parent: AstNodes::StaticMemberExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn optional(&self) -> bool {
        self.inner.optional
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, PrivateFieldExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn object(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.inner.field.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.object,
            parent: AstNodes::PrivateFieldExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn field(&self) -> AstNode<'_, 'a, PrivateIdentifier<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.field,
            parent: AstNodes::PrivateFieldExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn optional(&self) -> bool {
        self.inner.optional
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, CallExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn callee(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self
            .inner
            .type_arguments
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.arguments.first().map(|n| n.span_in(self.rows).start))
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.callee,
            parent: AstNodes::CallExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_arguments(&self) -> Option<AstNode<'_, 'a, TSTypeParameterInstantiation<'a>>> {
        let following_span_start = self
            .inner
            .arguments
            .first()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        self.inner.type_arguments.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::CallExpression(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn arguments(&self) -> AstNode<'_, 'a, ArenaVec<'a, Argument<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.arguments,
            parent: AstNodes::CallExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn optional(&self) -> bool {
        self.inner.optional
    }

    #[inline]
    pub fn pure(&self) -> bool {
        self.inner.pure
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, NewExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn callee(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self
            .inner
            .type_arguments
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.arguments.first().map(|n| n.span_in(self.rows).start))
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.callee,
            parent: AstNodes::NewExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_arguments(&self) -> Option<AstNode<'_, 'a, TSTypeParameterInstantiation<'a>>> {
        let following_span_start = self
            .inner
            .arguments
            .first()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        self.inner.type_arguments.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::NewExpression(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn arguments(&self) -> AstNode<'_, 'a, ArenaVec<'a, Argument<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.arguments,
            parent: AstNodes::NewExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn pure(&self) -> bool {
        self.inner.pure
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ImportMeta> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, NewTarget> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, SpreadElement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn argument(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.argument,
            parent: AstNodes::SpreadElement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, Argument<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            Argument::SpreadElement(s) => AstNodeKind::SpreadElement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            it @ match_expression!(Argument) => {
                AstNode { inner: it.to_expression(), parent, rows: self.rows, following_span_start }
                    .as_kind()
            }
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, UpdateExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn operator(&self) -> UpdateOperator {
        self.inner.operator
    }

    #[inline]
    pub fn prefix(&self) -> bool {
        self.inner.prefix
    }

    #[inline]
    pub fn argument(&self) -> AstNode<'_, 'a, SimpleAssignmentTarget<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.argument,
            parent: AstNodes::UpdateExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, UnaryExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn operator(&self) -> UnaryOperator {
        self.inner.operator
    }

    #[inline]
    pub fn argument(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.argument,
            parent: AstNodes::UnaryExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, BinaryExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn left(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.inner.right.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.left,
            parent: AstNodes::BinaryExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn operator(&self) -> BinaryOperator {
        self.inner.operator
    }

    #[inline]
    pub fn right(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.right,
            parent: AstNodes::BinaryExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, PrivateInExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn left(&self) -> AstNode<'_, 'a, PrivateIdentifier<'a>> {
        let following_span_start = self.inner.right.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.left,
            parent: AstNodes::PrivateInExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn right(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.right,
            parent: AstNodes::PrivateInExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, LogicalExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn left(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.inner.right.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.left,
            parent: AstNodes::LogicalExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn operator(&self) -> LogicalOperator {
        self.inner.operator
    }

    #[inline]
    pub fn right(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.right,
            parent: AstNodes::LogicalExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ConditionalExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn test(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.inner.consequent.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.test,
            parent: AstNodes::ConditionalExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn consequent(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.inner.alternate.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.consequent,
            parent: AstNodes::ConditionalExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn alternate(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.alternate,
            parent: AstNodes::ConditionalExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, AssignmentExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn operator(&self) -> AssignmentOperator {
        self.inner.operator
    }

    #[inline]
    pub fn left(&self) -> AstNode<'_, 'a, AssignmentTarget<'a>> {
        let following_span_start = self.inner.right.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.left,
            parent: AstNodes::AssignmentExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn right(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.right,
            parent: AstNodes::AssignmentExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, AssignmentTarget<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            it @ match_simple_assignment_target!(AssignmentTarget) => AstNode {
                inner: it.to_simple_assignment_target(),
                parent,
                rows: self.rows,
                following_span_start,
            }
            .as_kind(),
            it @ match_assignment_target_pattern!(AssignmentTarget) => AstNode {
                inner: it.to_assignment_target_pattern(),
                parent,
                rows: self.rows,
                following_span_start,
            }
            .as_kind(),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, SimpleAssignmentTarget<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            SimpleAssignmentTarget::AssignmentTargetIdentifier(s) => {
                AstNodeKind::IdentifierReference(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            SimpleAssignmentTarget::TSAsExpression(s) => AstNodeKind::TSAsExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            SimpleAssignmentTarget::TSSatisfiesExpression(s) => {
                AstNodeKind::TSSatisfiesExpression(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            SimpleAssignmentTarget::TSNonNullExpression(s) => {
                AstNodeKind::TSNonNullExpression(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            SimpleAssignmentTarget::TSTypeAssertion(s) => AstNodeKind::TSTypeAssertion(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            it @ match_member_expression!(SimpleAssignmentTarget) => AstNode {
                inner: it.to_member_expression(),
                parent,
                rows: self.rows,
                following_span_start,
            }
            .as_kind(),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, AssignmentTargetPattern<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            AssignmentTargetPattern::ArrayAssignmentTarget(s) => {
                AstNodeKind::ArrayAssignmentTarget(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            AssignmentTargetPattern::ObjectAssignmentTarget(s) => {
                AstNodeKind::ObjectAssignmentTarget(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ArrayAssignmentTarget<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn elements(&self) -> AstNode<'_, 'a, ArenaVec<'a, ArrayAssignmentTargetElement<'a>>> {
        let following_span_start =
            self.inner.rest.as_ref().map_or(0, |n| n.span_in(self.rows).start);
        AstNode {
            inner: &self.inner.elements,
            parent: AstNodes::ArrayAssignmentTarget(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn rest(&self) -> Option<AstNode<'_, 'a, AssignmentTargetRest<'a>>> {
        let following_span_start = 0;
        self.inner.rest.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::ArrayAssignmentTarget(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ObjectAssignmentTarget<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn properties(&self) -> AstNode<'_, 'a, ArenaVec<'a, AssignmentTargetProperty<'a>>> {
        let following_span_start =
            self.inner.rest.as_ref().map_or(0, |n| n.span_in(self.rows).start);
        AstNode {
            inner: &self.inner.properties,
            parent: AstNodes::ObjectAssignmentTarget(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn rest(&self) -> Option<AstNode<'_, 'a, AssignmentTargetRest<'a>>> {
        let following_span_start = 0;
        self.inner.rest.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::ObjectAssignmentTarget(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, AssignmentTargetRest<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn target(&self) -> AstNode<'_, 'a, AssignmentTarget<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.target,
            parent: AstNodes::AssignmentTargetRest(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ArrayAssignmentTargetElement<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            ArrayAssignmentTargetElement::Elision(s) => AstNodeKind::Elision(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            it @ match_assignment_target_maybe_default!(ArrayAssignmentTargetElement) => AstNode {
                inner: it.to_assignment_target_maybe_default(),
                parent,
                rows: self.rows,
                following_span_start,
            }
            .as_kind(),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, AssignmentTargetMaybeDefault<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(s) => {
                AstNodeKind::AssignmentTargetWithDefault(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            it @ match_assignment_target!(AssignmentTargetMaybeDefault) => AstNode {
                inner: it.to_assignment_target(),
                parent,
                rows: self.rows,
                following_span_start,
            }
            .as_kind(),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, AssignmentTargetWithDefault<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn binding(&self) -> AstNode<'_, 'a, AssignmentTarget<'a>> {
        let following_span_start = self.inner.init.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.binding,
            parent: AstNodes::AssignmentTargetWithDefault(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn init(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.init,
            parent: AstNodes::AssignmentTargetWithDefault(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, AssignmentTargetProperty<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(s) => {
                AstNodeKind::AssignmentTargetPropertyIdentifier(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            AssignmentTargetProperty::AssignmentTargetPropertyProperty(s) => {
                AstNodeKind::AssignmentTargetPropertyProperty(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, AssignmentTargetPropertyIdentifier<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn binding(&self) -> AstNode<'_, 'a, IdentifierReference<'a>> {
        let following_span_start = self
            .inner
            .init
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.binding,
            parent: AstNodes::AssignmentTargetPropertyIdentifier(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn init(&self) -> Option<AstNode<'_, 'a, Expression<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.init.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::AssignmentTargetPropertyIdentifier(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, AssignmentTargetPropertyProperty<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn name(&self) -> AstNode<'_, 'a, PropertyKey<'a>> {
        let following_span_start = self.inner.binding.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.name,
            parent: AstNodes::AssignmentTargetPropertyProperty(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn binding(&self) -> AstNode<'_, 'a, AssignmentTargetMaybeDefault<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.binding,
            parent: AstNodes::AssignmentTargetPropertyProperty(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, SequenceExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn expressions(&self) -> AstNode<'_, 'a, ArenaVec<'a, Expression<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.expressions,
            parent: AstNodes::SequenceExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, Super> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, AwaitExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn argument(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.argument,
            parent: AstNodes::AwaitExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ChainExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn expression(&self) -> AstNode<'_, 'a, ChainElement<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.expression,
            parent: AstNodes::ChainExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ChainElement<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            ChainElement::CallExpression(s) => AstNodeKind::CallExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            ChainElement::TSNonNullExpression(s) => AstNodeKind::TSNonNullExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            it @ match_member_expression!(ChainElement) => AstNode {
                inner: it.to_member_expression(),
                parent,
                rows: self.rows,
                following_span_start,
            }
            .as_kind(),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ParenthesizedExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn expression(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.expression,
            parent: AstNodes::ParenthesizedExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, Statement<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            Statement::BlockStatement(s) => AstNodeKind::BlockStatement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Statement::BreakStatement(s) => AstNodeKind::BreakStatement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Statement::ContinueStatement(s) => AstNodeKind::ContinueStatement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Statement::DebuggerStatement(s) => AstNodeKind::DebuggerStatement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Statement::DoWhileStatement(s) => AstNodeKind::DoWhileStatement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Statement::EmptyStatement(s) => AstNodeKind::EmptyStatement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Statement::ExpressionStatement(s) => AstNodeKind::ExpressionStatement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Statement::ForInStatement(s) => AstNodeKind::ForInStatement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Statement::ForOfStatement(s) => AstNodeKind::ForOfStatement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Statement::ForStatement(s) => AstNodeKind::ForStatement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Statement::IfStatement(s) => AstNodeKind::IfStatement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Statement::LabeledStatement(s) => AstNodeKind::LabeledStatement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Statement::ReturnStatement(s) => AstNodeKind::ReturnStatement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Statement::SwitchStatement(s) => AstNodeKind::SwitchStatement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Statement::ThrowStatement(s) => AstNodeKind::ThrowStatement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Statement::TryStatement(s) => AstNodeKind::TryStatement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Statement::WhileStatement(s) => AstNodeKind::WhileStatement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Statement::WithStatement(s) => AstNodeKind::WithStatement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            it @ match_declaration!(Statement) => AstNode {
                inner: it.to_declaration(),
                parent,
                rows: self.rows,
                following_span_start,
            }
            .as_kind(),
            it @ match_module_declaration!(Statement) => AstNode {
                inner: it.to_module_declaration(),
                parent,
                rows: self.rows,
                following_span_start,
            }
            .as_kind(),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, Directive<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn expression(&self) -> AstNode<'_, 'a, StringLiteral<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.expression,
            parent: AstNodes::Directive(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn directive(&self) -> Str<'a> {
        self.inner.directive
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, Hashbang<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn value(&self) -> Str<'a> {
        self.inner.value
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, BlockStatement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn body(&self) -> AstNode<'_, 'a, ArenaVec<'a, Statement<'a>>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.body,
            parent: AstNodes::BlockStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, Declaration<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            Declaration::VariableDeclaration(s) => AstNodeKind::VariableDeclaration(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Declaration::FunctionDeclaration(s) => AstNodeKind::Function(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Declaration::ClassDeclaration(s) => AstNodeKind::Class(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Declaration::TSTypeAliasDeclaration(s) => {
                AstNodeKind::TSTypeAliasDeclaration(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            Declaration::TSInterfaceDeclaration(s) => {
                AstNodeKind::TSInterfaceDeclaration(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            Declaration::TSEnumDeclaration(s) => AstNodeKind::TSEnumDeclaration(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Declaration::TSExternalModuleDeclaration(s) => {
                AstNodeKind::TSExternalModuleDeclaration(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            Declaration::TSNamespaceDeclaration(s) => {
                AstNodeKind::TSNamespaceDeclaration(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            Declaration::TSGlobalDeclaration(s) => AstNodeKind::TSGlobalDeclaration(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            Declaration::TSImportEqualsDeclaration(s) => {
                AstNodeKind::TSImportEqualsDeclaration(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, VariableDeclaration<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn kind(&self) -> VariableDeclarationKind {
        self.inner.kind
    }

    #[inline]
    pub fn declarations(&self) -> AstNode<'_, 'a, ArenaVec<'a, VariableDeclarator<'a>>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.declarations,
            parent: AstNodes::VariableDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn declare(&self) -> bool {
        self.inner.declare
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, VariableDeclarator<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn id(&self) -> AstNode<'_, 'a, BindingPattern<'a>> {
        let following_span_start = self
            .inner
            .type_annotation
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.init.as_ref().map(|n| n.span_in(self.rows).start))
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.id,
            parent: AstNodes::VariableDeclarator(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_annotation(&self) -> Option<AstNode<'_, 'a, TSTypeAnnotation<'a>>> {
        let following_span_start = self
            .inner
            .init
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        self.inner.type_annotation.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::VariableDeclarator(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn init(&self) -> Option<AstNode<'_, 'a, Expression<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.init.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::VariableDeclarator(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn definite(&self) -> bool {
        self.inner.definite
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, EmptyStatement> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ExpressionStatement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn expression(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.expression,
            parent: AstNodes::ExpressionStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, IfStatement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn test(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.inner.consequent.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.test,
            parent: AstNodes::IfStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn consequent(&self) -> AstNode<'_, 'a, Statement<'a>> {
        let following_span_start =
            self.inner.alternate.as_ref().map_or(0, |n| n.span_in(self.rows).start);
        AstNode {
            inner: &self.inner.consequent,
            parent: AstNodes::IfStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn alternate(&self) -> Option<AstNode<'_, 'a, Statement<'a>>> {
        let following_span_start = 0;
        self.inner.alternate.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::IfStatement(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, DoWhileStatement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn body(&self) -> AstNode<'_, 'a, Statement<'a>> {
        let following_span_start = self.inner.test.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.body,
            parent: AstNodes::DoWhileStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn test(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.test,
            parent: AstNodes::DoWhileStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, WhileStatement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn test(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.inner.body.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.test,
            parent: AstNodes::WhileStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn body(&self) -> AstNode<'_, 'a, Statement<'a>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.body,
            parent: AstNodes::WhileStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ForStatement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn init(&self) -> Option<AstNode<'_, 'a, ForStatementInit<'a>>> {
        let following_span_start = self
            .inner
            .test
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.update.as_ref().map(|n| n.span_in(self.rows).start))
            .or_else(|| Some(self.inner.body.span_in(self.rows).start))
            .unwrap_or(0);
        self.inner.init.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::ForStatement(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn test(&self) -> Option<AstNode<'_, 'a, Expression<'a>>> {
        let following_span_start = self
            .inner
            .update
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| Some(self.inner.body.span_in(self.rows).start))
            .unwrap_or(0);
        self.inner.test.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::ForStatement(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn update(&self) -> Option<AstNode<'_, 'a, Expression<'a>>> {
        let following_span_start = self.inner.body.span_in(self.rows).start;
        self.inner.update.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::ForStatement(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn body(&self) -> AstNode<'_, 'a, Statement<'a>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.body,
            parent: AstNodes::ForStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ForStatementInit<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            ForStatementInit::VariableDeclaration(s) => AstNodeKind::VariableDeclaration(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            it @ match_expression!(ForStatementInit) => {
                AstNode { inner: it.to_expression(), parent, rows: self.rows, following_span_start }
                    .as_kind()
            }
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ForInStatement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn left(&self) -> AstNode<'_, 'a, ForStatementLeft<'a>> {
        let following_span_start = self.inner.right.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.left,
            parent: AstNodes::ForInStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn right(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.inner.body.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.right,
            parent: AstNodes::ForInStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn body(&self) -> AstNode<'_, 'a, Statement<'a>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.body,
            parent: AstNodes::ForInStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ForStatementLeft<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            ForStatementLeft::VariableDeclaration(s) => AstNodeKind::VariableDeclaration(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            it @ match_assignment_target!(ForStatementLeft) => AstNode {
                inner: it.to_assignment_target(),
                parent,
                rows: self.rows,
                following_span_start,
            }
            .as_kind(),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ForOfStatement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn r#await(&self) -> bool {
        self.inner.r#await
    }

    #[inline]
    pub fn left(&self) -> AstNode<'_, 'a, ForStatementLeft<'a>> {
        let following_span_start = self.inner.right.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.left,
            parent: AstNodes::ForOfStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn right(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.inner.body.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.right,
            parent: AstNodes::ForOfStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn body(&self) -> AstNode<'_, 'a, Statement<'a>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.body,
            parent: AstNodes::ForOfStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ContinueStatement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn label(&self) -> Option<AstNode<'_, 'a, LabelIdentifier<'a>>> {
        let following_span_start = 0;
        self.inner.label.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::ContinueStatement(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, BreakStatement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn label(&self) -> Option<AstNode<'_, 'a, LabelIdentifier<'a>>> {
        let following_span_start = 0;
        self.inner.label.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::BreakStatement(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ReturnStatement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn argument(&self) -> Option<AstNode<'_, 'a, Expression<'a>>> {
        let following_span_start = 0;
        self.inner.argument.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::ReturnStatement(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, WithStatement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn object(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.inner.body.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.object,
            parent: AstNodes::WithStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn body(&self) -> AstNode<'_, 'a, Statement<'a>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.body,
            parent: AstNodes::WithStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, SwitchStatement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn discriminant(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start =
            self.inner.cases.first().map_or(0, |n| n.span_in(self.rows).start);
        AstNode {
            inner: &self.inner.discriminant,
            parent: AstNodes::SwitchStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn cases(&self) -> AstNode<'_, 'a, ArenaVec<'a, ArenaRow<'a, SwitchCase<'a>>>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.cases,
            parent: AstNodes::SwitchStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, SwitchCase<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn test(&self) -> Option<AstNode<'_, 'a, Expression<'a>>> {
        let following_span_start = self
            .inner
            .consequent
            .first()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        self.inner.test.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::SwitchCase(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn consequent(&self) -> AstNode<'_, 'a, ArenaVec<'a, Statement<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.consequent,
            parent: AstNodes::SwitchCase(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, LabeledStatement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn label(&self) -> AstNode<'_, 'a, LabelIdentifier<'a>> {
        let following_span_start = self.inner.body.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.label,
            parent: AstNodes::LabeledStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn body(&self) -> AstNode<'_, 'a, Statement<'a>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.body,
            parent: AstNodes::LabeledStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ThrowStatement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn argument(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.argument,
            parent: AstNodes::ThrowStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TryStatement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn block(&self) -> AstNode<'_, 'a, BlockStatement<'a>> {
        let following_span_start = self
            .inner
            .handler
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.finalizer.as_ref().map(|n| n.span_in(self.rows).start))
            .unwrap_or(0);
        AstNode {
            inner: self.rows.read(&self.inner.block),
            parent: AstNodes::TryStatement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn handler(&self) -> Option<AstNode<'_, 'a, CatchClause<'a>>> {
        let following_span_start =
            self.inner.finalizer.as_ref().map_or(0, |n| n.span_in(self.rows).start);
        self.inner.handler.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TryStatement(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn finalizer(&self) -> Option<AstNode<'_, 'a, BlockStatement<'a>>> {
        let following_span_start = 0;
        self.inner.finalizer.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TryStatement(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, CatchClause<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn param(&self) -> Option<AstNode<'_, 'a, CatchParameter<'a>>> {
        let following_span_start = self.inner.body.span_in(self.rows).start;
        self.inner.param.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::CatchClause(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn body(&self) -> AstNode<'_, 'a, BlockStatement<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: self.rows.read(&self.inner.body),
            parent: AstNodes::CatchClause(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, CatchParameter<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn pattern(&self) -> AstNode<'_, 'a, BindingPattern<'a>> {
        let following_span_start = self
            .inner
            .type_annotation
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.pattern,
            parent: AstNodes::CatchParameter(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_annotation(&self) -> Option<AstNode<'_, 'a, TSTypeAnnotation<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.type_annotation.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::CatchParameter(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, DebuggerStatement> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, BindingPattern<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            BindingPattern::BindingIdentifier(s) => AstNodeKind::BindingIdentifier(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            BindingPattern::ObjectPattern(s) => AstNodeKind::ObjectPattern(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            BindingPattern::ArrayPattern(s) => AstNodeKind::ArrayPattern(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            BindingPattern::AssignmentPattern(s) => AstNodeKind::AssignmentPattern(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, AssignmentPattern<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn left(&self) -> AstNode<'_, 'a, BindingPattern<'a>> {
        let following_span_start = self.inner.right.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.left,
            parent: AstNodes::AssignmentPattern(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn right(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.right,
            parent: AstNodes::AssignmentPattern(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ObjectPattern<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn properties(&self) -> AstNode<'_, 'a, ArenaVec<'a, BindingProperty<'a>>> {
        let following_span_start =
            self.inner.rest.as_ref().map_or(0, |n| n.span_in(self.rows).start);
        AstNode {
            inner: &self.inner.properties,
            parent: AstNodes::ObjectPattern(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn rest(&self) -> Option<AstNode<'_, 'a, BindingRestElement<'a>>> {
        let following_span_start = 0;
        self.inner.rest.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::ObjectPattern(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, BindingProperty<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn key(&self) -> AstNode<'_, 'a, PropertyKey<'a>> {
        let following_span_start = self.inner.value.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.key,
            parent: AstNodes::BindingProperty(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn value(&self) -> AstNode<'_, 'a, BindingPattern<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.value,
            parent: AstNodes::BindingProperty(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn shorthand(&self) -> bool {
        self.inner.shorthand
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ArrayPattern<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn elements(&self) -> AstNode<'_, 'a, ArenaVec<'a, ArrayPatternElement<'a>>> {
        let following_span_start =
            self.inner.rest.as_ref().map_or(0, |n| n.span_in(self.rows).start);
        AstNode {
            inner: &self.inner.elements,
            parent: AstNodes::ArrayPattern(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn rest(&self) -> Option<AstNode<'_, 'a, BindingRestElement<'a>>> {
        let following_span_start = 0;
        self.inner.rest.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::ArrayPattern(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ArrayPatternElement<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            ArrayPatternElement::Elision(s) => AstNodeKind::Elision(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            it @ match_binding_pattern!(ArrayPatternElement) => AstNode {
                inner: it.to_binding_pattern(),
                parent,
                rows: self.rows,
                following_span_start,
            }
            .as_kind(),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, BindingRestElement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn argument(&self) -> AstNode<'_, 'a, BindingPattern<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.argument,
            parent: AstNodes::BindingRestElement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, Function<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn r#type(&self) -> FunctionType {
        self.inner.r#type
    }

    #[inline]
    pub fn id(&self) -> Option<AstNode<'_, 'a, BindingIdentifier<'a>>> {
        let following_span_start = self
            .inner
            .type_parameters
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.this_param.as_ref().map(|n| n.span_in(self.rows).start))
            .or_else(|| Some(self.inner.params.span_in(self.rows).start))
            .unwrap_or(0);
        self.inner.id.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::Function(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn generator(&self) -> bool {
        self.inner.generator
    }

    #[inline]
    pub fn r#async(&self) -> bool {
        self.inner.r#async
    }

    #[inline]
    pub fn declare(&self) -> bool {
        self.inner.declare
    }

    #[inline]
    pub fn type_parameters(&self) -> Option<AstNode<'_, 'a, TSTypeParameterDeclaration<'a>>> {
        let following_span_start = self
            .inner
            .this_param
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| Some(self.inner.params.span_in(self.rows).start))
            .unwrap_or(0);
        self.inner.type_parameters.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::Function(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn this_param(&self) -> Option<AstNode<'_, 'a, TSThisParameter<'a>>> {
        let following_span_start = self.inner.params.span_in(self.rows).start;
        self.inner.this_param.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::Function(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn params(&self) -> AstNode<'_, 'a, FormalParameters<'a>> {
        let following_span_start = self
            .inner
            .return_type
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.body.as_ref().map(|n| n.span_in(self.rows).start))
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: self.rows.read(&self.inner.params),
            parent: AstNodes::Function(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn return_type(&self) -> Option<AstNode<'_, 'a, TSTypeAnnotation<'a>>> {
        let following_span_start = self
            .inner
            .body
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        self.inner.return_type.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::Function(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn body(&self) -> Option<AstNode<'_, 'a, FunctionBody<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.body.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::Function(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn pure(&self) -> bool {
        self.inner.pure
    }

    #[inline]
    pub fn pife(&self) -> bool {
        self.inner.pife
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, FormalParameters<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn kind(&self) -> FormalParameterKind {
        self.inner.kind
    }

    #[inline]
    pub fn items(&self) -> AstNode<'_, 'a, ArenaVec<'a, FormalParameter<'a>>> {
        let following_span_start =
            self.inner.rest.as_ref().map_or(0, |n| n.span_in(self.rows).start);
        AstNode {
            inner: &self.inner.items,
            parent: AstNodes::FormalParameters(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn rest(&self) -> Option<AstNode<'_, 'a, FormalParameterRest<'a>>> {
        let following_span_start = 0;
        self.inner.rest.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::FormalParameters(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, FormalParameter<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn decorators(&self) -> AstNode<'_, 'a, ArenaVec<'a, Decorator<'a>>> {
        let following_span_start = self.inner.pattern.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.decorators,
            parent: AstNodes::FormalParameter(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn pattern(&self) -> AstNode<'_, 'a, BindingPattern<'a>> {
        let following_span_start = self
            .inner
            .type_annotation
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.initializer.as_ref().map(|n| n.span_in(self.rows).start))
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.pattern,
            parent: AstNodes::FormalParameter(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_annotation(&self) -> Option<AstNode<'_, 'a, TSTypeAnnotation<'a>>> {
        let following_span_start = self
            .inner
            .initializer
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        self.inner.type_annotation.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::FormalParameter(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn initializer(&self) -> Option<AstNode<'_, 'a, Expression<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.initializer.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::FormalParameter(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn optional(&self) -> bool {
        self.inner.optional
    }

    #[inline]
    pub fn accessibility(&self) -> Option<TSAccessibility> {
        self.inner.accessibility
    }

    #[inline]
    pub fn readonly(&self) -> bool {
        self.inner.readonly
    }

    #[inline]
    pub fn r#override(&self) -> bool {
        self.inner.r#override
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, FormalParameterRest<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn decorators(&self) -> AstNode<'_, 'a, ArenaVec<'a, Decorator<'a>>> {
        let following_span_start = self.inner.rest.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.decorators,
            parent: AstNodes::FormalParameterRest(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn rest(&self) -> AstNode<'_, 'a, BindingRestElement<'a>> {
        let following_span_start = self
            .inner
            .type_annotation
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.rest,
            parent: AstNodes::FormalParameterRest(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_annotation(&self) -> Option<AstNode<'_, 'a, TSTypeAnnotation<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.type_annotation.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::FormalParameterRest(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, FunctionBody<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn directives(&self) -> AstNode<'_, 'a, ArenaVec<'a, Directive<'a>>> {
        let following_span_start = self
            .inner
            .statements
            .first()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.directives,
            parent: AstNodes::FunctionBody(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn statements(&self) -> AstNode<'_, 'a, ArenaVec<'a, Statement<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.statements,
            parent: AstNodes::FunctionBody(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ArrowFunctionBody<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            ArrowFunctionBody::FunctionBody(s) => AstNodeKind::FunctionBody(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            it @ match_expression!(ArrowFunctionBody) => {
                AstNode { inner: it.to_expression(), parent, rows: self.rows, following_span_start }
                    .as_kind()
            }
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ArrowFunctionExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn r#async(&self) -> bool {
        self.inner.r#async
    }

    #[inline]
    pub fn type_parameters(&self) -> Option<AstNode<'_, 'a, TSTypeParameterDeclaration<'a>>> {
        let following_span_start = self.inner.params.span_in(self.rows).start;
        self.inner.type_parameters.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::ArrowFunctionExpression(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn params(&self) -> AstNode<'_, 'a, FormalParameters<'a>> {
        let following_span_start = self
            .inner
            .return_type
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| Some(self.inner.body.span_in(self.rows).start))
            .unwrap_or(0);
        AstNode {
            inner: self.rows.read(&self.inner.params),
            parent: AstNodes::ArrowFunctionExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn return_type(&self) -> Option<AstNode<'_, 'a, TSTypeAnnotation<'a>>> {
        let following_span_start = self.inner.body.span_in(self.rows).start;
        self.inner.return_type.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::ArrowFunctionExpression(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn body(&self) -> AstNode<'_, 'a, ArrowFunctionBody<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.body,
            parent: AstNodes::ArrowFunctionExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn pure(&self) -> bool {
        self.inner.pure
    }

    #[inline]
    pub fn pife(&self) -> bool {
        self.inner.pife
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, YieldExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn delegate(&self) -> bool {
        self.inner.delegate
    }

    #[inline]
    pub fn argument(&self) -> Option<AstNode<'_, 'a, Expression<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.argument.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::YieldExpression(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, Class<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn r#type(&self) -> ClassType {
        self.inner.r#type
    }

    #[inline]
    pub fn decorators(&self) -> AstNode<'_, 'a, ArenaVec<'a, Decorator<'a>>> {
        let following_span_start = self
            .inner
            .id
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.type_parameters.as_ref().map(|n| n.span_in(self.rows).start))
            .or_else(|| self.inner.heritage.as_ref().map(|n| n.span_in(self.rows).start))
            .or_else(|| self.inner.implements.first().map(|n| n.span_in(self.rows).start))
            .or_else(|| Some(self.inner.body.span_in(self.rows).start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.decorators,
            parent: AstNodes::Class(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn id(&self) -> Option<AstNode<'_, 'a, BindingIdentifier<'a>>> {
        let following_span_start = self
            .inner
            .type_parameters
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.heritage.as_ref().map(|n| n.span_in(self.rows).start))
            .or_else(|| self.inner.implements.first().map(|n| n.span_in(self.rows).start))
            .or_else(|| Some(self.inner.body.span_in(self.rows).start))
            .unwrap_or(0);
        self.inner.id.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::Class(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn type_parameters(&self) -> Option<AstNode<'_, 'a, TSTypeParameterDeclaration<'a>>> {
        let following_span_start = self
            .inner
            .heritage
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.implements.first().map(|n| n.span_in(self.rows).start))
            .or_else(|| Some(self.inner.body.span_in(self.rows).start))
            .unwrap_or(0);
        self.inner.type_parameters.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::Class(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn heritage(&self) -> Option<AstNode<'_, 'a, ClassHeritage<'a>>> {
        let following_span_start = self
            .inner
            .implements
            .first()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| Some(self.inner.body.span_in(self.rows).start))
            .unwrap_or(0);
        self.inner.heritage.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::Class(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn implements(&self) -> AstNode<'_, 'a, ArenaVec<'a, ArenaRow<'a, TSClassImplements<'a>>>> {
        let following_span_start = self.inner.body.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.implements,
            parent: AstNodes::Class(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn body(&self) -> AstNode<'_, 'a, ClassBody<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: self.rows.read(&self.inner.body),
            parent: AstNodes::Class(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn r#abstract(&self) -> bool {
        self.inner.r#abstract
    }

    #[inline]
    pub fn declare(&self) -> bool {
        self.inner.declare
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ClassHeritage<'a>> {
    #[inline]
    pub fn expression(&self) -> AstNode<'parent, 'a, Expression<'a>> {
        let following_span_start = self
            .inner
            .type_arguments
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.expression,
            parent: self.parent,
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_arguments(&self) -> Option<AstNode<'parent, 'a, TSTypeParameterInstantiation<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.type_arguments.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: self.parent,
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ClassBody<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn body(&self) -> AstNode<'_, 'a, ArenaVec<'a, ClassElement<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.body,
            parent: AstNodes::ClassBody(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ClassElement<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            ClassElement::StaticBlock(s) => AstNodeKind::StaticBlock(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            ClassElement::MethodDefinition(s) => AstNodeKind::MethodDefinition(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            ClassElement::PropertyDefinition(s) => AstNodeKind::PropertyDefinition(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            ClassElement::AccessorProperty(s) => AstNodeKind::AccessorProperty(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            ClassElement::TSIndexSignature(s) => AstNodeKind::TSIndexSignature(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, MethodDefinition<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn r#type(&self) -> MethodDefinitionType {
        self.inner.r#type
    }

    #[inline]
    pub fn decorators(&self) -> AstNode<'_, 'a, ArenaVec<'a, Decorator<'a>>> {
        let following_span_start = self.inner.key.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.decorators,
            parent: AstNodes::MethodDefinition(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn key(&self) -> AstNode<'_, 'a, PropertyKey<'a>> {
        let following_span_start = self.inner.value.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.key,
            parent: AstNodes::MethodDefinition(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn value(&self) -> AstNode<'_, 'a, Function<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: self.rows.read(&self.inner.value),
            parent: AstNodes::MethodDefinition(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn kind(&self) -> MethodDefinitionKind {
        self.inner.kind
    }

    #[inline]
    pub fn r#static(&self) -> bool {
        self.inner.r#static
    }

    #[inline]
    pub fn r#override(&self) -> bool {
        self.inner.r#override
    }

    #[inline]
    pub fn optional(&self) -> bool {
        self.inner.optional
    }

    #[inline]
    pub fn accessibility(&self) -> Option<TSAccessibility> {
        self.inner.accessibility
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, PropertyDefinition<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn r#type(&self) -> PropertyDefinitionType {
        self.inner.r#type
    }

    #[inline]
    pub fn decorators(&self) -> AstNode<'_, 'a, ArenaVec<'a, Decorator<'a>>> {
        let following_span_start = self.inner.key.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.decorators,
            parent: AstNodes::PropertyDefinition(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn key(&self) -> AstNode<'_, 'a, PropertyKey<'a>> {
        let following_span_start = self
            .inner
            .type_annotation
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.value.as_ref().map(|n| n.span_in(self.rows).start))
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.key,
            parent: AstNodes::PropertyDefinition(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_annotation(&self) -> Option<AstNode<'_, 'a, TSTypeAnnotation<'a>>> {
        let following_span_start = self
            .inner
            .value
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        self.inner.type_annotation.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::PropertyDefinition(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn value(&self) -> Option<AstNode<'_, 'a, Expression<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.value.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::PropertyDefinition(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn r#static(&self) -> bool {
        self.inner.r#static
    }

    #[inline]
    pub fn declare(&self) -> bool {
        self.inner.declare
    }

    #[inline]
    pub fn r#override(&self) -> bool {
        self.inner.r#override
    }

    #[inline]
    pub fn optional(&self) -> bool {
        self.inner.optional
    }

    #[inline]
    pub fn definite(&self) -> bool {
        self.inner.definite
    }

    #[inline]
    pub fn readonly(&self) -> bool {
        self.inner.readonly
    }

    #[inline]
    pub fn accessibility(&self) -> Option<TSAccessibility> {
        self.inner.accessibility
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, PrivateIdentifier<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn name(&self) -> Ident<'a> {
        self.inner.name
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, StaticBlock<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn body(&self) -> AstNode<'_, 'a, ArenaVec<'a, Statement<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.body,
            parent: AstNodes::StaticBlock(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ModuleDeclaration<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            ModuleDeclaration::ImportDeclaration(s) => AstNodeKind::ImportDeclaration(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            ModuleDeclaration::ExportAllDeclaration(s) => {
                AstNodeKind::ExportAllDeclaration(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            ModuleDeclaration::ExportDefaultDeclaration(s) => {
                AstNodeKind::ExportDefaultDeclaration(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            ModuleDeclaration::ExportDeclaration(s) => AstNodeKind::ExportDeclaration(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            ModuleDeclaration::ExportNamedDeclaration(s) => {
                AstNodeKind::ExportNamedDeclaration(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            ModuleDeclaration::ExportFromDeclaration(s) => {
                AstNodeKind::ExportFromDeclaration(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            ModuleDeclaration::TSExportAssignment(s) => AstNodeKind::TSExportAssignment(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            ModuleDeclaration::TSNamespaceExportDeclaration(s) => {
                AstNodeKind::TSNamespaceExportDeclaration(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, AccessorProperty<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn r#type(&self) -> AccessorPropertyType {
        self.inner.r#type
    }

    #[inline]
    pub fn decorators(&self) -> AstNode<'_, 'a, ArenaVec<'a, Decorator<'a>>> {
        let following_span_start = self.inner.key.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.decorators,
            parent: AstNodes::AccessorProperty(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn key(&self) -> AstNode<'_, 'a, PropertyKey<'a>> {
        let following_span_start = self
            .inner
            .type_annotation
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.value.as_ref().map(|n| n.span_in(self.rows).start))
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.key,
            parent: AstNodes::AccessorProperty(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_annotation(&self) -> Option<AstNode<'_, 'a, TSTypeAnnotation<'a>>> {
        let following_span_start = self
            .inner
            .value
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        self.inner.type_annotation.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::AccessorProperty(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn value(&self) -> Option<AstNode<'_, 'a, Expression<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.value.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::AccessorProperty(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn r#static(&self) -> bool {
        self.inner.r#static
    }

    #[inline]
    pub fn r#override(&self) -> bool {
        self.inner.r#override
    }

    #[inline]
    pub fn definite(&self) -> bool {
        self.inner.definite
    }

    #[inline]
    pub fn accessibility(&self) -> Option<TSAccessibility> {
        self.inner.accessibility
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ImportExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn source(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self
            .inner
            .options
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.source,
            parent: AstNodes::ImportExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn options(&self) -> Option<AstNode<'_, 'a, Expression<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.options.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::ImportExpression(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn phase(&self) -> Option<ImportPhase> {
        self.inner.phase
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ImportDeclaration<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn specifiers(
        &self,
    ) -> Option<AstNode<'_, 'a, ArenaVec<'a, ImportDeclarationSpecifier<'a>>>> {
        let following_span_start = self.inner.source.span_in(self.rows).start;
        self.inner.specifiers.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::ImportDeclaration(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn source(&self) -> AstNode<'_, 'a, StringLiteral<'a>> {
        let following_span_start =
            self.inner.with_clause.as_ref().map_or(0, |n| n.span_in(self.rows).start);
        AstNode {
            inner: &self.inner.source,
            parent: AstNodes::ImportDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn phase(&self) -> Option<ImportPhase> {
        self.inner.phase
    }

    #[inline]
    pub fn with_clause(&self) -> Option<AstNode<'_, 'a, WithClause<'a>>> {
        let following_span_start = 0;
        self.inner.with_clause.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::ImportDeclaration(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn import_kind(&self) -> ImportOrExportKind {
        self.inner.import_kind
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ImportDeclarationSpecifier<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            ImportDeclarationSpecifier::ImportSpecifier(s) => {
                AstNodeKind::ImportSpecifier(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            ImportDeclarationSpecifier::ImportDefaultSpecifier(s) => {
                AstNodeKind::ImportDefaultSpecifier(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            ImportDeclarationSpecifier::ImportNamespaceSpecifier(s) => {
                AstNodeKind::ImportNamespaceSpecifier(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ImportSpecifier<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn imported(&self) -> AstNode<'_, 'a, ModuleExportName<'a>> {
        let following_span_start = self.inner.local.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.imported,
            parent: AstNodes::ImportSpecifier(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn local(&self) -> AstNode<'_, 'a, BindingIdentifier<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.local,
            parent: AstNodes::ImportSpecifier(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn import_kind(&self) -> ImportOrExportKind {
        self.inner.import_kind
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ImportDefaultSpecifier<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn local(&self) -> AstNode<'_, 'a, BindingIdentifier<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.local,
            parent: AstNodes::ImportDefaultSpecifier(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ImportNamespaceSpecifier<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn local(&self) -> AstNode<'_, 'a, BindingIdentifier<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.local,
            parent: AstNodes::ImportNamespaceSpecifier(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, WithClause<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn keyword(&self) -> WithClauseKeyword {
        self.inner.keyword
    }

    #[inline]
    pub fn with_entries(&self) -> AstNode<'_, 'a, ArenaVec<'a, ArenaRow<'a, ImportAttribute<'a>>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.with_entries,
            parent: AstNodes::WithClause(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ImportAttribute<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn key(&self) -> AstNode<'_, 'a, ImportAttributeKey<'a>> {
        let following_span_start = self.inner.value.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.key,
            parent: AstNodes::ImportAttribute(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn value(&self) -> AstNode<'_, 'a, StringLiteral<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.value,
            parent: AstNodes::ImportAttribute(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ImportAttributeKey<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            ImportAttributeKey::Identifier(s) => AstNodeKind::IdentifierName(AstNode {
                inner: s,
                parent,
                rows: self.rows,
                following_span_start,
            }),
            ImportAttributeKey::StringLiteral(s) => AstNodeKind::StringLiteral(AstNode {
                inner: s,
                parent,
                rows: self.rows,
                following_span_start,
            }),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ExportDeclaration<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn declaration(&self) -> AstNode<'_, 'a, Declaration<'a>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.declaration,
            parent: AstNodes::ExportDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ExportNamedDeclaration<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn specifiers(&self) -> AstNode<'_, 'a, ArenaVec<'a, ExportSpecifier<'a>>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.specifiers,
            parent: AstNodes::ExportNamedDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn export_kind(&self) -> ImportOrExportKind {
        self.inner.export_kind
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ExportFromDeclaration<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn specifiers(&self) -> AstNode<'_, 'a, ArenaVec<'a, ExportSpecifier<'a>>> {
        let following_span_start = self.inner.source.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.specifiers,
            parent: AstNodes::ExportFromDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn source(&self) -> AstNode<'_, 'a, StringLiteral<'a>> {
        let following_span_start =
            self.inner.with_clause.as_ref().map_or(0, |n| n.span_in(self.rows).start);
        AstNode {
            inner: &self.inner.source,
            parent: AstNodes::ExportFromDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn export_kind(&self) -> ImportOrExportKind {
        self.inner.export_kind
    }

    #[inline]
    pub fn with_clause(&self) -> Option<AstNode<'_, 'a, WithClause<'a>>> {
        let following_span_start = 0;
        self.inner.with_clause.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::ExportFromDeclaration(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ExportDefaultDeclaration<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn declaration(&self) -> AstNode<'_, 'a, ExportDefaultDeclarationKind<'a>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.declaration,
            parent: AstNodes::ExportDefaultDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ExportAllDeclaration<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn exported(&self) -> Option<AstNode<'_, 'a, ModuleExportName<'a>>> {
        let following_span_start = self.inner.source.span_in(self.rows).start;
        self.inner.exported.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::ExportAllDeclaration(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn source(&self) -> AstNode<'_, 'a, StringLiteral<'a>> {
        let following_span_start =
            self.inner.with_clause.as_ref().map_or(0, |n| n.span_in(self.rows).start);
        AstNode {
            inner: &self.inner.source,
            parent: AstNodes::ExportAllDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn with_clause(&self) -> Option<AstNode<'_, 'a, WithClause<'a>>> {
        let following_span_start = 0;
        self.inner.with_clause.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::ExportAllDeclaration(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn export_kind(&self) -> ImportOrExportKind {
        self.inner.export_kind
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ExportSpecifier<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn local(&self) -> AstNode<'_, 'a, ModuleExportName<'a>> {
        let following_span_start = self.inner.exported.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.local,
            parent: AstNodes::ExportSpecifier(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn exported(&self) -> AstNode<'_, 'a, ModuleExportName<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.exported,
            parent: AstNodes::ExportSpecifier(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn export_kind(&self) -> ImportOrExportKind {
        self.inner.export_kind
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ExportDefaultDeclarationKind<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            ExportDefaultDeclarationKind::FunctionDeclaration(s) => {
                AstNodeKind::Function(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            ExportDefaultDeclarationKind::ClassDeclaration(s) => AstNodeKind::Class(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            ExportDefaultDeclarationKind::TSInterfaceDeclaration(s) => {
                AstNodeKind::TSInterfaceDeclaration(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            it @ match_expression!(ExportDefaultDeclarationKind) => {
                AstNode { inner: it.to_expression(), parent, rows: self.rows, following_span_start }
                    .as_kind()
            }
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, ModuleExportName<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            ModuleExportName::IdentifierName(s) => AstNodeKind::IdentifierName(AstNode {
                inner: s,
                parent,
                rows: self.rows,
                following_span_start,
            }),
            ModuleExportName::IdentifierReference(s) => AstNodeKind::IdentifierReference(AstNode {
                inner: s,
                parent,
                rows: self.rows,
                following_span_start,
            }),
            ModuleExportName::StringLiteral(s) => AstNodeKind::StringLiteral(AstNode {
                inner: s,
                parent,
                rows: self.rows,
                following_span_start,
            }),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, V8IntrinsicExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn name(&self) -> AstNode<'_, 'a, IdentifierName<'a>> {
        let following_span_start = self
            .inner
            .arguments
            .first()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.name,
            parent: AstNodes::V8IntrinsicExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn arguments(&self) -> AstNode<'_, 'a, ArenaVec<'a, Argument<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.arguments,
            parent: AstNodes::V8IntrinsicExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, BooleanLiteral> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn value(&self) -> bool {
        self.inner.value
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, NullLiteral> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, NumericLiteral<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn value(&self) -> f64 {
        self.inner.value
    }

    #[inline]
    pub fn raw(&self) -> Option<Str<'a>> {
        self.inner.raw
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, StringLiteral<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn value(&self) -> JSStr<'a> {
        self.inner.value
    }

    #[inline]
    pub fn raw(&self) -> Option<Str<'a>> {
        self.inner.raw
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, BigIntLiteral<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn value(&self) -> Str<'a> {
        self.inner.value
    }

    #[inline]
    pub fn raw(&self) -> Option<Str<'a>> {
        self.inner.raw
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, RegExpLiteral<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn regex(&self) -> &RegExp<'a> {
        &self.inner.regex
    }

    #[inline]
    pub fn raw(&self) -> Option<Str<'a>> {
        self.inner.raw
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXElement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn opening_element(&self) -> AstNode<'_, 'a, JSXOpeningElement<'a>> {
        let following_span_start = self
            .inner
            .children
            .first()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.closing_element.as_ref().map(|n| n.span_in(self.rows).start))
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: self.rows.read(&self.inner.opening_element),
            parent: AstNodes::JSXElement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn children(&self) -> AstNode<'_, 'a, ArenaVec<'a, JSXChild<'a>>> {
        let following_span_start = self
            .inner
            .closing_element
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.children,
            parent: AstNodes::JSXElement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn closing_element(&self) -> Option<AstNode<'_, 'a, JSXClosingElement<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.closing_element.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::JSXElement(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXOpeningElement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn name(&self) -> AstNode<'_, 'a, JSXElementName<'a>> {
        let following_span_start = self
            .inner
            .type_arguments
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.attributes.first().map(|n| n.span_in(self.rows).start))
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.name,
            parent: AstNodes::JSXOpeningElement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_arguments(&self) -> Option<AstNode<'_, 'a, TSTypeParameterInstantiation<'a>>> {
        let following_span_start = self
            .inner
            .attributes
            .first()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        self.inner.type_arguments.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::JSXOpeningElement(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn attributes(&self) -> AstNode<'_, 'a, ArenaVec<'a, JSXAttributeItem<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.attributes,
            parent: AstNodes::JSXOpeningElement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXClosingElement<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn name(&self) -> AstNode<'_, 'a, JSXElementName<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.name,
            parent: AstNodes::JSXClosingElement(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXFragment<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn opening_fragment(&self) -> AstNode<'_, 'a, JSXOpeningFragment> {
        let following_span_start = self
            .inner
            .children
            .first()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| Some(self.inner.closing_fragment.span_in(self.rows).start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.opening_fragment,
            parent: AstNodes::JSXFragment(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn children(&self) -> AstNode<'_, 'a, ArenaVec<'a, JSXChild<'a>>> {
        let following_span_start = self.inner.closing_fragment.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.children,
            parent: AstNodes::JSXFragment(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn closing_fragment(&self) -> AstNode<'_, 'a, JSXClosingFragment> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.closing_fragment,
            parent: AstNodes::JSXFragment(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXOpeningFragment> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXClosingFragment> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXElementName<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            JSXElementName::Identifier(s) => AstNodeKind::JSXIdentifier(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            JSXElementName::IdentifierReference(s) => AstNodeKind::IdentifierReference(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            JSXElementName::NamespacedName(s) => AstNodeKind::JSXNamespacedName(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            JSXElementName::MemberExpression(s) => AstNodeKind::JSXMemberExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            JSXElementName::ThisExpression(s) => AstNodeKind::ThisExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXNamespacedName<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn namespace(&self) -> AstNode<'_, 'a, JSXIdentifier<'a>> {
        let following_span_start = self.inner.name.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.namespace,
            parent: AstNodes::JSXNamespacedName(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn name(&self) -> AstNode<'_, 'a, JSXIdentifier<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.name,
            parent: AstNodes::JSXNamespacedName(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXMemberExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn object(&self) -> AstNode<'_, 'a, JSXMemberExpressionObject<'a>> {
        let following_span_start = self.inner.property.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.object,
            parent: AstNodes::JSXMemberExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn property(&self) -> AstNode<'_, 'a, JSXIdentifier<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.property,
            parent: AstNodes::JSXMemberExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXMemberExpressionObject<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            JSXMemberExpressionObject::IdentifierReference(s) => {
                AstNodeKind::IdentifierReference(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            JSXMemberExpressionObject::MemberExpression(s) => {
                AstNodeKind::JSXMemberExpression(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            JSXMemberExpressionObject::ThisExpression(s) => AstNodeKind::ThisExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXExpressionContainer<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn expression(&self) -> AstNode<'_, 'a, JSXExpression<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.expression,
            parent: AstNodes::JSXExpressionContainer(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXExpression<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            JSXExpression::EmptyExpression(s) => AstNodeKind::JSXEmptyExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            it @ match_expression!(JSXExpression) => {
                AstNode { inner: it.to_expression(), parent, rows: self.rows, following_span_start }
                    .as_kind()
            }
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXEmptyExpression> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXAttributeItem<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            JSXAttributeItem::Attribute(s) => AstNodeKind::JSXAttribute(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            JSXAttributeItem::SpreadAttribute(s) => AstNodeKind::JSXSpreadAttribute(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXAttribute<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn name(&self) -> AstNode<'_, 'a, JSXAttributeName<'a>> {
        let following_span_start = self
            .inner
            .value
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.name,
            parent: AstNodes::JSXAttribute(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn value(&self) -> Option<AstNode<'_, 'a, JSXAttributeValue<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.value.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::JSXAttribute(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXSpreadAttribute<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn argument(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.argument,
            parent: AstNodes::JSXSpreadAttribute(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXAttributeName<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            JSXAttributeName::Identifier(s) => AstNodeKind::JSXIdentifier(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            JSXAttributeName::NamespacedName(s) => AstNodeKind::JSXNamespacedName(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXAttributeValue<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            JSXAttributeValue::StringLiteral(s) => AstNodeKind::StringLiteral(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            JSXAttributeValue::ExpressionContainer(s) => {
                AstNodeKind::JSXExpressionContainer(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            JSXAttributeValue::Element(s) => AstNodeKind::JSXElement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            JSXAttributeValue::Fragment(s) => AstNodeKind::JSXFragment(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXIdentifier<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn name(&self) -> Str<'a> {
        self.inner.name
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXChild<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            JSXChild::Text(s) => AstNodeKind::JSXText(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            JSXChild::Element(s) => AstNodeKind::JSXElement(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            JSXChild::Fragment(s) => AstNodeKind::JSXFragment(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            JSXChild::ExpressionContainer(s) => AstNodeKind::JSXExpressionContainer(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            JSXChild::Spread(s) => AstNodeKind::JSXSpreadChild(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXSpreadChild<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn expression(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.expression,
            parent: AstNodes::JSXSpreadChild(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSXText<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn value(&self) -> Str<'a> {
        self.inner.value
    }

    #[inline]
    pub fn raw(&self) -> Option<Str<'a>> {
        self.inner.raw
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSThisParameter<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn this_span(&self) -> Span {
        self.inner.this_span
    }

    #[inline]
    pub fn type_annotation(&self) -> Option<AstNode<'_, 'a, TSTypeAnnotation<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.type_annotation.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSThisParameter(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSEnumDeclaration<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn id(&self) -> AstNode<'_, 'a, BindingIdentifier<'a>> {
        let following_span_start = self.inner.body.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.id,
            parent: AstNodes::TSEnumDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn body(&self) -> AstNode<'_, 'a, TSEnumBody<'a>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.body,
            parent: AstNodes::TSEnumDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn r#const(&self) -> bool {
        self.inner.r#const
    }

    #[inline]
    pub fn declare(&self) -> bool {
        self.inner.declare
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSEnumBody<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn members(&self) -> AstNode<'_, 'a, ArenaVec<'a, ArenaRow<'a, TSEnumMember<'a>>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.members,
            parent: AstNodes::TSEnumBody(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSEnumMember<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn id(&self) -> AstNode<'_, 'a, TSEnumMemberName<'a>> {
        let following_span_start = self
            .inner
            .initializer
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.id,
            parent: AstNodes::TSEnumMember(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn initializer(&self) -> Option<AstNode<'_, 'a, Expression<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.initializer.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::TSEnumMember(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSEnumMemberName<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            TSEnumMemberName::Identifier(s) => AstNodeKind::IdentifierName(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSEnumMemberName::String(s) => AstNodeKind::StringLiteral(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSEnumMemberName::ComputedString(s) => AstNodeKind::StringLiteral(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSEnumMemberName::ComputedTemplateString(s) => AstNodeKind::TemplateLiteral(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSTypeAnnotation<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn type_annotation(&self) -> AstNode<'_, 'a, TSType<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.type_annotation,
            parent: AstNodes::TSTypeAnnotation(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSLiteralType<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn literal(&self) -> AstNode<'_, 'a, TSLiteral<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.literal,
            parent: AstNodes::TSLiteralType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSLiteral<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            TSLiteral::BooleanLiteral(s) => AstNodeKind::BooleanLiteral(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSLiteral::NumericLiteral(s) => AstNodeKind::NumericLiteral(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSLiteral::BigIntLiteral(s) => AstNodeKind::BigIntLiteral(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSLiteral::StringLiteral(s) => AstNodeKind::StringLiteral(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSLiteral::TemplateLiteral(s) => AstNodeKind::TemplateLiteral(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSLiteral::UnaryExpression(s) => AstNodeKind::UnaryExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSType<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            TSType::TSAnyKeyword(s) => AstNodeKind::TSAnyKeyword(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSBigIntKeyword(s) => AstNodeKind::TSBigIntKeyword(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSBooleanKeyword(s) => AstNodeKind::TSBooleanKeyword(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSIntrinsicKeyword(s) => AstNodeKind::TSIntrinsicKeyword(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSNeverKeyword(s) => AstNodeKind::TSNeverKeyword(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSNullKeyword(s) => AstNodeKind::TSNullKeyword(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSNumberKeyword(s) => AstNodeKind::TSNumberKeyword(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSObjectKeyword(s) => AstNodeKind::TSObjectKeyword(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSStringKeyword(s) => AstNodeKind::TSStringKeyword(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSSymbolKeyword(s) => AstNodeKind::TSSymbolKeyword(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSUndefinedKeyword(s) => AstNodeKind::TSUndefinedKeyword(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSUnknownKeyword(s) => AstNodeKind::TSUnknownKeyword(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSVoidKeyword(s) => AstNodeKind::TSVoidKeyword(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSArrayType(s) => AstNodeKind::TSArrayType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSConditionalType(s) => AstNodeKind::TSConditionalType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSConstructorType(s) => AstNodeKind::TSConstructorType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSFunctionType(s) => AstNodeKind::TSFunctionType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSImportType(s) => AstNodeKind::TSImportType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSIndexedAccessType(s) => AstNodeKind::TSIndexedAccessType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSInferType(s) => AstNodeKind::TSInferType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSIntersectionType(s) => AstNodeKind::TSIntersectionType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSLiteralType(s) => AstNodeKind::TSLiteralType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSMappedType(s) => AstNodeKind::TSMappedType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSNamedTupleMember(s) => AstNodeKind::TSNamedTupleMember(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSTemplateLiteralType(s) => AstNodeKind::TSTemplateLiteralType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSThisType(s) => AstNodeKind::TSThisType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSTupleType(s) => AstNodeKind::TSTupleType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSTypeLiteral(s) => AstNodeKind::TSTypeLiteral(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSTypeOperatorType(s) => AstNodeKind::TSTypeOperator(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSTypePredicate(s) => AstNodeKind::TSTypePredicate(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSTypeQuery(s) => AstNodeKind::TSTypeQuery(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSTypeReference(s) => AstNodeKind::TSTypeReference(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSUnionType(s) => AstNodeKind::TSUnionType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::TSParenthesizedType(s) => AstNodeKind::TSParenthesizedType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::JSDocNullableType(s) => AstNodeKind::JSDocNullableType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::JSDocNonNullableType(s) => AstNodeKind::JSDocNonNullableType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSType::JSDocUnknownType(s) => AstNodeKind::JSDocUnknownType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSConditionalType<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn check_type(&self) -> AstNode<'_, 'a, TSType<'a>> {
        let following_span_start = self.inner.extends_type.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.check_type,
            parent: AstNodes::TSConditionalType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn extends_type(&self) -> AstNode<'_, 'a, TSType<'a>> {
        let following_span_start = self.inner.true_type.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.extends_type,
            parent: AstNodes::TSConditionalType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn true_type(&self) -> AstNode<'_, 'a, TSType<'a>> {
        let following_span_start = self.inner.false_type.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.true_type,
            parent: AstNodes::TSConditionalType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn false_type(&self) -> AstNode<'_, 'a, TSType<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.false_type,
            parent: AstNodes::TSConditionalType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSUnionType<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn types(&self) -> AstNode<'_, 'a, ArenaVec<'a, TSType<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.types,
            parent: AstNodes::TSUnionType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSIntersectionType<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn types(&self) -> AstNode<'_, 'a, ArenaVec<'a, TSType<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.types,
            parent: AstNodes::TSIntersectionType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSParenthesizedType<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn type_annotation(&self) -> AstNode<'_, 'a, TSType<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.type_annotation,
            parent: AstNodes::TSParenthesizedType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSTypeOperator<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn operator(&self) -> TSTypeOperatorOperator {
        self.inner.operator
    }

    #[inline]
    pub fn type_annotation(&self) -> AstNode<'_, 'a, TSType<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.type_annotation,
            parent: AstNodes::TSTypeOperator(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSArrayType<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn element_type(&self) -> AstNode<'_, 'a, TSType<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.element_type,
            parent: AstNodes::TSArrayType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSIndexedAccessType<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn object_type(&self) -> AstNode<'_, 'a, TSType<'a>> {
        let following_span_start = self.inner.index_type.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.object_type,
            parent: AstNodes::TSIndexedAccessType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn index_type(&self) -> AstNode<'_, 'a, TSType<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.index_type,
            parent: AstNodes::TSIndexedAccessType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSTupleType<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn element_types(&self) -> AstNode<'_, 'a, ArenaVec<'a, TSTupleElement<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.element_types,
            parent: AstNodes::TSTupleType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSNamedTupleMember<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn label(&self) -> AstNode<'_, 'a, IdentifierName<'a>> {
        let following_span_start = self.inner.element_type.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.label,
            parent: AstNodes::TSNamedTupleMember(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn element_type(&self) -> AstNode<'_, 'a, TSTupleElement<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.element_type,
            parent: AstNodes::TSNamedTupleMember(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn optional(&self) -> bool {
        self.inner.optional
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSOptionalType<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn type_annotation(&self) -> AstNode<'_, 'a, TSType<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.type_annotation,
            parent: AstNodes::TSOptionalType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSRestType<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn type_annotation(&self) -> AstNode<'_, 'a, TSType<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.type_annotation,
            parent: AstNodes::TSRestType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSTupleElement<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            TSTupleElement::TSOptionalType(s) => AstNodeKind::TSOptionalType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSTupleElement::TSRestType(s) => AstNodeKind::TSRestType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            it @ match_ts_type!(TSTupleElement) => {
                AstNode { inner: it.to_ts_type(), parent, rows: self.rows, following_span_start }
                    .as_kind()
            }
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSAnyKeyword> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSStringKeyword> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSBooleanKeyword> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSNumberKeyword> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSNeverKeyword> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSIntrinsicKeyword> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSUnknownKeyword> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSNullKeyword> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSUndefinedKeyword> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSVoidKeyword> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSSymbolKeyword> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSThisType> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSObjectKeyword> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSBigIntKeyword> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSTypeReference<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn type_name(&self) -> AstNode<'_, 'a, TSTypeName<'a>> {
        let following_span_start = self
            .inner
            .type_arguments
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.type_name,
            parent: AstNodes::TSTypeReference(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_arguments(&self) -> Option<AstNode<'_, 'a, TSTypeParameterInstantiation<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.type_arguments.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSTypeReference(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSTypeName<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            TSTypeName::IdentifierReference(s) => AstNodeKind::IdentifierReference(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSTypeName::QualifiedName(s) => AstNodeKind::TSQualifiedName(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSTypeName::ThisExpression(s) => AstNodeKind::ThisExpression(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSQualifiedName<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn left(&self) -> AstNode<'_, 'a, TSTypeName<'a>> {
        let following_span_start = self.inner.right.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.left,
            parent: AstNodes::TSQualifiedName(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn right(&self) -> AstNode<'_, 'a, IdentifierName<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.right,
            parent: AstNodes::TSQualifiedName(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSTypeParameterInstantiation<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn params(&self) -> AstNode<'_, 'a, ArenaVec<'a, TSType<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.params,
            parent: AstNodes::TSTypeParameterInstantiation(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSTypeParameter<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn name(&self) -> AstNode<'_, 'a, BindingIdentifier<'a>> {
        let following_span_start = self
            .inner
            .constraint
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.default.as_ref().map(|n| n.span_in(self.rows).start))
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.name,
            parent: AstNodes::TSTypeParameter(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn constraint(&self) -> Option<AstNode<'_, 'a, TSType<'a>>> {
        let following_span_start = self
            .inner
            .default
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        self.inner.constraint.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::TSTypeParameter(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn default(&self) -> Option<AstNode<'_, 'a, TSType<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.default.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::TSTypeParameter(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn r#in(&self) -> bool {
        self.inner.r#in
    }

    #[inline]
    pub fn out(&self) -> bool {
        self.inner.out
    }

    #[inline]
    pub fn r#const(&self) -> bool {
        self.inner.r#const
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSTypeParameterDeclaration<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn params(&self) -> AstNode<'_, 'a, ArenaVec<'a, ArenaRow<'a, TSTypeParameter<'a>>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.params,
            parent: AstNodes::TSTypeParameterDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSTypeAliasDeclaration<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn id(&self) -> AstNode<'_, 'a, BindingIdentifier<'a>> {
        let following_span_start = self
            .inner
            .type_parameters
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| Some(self.inner.type_annotation.span_in(self.rows).start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.id,
            parent: AstNodes::TSTypeAliasDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_parameters(&self) -> Option<AstNode<'_, 'a, TSTypeParameterDeclaration<'a>>> {
        let following_span_start = self.inner.type_annotation.span_in(self.rows).start;
        self.inner.type_parameters.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSTypeAliasDeclaration(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn type_annotation(&self) -> AstNode<'_, 'a, TSType<'a>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.type_annotation,
            parent: AstNodes::TSTypeAliasDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn declare(&self) -> bool {
        self.inner.declare
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSClassImplements<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn expression(&self) -> AstNode<'_, 'a, TSTypeName<'a>> {
        let following_span_start = self
            .inner
            .type_arguments
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.expression,
            parent: AstNodes::TSClassImplements(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_arguments(&self) -> Option<AstNode<'_, 'a, TSTypeParameterInstantiation<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.type_arguments.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSClassImplements(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSInterfaceDeclaration<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn id(&self) -> AstNode<'_, 'a, BindingIdentifier<'a>> {
        let following_span_start = self
            .inner
            .type_parameters
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.extends.first().map(|n| n.span_in(self.rows).start))
            .or_else(|| Some(self.inner.body.span_in(self.rows).start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.id,
            parent: AstNodes::TSInterfaceDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_parameters(&self) -> Option<AstNode<'_, 'a, TSTypeParameterDeclaration<'a>>> {
        let following_span_start = self
            .inner
            .extends
            .first()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| Some(self.inner.body.span_in(self.rows).start))
            .unwrap_or(0);
        self.inner.type_parameters.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSInterfaceDeclaration(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn extends(&self) -> AstNode<'_, 'a, ArenaVec<'a, ArenaRow<'a, TSInterfaceHeritage<'a>>>> {
        let following_span_start = self.inner.body.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.extends,
            parent: AstNodes::TSInterfaceDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn body(&self) -> AstNode<'_, 'a, TSInterfaceBody<'a>> {
        let following_span_start = 0;
        AstNode {
            inner: self.rows.read(&self.inner.body),
            parent: AstNodes::TSInterfaceDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn declare(&self) -> bool {
        self.inner.declare
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSInterfaceBody<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn body(&self) -> AstNode<'_, 'a, ArenaVec<'a, TSSignature<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.body,
            parent: AstNodes::TSInterfaceBody(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSPropertySignature<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn optional(&self) -> bool {
        self.inner.optional
    }

    #[inline]
    pub fn readonly(&self) -> bool {
        self.inner.readonly
    }

    #[inline]
    pub fn key(&self) -> AstNode<'_, 'a, PropertyKey<'a>> {
        let following_span_start = self
            .inner
            .type_annotation
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.key,
            parent: AstNodes::TSPropertySignature(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_annotation(&self) -> Option<AstNode<'_, 'a, TSTypeAnnotation<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.type_annotation.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSPropertySignature(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSSignature<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            TSSignature::TSIndexSignature(s) => AstNodeKind::TSIndexSignature(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSSignature::TSPropertySignature(s) => AstNodeKind::TSPropertySignature(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSSignature::TSCallSignatureDeclaration(s) => {
                AstNodeKind::TSCallSignatureDeclaration(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            TSSignature::TSConstructSignatureDeclaration(s) => {
                AstNodeKind::TSConstructSignatureDeclaration(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            TSSignature::TSMethodSignature(s) => AstNodeKind::TSMethodSignature(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSIndexSignature<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn parameter(&self) -> AstNode<'_, 'a, TSIndexSignatureName<'a>> {
        let following_span_start = self.inner.type_annotation.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.parameter,
            parent: AstNodes::TSIndexSignature(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_annotation(&self) -> AstNode<'_, 'a, TSTypeAnnotation<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: self.rows.read(&self.inner.type_annotation),
            parent: AstNodes::TSIndexSignature(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn readonly(&self) -> bool {
        self.inner.readonly
    }

    #[inline]
    pub fn r#static(&self) -> bool {
        self.inner.r#static
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSCallSignatureDeclaration<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn type_parameters(&self) -> Option<AstNode<'_, 'a, TSTypeParameterDeclaration<'a>>> {
        let following_span_start = self
            .inner
            .this_param
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| Some(self.inner.params.span_in(self.rows).start))
            .unwrap_or(0);
        self.inner.type_parameters.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSCallSignatureDeclaration(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn this_param(&self) -> Option<AstNode<'_, 'a, TSThisParameter<'a>>> {
        let following_span_start = self.inner.params.span_in(self.rows).start;
        self.inner.this_param.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSCallSignatureDeclaration(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn params(&self) -> AstNode<'_, 'a, FormalParameters<'a>> {
        let following_span_start = self
            .inner
            .return_type
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: self.rows.read(&self.inner.params),
            parent: AstNodes::TSCallSignatureDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn return_type(&self) -> Option<AstNode<'_, 'a, TSTypeAnnotation<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.return_type.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSCallSignatureDeclaration(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSMethodSignature<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn key(&self) -> AstNode<'_, 'a, PropertyKey<'a>> {
        let following_span_start = self
            .inner
            .type_parameters
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.this_param.as_ref().map(|n| n.span_in(self.rows).start))
            .or_else(|| Some(self.inner.params.span_in(self.rows).start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.key,
            parent: AstNodes::TSMethodSignature(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn optional(&self) -> bool {
        self.inner.optional
    }

    #[inline]
    pub fn kind(&self) -> TSMethodSignatureKind {
        self.inner.kind
    }

    #[inline]
    pub fn type_parameters(&self) -> Option<AstNode<'_, 'a, TSTypeParameterDeclaration<'a>>> {
        let following_span_start = self
            .inner
            .this_param
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| Some(self.inner.params.span_in(self.rows).start))
            .unwrap_or(0);
        self.inner.type_parameters.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSMethodSignature(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn this_param(&self) -> Option<AstNode<'_, 'a, TSThisParameter<'a>>> {
        let following_span_start = self.inner.params.span_in(self.rows).start;
        self.inner.this_param.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSMethodSignature(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn params(&self) -> AstNode<'_, 'a, FormalParameters<'a>> {
        let following_span_start = self
            .inner
            .return_type
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: self.rows.read(&self.inner.params),
            parent: AstNodes::TSMethodSignature(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn return_type(&self) -> Option<AstNode<'_, 'a, TSTypeAnnotation<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.return_type.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSMethodSignature(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSConstructSignatureDeclaration<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn type_parameters(&self) -> Option<AstNode<'_, 'a, TSTypeParameterDeclaration<'a>>> {
        let following_span_start = self.inner.params.span_in(self.rows).start;
        self.inner.type_parameters.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSConstructSignatureDeclaration(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn params(&self) -> AstNode<'_, 'a, FormalParameters<'a>> {
        let following_span_start = self
            .inner
            .return_type
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: self.rows.read(&self.inner.params),
            parent: AstNodes::TSConstructSignatureDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn return_type(&self) -> Option<AstNode<'_, 'a, TSTypeAnnotation<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.return_type.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSConstructSignatureDeclaration(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSIndexSignatureName<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn name(&self) -> Ident<'a> {
        self.inner.name
    }

    #[inline]
    pub fn type_annotation(&self) -> AstNode<'_, 'a, TSTypeAnnotation<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: self.rows.read(&self.inner.type_annotation),
            parent: AstNodes::TSIndexSignatureName(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSInterfaceHeritage<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn type_name(&self) -> AstNode<'_, 'a, TSTypeName<'a>> {
        let following_span_start = self
            .inner
            .type_arguments
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.type_name,
            parent: AstNodes::TSInterfaceHeritage(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_arguments(&self) -> Option<AstNode<'_, 'a, TSTypeParameterInstantiation<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.type_arguments.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSInterfaceHeritage(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSTypePredicate<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn parameter_name(&self) -> AstNode<'_, 'a, TSTypePredicateName<'a>> {
        let following_span_start = self
            .inner
            .type_annotation
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.parameter_name,
            parent: AstNodes::TSTypePredicate(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn asserts(&self) -> bool {
        self.inner.asserts
    }

    #[inline]
    pub fn type_annotation(&self) -> Option<AstNode<'_, 'a, TSTypeAnnotation<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.type_annotation.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSTypePredicate(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSTypePredicateName<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            TSTypePredicateName::Identifier(s) => AstNodeKind::IdentifierName(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSTypePredicateName::This(s) => AstNodeKind::TSThisType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSExternalModuleDeclaration<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn id(&self) -> AstNode<'_, 'a, StringLiteral<'a>> {
        let following_span_start = self
            .inner
            .attributes
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.body.as_ref().map(|n| n.span_in(self.rows).start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.id,
            parent: AstNodes::TSExternalModuleDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn attributes(&self) -> Option<AstNode<'_, 'a, WithClause<'a>>> {
        let following_span_start =
            self.inner.body.as_ref().map_or(0, |n| n.span_in(self.rows).start);
        self.inner.attributes.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSExternalModuleDeclaration(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn body(&self) -> Option<AstNode<'_, 'a, TSModuleBlock<'a>>> {
        let following_span_start = 0;
        self.inner.body.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSExternalModuleDeclaration(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn declare(&self) -> bool {
        self.inner.declare
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSNamespaceDeclaration<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn id(&self) -> AstNode<'_, 'a, BindingIdentifier<'a>> {
        let following_span_start = self.inner.body.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.id,
            parent: AstNodes::TSNamespaceDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn body(&self) -> AstNode<'_, 'a, TSNamespaceDeclarationBody<'a>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.body,
            parent: AstNodes::TSNamespaceDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn kind(&self) -> TSNamespaceDeclarationKind {
        self.inner.kind
    }

    #[inline]
    pub fn declare(&self) -> bool {
        self.inner.declare
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSNamespaceDeclarationBody<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            TSNamespaceDeclarationBody::TSNamespaceDeclaration(s) => {
                AstNodeKind::TSNamespaceDeclaration(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            TSNamespaceDeclarationBody::TSModuleBlock(s) => AstNodeKind::TSModuleBlock(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSGlobalDeclaration<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn global_span(&self) -> Span {
        self.inner.global_span
    }

    #[inline]
    pub fn body(&self) -> AstNode<'_, 'a, TSModuleBlock<'a>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.body,
            parent: AstNodes::TSGlobalDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn declare(&self) -> bool {
        self.inner.declare
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSModuleBlock<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn directives(&self) -> AstNode<'_, 'a, ArenaVec<'a, Directive<'a>>> {
        let following_span_start = self
            .inner
            .body
            .first()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.directives,
            parent: AstNodes::TSModuleBlock(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn body(&self) -> AstNode<'_, 'a, ArenaVec<'a, Statement<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.body,
            parent: AstNodes::TSModuleBlock(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSTypeLiteral<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn members(&self) -> AstNode<'_, 'a, ArenaVec<'a, TSSignature<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.members,
            parent: AstNodes::TSTypeLiteral(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSInferType<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn type_parameter(&self) -> AstNode<'_, 'a, TSTypeParameter<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: self.rows.read(&self.inner.type_parameter),
            parent: AstNodes::TSInferType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSTypeQuery<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn expr_name(&self) -> AstNode<'_, 'a, TSTypeQueryExprName<'a>> {
        let following_span_start = self
            .inner
            .type_arguments
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.expr_name,
            parent: AstNodes::TSTypeQuery(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_arguments(&self) -> Option<AstNode<'_, 'a, TSTypeParameterInstantiation<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.type_arguments.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSTypeQuery(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSTypeQueryExprName<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            TSTypeQueryExprName::TSImportType(s) => AstNodeKind::TSImportType(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            it @ match_ts_type_name!(TSTypeQueryExprName) => AstNode {
                inner: it.to_ts_type_name(),
                parent,
                rows: self.rows,
                following_span_start,
            }
            .as_kind(),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSImportType<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn source(&self) -> AstNode<'_, 'a, StringLiteral<'a>> {
        let following_span_start = self
            .inner
            .options
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.qualifier.as_ref().map(|n| n.span_in(self.rows).start))
            .or_else(|| self.inner.type_arguments.as_ref().map(|n| n.span_in(self.rows).start))
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.source,
            parent: AstNodes::TSImportType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn options(&self) -> Option<AstNode<'_, 'a, ObjectExpression<'a>>> {
        let following_span_start = self
            .inner
            .qualifier
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.type_arguments.as_ref().map(|n| n.span_in(self.rows).start))
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        self.inner.options.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSImportType(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn qualifier(&self) -> Option<AstNode<'_, 'a, TSImportTypeQualifier<'a>>> {
        let following_span_start = self
            .inner
            .type_arguments
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        self.inner.qualifier.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::TSImportType(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn type_arguments(&self) -> Option<AstNode<'_, 'a, TSTypeParameterInstantiation<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.type_arguments.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSImportType(self),
            rows: self.rows,
            following_span_start,
        })
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSImportTypeQualifier<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            TSImportTypeQualifier::Identifier(s) => AstNodeKind::IdentifierName(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
            TSImportTypeQualifier::QualifiedName(s) => {
                AstNodeKind::TSImportTypeQualifiedName(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSImportTypeQualifiedName<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn left(&self) -> AstNode<'_, 'a, TSImportTypeQualifier<'a>> {
        let following_span_start = self.inner.right.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.left,
            parent: AstNodes::TSImportTypeQualifiedName(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn right(&self) -> AstNode<'_, 'a, IdentifierName<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.right,
            parent: AstNodes::TSImportTypeQualifiedName(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSFunctionType<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn type_parameters(&self) -> Option<AstNode<'_, 'a, TSTypeParameterDeclaration<'a>>> {
        let following_span_start = self
            .inner
            .this_param
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| Some(self.inner.params.span_in(self.rows).start))
            .unwrap_or(0);
        self.inner.type_parameters.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSFunctionType(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn this_param(&self) -> Option<AstNode<'_, 'a, TSThisParameter<'a>>> {
        let following_span_start = self.inner.params.span_in(self.rows).start;
        self.inner.this_param.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSFunctionType(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn params(&self) -> AstNode<'_, 'a, FormalParameters<'a>> {
        let following_span_start = self.inner.return_type.span_in(self.rows).start;
        AstNode {
            inner: self.rows.read(&self.inner.params),
            parent: AstNodes::TSFunctionType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn return_type(&self) -> AstNode<'_, 'a, TSTypeAnnotation<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: self.rows.read(&self.inner.return_type),
            parent: AstNodes::TSFunctionType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSConstructorType<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn r#abstract(&self) -> bool {
        self.inner.r#abstract
    }

    #[inline]
    pub fn type_parameters(&self) -> Option<AstNode<'_, 'a, TSTypeParameterDeclaration<'a>>> {
        let following_span_start = self.inner.params.span_in(self.rows).start;
        self.inner.type_parameters.as_ref().map(|inner| AstNode {
            inner: self.rows.read(inner),
            parent: AstNodes::TSConstructorType(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn params(&self) -> AstNode<'_, 'a, FormalParameters<'a>> {
        let following_span_start = self.inner.return_type.span_in(self.rows).start;
        AstNode {
            inner: self.rows.read(&self.inner.params),
            parent: AstNodes::TSConstructorType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn return_type(&self) -> AstNode<'_, 'a, TSTypeAnnotation<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: self.rows.read(&self.inner.return_type),
            parent: AstNodes::TSConstructorType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSMappedType<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn key(&self) -> AstNode<'_, 'a, BindingIdentifier<'a>> {
        let following_span_start = self.inner.constraint.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.key,
            parent: AstNodes::TSMappedType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn constraint(&self) -> AstNode<'_, 'a, TSType<'a>> {
        let following_span_start = self
            .inner
            .name_type
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or_else(|| self.inner.type_annotation.as_ref().map(|n| n.span_in(self.rows).start))
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.constraint,
            parent: AstNodes::TSMappedType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn name_type(&self) -> Option<AstNode<'_, 'a, TSType<'a>>> {
        let following_span_start = self
            .inner
            .type_annotation
            .as_ref()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        self.inner.name_type.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::TSMappedType(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn type_annotation(&self) -> Option<AstNode<'_, 'a, TSType<'a>>> {
        let following_span_start = self.following_span_start;
        self.inner.type_annotation.as_ref().map(|inner| AstNode {
            inner,
            parent: AstNodes::TSMappedType(self),
            rows: self.rows,
            following_span_start,
        })
    }

    #[inline]
    pub fn optional(&self) -> Option<TSMappedTypeModifierOperator> {
        self.inner.optional
    }

    #[inline]
    pub fn readonly(&self) -> Option<TSMappedTypeModifierOperator> {
        self.inner.readonly
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSTemplateLiteralType<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn quasis(&self) -> AstNode<'_, 'a, ArenaVec<'a, ArenaRow<'a, TemplateElement<'a>>>> {
        let following_span_start = self
            .inner
            .types
            .first()
            .map(|n| n.span_in(self.rows).start)
            .or(Some(self.following_span_start))
            .unwrap_or(0);
        AstNode {
            inner: &self.inner.quasis,
            parent: AstNodes::TSTemplateLiteralType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn types(&self) -> AstNode<'_, 'a, ArenaVec<'a, TSType<'a>>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.types,
            parent: AstNodes::TSTemplateLiteralType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSAsExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn expression(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.inner.type_annotation.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.expression,
            parent: AstNodes::TSAsExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_annotation(&self) -> AstNode<'_, 'a, TSType<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.type_annotation,
            parent: AstNodes::TSAsExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSSatisfiesExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn expression(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.inner.type_annotation.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.expression,
            parent: AstNodes::TSSatisfiesExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_annotation(&self) -> AstNode<'_, 'a, TSType<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.type_annotation,
            parent: AstNodes::TSSatisfiesExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSTypeAssertion<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn type_annotation(&self) -> AstNode<'_, 'a, TSType<'a>> {
        let following_span_start = self.inner.expression.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.type_annotation,
            parent: AstNodes::TSTypeAssertion(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn expression(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.expression,
            parent: AstNodes::TSTypeAssertion(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSImportEqualsDeclaration<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn id(&self) -> AstNode<'_, 'a, BindingIdentifier<'a>> {
        let following_span_start = self.inner.module_reference.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.id,
            parent: AstNodes::TSImportEqualsDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn module_reference(&self) -> AstNode<'_, 'a, TSModuleReference<'a>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.module_reference,
            parent: AstNodes::TSImportEqualsDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn import_kind(&self) -> ImportOrExportKind {
        self.inner.import_kind
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSModuleReference<'a>> {
    /// Resolves this node to its variant, which has the same parent.
    #[inline]
    pub fn as_kind(&self) -> AstNodeKind<'parent, 'a> {
        let parent = self.parent;
        let following_span_start = self.following_span_start;
        match self.inner {
            TSModuleReference::ExternalModuleReference(s) => {
                AstNodeKind::TSExternalModuleReference(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            TSModuleReference::IdentifierReference(s) => {
                AstNodeKind::IdentifierReference(AstNode {
                    inner: self.rows.read(s),
                    parent,
                    rows: self.rows,
                    following_span_start,
                })
            }
            TSModuleReference::QualifiedName(s) => AstNodeKind::TSQualifiedName(AstNode {
                inner: self.rows.read(s),
                parent,
                rows: self.rows,
                following_span_start,
            }),
        }
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSExternalModuleReference<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn expression(&self) -> AstNode<'_, 'a, StringLiteral<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.expression,
            parent: AstNodes::TSExternalModuleReference(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSNonNullExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn expression(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.expression,
            parent: AstNodes::TSNonNullExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, Decorator<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn expression(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.expression,
            parent: AstNodes::Decorator(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSExportAssignment<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn expression(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.expression,
            parent: AstNodes::TSExportAssignment(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSNamespaceExportDeclaration<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn id(&self) -> AstNode<'_, 'a, IdentifierName<'a>> {
        let following_span_start = 0;
        AstNode {
            inner: &self.inner.id,
            parent: AstNodes::TSNamespaceExportDeclaration(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, TSInstantiationExpression<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn expression(&self) -> AstNode<'_, 'a, Expression<'a>> {
        let following_span_start = self.inner.type_arguments.span_in(self.rows).start;
        AstNode {
            inner: &self.inner.expression,
            parent: AstNodes::TSInstantiationExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn type_arguments(&self) -> AstNode<'_, 'a, TSTypeParameterInstantiation<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: self.rows.read(&self.inner.type_arguments),
            parent: AstNodes::TSInstantiationExpression(self),
            rows: self.rows,
            following_span_start,
        }
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSDocNullableType<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn type_annotation(&self) -> AstNode<'_, 'a, TSType<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.type_annotation,
            parent: AstNodes::JSDocNullableType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn postfix(&self) -> bool {
        self.inner.postfix
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSDocNonNullableType<'a>> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    #[inline]
    pub fn type_annotation(&self) -> AstNode<'_, 'a, TSType<'a>> {
        let following_span_start = self.following_span_start;
        AstNode {
            inner: &self.inner.type_annotation,
            parent: AstNodes::JSDocNonNullableType(self),
            rows: self.rows,
            following_span_start,
        }
    }

    #[inline]
    pub fn postfix(&self) -> bool {
        self.inner.postfix
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}

impl<'parent, 'a> AstNode<'parent, 'a, JSDocUnknownType> {
    #[inline]
    pub fn node_id(&self) -> NodeId {
        self.inner.node_id()
    }

    pub fn format_leading_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_leading_comments(self.span()).fmt(f);
    }

    pub fn format_trailing_comments(&self, f: &mut JsFormatter<'_, 'a>) {
        format_trailing_comments(self.parent.span(), self.inner.span(), self.following_span_start)
            .fmt(f);
    }
}
