//! JavaScript AST node definitions
//!
//! This module contains the core AST node definitions for JavaScript syntax including:
//! - Program structure and statements
//! - Expressions and literals
//! - Functions and classes
//! - Patterns and identifiers
//! - Module declarations (import/export)
//! - JSX syntax support
//!
//! The AST design follows ECMAScript specifications while providing
//! clear distinctions between different identifier types for better type safety.
#![expect(
    missing_docs, // TODO: document individual struct fields
    clippy::enum_variant_names,
    clippy::struct_field_names,
)]

// NB: `#[span]`, `#[scope(...)]`,`#[visit(...)]` and `#[generate_derive(...)]` do NOT do anything to the code.
// They are purely markers for codegen used in `tasks/ast_tools`. See docs in that crate.
// Read [`macro@oxc_ast_macros::ast`] for more information.

use std::cell::Cell;

use oxc_allocator::{
    ArenaRow, CloneIn, Dummy, GetAddress, ReplaceWith, TakeIn, UnstableAddress, Vec,
};
use oxc_ast_macros::ast;
use oxc_estree::ESTree;
use oxc_span::{ContentEq, GetSpan, GetSpanMut, SourceType, Span};
use oxc_str::{Ident, JSStr, Str};
use oxc_syntax::{
    GetNodeId,
    label::LabelId,
    node::NodeId,
    operator::{
        AssignmentOperator, BinaryOperator, LogicalOperator, UnaryOperator, UpdateOperator,
    },
    reference::ReferenceId,
    scope::ScopeId,
    symbol::SymbolId,
};

use super::*;

/// Represents the root of a JavaScript abstract syntax tree (AST), containing metadata about the source,
/// directives, top-level statements, and scope information.
#[ast(visit)]
#[scope(
    flags = ScopeFlags::Top,
    strict_if = self.source_type.is_strict() || self.has_use_strict_directive(),
)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(field_order(body, source_type, hashbang, span), via = ProgramConverter)]
pub struct Program<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub source_type: SourceType,
    #[content_eq(skip)]
    #[estree(skip)]
    pub source_text: &'a str,
    /// Sorted comments
    #[content_eq(skip)]
    #[estree(skip)]
    pub comments: Vec<'a, Comment>,
    pub hashbang: Option<Hashbang<'a>>,
    #[estree(prepend_to = body)]
    pub directives: Vec<'a, Directive<'a>>,
    pub body: Vec<'a, Statement<'a>>,
    pub scope_id: Cell<Option<ScopeId>>,
    #[content_eq(skip)]
    #[estree(skip)]
    pub next_node_id: NodeIdCounter<'a>,
}

/// Represents a type for AST nodes corresponding to JavaScript's expressions.
///
/// Inherits variants from [`MemberExpression`]. See [`ast` module docs] for explanation of inheritance.
///
/// [`ast` module docs]: `super`
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum Expression<'a> {
    /// See [`BooleanLiteral`] for AST node details.
    BooleanLiteral(ArenaRow<'a, BooleanLiteral>) = 0,
    /// See [`NullLiteral`] for AST node details.
    NullLiteral(ArenaRow<'a, NullLiteral>) = 1,
    /// See [`NumericLiteral`] for AST node details.
    NumericLiteral(ArenaRow<'a, NumericLiteral<'a>>) = 2,
    /// See [`BigIntLiteral`] for AST node details.
    BigIntLiteral(ArenaRow<'a, BigIntLiteral<'a>>) = 3,
    /// See [`RegExpLiteral`] for AST node details.
    RegExpLiteral(ArenaRow<'a, RegExpLiteral<'a>>) = 4,
    /// See [`StringLiteral`] for AST node details.
    StringLiteral(ArenaRow<'a, StringLiteral<'a>>) = 5,
    /// See [`TemplateLiteral`] for AST node details.
    TemplateLiteral(ArenaRow<'a, TemplateLiteral<'a>>) = 6,

    /// See [`IdentifierReference`] for AST node details.
    Identifier(ArenaRow<'a, IdentifierReference<'a>>) = 7,

    /// See [`Super`] for AST node details.
    Super(ArenaRow<'a, Super>) = 8,

    /// See [`ArrayExpression`] for AST node details.
    ArrayExpression(ArenaRow<'a, ArrayExpression<'a>>) = 9,
    /// See [`ArrowFunctionExpression`] for AST node details.
    ArrowFunctionExpression(ArenaRow<'a, ArrowFunctionExpression<'a>>) = 10,
    /// See [`AssignmentExpression`] for AST node details.
    AssignmentExpression(ArenaRow<'a, AssignmentExpression<'a>>) = 11,
    /// See [`AwaitExpression`] for AST node details.
    AwaitExpression(ArenaRow<'a, AwaitExpression<'a>>) = 12,
    /// See [`BinaryExpression`] for AST node details.
    BinaryExpression(ArenaRow<'a, BinaryExpression<'a>>) = 13,
    /// See [`CallExpression`] for AST node details.
    CallExpression(ArenaRow<'a, CallExpression<'a>>) = 14,
    /// See [`ChainExpression`] for AST node details.
    ChainExpression(ArenaRow<'a, ChainExpression<'a>>) = 15,
    /// See [`Class`] for AST node details.
    ClassExpression(ArenaRow<'a, Class<'a>>) = 16,
    /// See [`ConditionalExpression`] for AST node details.
    ConditionalExpression(ArenaRow<'a, ConditionalExpression<'a>>) = 17,
    /// See [`Function`] for AST node details.
    #[visit(args(flags = ScopeFlags::Function))]
    FunctionExpression(ArenaRow<'a, Function<'a>>) = 18,
    /// See [`ImportExpression`] for AST node details.
    ImportExpression(ArenaRow<'a, ImportExpression<'a>>) = 19,
    /// See [`LogicalExpression`] for AST node details.
    LogicalExpression(ArenaRow<'a, LogicalExpression<'a>>) = 20,
    /// See [`NewExpression`] for AST node details.
    NewExpression(ArenaRow<'a, NewExpression<'a>>) = 21,
    /// See [`ObjectExpression`] for AST node details.
    ObjectExpression(ArenaRow<'a, ObjectExpression<'a>>) = 22,
    /// See [`ParenthesizedExpression`] for AST node details.
    ParenthesizedExpression(ArenaRow<'a, ParenthesizedExpression<'a>>) = 23,
    /// See [`SequenceExpression`] for AST node details.
    SequenceExpression(ArenaRow<'a, SequenceExpression<'a>>) = 24,
    /// See [`TaggedTemplateExpression`] for AST node details.
    TaggedTemplateExpression(ArenaRow<'a, TaggedTemplateExpression<'a>>) = 25,
    /// See [`ThisExpression`] for AST node details.
    ThisExpression(ArenaRow<'a, ThisExpression>) = 26,
    /// See [`UnaryExpression`] for AST node details.
    UnaryExpression(ArenaRow<'a, UnaryExpression<'a>>) = 27,
    /// See [`UpdateExpression`] for AST node details.
    UpdateExpression(ArenaRow<'a, UpdateExpression<'a>>) = 28,
    /// See [`YieldExpression`] for AST node details.
    YieldExpression(ArenaRow<'a, YieldExpression<'a>>) = 29,
    /// See [`PrivateInExpression`] for AST node details.
    PrivateInExpression(ArenaRow<'a, PrivateInExpression<'a>>) = 30,

    /// See [`ImportMeta`] for AST node details.
    ImportMeta(ArenaRow<'a, ImportMeta>) = 31,
    /// See [`NewTarget`] for AST node details.
    NewTarget(ArenaRow<'a, NewTarget>) = 32,

    /// See [`JSXElement`] for AST node details.
    JSXElement(ArenaRow<'a, JSXElement<'a>>) = 33,
    /// See [`JSXFragment`] for AST node details.
    JSXFragment(ArenaRow<'a, JSXFragment<'a>>) = 34,

    /// See [`TSAsExpression`] for AST node details.
    TSAsExpression(ArenaRow<'a, TSAsExpression<'a>>) = 35,
    /// See [`TSSatisfiesExpression`] for AST node details.
    TSSatisfiesExpression(ArenaRow<'a, TSSatisfiesExpression<'a>>) = 36,
    /// See [`TSTypeAssertion`] for AST node details.
    TSTypeAssertion(ArenaRow<'a, TSTypeAssertion<'a>>) = 37,
    /// See [`TSNonNullExpression`] for AST node details.
    TSNonNullExpression(ArenaRow<'a, TSNonNullExpression<'a>>) = 38,
    /// See [`TSInstantiationExpression`] for AST node details.
    TSInstantiationExpression(ArenaRow<'a, TSInstantiationExpression<'a>>) = 39,
    /// See [`V8IntrinsicExpression`] for AST node details.
    V8IntrinsicExpression(ArenaRow<'a, V8IntrinsicExpression<'a>>) = 40,

    // `MemberExpression` variants added here by `#[ast]` macro
    INHERIT(MemberExpression<'a>),
}

/// `foo` in `let foo = 1;`
///
/// Fundamental syntactic structure used for naming variables, functions, and properties.
/// It must start with a Unicode letter (including $ and _) and can be followed by Unicode letters,
/// digits, `$`, or `_`.
#[ast(visit)]
#[derive(Debug, Clone)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    rename = "Identifier",
    add_fields(decorators = TsEmptyArray, optional = TsFalse, typeAnnotation = TsNull),
    field_order(decorators, name, optional, typeAnnotation, span),
)]
pub struct IdentifierName<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub name: Ident<'a>,
}

/// `x` inside `func` in `const x = 0; function func() { console.log(x); }`
///
/// Represents an identifier reference, which is a reference to a variable, function, class, or object.
///
/// See: [13.1 Identifiers](https://tc39.es/ecma262/#sec-identifiers)
#[ast(visit)]
#[derive(Debug, Clone)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    rename = "Identifier",
    add_fields(decorators = TsEmptyArray, optional = TsFalse, typeAnnotation = TsNull),
    field_order(decorators, name, optional, typeAnnotation, span),
)]
pub struct IdentifierReference<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    /// The name of the identifier being referenced.
    pub name: Ident<'a>,
    /// Reference ID
    ///
    /// Identifies what identifier this refers to, and how it is used. This is
    /// set in the bind step of semantic analysis, and will always be [`None`]
    /// immediately after parsing.
    pub reference_id: Cell<Option<ReferenceId>>,
}

/// `x` in `const x = 0;`
///
/// Represents a binding identifier, which is an identifier that is used to declare a variable,
/// function, class, or object.
///
/// See: [13.1 Identifiers](https://tc39.es/ecma262/#sec-identifiers)
///
/// Also see other examples in docs for [`BindingPattern`].
#[ast(visit)]
#[derive(Debug, Clone)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    rename = "Identifier",
    add_fields(decorators = TsEmptyArray, optional = TsFalse, typeAnnotation = TsTypeAnnotationOrNull),
    field_order(decorators, name, optional, typeAnnotation, span),
)]
pub struct BindingIdentifier<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    /// The identifier name being bound.
    pub name: Ident<'a>,
    /// Unique identifier for this binding.
    ///
    /// This gets initialized during [`semantic analysis`] in the bind step. If
    /// you choose to skip semantic analysis, this will always be [`None`].
    ///
    /// [`semantic analysis`]: <https://docs.rs/oxc_semantic/latest/oxc_semantic/struct.SemanticBuilder.html>
    pub symbol_id: Cell<Option<SymbolId>>,
}

/// `loop` in `loop: while (true) { break loop; }`
///
/// Represents a label identifier, which is an identifier that is used to label a statement.
///
/// See: [13.1 Identifiers](https://tc39.es/ecma262/#sec-identifiers)
#[ast(visit)]
#[derive(Debug, Clone)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    rename = "Identifier",
    add_fields(decorators = TsEmptyArray, optional = TsFalse, typeAnnotation = TsNull),
    field_order(decorators, name, optional, typeAnnotation, span),
)]
pub struct LabelIdentifier<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub name: Ident<'a>,
    /// Unique identifier for the label this identifier declares or targets.
    ///
    /// This gets initialized during semantic analysis. A `break` or `continue` label that does
    /// not resolve to an enclosing label is [`None`]. If you choose to skip semantic analysis,
    /// this will always be [`None`].
    pub label_id: Cell<Option<LabelId>>,
}

/// `this` in `return this.prop;`
///
/// Represents a `this` expression, which is a reference to the current object.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct ThisExpression {
    pub node_id: Cell<NodeId>,
    pub span: Span,
}

/// `[1, 2, ...[3, 4], null]` in `const array = [1, 2, ...[3, 4], null];`
///
/// Represents an array literal, which can include elements, spread elements, or null values.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct ArrayExpression<'a> {
    pub node_id: Cell<NodeId>,
    #[content_eq(skip)]
    #[estree(flatten)]
    pub span: ArenaRow<'a, Span>,
    pub elements: Vec<'a, ArrayExpressionElement<'a>>,
}

/// Represents an element in an array literal.
///
/// Inherits variants from [`Expression`]. See [`ast` module docs] for explanation of inheritance.
///
/// [`ast` module docs]: `super`
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut)]
pub enum ArrayExpressionElement<'a> {
    /// `...[3, 4]` in `const array = [1, 2, ...[3, 4], null];`
    SpreadElement(ArenaRow<'a, SpreadElement<'a>>) = 64,
    /// `<empty>` in `const array = [1, , 2];`
    ///
    /// Array hole for sparse arrays.
    /// <https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Trailing_commas#arrays>
    Elision(ArenaRow<'a, Elision>) = 65,

    // `Expression` variants added here by `#[ast]` macro
    INHERIT(Expression<'a>),
}

/// empty slot in `const array = [1, , 2];`
///
/// Array Expression Elision Element
#[ast(visit)]
#[derive(Debug, Clone)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(via = Null)]
pub struct Elision {
    pub node_id: Cell<NodeId>,
    pub span: Span,
}

/// `{ a: 1 }` in `const obj = { a: 1 };`
///
/// Represents an object literal, which can include properties, spread properties,
/// or computed properties.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct ObjectExpression<'a> {
    pub node_id: Cell<NodeId>,
    #[content_eq(skip)]
    #[estree(flatten)]
    pub span: ArenaRow<'a, Span>,
    /// Properties declared in the object
    pub properties: Vec<'a, ObjectPropertyKind<'a>>,
}

/// Represents a property in an object literal.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum ObjectPropertyKind<'a> {
    /// `a: 1` or shorthand `b` in `const obj = { a: 1, b };`
    ObjectProperty(ArenaRow<'a, ObjectProperty<'a>>) = 0,
    /// `a() {}`, `get a() {}` or `set a(v) {}` in `const obj = { a() {} };`
    MethodProperty(ArenaRow<'a, ObjectMethodProperty<'a>>) = 1,
    /// `...{ a: 1 }` in `const obj = { ...{ a: 1 } };`
    SpreadProperty(ArenaRow<'a, SpreadElement<'a>>) = 2,
}

/// `a: 1` or shorthand `b` in `const obj = { a: 1, b };`
///
/// Represents a key-value or shorthand property in an object literal.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    rename = "Property",
    add_fields(kind = Init, method = False, computed = PropertyKeyComputed, optional = TsFalse),
    field_order(kind, key, value, method, shorthand, computed, optional, span),
)]
pub struct ObjectProperty<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub key: PropertyKey<'a>,
    pub value: Expression<'a>,
    pub shorthand: bool,
}

/// `a() {}`, `get a() {}` or `set a(v) {}` in `const obj = { a() {} };`
///
/// Represents a method, getter or setter in an object literal.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    rename = "Property",
    add_fields(
        method = ObjectMethodPropertyMethod,
        shorthand = False,
        computed = PropertyKeyComputed,
        optional = TsFalse,
    ),
    field_order(kind, key, value, method, shorthand, computed, optional, span),
)]
pub struct ObjectMethodProperty<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub kind: ObjectMethodKind,
    pub key: PropertyKey<'a>,
    #[visit(args(flags = ScopeFlags::Function))]
    pub value: ArenaRow<'a, Function<'a>>, // FunctionExpression
}

/// The kind of an [`ObjectMethodProperty`].
#[ast]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[generate_derive(CloneIn, Dummy, ContentEq, ESTree)]
pub enum ObjectMethodKind {
    /// `a() {}` in `const obj = { a() {} };`
    #[estree(rename = "init")]
    Method = 0,
    /// `get a() { return 1; }` in `const obj = { get a() { return 1; } };`
    Get = 1,
    /// `set a(value) { this._a = value; }` in `const obj = { set a(value) { this._a = value; } };`
    Set = 2,
}

/// Property Key
///
/// The own variants are non-computed keys. The inherited [`Expression`] variants are computed
/// keys, so `"a"` in `{ "a": 1 }` is [`PropertyKey::StaticStringLiteral`], while `"a"` in
/// `{ ["a"]: 1 }` is [`PropertyKey::StringLiteral`].
///
/// A [`PropertyKey::StaticNumericLiteral`] can hold positive infinity when the source
/// contains an overflowing numeric literal, such as `2e308`. Transforms that create a numeric
/// key with a negative sign (including `-0`), `NaN`, or either infinity must use a computed key.
///
/// Inherits variants from [`Expression`]. See [`ast` module docs] for explanation of inheritance.
///
/// [`ast` module docs]: `super`
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum PropertyKey<'a> {
    /// `a` in `const obj = { a: 1 }; obj.a;`
    StaticIdentifier(ArenaRow<'a, IdentifierName<'a>>) = 64,
    /// `"a"` in `const obj = { "a": 1 };`
    StaticStringLiteral(ArenaRow<'a, StringLiteral<'a>>) = 65,
    /// `1` in `const obj = { 1: 1 };`
    StaticNumericLiteral(ArenaRow<'a, NumericLiteral<'a>>) = 66,
    /// `1n` in `const obj = { 1n: 1 };`
    StaticBigIntLiteral(ArenaRow<'a, BigIntLiteral<'a>>) = 67,
    /// `#a` in `class C { #a = 1; }; const c = new C(); c.#a;`
    PrivateIdentifier(ArenaRow<'a, PrivateIdentifier<'a>>) = 68,

    // `Expression` variants added here by `#[ast]` macro
    INHERIT(Expression<'a>),
}

/// `` `Hello, ${name}` `` in `` const foo = `Hello, ${name}` ``
///
/// Represents a template literal, which can include quasi elements and expression elements.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct TemplateLiteral<'a> {
    pub node_id: Cell<NodeId>,
    #[content_eq(skip)]
    #[estree(flatten)]
    pub span: ArenaRow<'a, Span>,
    pub quasis: Vec<'a, ArenaRow<'a, TemplateElement<'a>>>,
    pub expressions: Vec<'a, Expression<'a>>,
}

/// `` tag`Hello, ${name}` `` in `` const foo = tag`Hello, ${name}`; ``.
///
/// Or with TS type arguments:
/// ```ts
/// const foo = tag<T>`Hello, ${name}`;
/// ```
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct TaggedTemplateExpression<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub tag: Expression<'a>,
    pub type_arguments: Option<ArenaRow<'a, TSTypeParameterInstantiation<'a>>>,
    pub quasi: TemplateLiteral<'a>,
}

/// `Hello, ` in `` `Hello, ${name}` ``
///
/// Represents a quasi element in a template literal.
#[ast(visit)]
#[derive(Debug, Clone)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(via = TemplateElementConverter)]
pub struct TemplateElement<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub value: TemplateElementValue<'a>,
    pub tail: bool,
}

/// See [template-strings-cooked-vs-raw](https://exploringjs.com/js/book/ch_template-literals.html#template-strings-cooked-vs-raw)
#[ast]
#[derive(Debug, Clone)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn, ContentEq, ESTree)]
#[estree(no_type)]
pub struct TemplateElementValue<'a> {
    /// A raw interpretation where backslashes do not have special meaning.
    /// For example, \t produces two characters – a backslash and a t.
    /// This interpretation of the template strings is stored in property .raw of the first argument (an Array).
    pub raw: Str<'a>,
    /// A cooked interpretation where backslashes have special meaning.
    /// For example, \t produces a tab character.
    /// This interpretation of the template strings is stored as an Array in the first argument.
    /// cooked = None when template literal has invalid escape sequence
    pub cooked: Option<JSStr<'a>>,
}

/// Represents a member access expression, which can include computed member access,
/// static member access, or private field access.
///
/// <https://tc39.es/ecma262/#prod-MemberExpression>
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum MemberExpression<'a> {
    /// `ar[0]` in `const ar = [1, 2]; ar[0];`
    ComputedMemberExpression(ArenaRow<'a, ComputedMemberExpression<'a>>) = 48,
    /// `console.log` in `console.log('Hello, World!');`
    StaticMemberExpression(ArenaRow<'a, StaticMemberExpression<'a>>) = 49,
    /// `c.#a` in `class C { #a = 1; }; const c = new C(); c.#a;`
    PrivateFieldExpression(ArenaRow<'a, PrivateFieldExpression<'a>>) = 50,
}

/// `ar[0]` in `const ar = [1, 2]; ar[0];`
///
/// Represents a computed member access expression, which can include an object and an expression.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(rename = "MemberExpression", add_fields(computed = True))]
pub struct ComputedMemberExpression<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub object: Expression<'a>,
    #[estree(rename = "property")]
    pub expression: Expression<'a>,
    pub optional: bool, // for optional chaining
}

/// `console.log` in `console.log('Hello, World!');`
///
/// Represents a static member access expression, which can include an object and a property.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(rename = "MemberExpression", add_fields(computed = False))]
pub struct StaticMemberExpression<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub object: Expression<'a>,
    pub property: IdentifierName<'a>,
    pub optional: bool, // for optional chaining
}

/// `this.#a` in `class C { #a = 1; getA() { return this.#a; } }`
///
/// Represents a private field access expression, which can include an object and a private identifier.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(rename = "MemberExpression", add_fields(computed = False))]
pub struct PrivateFieldExpression<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub object: Expression<'a>,
    #[estree(rename = "property")]
    pub field: PrivateIdentifier<'a>,
    pub optional: bool, // for optional chaining
}

/// `foo()` in `function foo() { return 1; }; foo();`
///
/// Represents a call expression, which can include a callee and arguments.
///
/// ## Examples
/// ```ts
/// //        ___ callee
/// const x = foo(1, 2)
///
/// //            ^^^^ arguments
/// const y = foo.bar?.(1, 2)
/// //               ^ optional
///
/// const z = foo<number, string>(1, 2)
/// //            ^^^^^^^^^^^^^^ type_arguments
/// ```
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct CallExpression<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub callee: Expression<'a>,
    pub type_arguments: Option<ArenaRow<'a, TSTypeParameterInstantiation<'a>>>,
    pub arguments: Vec<'a, Argument<'a>>,
    pub optional: bool, // for optional chaining
    /// `true` if the call expression is marked with a `/* @__PURE__ */` comment
    #[builder(default)]
    #[estree(skip)]
    pub pure: bool,
}

/// `new C()` in `class C {}; new C();`
///
/// Represents a new expression, which can include a callee and arguments.
///
/// ## Example
/// ```ts
/// //           callee         arguments
/// //              ↓↓↓         ↓↓↓↓
/// const foo = new Foo<number>(1, 2)
/// //                 ↑↑↑↑↑↑↑↑
/// //                 type_arguments
/// ```
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct NewExpression<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub callee: Expression<'a>,
    pub type_arguments: Option<ArenaRow<'a, TSTypeParameterInstantiation<'a>>>,
    pub arguments: Vec<'a, Argument<'a>>,
    #[builder(default)]
    #[estree(skip)]
    /// `true` if the new expression is marked with a `/* @__PURE__ */` comment
    pub pure: bool,
}

/// `import.meta` in `console.log(import.meta);`.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    rename = "MetaProperty",
    ts_alias = "MetaProperty",
    add_ts_def = "
        interface MetaProperty extends Span {
            type: 'MetaProperty';
            meta: IdentifierName;
            property: IdentifierName;
            parent/* IF !LINTER */?/* END IF */: Node;
        }
    ",
    add_fields(meta = ImportMetaMeta, property = ImportMetaProperty),
    field_order(meta, property, span),
)]
pub struct ImportMeta {
    pub node_id: Cell<NodeId>,
    pub span: Span,
}

/// `new.target` in `function F() { return new.target; }`.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    rename = "MetaProperty",
    ts_alias = "MetaProperty",
    add_fields(meta = NewTargetMeta, property = NewTargetProperty),
    field_order(meta, property, span),
)]
pub struct NewTarget {
    pub node_id: Cell<NodeId>,
    pub span: Span,
}

/// `...[1, 2]` in `const arr = [...[1, 2]];`
///
/// Represents a spread element, which can include an argument.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct SpreadElement<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    /// The expression being spread.
    pub argument: Expression<'a>,
}

/// Argument
///
/// Inherits variants from [`Expression`]. See [`ast` module docs] for explanation of inheritance.
///
/// [`ast` module docs]: `super`
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum Argument<'a> {
    /// `...[1, 2]` in `const arr = [...[1, 2]];`
    SpreadElement(ArenaRow<'a, SpreadElement<'a>>) = 64,

    // `Expression` variants added here by `#[ast]` macro
    INHERIT(Expression<'a>),
}

/// `++i` in `let i = 0; ++i;`
///
/// Represents an update expression, which can include an operator and an argument.
/// The following syntaxes are supported: `++a`, `a++`, `--a`, `a--`.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct UpdateExpression<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub operator: UpdateOperator,
    pub prefix: bool,
    pub argument: SimpleAssignmentTarget<'a>,
}

/// `typeof` in `typeof a === "string"`
///
/// Represents a unary expression, which includes an operator and an argument.
/// The following syntaxes are supported: `+a`, `-a`, `~a`, `!a`, `delete a`, `void a`, `typeof a`.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(add_fields(prefix = True))]
pub struct UnaryExpression<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub operator: UnaryOperator,
    pub argument: Expression<'a>,
}

/// `1 + 1` in `const two = 1 + 1;`
///
/// Represents a binary expression, which include a left expression, an operator, and a right expression.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct BinaryExpression<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub left: Expression<'a>,
    pub operator: BinaryOperator,
    pub right: Expression<'a>,
}

/// `#brand in obj` in `class Foo { #brand; static isFoo(obj) { return #brand in obj; } }`.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(rename = "BinaryExpression", add_fields(operator = In), field_order(left, operator, right, span))]
pub struct PrivateInExpression<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub left: PrivateIdentifier<'a>,
    pub right: Expression<'a>,
}

/// `||` in `const foo = bar || 2;`
///
/// Represents a logical expression, which includes a left expression, an operator, and a right expression.
/// The following syntaxes are supported: `||`, `&&` and `??`.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct LogicalExpression<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub left: Expression<'a>,
    pub operator: LogicalOperator,
    pub right: Expression<'a>,
}

/// `bar ? 1 : 2` in `const foo = bar ? 1 : 2;`
///
/// Represents a conditional expression, which includes a test, a consequent, and an alternate.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct ConditionalExpression<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub test: Expression<'a>,
    pub consequent: Expression<'a>,
    pub alternate: Expression<'a>,
}

/// `foo = 1` in `let foo; foo = 1;`
///
/// Represents an assignment expression, which includes an operator, a target, and an expression.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct AssignmentExpression<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub operator: AssignmentOperator,
    pub left: AssignmentTarget<'a>,
    pub right: Expression<'a>,
}

/// Destructuring Assignment
///
/// Inherits variants from [`SimpleAssignmentTarget`] and [`AssignmentTargetPattern`].
/// See [`ast` module docs] for explanation of inheritance.
///
/// [`ast` module docs]: `super`
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum AssignmentTarget<'a> {
    // `SimpleAssignmentTarget` and `AssignmentTargetPattern` variants added here by `#[ast]` macro
    INHERIT(SimpleAssignmentTarget<'a>),
    INHERIT(AssignmentTargetPattern<'a>),
}

/// Simple Assignment Target
///
/// Inherits variants from [`MemberExpression`]. See [`ast` module docs] for explanation of inheritance.
///
/// [`ast` module docs]: `super`
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum SimpleAssignmentTarget<'a> {
    AssignmentTargetIdentifier(ArenaRow<'a, IdentifierReference<'a>>) = 0,
    TSAsExpression(ArenaRow<'a, TSAsExpression<'a>>) = 1,
    TSSatisfiesExpression(ArenaRow<'a, TSSatisfiesExpression<'a>>) = 2,
    TSNonNullExpression(ArenaRow<'a, TSNonNullExpression<'a>>) = 3,
    TSTypeAssertion(ArenaRow<'a, TSTypeAssertion<'a>>) = 4,

    // `MemberExpression` variants added here by `#[ast]` macro
    INHERIT(MemberExpression<'a>),
}

#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum AssignmentTargetPattern<'a> {
    ArrayAssignmentTarget(ArenaRow<'a, ArrayAssignmentTarget<'a>>) = 8,
    ObjectAssignmentTarget(ArenaRow<'a, ObjectAssignmentTarget<'a>>) = 9,
}

/// `[a, b]` in `[a, b] = arr;`
///
/// Represents an array assignment target, which can include elements and a rest element.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    rename = "ArrayPattern",
    add_fields(decorators = TsEmptyArray, optional = TsFalse, typeAnnotation = TsNull),
    field_order(decorators, elements, optional, typeAnnotation, span),
)]
pub struct ArrayAssignmentTarget<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub elements: Vec<'a, ArrayAssignmentTargetElement<'a>>,
    #[estree(append_to = elements)]
    pub rest: Option<ArenaRow<'a, AssignmentTargetRest<'a>>>,
}

/// `{ foo }` in `({ foo } = obj);`
///
/// Represents an object assignment target, which can include properties and a rest element.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    rename = "ObjectPattern",
    add_fields(decorators = TsEmptyArray, optional = TsFalse, typeAnnotation = TsNull),
    field_order(decorators, properties, optional, typeAnnotation, span),
)]
pub struct ObjectAssignmentTarget<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub properties: Vec<'a, AssignmentTargetProperty<'a>>,
    #[estree(append_to = properties)]
    pub rest: Option<ArenaRow<'a, AssignmentTargetRest<'a>>>,
}

/// `rest` in `[foo, ...rest] = arr;` or `({foo, ...rest} = obj);`.
///
/// Represents rest element in an `ArrayAssignmentTarget` or `ObjectAssignmentTarget`.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    rename = "RestElement",
    add_fields(decorators = TsEmptyArray, optional = TsFalse, typeAnnotation = TsNull, value = TsNull),
    field_order(decorators, target, optional, typeAnnotation, value, span),
)]
pub struct AssignmentTargetRest<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    #[estree(rename = "argument")]
    pub target: AssignmentTarget<'a>,
}

/// Represents an element in an [`ArrayAssignmentTarget`].
///
/// Inherits variants from [`AssignmentTargetMaybeDefault`]. See [`ast` module docs] for explanation of inheritance.
///
/// [`ast` module docs]: `super`
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum ArrayAssignmentTargetElement<'a> {
    /// `<empty>` in `[a, , b] = arr;`
    Elision(ArenaRow<'a, Elision>) = 65,

    // `AssignmentTargetMaybeDefault` variants added here by `#[ast]` macro
    INHERIT(AssignmentTargetMaybeDefault<'a>),
}

/// Assignment Target Maybe Default
///
/// Inherits variants from [`AssignmentTarget`]. See [`ast` module docs] for explanation of inheritance.
///
/// [`ast` module docs]: `super`
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum AssignmentTargetMaybeDefault<'a> {
    AssignmentTargetWithDefault(ArenaRow<'a, AssignmentTargetWithDefault<'a>>) = 16,

    // `AssignmentTarget` variants added here by `#[ast]` macro
    INHERIT(AssignmentTarget<'a>),
}

#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    rename = "AssignmentPattern",
    add_fields(decorators = TsEmptyArray, optional = TsFalse, typeAnnotation = TsNull),
    field_order(decorators, binding, init, optional, typeAnnotation, span),
)]
pub struct AssignmentTargetWithDefault<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    #[estree(rename = "left")]
    pub binding: AssignmentTarget<'a>,
    #[estree(rename = "right")]
    pub init: Expression<'a>,
}

#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum AssignmentTargetProperty<'a> {
    AssignmentTargetPropertyIdentifier(ArenaRow<'a, AssignmentTargetPropertyIdentifier<'a>>) = 0,
    AssignmentTargetPropertyProperty(ArenaRow<'a, AssignmentTargetPropertyProperty<'a>>) = 1,
}

/// `foo` in `({ foo } = obj);`
///
/// Represents an assignment target property identifier, which includes a binding,
/// and an optional init expression.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    rename = "Property",
    add_fields(kind = Init, method = False, shorthand = True, computed = False, optional = TsFalse),
    field_order(kind, binding, init, method, shorthand, computed, optional, span),
)]
pub struct AssignmentTargetPropertyIdentifier<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    #[estree(rename = "key")]
    pub binding: IdentifierReference<'a>,
    #[estree(rename = "value", via = AssignmentTargetPropertyIdentifierInit)]
    pub init: Option<Expression<'a>>,
}

/// `foo: bar` in `({ foo: bar } = obj);`
///
/// Represents an assignment target property property, which includes a name and a binding.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    rename = "Property",
    add_fields(
        kind = Init,
        method = False,
        shorthand = False,
        computed = AssignmentTargetPropertyPropertyComputed,
        optional = TsFalse,
    ),
    field_order(kind, name, binding, method, shorthand, computed, optional, span),
)]
pub struct AssignmentTargetPropertyProperty<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    /// The property key
    /// ```ignore
    /// ({ prop: renamed } = obj)
    ///    ^^^^
    /// ```
    #[estree(rename = "key")]
    pub name: PropertyKey<'a>,
    /// The binding part of the property
    /// ```ignore
    /// ({ prop: renamed } = obj)
    ///          ^^^^^^^
    /// ```
    #[estree(rename = "value")]
    pub binding: AssignmentTargetMaybeDefault<'a>,
}

/// `a++, b++` in `let a = 1, b = 2; let result = (a++, b++);`
///
/// Represents a sequence expression.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct SequenceExpression<'a> {
    pub node_id: Cell<NodeId>,
    #[content_eq(skip)]
    #[estree(flatten)]
    pub span: ArenaRow<'a, Span>,
    pub expressions: Vec<'a, Expression<'a>>,
}

/// `super` in `class C extends B { constructor() { super(); } }`
///
/// Represents a super expression.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct Super {
    pub node_id: Cell<NodeId>,
    pub span: Span,
}

/// `await` in `await foo();`
///
/// Represents an await expression, which can include an argument.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct AwaitExpression<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub argument: Expression<'a>,
}

/// `foo?.bar` in `foo?.bar;`
///
/// Represents a chain expression, which can include an expression.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct ChainExpression<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub expression: ChainElement<'a>,
}

/// Chain Element
///
/// Inherits variants from [`MemberExpression`]. See [`ast` module docs] for explanation of inheritance.
///
/// [`ast` module docs]: `super`
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum ChainElement<'a> {
    CallExpression(ArenaRow<'a, CallExpression<'a>>) = 0,
    /// `foo?.baz!` or `foo?.[bar]!`
    TSNonNullExpression(ArenaRow<'a, TSNonNullExpression<'a>>) = 1,

    // `MemberExpression` variants added here by `#[ast]` macro
    INHERIT(MemberExpression<'a>),
}

/// `(a + b)` in `const res = (a + b) / c;`
///
/// Represents a parenthesized expression, which can include an expression.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(via = ParenthesizedExpressionConverter)]
pub struct ParenthesizedExpression<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub expression: Expression<'a>,
}

/// Statement
///
/// Inherits variants from [`Declaration`] and [`ModuleDeclaration`].
/// See [`ast` module docs] for explanation of inheritance.
///
/// [`ast` module docs]: `super`
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum Statement<'a> {
    // Statements
    BlockStatement(ArenaRow<'a, BlockStatement<'a>>) = 0,
    BreakStatement(ArenaRow<'a, BreakStatement<'a>>) = 1,
    ContinueStatement(ArenaRow<'a, ContinueStatement<'a>>) = 2,
    DebuggerStatement(ArenaRow<'a, DebuggerStatement>) = 3,
    DoWhileStatement(ArenaRow<'a, DoWhileStatement<'a>>) = 4,
    EmptyStatement(ArenaRow<'a, EmptyStatement>) = 5,
    ExpressionStatement(ArenaRow<'a, ExpressionStatement<'a>>) = 6,
    ForInStatement(ArenaRow<'a, ForInStatement<'a>>) = 7,
    ForOfStatement(ArenaRow<'a, ForOfStatement<'a>>) = 8,
    ForStatement(ArenaRow<'a, ForStatement<'a>>) = 9,
    IfStatement(ArenaRow<'a, IfStatement<'a>>) = 10,
    LabeledStatement(ArenaRow<'a, LabeledStatement<'a>>) = 11,
    ReturnStatement(ArenaRow<'a, ReturnStatement<'a>>) = 12,
    SwitchStatement(ArenaRow<'a, SwitchStatement<'a>>) = 13,
    ThrowStatement(ArenaRow<'a, ThrowStatement<'a>>) = 14,
    TryStatement(ArenaRow<'a, TryStatement<'a>>) = 15,
    WhileStatement(ArenaRow<'a, WhileStatement<'a>>) = 16,
    WithStatement(ArenaRow<'a, WithStatement<'a>>) = 17,

    // `Declaration` and `ModuleDeclaration` variants added here by `#[ast]` macro
    INHERIT(Declaration<'a>),
    INHERIT(ModuleDeclaration<'a>),
}

/// `"use strict";` in `"use strict";`
///
/// Represents a directive statement, which can include a string literal.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(rename = "ExpressionStatement")]
pub struct Directive<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    /// Directive with any escapes unescaped
    pub expression: StringLiteral<'a>,
    /// Raw content of directive as it appears in source, any escapes left as is
    pub directive: Str<'a>,
}

/// `#! /usr/bin/env node` in `#! /usr/bin/env node`
///
/// Represents a hashbang directive, which can include a value.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct Hashbang<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub value: Str<'a>,
}

/// `{ let foo = 1; }` in `if(true) { let foo = 1; }`
///
/// Represents a block statement, which can include a body.
#[ast(visit)]
#[scope]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct BlockStatement<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub body: Vec<'a, Statement<'a>>,
    pub scope_id: Cell<Option<ScopeId>>,
}

/// Declarations and the Variable Statement
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum Declaration<'a> {
    VariableDeclaration(ArenaRow<'a, VariableDeclaration<'a>>) = 32,
    #[visit(args(flags = ScopeFlags::Function))]
    FunctionDeclaration(ArenaRow<'a, Function<'a>>) = 33,
    ClassDeclaration(ArenaRow<'a, Class<'a>>) = 34,

    TSTypeAliasDeclaration(ArenaRow<'a, TSTypeAliasDeclaration<'a>>) = 35,
    TSInterfaceDeclaration(ArenaRow<'a, TSInterfaceDeclaration<'a>>) = 36,
    TSEnumDeclaration(ArenaRow<'a, TSEnumDeclaration<'a>>) = 37,
    TSExternalModuleDeclaration(ArenaRow<'a, TSExternalModuleDeclaration<'a>>) = 38,
    TSNamespaceDeclaration(ArenaRow<'a, TSNamespaceDeclaration<'a>>) = 39,
    TSGlobalDeclaration(ArenaRow<'a, TSGlobalDeclaration<'a>>) = 40,
    TSImportEqualsDeclaration(ArenaRow<'a, TSImportEqualsDeclaration<'a>>) = 41,
}

/// `let a;` in `let a; a = 1;`
///
/// Represents a variable declaration, which can include a kind, declarations, and modifiers.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct VariableDeclaration<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub kind: VariableDeclarationKind,
    pub declarations: Vec<'a, VariableDeclarator<'a>>,
    #[ts]
    pub declare: bool,
}

#[ast]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[generate_derive(CloneIn, Dummy, ContentEq, ESTree)]
pub enum VariableDeclarationKind {
    Var = 0,
    Let = 1,
    Const = 2,
    Using = 3,
    #[estree(rename = "await using")]
    AwaitUsing = 4,
}

/// A single variable declaration in a list of [variable declarations](VariableDeclaration).
///
/// ## Examples
/// ```ts
/// // declarators may or may not have initializers
/// let foo, b = 1;
/// //  ^^^ id   ^ init
/// ```
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct VariableDeclarator<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    #[estree(via = VariableDeclaratorId)]
    pub id: BindingPattern<'a>,
    #[estree(skip)]
    pub type_annotation: Option<ArenaRow<'a, TSTypeAnnotation<'a>>>,
    pub init: Option<Expression<'a>>,
    #[ts]
    pub definite: bool,
}

/// Empty Statement
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct EmptyStatement {
    pub node_id: Cell<NodeId>,
    pub span: Span,
}

/// Expression Statement
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(add_fields(directive = ExpressionStatementDirective))] // Only in TS AST
pub struct ExpressionStatement<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub expression: Expression<'a>,
}

/// If Statement
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct IfStatement<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub test: Expression<'a>,
    pub consequent: Statement<'a>,
    pub alternate: Option<Statement<'a>>,
}

/// Do-While Statement
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct DoWhileStatement<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub body: Statement<'a>,
    pub test: Expression<'a>,
}

/// While Statement
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct WhileStatement<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub test: Expression<'a>,
    pub body: Statement<'a>,
}

/// For Statement
#[ast(visit)]
#[scope]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct ForStatement<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub init: Option<ForStatementInit<'a>>,
    pub test: Option<Expression<'a>>,
    pub update: Option<Expression<'a>>,
    pub body: Statement<'a>,
    pub scope_id: Cell<Option<ScopeId>>,
}

/// For Statement Init
///
/// Inherits variants from [`Expression`]. See [`ast` module docs] for explanation of inheritance.
///
/// [`ast` module docs]: `super`
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum ForStatementInit<'a> {
    VariableDeclaration(ArenaRow<'a, VariableDeclaration<'a>>) = 64,

    // `Expression` variants added here by `#[ast]` macro
    INHERIT(Expression<'a>),
}

/// For-In Statement
#[ast(visit)]
#[scope]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct ForInStatement<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub left: ForStatementLeft<'a>,
    pub right: Expression<'a>,
    pub body: Statement<'a>,
    pub scope_id: Cell<Option<ScopeId>>,
}

/// For Statement Left
///
/// Inherits variants from [`AssignmentTarget`]. See [`ast` module docs] for explanation of inheritance.
///
/// [`ast` module docs]: `super`
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum ForStatementLeft<'a> {
    VariableDeclaration(ArenaRow<'a, VariableDeclaration<'a>>) = 16,

    // `AssignmentTarget` variants added here by `#[ast]` macro
    INHERIT(AssignmentTarget<'a>),
}

/// For-Of Statement
#[ast(visit)]
#[scope]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct ForOfStatement<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub r#await: bool,
    pub left: ForStatementLeft<'a>,
    pub right: Expression<'a>,
    pub body: Statement<'a>,
    pub scope_id: Cell<Option<ScopeId>>,
}

/// Continue Statement
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct ContinueStatement<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub label: Option<LabelIdentifier<'a>>,
}

/// Break Statement
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct BreakStatement<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub label: Option<LabelIdentifier<'a>>,
}

/// Return Statement
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct ReturnStatement<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub argument: Option<Expression<'a>>,
}

/// With Statement
#[ast(visit)]
#[scope(flags = ScopeFlags::With)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct WithStatement<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub object: Expression<'a>,
    #[scope(enter_before)]
    pub body: Statement<'a>,
    pub scope_id: Cell<Option<ScopeId>>,
}

/// Switch Statement
#[ast(visit)]
#[scope]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct SwitchStatement<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub discriminant: Expression<'a>,
    #[scope(enter_before)]
    pub cases: Vec<'a, ArenaRow<'a, SwitchCase<'a>>>,
    pub scope_id: Cell<Option<ScopeId>>,
}

#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct SwitchCase<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub test: Option<Expression<'a>>,
    pub consequent: Vec<'a, Statement<'a>>,
}

/// Labelled Statement
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct LabeledStatement<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub label: LabelIdentifier<'a>,
    pub body: Statement<'a>,
}

/// Throw Statement
///
/// # Example
/// ```ts
/// throw new Error('something went wrong!');
/// //    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ argument
/// ```
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct ThrowStatement<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    /// The expression being thrown, e.g. `err` in `throw err;`
    pub argument: Expression<'a>,
}

/// Try Statement
///
/// # Example
/// ```ts
/// var x;
/// let didRun = false;
///
/// try {                 // block
///     x = 1;
/// } catch (e) {         // handler
///     console.error(e);
/// } finally {           // finalizer
///     didRun = true;
/// }
/// ```
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct TryStatement<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    /// Statements in the `try` block
    pub block: ArenaRow<'a, BlockStatement<'a>>,
    /// The `catch` clause, including the parameter and the block statement
    pub handler: Option<ArenaRow<'a, CatchClause<'a>>>,
    /// The `finally` clause
    pub finalizer: Option<ArenaRow<'a, BlockStatement<'a>>>,
}

/// Catch Clause in a [`try/catch` statement](TryStatement).
///
/// This node creates a new scope inside its `body`.
///
/// # Example
/// ```ts
/// try {
///   throw new Error('foo');
/// } catch (e) {             // `param` is `e`
///   console.error(e);       // `body`
/// }
/// ```
#[ast(visit)]
#[scope(flags = ScopeFlags::CatchClause)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct CatchClause<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    /// The caught error parameter, e.g. `e` in `catch (e) {}`
    pub param: Option<CatchParameter<'a>>,
    /// The statements run when an error is caught
    pub body: ArenaRow<'a, BlockStatement<'a>>,
    pub scope_id: Cell<Option<ScopeId>>,
}

/// A caught error parameter in a [catch clause](CatchClause).
///
/// # Examples
///
/// ```ts
/// try {} catch (err) {}
/// //            ^^^ pattern
/// ```
///
/// ```ts
/// try {} catch ({ err }) {}
/// //            ^^^^^^^  pattern
/// ```
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(no_type, via = CatchParameterConverter)]
pub struct CatchParameter<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    /// The bound error
    #[estree(flatten)]
    pub pattern: BindingPattern<'a>,
    #[estree(skip)]
    pub type_annotation: Option<ArenaRow<'a, TSTypeAnnotation<'a>>>,
}

/// Debugger Statement
///
/// # Example
/// ```ts
/// let x = 1;
/// debugger; // <--
/// ```
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct DebuggerStatement {
    pub node_id: Cell<NodeId>,
    pub span: Span,
}

#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum BindingPattern<'a> {
    /// `x` in `const x = 1;`.
    ///
    /// Also e.g. `x` in:
    /// - `const [x] = arr;`
    /// - `const { a: x } = obj;`
    /// - `const [ ...x ] = arr;`
    /// - `const [x = 1] = arr;`
    /// - `function f(x) {}`
    /// - `try {} catch (x) {}`
    BindingIdentifier(ArenaRow<'a, BindingIdentifier<'a>>) = 0,
    /// `{x}` in `const {x} = 1;`.
    ///
    /// Also e.g. `{x}` in:
    /// - `const [{x}] = arr;`
    /// - `const { a: {x} } = obj;`
    /// - `const [{x} = obj] = arr;`
    /// - `const [ ...{x} ] = arr;`
    /// - `function f({x}) {}`
    /// - `try {} catch ({x}) {}`
    ObjectPattern(ArenaRow<'a, ObjectPattern<'a>>) = 1,
    /// `[x]` in `const [x] = 1;`
    ///
    /// Also e.g. `[x]` in:
    /// - `const { a: [x] } = obj;`
    /// - `const { a: [x] = arr } = obj;`
    /// - `const [[x]] = obj;`
    /// - `const [ ...[x] ] = arr;`
    /// - `function f([x]) {}`
    /// - `try {} catch ([x]) {}`
    ArrayPattern(ArenaRow<'a, ArrayPattern<'a>>) = 2,
    /// `x = 1` in `const {x = 1} = obj;`.
    ///
    /// Also e.g. `x = 1` in:
    /// - `const [x = 1] = arr;`
    /// - `const { a: x = 1 } = obj;`
    ///
    /// Also e.g. `{x} = obj` in:
    /// - `const [{x} = obj] = arr;`
    /// - `const { a: {x} = obj2 } = obj;`
    ///
    /// Invalid in:
    /// - [`FormalParameter`] - uses [`FormalParameter::initializer`] instead.
    /// - [`CatchParameter`] - e.g. `try {} catch (e = 1) {}` is a syntax error.
    /// - [`BindingRestElement`] - e.g. `const [...x = 1] = arr;` is a syntax error.
    AssignmentPattern(ArenaRow<'a, AssignmentPattern<'a>>) = 3,
}

/// `x = 1` in `const {x = 1} = obj;`.
///
/// See other examples in docs for [`BindingPattern`].
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    add_fields(decorators = TsEmptyArray, optional = TsFalse, typeAnnotation = TsNull),
    field_order(decorators, left, right, optional, typeAnnotation, span),
)]
pub struct AssignmentPattern<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub left: BindingPattern<'a>,
    pub right: Expression<'a>,
}

/// `{x}` in `const {x} = obj;`.
///
/// See other examples in docs for [`BindingPattern`].
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    add_fields(decorators = TsEmptyArray, optional = TsFalse, typeAnnotation = TsTypeAnnotationOrNull),
    field_order(decorators, properties, optional, typeAnnotation, span),
)]
pub struct ObjectPattern<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub properties: Vec<'a, BindingProperty<'a>>,
    #[estree(append_to = properties)]
    pub rest: Option<ArenaRow<'a, BindingRestElement<'a>>>,
}

#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    rename = "Property",
    add_fields(kind = Init, method = False, computed = PropertyKeyComputed, optional = TsFalse),
    field_order(kind, key, value, method, shorthand, computed, optional, span),
)]
pub struct BindingProperty<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub key: PropertyKey<'a>,
    pub value: BindingPattern<'a>,
    pub shorthand: bool,
}

/// `[x]` in `const [x] = arr;`.
///
/// See other examples in docs for [`BindingPattern`].
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    add_fields(decorators = TsEmptyArray, optional = TsFalse, typeAnnotation = TsTypeAnnotationOrNull),
    field_order(decorators, elements, optional, typeAnnotation, span),
)]
pub struct ArrayPattern<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub elements: Vec<'a, ArrayPatternElement<'a>>,
    #[estree(append_to = elements)]
    pub rest: Option<ArenaRow<'a, BindingRestElement<'a>>>,
}

/// Represents an element in an [`ArrayPattern`].
///
/// Inherits variants from [`BindingPattern`]. See [`ast` module docs] for explanation of inheritance.
///
/// [`ast` module docs]: `super`
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum ArrayPatternElement<'a> {
    /// `<empty>` in `const [a, , b] = arr;`
    Elision(ArenaRow<'a, Elision>) = 65,

    // `BindingPattern` variants added here by `#[ast]` macro
    INHERIT(BindingPattern<'a>),
}

/// A `...rest` binding in an [array](ArrayPattern) or [object](ObjectPattern) destructure.
///
/// ## Examples
/// ```ts
/// const [a, ...rest] = [1, 2, 3];
/// //           ^^^^  argument
/// const { x, y, ...others} = foo.bar();
/// //               ^^^^^^  argument
/// ```
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    rename = "RestElement",
    add_fields(decorators = TsEmptyArray, optional = TsFalse, typeAnnotation = TsTypeAnnotationOrNull, value = TsNull),
    field_order(decorators, argument, optional, typeAnnotation, value, span),
)]
pub struct BindingRestElement<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub argument: BindingPattern<'a>,
}

/// Function Statement or Expression
///
/// Includes generator functions and function-valued class properties.
/// Arrow functions are represented by [`ArrowFunctionExpression`].
///
/// # Examples
/// ```ts
/// //    id ___             ____ return_type
/// function foo(a: number): void {
/// //           ^^^^^^^^^ params
///     console.log(a);
/// }
/// ```
///
/// ```ts
/// // `async` and `generator` are true
/// async function* foo() {
///     yield 1;
/// }
/// ```
///
/// ```js
/// // function.id is None
/// // use function.r#type to check if a node is a function expression.
/// const foo = function() { }
/// ```
///
/// ```ts
/// // Function overloads will not have a body
/// function add(a: number, b: number): number; // <-- No body
/// function add(a: string, b: string): string; // <-- No body
/// function add(a: any, b: any): any {         // <-- Body is between `{}`, inclusive.
///    return a + b;
/// }
/// ```
#[ast(visit)]
#[visit(args(flags = ScopeFlags))]
#[scope(
    // `flags` passed in to visitor via parameter defined by `#[visit(args(flags = ...))]` on parents
    flags = flags,
    strict_if = self.has_use_strict_directive(),
)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
// https://github.com/estree/estree/blob/master/es5.md#patterns
// https://github.com/DefinitelyTyped/DefinitelyTyped/blob/cd61c555bfc93e985b313263a42ed78074570d08/types/estree/index.d.ts#L411
#[estree(
    add_ts_def = "type ParamPattern = FormalParameter | TSParameterProperty | FormalParameterRest",
    add_fields(expression = False),
)]
pub struct Function<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub r#type: FunctionType,
    /// The function identifier. [`None`] for anonymous function expressions.
    pub id: Option<BindingIdentifier<'a>>,
    /// Is this a generator function?
    ///
    /// ```ts
    /// function* foo() { } // <- generator: true
    /// function bar() { }  // <- generator: false
    /// ```
    pub generator: bool,
    pub r#async: bool,
    #[ts]
    pub declare: bool,
    pub type_parameters: Option<ArenaRow<'a, TSTypeParameterDeclaration<'a>>>,
    /// Declaring `this` in a Function <https://www.typescriptlang.org/docs/handbook/2/functions.html#declaring-this-in-a-function>
    ///
    /// The JavaScript specification states that you cannot have a parameter called `this`,
    /// and so TypeScript uses that syntax space to let you declare the type for `this` in the function body.
    ///
    /// ```ts
    /// interface DB {
    ///     filterUsers(filter: (this: User) => boolean): User[];
    ///     //                   ^^^^
    /// }
    ///
    /// const db = getDB();
    /// const admins = db.filterUsers(function (this: User) {
    ///     return this.admin;
    /// });
    /// ```
    #[estree(skip)]
    pub this_param: Option<ArenaRow<'a, TSThisParameter<'a>>>,
    /// Function parameters.
    ///
    /// Does not include `this` parameters used by some TypeScript functions.
    #[estree(via = FunctionParams)]
    pub params: ArenaRow<'a, FormalParameters<'a>>,
    /// The TypeScript return type annotation.
    pub return_type: Option<ArenaRow<'a, TSTypeAnnotation<'a>>>,
    /// The function body.
    ///
    /// [`None`] for function declarations, e.g.
    /// ```ts
    /// // TypeScript function declarations have no body
    /// declare function foo(a: number): number;
    ///
    /// function bar(a: number): number; // <- overloads have no body
    /// function bar(a: number): number {
    ///     return a;
    /// }
    /// ```
    pub body: Option<ArenaRow<'a, FunctionBody<'a>>>,
    pub scope_id: Cell<Option<ScopeId>>,
    /// `true` if the function is marked with a `/*#__NO_SIDE_EFFECTS__*/` comment
    #[builder(default)]
    #[estree(skip)]
    pub pure: bool,
    #[builder(default)]
    #[estree(skip)]
    /// `true` if the function should be marked as "Possibly-Invoked Function Expression" (PIFE).
    ///
    /// This only affects FunctionExpressions.
    ///
    /// References:
    /// - v8 blog post about PIFEs: <https://v8.dev/blog/preparser#pife>
    /// - related PR: <https://github.com/oxc-project/oxc/pull/12353>
    pub pife: bool,
}

#[ast]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[generate_derive(CloneIn, Dummy, ContentEq, ESTree)]
#[estree(no_rename_variants)]
pub enum FunctionType {
    FunctionDeclaration = 0,
    FunctionExpression = 1,
    TSDeclareFunction = 2,
    /// <https://github.com/typescript-eslint/typescript-eslint/pull/1289>
    TSEmptyBodyFunctionExpression = 3,
}

/// <https://tc39.es/ecma262/#prod-FormalParameters>
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    via = FormalParametersConverter,
    add_ts_def = "
        interface FormalParameterRest extends Span {
            type: 'RestElement';
            argument: BindingPattern;
            decorators?: Array<Decorator>;
            optional?: boolean;
            typeAnnotation?: TSTypeAnnotation | null;
            value?: null;
            parent/* IF !LINTER */?/* END IF */: Node;
        }
    "
)]
pub struct FormalParameters<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub kind: FormalParameterKind,
    #[estree(ts_type = "Array<FormalParameter | TSParameterProperty | FormalParameterRest>")]
    pub items: Vec<'a, FormalParameter<'a>>,
    #[estree(skip)]
    pub rest: Option<ArenaRow<'a, FormalParameterRest<'a>>>,
}

#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
// Pluralize as `FormalParameterList` to avoid naming clash with `FormalParameters`.
#[plural(FormalParameterList)]
#[estree(
    no_type,
    via = FormalParameterConverter,
    add_ts_def = "
        type FormalParameter =
            & ({
                decorators?: Array<Decorator>;
            })
            & BindingPattern;

        export interface TSParameterProperty extends Span {
            type: 'TSParameterProperty';
            accessibility: TSAccessibility | null;
            decorators: Array<Decorator>;
            override: boolean;
            parameter: FormalParameter;
            readonly: boolean;
            static: boolean;
            parent/* IF !LINTER */?/* END IF */: Node;
        }
    "
)]
pub struct FormalParameter<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    #[ts]
    pub decorators: Vec<'a, Decorator<'a>>,
    #[estree(flatten)]
    pub pattern: BindingPattern<'a>,
    pub type_annotation: Option<ArenaRow<'a, TSTypeAnnotation<'a>>>,
    pub initializer: Option<ArenaRow<'a, Expression<'a>>>,
    #[ts]
    pub optional: bool,
    #[estree(skip)]
    pub accessibility: Option<TSAccessibility>,
    #[ts]
    #[estree(skip)]
    pub readonly: bool,
    #[ts]
    #[estree(skip)]
    pub r#override: bool,
}

#[ast]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[generate_derive(CloneIn, Dummy, ContentEq, ESTree)]
#[estree(no_rename_variants, no_ts_def)]
pub enum FormalParameterKind {
    /// <https://tc39.es/ecma262/#prod-FormalParameters>
    FormalParameter = 0,
    /// <https://tc39.es/ecma262/#prod-UniqueFormalParameters>
    UniqueFormalParameters = 1,
    /// <https://tc39.es/ecma262/#prod-ArrowFormalParameters>
    ArrowFormalParameters = 2,
    /// Part of TypeScript type signatures
    Signature = 3,
}

/// Rest parameter in a function's formal parameters.
///
/// Wrapper around [`BindingRestElement`] with optional type annotation for TypeScript.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct FormalParameterRest<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub decorators: Vec<'a, Decorator<'a>>,
    pub rest: BindingRestElement<'a>,
    pub type_annotation: Option<ArenaRow<'a, TSTypeAnnotation<'a>>>,
}

/// <https://tc39.es/ecma262/#prod-FunctionBody>
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(rename = "BlockStatement")]
pub struct FunctionBody<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    #[estree(prepend_to = statements)]
    pub directives: Vec<'a, Directive<'a>>,
    #[estree(rename = "body")]
    pub statements: Vec<'a, Statement<'a>>,
}

/// The body of an [`ArrowFunctionExpression`].
///
/// Arrow functions have either a concise expression body (`() => expression`) or a block body
/// (`() => { statements }`).
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
#[estree(no_ts_def)]
pub enum ArrowFunctionBody<'a> {
    FunctionBody(ArenaRow<'a, FunctionBody<'a>>) = 64,

    // `Expression` variants added here by `#[ast]` macro
    INHERIT(Expression<'a>),
}

/// Arrow Function Definitions
#[ast(visit)]
#[scope(
    flags = ScopeFlags::Function | ScopeFlags::Arrow,
    strict_if = self.has_use_strict_directive(),
)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    add_fields(expression = ArrowFunctionExpressionExpression, id = Null, generator = False),
    field_order(expression, r#async, type_parameters, params, return_type, body, id, generator, span),
)]
pub struct ArrowFunctionExpression<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub r#async: bool,
    pub type_parameters: Option<ArenaRow<'a, TSTypeParameterDeclaration<'a>>>,
    pub params: ArenaRow<'a, FormalParameters<'a>>,
    pub return_type: Option<ArenaRow<'a, TSTypeAnnotation<'a>>>,
    // ESTree: https://github.com/estree/estree/blob/master/es2015.md#arrowfunctionexpression
    #[estree(ts_type = "FunctionBody | Expression")]
    pub body: ArrowFunctionBody<'a>,
    pub scope_id: Cell<Option<ScopeId>>,
    /// `true` if the function is marked with a `/*#__NO_SIDE_EFFECTS__*/` comment
    #[builder(default)]
    #[estree(skip)]
    pub pure: bool,
    #[builder(default)]
    #[estree(skip)]
    /// `true` if the function should be marked as "Possibly-Invoked Function Expression" (PIFE).
    ///
    /// References:
    /// - v8 blog post about PIFEs: <https://v8.dev/blog/preparser#pife>
    /// - introduced PR: <https://github.com/oxc-project/oxc/pull/12353>
    pub pife: bool,
}

/// Generator Function Definitions
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct YieldExpression<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub delegate: bool,
    pub argument: Option<Expression<'a>>,
}

/// Class Definitions
#[ast(visit)]
#[scope(flags = ScopeFlags::StrictMode)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    add_fields(superClass = ClassSuperClass, superTypeArguments = ClassSuperTypeArguments),
    field_order(
        r#type,
        decorators,
        id,
        type_parameters,
        superClass,
        superTypeArguments,
        implements,
        body,
        r#abstract,
        declare,
        span,
    ),
)]
pub struct Class<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub r#type: ClassType,
    /// Decorators applied to the class.
    ///
    /// Decorators are currently a stage 3 proposal. Oxc handles both TC39 and
    /// legacy TypeScript decorators.
    ///
    /// ## Example
    /// ```ts
    /// @Bar() // <-- Decorator
    /// class Foo {}
    /// ```
    pub decorators: Vec<'a, Decorator<'a>>,
    /// Class identifier, AKA the name
    pub id: Option<BindingIdentifier<'a>>,
    #[scope(enter_before)]
    pub type_parameters: Option<ArenaRow<'a, TSTypeParameterDeclaration<'a>>>,
    /// The class heritage.
    ///
    /// ## Example
    /// ```ts
    /// class Foo<T> extends Bar<T> {}
    /// //           ^^^^^^^^^^^^^^
    /// ```
    #[estree(skip)]
    pub heritage: Option<ClassHeritage<'a>>,
    /// Interface implementation clause for TypeScript classes.
    ///
    /// ## Example
    /// ```ts
    /// interface Bar {}
    /// class Foo implements Bar {}
    /// //                   ^^^
    /// ```
    pub implements: Vec<'a, ArenaRow<'a, TSClassImplements<'a>>>,
    pub body: ArenaRow<'a, ClassBody<'a>>,
    /// Whether the class is abstract
    ///
    /// ## Example
    /// ```ts
    /// class Foo {}          // false
    /// abstract class Bar {} // true
    /// ```
    #[ts]
    pub r#abstract: bool,
    /// Whether the class was `declare`ed
    ///
    /// ## Example
    /// ```ts
    /// declare class Foo {}
    /// ```
    #[ts]
    pub declare: bool,
    /// Id of the scope created by the [`Class`], including type parameters and
    /// statements within the [`ClassBody`].
    pub scope_id: Cell<Option<ScopeId>>,
}

/// The expression and optional type arguments in a class heritage clause.
///
/// ```ts
/// class Foo extends Bar<Baz> {}
/// //                ^^^ ^^^^^
/// //                |   |
/// //                |   +-- type_arguments
/// //                +------ expression
/// ```
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn, ContentEq, ESTree)]
#[estree(skip, no_type, no_ts_def)]
pub struct ClassHeritage<'a> {
    /// Superclass expression. This will usually be an [`IdentifierReference`].
    pub expression: Expression<'a>,
    /// Type arguments passed to the superclass.
    pub type_arguments: Option<ArenaRow<'a, TSTypeParameterInstantiation<'a>>>,
}

#[ast]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[generate_derive(CloneIn, Dummy, ContentEq, ESTree)]
#[estree(no_rename_variants)]
pub enum ClassType {
    /// Class declaration statement
    /// ```ts
    /// class Foo { }
    /// ```
    ClassDeclaration = 0,
    /// Class expression
    ///
    /// ```ts
    /// const Foo = class {}
    /// ```
    ClassExpression = 1,
}

#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct ClassBody<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub body: Vec<'a, ClassElement<'a>>,
}

/// Class Body Element
///
/// ## Example
/// ```ts
/// class Foo {
///   [prop: string]: string // ClassElement::TSIndexSignature
///
///   public x: number // ClassElement::PropertyDefinition
///
///   accessor z() { return 5 } // ClassElement::AccessorProperty
///
///   // These are all ClassElement::MethodDefinitions
///   get y() { return 5 }
///   set y(value) { }
///   static foo() {}
///   bar() {}
/// }
/// ```
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum ClassElement<'a> {
    StaticBlock(ArenaRow<'a, StaticBlock<'a>>) = 0,
    /// Class Methods
    ///
    /// Includes static and non-static methods, constructors, getters, and setters.
    MethodDefinition(ArenaRow<'a, MethodDefinition<'a>>) = 1,
    PropertyDefinition(ArenaRow<'a, PropertyDefinition<'a>>) = 2,
    AccessorProperty(ArenaRow<'a, AccessorProperty<'a>>) = 3,
    /// Index Signature
    ///
    /// ## Example
    /// ```ts
    /// class Foo {
    ///   [keys: string]: string
    /// }
    /// ```
    TSIndexSignature(ArenaRow<'a, TSIndexSignature<'a>>) = 4,
}

#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    add_fields(computed = PropertyKeyComputed),
    field_order(
        r#type, decorators, key, value, kind, computed, r#static, r#override, optional,
        accessibility, span,
    ),
)]
pub struct MethodDefinition<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    /// Method definition type
    ///
    /// This will always be true when an `abstract` modifier is used on the method.
    pub r#type: MethodDefinitionType,
    pub decorators: Vec<'a, Decorator<'a>>,
    pub key: PropertyKey<'a>,
    #[visit(args(flags = self.kind.scope_flags()))]
    pub value: ArenaRow<'a, Function<'a>>, // FunctionExpression
    pub kind: MethodDefinitionKind,
    pub r#static: bool,
    #[ts]
    pub r#override: bool,
    #[ts]
    pub optional: bool,
    pub accessibility: Option<TSAccessibility>,
}

#[ast]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[generate_derive(CloneIn, Dummy, ContentEq, ESTree)]
#[estree(no_rename_variants)]
pub enum MethodDefinitionType {
    MethodDefinition = 0,
    TSAbstractMethodDefinition = 1,
}

#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    add_fields(computed = PropertyKeyComputed),
    field_order(
        r#type, decorators, key, type_annotation, value, computed, r#static, declare, r#override,
        optional, definite, readonly, accessibility, span,
    ),
)]
pub struct PropertyDefinition<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub r#type: PropertyDefinitionType,
    /// Decorators applied to the property.
    ///
    /// See [`Decorator`] for more information.
    pub decorators: Vec<'a, Decorator<'a>>,
    /// The expression used to declare the property.
    pub key: PropertyKey<'a>,
    /// Type annotation on the property.
    ///
    /// e.g. `class Foo { x: number; }`
    ///
    /// Will only ever be [`Some`] for TypeScript files.
    pub type_annotation: Option<ArenaRow<'a, TSTypeAnnotation<'a>>>,
    /// Initialized value in the declaration.
    ///
    /// ## Example
    /// ```ts
    /// class Foo {
    ///   x = 5;     // Some(NumericLiteral)
    ///   y;         // None
    ///   z: string; // None
    ///
    ///   constructor() {
    ///     this.z = "hello";
    ///   }
    /// }
    /// ```
    pub value: Option<Expression<'a>>,
    /// Property was declared with a `static` modifier
    pub r#static: bool,
    /// Property is declared with a `declare` modifier.
    ///
    /// ## Example
    /// ```ts
    /// class Foo {
    ///   x: number;         // false
    ///   declare y: string; // true
    /// }
    ///
    /// declare class Bar {
    ///   x: number;         // false
    /// }
    /// ```
    #[ts]
    pub declare: bool,
    #[ts]
    pub r#override: bool,
    /// `true` when created with an optional modifier (`?`)
    #[ts]
    pub optional: bool,
    #[ts]
    pub definite: bool,
    /// `true` when declared with a `readonly` modifier
    #[ts]
    pub readonly: bool,
    /// Accessibility modifier.
    ///
    /// Only ever [`Some`] for TypeScript files.
    ///
    /// ## Example
    ///
    /// ```ts
    /// class Foo {
    ///   public w: number;     // Some(TSAccessibility::Public)
    ///   private x: string;    // Some(TSAccessibility::Private)
    ///   protected y: boolean; // Some(TSAccessibility::Protected)
    ///   readonly z;           // None
    /// }
    /// ```
    pub accessibility: Option<TSAccessibility>,
}

#[ast]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[generate_derive(CloneIn, Dummy, ContentEq, ESTree)]
#[estree(no_rename_variants)]
pub enum PropertyDefinitionType {
    PropertyDefinition = 0,
    TSAbstractPropertyDefinition = 1,
}

#[ast]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[generate_derive(CloneIn, Dummy, ContentEq, ESTree)]
pub enum MethodDefinitionKind {
    /// Class constructor
    Constructor = 0,
    /// Static or instance method
    Method = 1,
    /// Getter method
    Get = 2,
    /// Setter method
    Set = 3,
}

/// An identifier for a private class member.
///
/// See: [MDN - Private class fields](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Classes/Private_class_fields)
#[ast(visit)]
#[derive(Debug, Clone)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct PrivateIdentifier<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub name: Ident<'a>,
}

/// Class Static Block
///
/// See: [MDN - Static initialization blocks](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Classes/Static_initialization_blocks)
///
/// ## Example
///
/// ```ts
/// class Foo {
///     static {
///         this.someStaticProperty = 5;
///     }
/// }
/// ```
#[ast(visit)]
#[scope(flags = ScopeFlags::ClassStaticBlock)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct StaticBlock<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub body: Vec<'a, Statement<'a>>,
    pub scope_id: Cell<Option<ScopeId>>,
}

/// ES Module Declaration
///
/// An ESM import or export statement.
///
/// ## Example
///
/// ```ts
/// // ImportDeclaration
/// import { foo } from 'foo';
/// import bar from 'bar';
/// import * as baz from 'baz';
///
/// export const a = 5;       // ExportDeclaration
///
/// const b = 6;
///
/// export { b };             // ExportNamedDeclaration
/// export default b;         // ExportDefaultDeclaration
/// export * as c from './c'; // ExportAllDeclaration
/// export = b;               // TSExportAssignment
/// export as namespace d;    // TSNamespaceExportDeclaration
/// ```
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum ModuleDeclaration<'a> {
    /// `import hello from './world.js';`
    /// `import * as t from './world.js';`
    ImportDeclaration(ArenaRow<'a, ImportDeclaration<'a>>) = 64,
    /// `export * as numbers from '../numbers.js'`
    ExportAllDeclaration(ArenaRow<'a, ExportAllDeclaration<'a>>) = 65,
    /// `export default 5;`
    ExportDefaultDeclaration(ArenaRow<'a, ExportDefaultDeclaration<'a>>) = 66,
    /// `export const five = 5;`
    ExportDeclaration(ArenaRow<'a, ExportDeclaration<'a>>) = 67,
    /// `export {six, seven};`
    ExportNamedDeclaration(ArenaRow<'a, ExportNamedDeclaration<'a>>) = 68,
    /// `export {five} from './numbers.js';`
    ExportFromDeclaration(ArenaRow<'a, ExportFromDeclaration<'a>>) = 69,

    /// `export = 5;`
    TSExportAssignment(ArenaRow<'a, TSExportAssignment<'a>>) = 70,
    /// `export as namespace React;`
    TSNamespaceExportDeclaration(ArenaRow<'a, TSNamespaceExportDeclaration<'a>>) = 71,
}

#[ast]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[generate_derive(CloneIn, Dummy, ContentEq, ESTree)]
#[estree(no_rename_variants)]
pub enum AccessorPropertyType {
    AccessorProperty = 0,
    TSAbstractAccessorProperty = 1,
}

/// Class Accessor Property
///
/// ## Example
/// ```ts
/// class Foo {
///   accessor y: string
/// }
/// ```
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    add_fields(
        computed = PropertyKeyComputed,
        declare = TsFalse,
        optional = TsFalse,
        readonly = TsFalse,
    ),
    field_order(
        r#type, decorators, key, type_annotation, value, computed, r#static, r#override, definite,
        accessibility, declare, optional, readonly, span,
    ),
)]
pub struct AccessorProperty<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub r#type: AccessorPropertyType,
    /// Decorators applied to the accessor property.
    ///
    /// See [`Decorator`] for more information.
    pub decorators: Vec<'a, Decorator<'a>>,
    /// The expression used to declare the property.
    pub key: PropertyKey<'a>,
    /// Type annotation on the property.
    ///
    /// Will only ever be [`Some`] for TypeScript files.
    pub type_annotation: Option<ArenaRow<'a, TSTypeAnnotation<'a>>>,
    /// Initialized value in the declaration, if present.
    pub value: Option<Expression<'a>>,
    /// Property was declared with a `static` modifier
    pub r#static: bool,
    /// Property was declared with a `override` modifier
    #[ts]
    pub r#override: bool,
    /// Property has a `!` after its key.
    #[ts]
    pub definite: bool,
    /// Accessibility modifier.
    ///
    /// Only ever [`Some`] for TypeScript files.
    ///
    /// ## Example
    ///
    /// ```ts
    /// class Foo {
    ///   public accessor w: number     // Some(TSAccessibility::Public)
    ///   private accessor x: string    // Some(TSAccessibility::Private)
    ///   protected accessor y: boolean // Some(TSAccessibility::Protected)
    ///   accessor z           // None
    /// }
    /// ```
    pub accessibility: Option<TSAccessibility>,
}

#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct ImportExpression<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub source: Expression<'a>,
    pub options: Option<Expression<'a>>,
    pub phase: Option<ImportPhase>,
}

#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct ImportDeclaration<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    /// `None` for `import 'foo'`, `Some([])` for `import {} from 'foo'`
    #[estree(via = ImportDeclarationSpecifiers)]
    pub specifiers: Option<Vec<'a, ImportDeclarationSpecifier<'a>>>,
    pub source: StringLiteral<'a>,
    pub phase: Option<ImportPhase>,
    /// Some(vec![]) for empty assertion
    #[estree(rename = "attributes", via = ImportDeclarationWithClause)]
    pub with_clause: Option<ArenaRow<'a, WithClause<'a>>>,
    /// `import type { foo } from 'bar'`
    #[ts]
    pub import_kind: ImportOrExportKind,
}

/// Import Phase
///
/// <https://github.com/tc39/proposal-defer-import-eval>
/// <https://github.com/tc39/proposal-source-phase-imports>
/// <https://github.com/estree/estree/blob/2b48e56efc223ea477a45b5e034039934c5791fa/stage3/source-phase-imports.md>
#[ast]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[generate_derive(CloneIn, Dummy, ContentEq, ESTree)]
pub enum ImportPhase {
    Source = 0,
    Defer = 1,
}

#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum ImportDeclarationSpecifier<'a> {
    /// `import {imported} from "source";`
    /// `import {imported as local} from "source";`
    ImportSpecifier(ArenaRow<'a, ImportSpecifier<'a>>) = 0,
    /// `import local from "source";`
    ImportDefaultSpecifier(ArenaRow<'a, ImportDefaultSpecifier<'a>>) = 1,
    /// `import * as local from "source";`
    ImportNamespaceSpecifier(ArenaRow<'a, ImportNamespaceSpecifier<'a>>) = 2,
}

/// Import specifier.
///
/// ```ts
/// import { imported, imported2 } from "source";
/// //       ^^^^^^^^  ^^^^^^^^^
/// import { imported as local } from "source";
/// //       ^^^^^^^^^^^^^^^^^
/// import { type Foo } from "source";
/// //       ^^^^^^^^
/// ```
///
/// In the case of `import { foo }`, `imported` and `local` both are the same name,
/// and have the same `Span`.
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct ImportSpecifier<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    /// Imported symbol.
    /// Can only be `IdentifierName` or `StringLiteral`.
    pub imported: ModuleExportName<'a>,
    /// Binding for local symbol.
    pub local: BindingIdentifier<'a>,
    /// Value or type.
    /// `import { foo }`      -> `ImportOrExportKind::Value`
    /// `import { type Bar }` -> `ImportOrExportKind::Type`
    #[ts]
    pub import_kind: ImportOrExportKind,
}

/// Default Import Specifier
///
/// ## Example
/// ```ts
/// import local from "source";
/// ```
///
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct ImportDefaultSpecifier<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    /// The name of the imported symbol.
    pub local: BindingIdentifier<'a>,
}

/// Namespace import specifier
///
/// ## Example
/// ```ts
/// import * as local from "source";
/// ```
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct ImportNamespaceSpecifier<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub local: BindingIdentifier<'a>,
}

#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(no_type, no_ts_def)]
pub struct WithClause<'a> {
    pub node_id: Cell<NodeId>,
    #[estree(skip)]
    pub span: Span,
    #[estree(skip)]
    pub keyword: WithClauseKeyword,
    #[estree(rename = "attributes")]
    pub with_entries: Vec<'a, ArenaRow<'a, ImportAttribute<'a>>>,
}

#[ast]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[generate_derive(CloneIn, Dummy, ContentEq)]
#[estree(no_ts_def)]
pub enum WithClauseKeyword {
    With = 0,
    Assert = 1,
}

#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct ImportAttribute<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub key: ImportAttributeKey<'a>,
    pub value: StringLiteral<'a>,
}

#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut)]
pub enum ImportAttributeKey<'a> {
    Identifier(IdentifierName<'a>) = 0,
    StringLiteral(StringLiteral<'a>) = 1,
}

/// Exported declaration.
///
/// ## Example
///
/// ```ts
/// export const foo = 1;
/// export interface Bar {}
/// ```
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    rename = "ExportNamedDeclaration",
    ts_alias = "ExportNamedDeclaration",
    add_ts_def = "
        interface ExportNamedDeclaration extends Span {
            type: 'ExportNamedDeclaration';
            declaration: Declaration | null;
            specifiers: Array<ExportSpecifier>;
            source: StringLiteral | null;
            exportKind?: ImportOrExportKind;
            attributes: Array<ImportAttribute>;
            parent/* IF !LINTER */?/* END IF */: Node;
        }
    ",
    add_fields(
        specifiers = EmptyArray,
        source = Null,
        exportKind = ExportDeclarationExportKind,
        attributes = EmptyArray,
    ),
    field_order(declaration, specifiers, source, exportKind, attributes, span),
)]
pub struct ExportDeclaration<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub declaration: Declaration<'a>,
}

/// Local named export declaration.
///
/// ## Example
///
/// ```ts
/// //       ________ specifiers
/// export { Foo, Bar };
/// export type { Baz };
/// //     ^^^^
/// // export_kind
/// ```
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    rename = "ExportNamedDeclaration",
    ts_alias = "ExportNamedDeclaration",
    add_fields(declaration = Null, source = Null, attributes = EmptyArray),
    field_order(declaration, specifiers, source, export_kind, attributes, span),
)]
pub struct ExportNamedDeclaration<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub specifiers: Vec<'a, ExportSpecifier<'a>>,
    /// `export type { foo }`
    #[ts]
    pub export_kind: ImportOrExportKind,
}

/// Named re-export declaration.
///
/// ## Example
///
/// ```ts
/// export { Foo, Bar } from 'module';
/// export type { Baz } from 'baz';
/// ```
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(
    rename = "ExportNamedDeclaration",
    ts_alias = "ExportNamedDeclaration",
    add_fields(declaration = Null),
    field_order(declaration, specifiers, source, export_kind, with_clause, span),
)]
pub struct ExportFromDeclaration<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub specifiers: Vec<'a, ExportSpecifier<'a>>,
    pub source: StringLiteral<'a>,
    /// `export type { foo } from 'module'`
    #[ts]
    pub export_kind: ImportOrExportKind,
    /// Some(vec![]) for empty assertion
    #[estree(rename = "attributes", via = ExportFromDeclarationWithClause)]
    pub with_clause: Option<ArenaRow<'a, WithClause<'a>>>,
}

/// Export Default Declaration
///
/// ## Example
///
/// ```ts
/// export default HoistableDeclaration
/// export default ClassDeclaration
/// export default AssignmentExpression
/// ```
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
#[estree(add_fields(exportKind = TsValue))]
pub struct ExportDefaultDeclaration<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub declaration: ExportDefaultDeclarationKind<'a>,
}

/// Export All Declaration
///
/// ## Example
///
/// ```ts
/// //          _______ exported
/// export * as numbers from '../numbers.js';
/// //                       ^^^^^^^^^^^^^^^ source
/// ```
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct ExportAllDeclaration<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    /// If this declaration is re-named
    pub exported: Option<ModuleExportName<'a>>,
    pub source: StringLiteral<'a>,
    /// Will be `Some(vec![])` for empty assertion
    #[estree(rename = "attributes", via = ExportAllDeclarationWithClause)]
    pub with_clause: Option<ArenaRow<'a, WithClause<'a>>>, // Some(vec![]) for empty assertion
    #[ts]
    pub export_kind: ImportOrExportKind, // `export type *`
}

/// Export Specifier
///
/// Each [`ExportSpecifier`] is one of the named exports in an [`ExportNamedDeclaration`].
///
/// Note: `export_kind` relates to whether this specific `ExportSpecifier` is preceded by `type` keyword.
/// If the whole `ExportNamedDeclaration` has a `type` prefix, its `ExportSpecifier`s will still have
/// `export_kind: ImportOrExportKind::Value`. e.g. in this case: `export type { Foo, Bar }`.
///
/// ## Example
///
/// ```ts
/// //       ____ export_kind
/// export { type Foo as Bar };
/// //      local ^^^    ^^^ exported
/// ```
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct ExportSpecifier<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub local: ModuleExportName<'a>,
    pub exported: ModuleExportName<'a>,
    #[ts]
    pub export_kind: ImportOrExportKind, // `export { type Foo as Bar };`
}

/// Export Default Declaration Kind
///
/// Inherits variants from [`Expression`]. See [`ast` module docs] for explanation of inheritance.
///
/// [`ast` module docs]: `super`
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetAddress, GetNodeId, GetSpan, GetSpanMut)]
pub enum ExportDefaultDeclarationKind<'a> {
    #[visit(args(flags = ScopeFlags::Function))]
    FunctionDeclaration(ArenaRow<'a, Function<'a>>) = 64,
    ClassDeclaration(ArenaRow<'a, Class<'a>>) = 65,

    TSInterfaceDeclaration(ArenaRow<'a, TSInterfaceDeclaration<'a>>) = 66,

    // `Expression` variants added here by `#[ast]` macro
    INHERIT(Expression<'a>),
}

/// Module Export Name
///
/// Supports:
///   * `import {"\0 any unicode" as foo} from ""`
///   * `export {foo as "\0 any unicode"}`
/// * es2022: <https://github.com/estree/estree/blob/e6015c4c63118634749001b1cd1c3f7a0388f16e/es2022.md#modules>
/// * <https://github.com/tc39/ecma262/pull/2154>
#[ast(visit)]
#[derive(Debug, Clone)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut)]
pub enum ModuleExportName<'a> {
    IdentifierName(IdentifierName<'a>) = 0,
    /// For `local` in `ExportSpecifier`: `foo` in `export { foo }`
    IdentifierReference(IdentifierReference<'a>) = 1,
    StringLiteral(StringLiteral<'a>) = 2,
}

/// Intrinsics in Google's V8 engine, like `%GetOptimizationStatus`.
/// See: [runtime.h](https://github.com/v8/v8/blob/5fe0aa3bc79c0a9d3ad546b79211f07105f09585/src/runtime/runtime.h#L43)
#[ast(visit)]
#[derive(Debug)]
#[generate_derive(CloneIn, Dummy, ReplaceWith, TakeIn)]
#[generate_derive(ContentEq, ESTree, GetNodeId, GetSpan, GetSpanMut, UnstableAddress)]
pub struct V8IntrinsicExpression<'a> {
    pub node_id: Cell<NodeId>,
    pub span: Span,
    pub name: IdentifierName<'a>,
    pub arguments: Vec<'a, Argument<'a>>,
}
