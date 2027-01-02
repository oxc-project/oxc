//! Emitting decorator metadata.
//!
//! This plugin is used to emit decorator metadata for legacy decorators by
//! the `__metadata` helper.
//!
//! ## Example
//!
//! Input:
//! ```ts
//! class Demo {
//!   @LogMethod
//!   public foo(bar: number) {}
//!
//!   @Prop
//!   prop: string = "hello";
//! }
//! ```
//!
//! Output:
//! ```js
//! class Demo {
//!   foo(bar) {}
//!   prop = "hello";
//! }
//! babelHelpers.decorate([
//!   LogMethod,
//!   babelHelpers.decorateParam(0, babelHelpers.decorateMetadata("design:type", Function)),
//!   babelHelpers.decorateParam(0, babelHelpers.decorateMetadata("design:paramtypes", [Number])),
//!   babelHelpers.decorateParam(0, babelHelpers.decorateMetadata("design:returntype", void 0))
//! ], Demo.prototype, "foo", null);
//! babelHelpers.decorate([Prop, babelHelpers.decorateMetadata("design:type", String)], Demo.prototype, "prop", void 0);
//! ```
//!
//! ## Implementation
//!
//! Implementation based on <https://github.com/microsoft/TypeScript/blob/d85767abfd83880cea17cea70f9913e9c4496dcc/src/compiler/transformers/ts.ts#L1119-L1136>
//!
//! ## Limitations
//!
//! ### Compared to TypeScript
//!
//! We do not have TypeScript's type-checker, so we cannot statically classify a
//! cross-file reference (`String` / `Number` / `Object`) the way tsc does.
//! Instead we emit the `typeof X === "undefined" ? Object : X` guard used by
//! SWC and Babel — matching the established ecosystem default.
//!
//! For example:
//!
//! Input:
//! ```ts
//! import { Foo } from "./mod";
//! class Cls {
//!   @dec
//!   p: Foo = ""
//! }
//! ```
//!
//! TypeScript Output:
//! ```js
//! __decorate([
//!   dec,
//!   __metadata("design:type", typeof (_a = typeof Foo !== "undefined" && Foo) === "function" ? _a : Object)
//! ], Cls.prototype, "p", void 0);
//! ```
//!
//! OXC Output:
//! ```js
//! babelHelpers.decorate([
//!   dec,
//!   babelHelpers.decorateMetadata("design:type", typeof Foo === "undefined" ? Object : Foo)
//! ], Cls.prototype, "p", void 0);
//! ```
//!
//! The OXC form returns the actual binding (including enum objects) when
//! defined — see [#14740](https://github.com/oxc-project/oxc/issues/14740) for
//! the design rationale.
//!
//! ## References
//! * TypeScript's [emitDecoratorMetadata](https://www.typescriptlang.org/tsconfig#emitDecoratorMetadata)

use oxc_allocator::{ArenaBox, ArenaVec};
use oxc_ast::ast::*;
use oxc_data_structures::stack::SparseStack;
use oxc_semantic::{Reference, ReferenceFlags, SymbolId};
use oxc_span::SPAN;
use oxc_str::static_ident;
use oxc_traverse::{MaybeBoundIdentifier, Traverse};
use rustc_hash::FxHashMap;

use crate::utils::decorated_class::has_parameter_decorators;
use crate::{
    Helper, common::helper_loader::helper_call_expr, context::TraverseCtx,
    decorator::DecoratorOptions, state::TransformState, utils::ast_builder::create_property_access,
};

/// Type of an enum inferred from its members
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EnumType {
    /// No members; contributes no type information when declarations are merged
    Empty,
    /// All members are string literals or template literals with string-only expressions
    String,
    /// All members are numeric, bigint, unary numeric, or auto-incremented
    Number,
    /// Mixed types or computed values
    Object,
}

/// Resolve compound types before creating any references to runtime constructors.
#[derive(Clone, Copy, PartialEq, Eq)]
enum MetadataType {
    Void,
    Object,
    Function,
    Array,
    Boolean,
    String,
    Number,
    BigInt,
    Symbol,
    Promise,
}

impl MetadataType {
    fn into_expression<'a>(self, ctx: &mut TraverseCtx<'a>) -> Expression<'a> {
        let name = match self {
            Self::Void => return Expression::new_void_0(SPAN, ctx),
            Self::Object => static_ident!("Object"),
            Self::Function => static_ident!("Function"),
            Self::Array => static_ident!("Array"),
            Self::Boolean => static_ident!("Boolean"),
            Self::String => static_ident!("String"),
            Self::Number => static_ident!("Number"),
            Self::BigInt => static_ident!("BigInt"),
            Self::Symbol => static_ident!("Symbol"),
            Self::Promise => static_ident!("Promise"),
        };
        ctx.create_unbound_ident_expr(SPAN, name, ReferenceFlags::Read)
    }
}

/// Metadata for decorated methods
pub(super) struct MethodMetadata<'a> {
    /// The `design:type` metadata expression
    pub r#type: Expression<'a>,
    /// The `design:paramtypes` metadata expression
    pub param_types: Expression<'a>,
    /// The `design:returntype` metadata expression (optional, omitted for getters/setters)
    pub return_type: Option<Expression<'a>>,
}

pub struct LegacyDecoratorMetadata<'a> {
    /// Stack of method metadata.
    ///
    /// Only the method that needs to be pushed onto a stack is the method metadata,
    /// which should be inserted after all real decorators. However, method parameters
    /// will be processed before the metadata generation, so we need to temporarily store
    /// them in a stack and pop them when in exit_method_definition.
    method_metadata_stack: SparseStack<MethodMetadata<'a>>,
    /// Stack of constructor metadata expressions, each expression
    /// is the `design:paramtypes`.
    ///
    /// Same as `method_metadata_stack`, but for constructors. Because the constructor is specially treated
    /// in the class, we need to handle it in `exit_class` rather than `exit_method_definition`.
    constructor_metadata_stack: SparseStack<Expression<'a>>,
    enum_types: FxHashMap<SymbolId, EnumType>,
    strict_null_checks: bool,
}

impl LegacyDecoratorMetadata<'_> {
    pub fn new(options: DecoratorOptions) -> Self {
        LegacyDecoratorMetadata {
            method_metadata_stack: SparseStack::new(),
            constructor_metadata_stack: SparseStack::new(),
            enum_types: FxHashMap::default(),
            strict_null_checks: options.strict_null_checks,
        }
    }
}

impl<'a> Traverse<'a, TransformState<'a>> for LegacyDecoratorMetadata<'a> {
    #[inline]
    fn exit_program(&mut self, _program: &mut Program<'a>, _ctx: &mut TraverseCtx<'a>) {
        debug_assert!(
            self.method_metadata_stack.is_exhausted(),
            "All method metadata should have been popped."
        );
        debug_assert!(
            self.constructor_metadata_stack.is_exhausted(),
            "All constructor metadata should have been popped."
        );
    }

    fn enter_statements(
        &mut self,
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        // Collect enum types for the whole statement list before any statement in it is visited,
        // so a class can refer to an enum declared below it. This can't wait for
        // `enter_ts_enum_declaration`: the TypeScript plugin lowers enums in `enter_statement`.
        for stmt in stmts.iter() {
            match stmt {
                Statement::TSEnumDeclaration(decl) => self.collect_enum_type(decl, ctx),
                Statement::ExportDeclaration(export) => {
                    if let Declaration::TSEnumDeclaration(decl) = &export.declaration {
                        self.collect_enum_type(decl, ctx);
                    }
                }
                _ => {}
            }
        }
    }

    fn enter_class(&mut self, class: &mut Class<'a>, ctx: &mut TraverseCtx<'a>) {
        let should_transform = !(class.is_expression() || class.declare);

        let constructor = class.body.body.iter_mut().find_map(|item| match item {
            ClassElement::MethodDefinition(method)
                if method.kind.is_constructor() && method.value.body.is_some() =>
            {
                Some(method)
            }
            _ => None,
        });

        let metadata = if should_transform
            && let Some(constructor) = constructor
            && (!class.decorators.is_empty() || has_parameter_decorators(&constructor.value.params))
        {
            let serialized_type =
                self.serialize_parameters_types_of_node(&constructor.value.params, ctx);

            Some(self.create_metadata("design:paramtypes", serialized_type, ctx))
        } else {
            None
        };

        self.constructor_metadata_stack.push(metadata);
    }

    fn enter_method_definition(
        &mut self,
        method: &mut MethodDefinition<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if method.kind.is_constructor() {
            // Handle constructor in `enter_class`
            return;
        }

        let is_typescript_syntax = method.value.is_typescript_syntax();
        let is_decorated = !is_typescript_syntax
            && (!method.decorators.is_empty() || has_parameter_decorators(&method.value.params));

        let metadata = is_decorated.then(|| {
            // TypeScript only emits `design:returntype` for regular methods,
            // not for getters or setters.

            let (design_type, return_type) = if method.kind.is_get() {
                // For getters, the design type is the return type (or `Object` if untyped)
                (self.serialize_type_annotation(method.value.return_type.as_ref(), ctx), None)
            } else if method.kind.is_set()
                && let Some(param) = method.value.params.items.first()
            {
                // For setters, the design type is the type of the first parameter
                (self.serialize_parameter_types_of_node(param, ctx), None)
            } else {
                // For methods, the design type is always `Function`
                (
                    MetadataType::Function.into_expression(ctx),
                    Some(self.serialize_return_type_of_node(&method.value, ctx)),
                )
            };

            let param_types = self.serialize_parameters_types_of_node(&method.value.params, ctx);

            MethodMetadata {
                r#type: self.create_metadata("design:type", design_type, ctx),
                param_types: self.create_metadata("design:paramtypes", param_types, ctx),
                return_type: return_type.map(|t| self.create_metadata("design:returntype", t, ctx)),
            }
        });

        self.method_metadata_stack.push(metadata);
    }

    #[inline]
    fn enter_property_definition(
        &mut self,
        prop: &mut PropertyDefinition<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if prop.decorators.is_empty() {
            return;
        }
        prop.decorators.push(self.create_design_type_metadata(prop.type_annotation.as_ref(), ctx));
    }

    #[inline]
    fn enter_accessor_property(
        &mut self,
        prop: &mut AccessorProperty<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if !prop.decorators.is_empty() {
            prop.decorators
                .push(self.create_design_type_metadata(prop.type_annotation.as_ref(), ctx));
        }
    }
}

impl<'a> LegacyDecoratorMetadata<'a> {
    /// Collects enum type information for decorator metadata generation.
    fn collect_enum_type(&mut self, decl: &TSEnumDeclaration<'a>, ctx: &TraverseCtx<'a>) {
        let symbol_id = decl.id.symbol_id();

        // Optimization:
        // If the enum doesn't have any type references, that implies that no decorators
        // refer to this enum, so there is no need to infer its type.
        let has_type_reference =
            ctx.scoping().get_resolved_references(symbol_id).any(Reference::is_type);
        if has_type_reference {
            let enum_type = Self::infer_enum_type(&decl.body.members);
            // A merged enum's declarations share a symbol. Empty declarations are neutral;
            // mixed member types make it `Object`.
            self.enum_types
                .entry(symbol_id)
                .and_modify(|existing| {
                    if *existing == EnumType::Empty {
                        *existing = enum_type;
                    } else if enum_type != EnumType::Empty && *existing != enum_type {
                        *existing = EnumType::Object;
                    }
                })
                .or_insert(enum_type);
        }
    }

    /// Infer the type of an enum based on its members
    fn infer_enum_type(members: &[TSEnumMember<'a>]) -> EnumType {
        let mut enum_type = EnumType::Empty;

        for member in members {
            if let Some(init) = &member.initializer {
                match init {
                    Expression::StringLiteral(_) | Expression::TemplateLiteral(_)
                        if enum_type != EnumType::Number =>
                    {
                        enum_type = EnumType::String;
                    }
                    // TS considers `+x`, `-x`, `~x` to be `Number` type, no matter what `x` is.
                    // All other unary expressions (`!x`, `void x`, `typeof x`, `delete x`) are illegal in enum initializers,
                    // so we can ignore those cases here and just say all `UnaryExpression`s are numeric.
                    // Bigint literals are also illegal in enum initializers, so we don't need to consider them here.
                    Expression::NumericLiteral(_) | Expression::UnaryExpression(_)
                        if enum_type != EnumType::String =>
                    {
                        enum_type = EnumType::Number;
                    }
                    // For other expressions, we can't determine the type statically
                    _ => return EnumType::Object,
                }
            } else {
                // No initializer means numeric (auto-incrementing from previous member)
                if enum_type == EnumType::String {
                    return EnumType::Object;
                }
                enum_type = EnumType::Number;
            }
        }

        enum_type
    }

    pub fn pop_method_metadata(&mut self) -> Option<MethodMetadata<'a>> {
        self.method_metadata_stack.pop()
    }

    pub fn pop_constructor_metadata(&mut self) -> Option<Expression<'a>> {
        self.constructor_metadata_stack.pop()
    }

    fn serialize_type_annotation(
        &self,
        type_annotation: Option<&ArenaBox<'a, TSTypeAnnotation<'a>>>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        if let Some(type_annotation) = type_annotation {
            self.serialize_type_node(&type_annotation.type_annotation, ctx)
        } else {
            MetadataType::Object.into_expression(ctx)
        }
    }

    fn serialize_type_node(&self, node: &TSType<'a>, ctx: &mut TraverseCtx<'a>) -> Expression<'a> {
        let node = Self::unwrap_type(node);
        if let TSType::TSTypeReference(t) = node {
            return self.serialize_type_reference_node(&t.type_name, ctx);
        }
        self.metadata_type(node).into_expression(ctx)
    }

    fn unwrap_type<'t>(mut node: &'t TSType<'a>) -> &'t TSType<'a> {
        loop {
            node = match node.without_parenthesized() {
                TSType::TSTypeOperatorType(t) if t.operator == TSTypeOperatorOperator::Readonly => {
                    &t.type_annotation
                }
                TSType::JSDocNullableType(t) => &t.type_annotation,
                TSType::JSDocNonNullableType(t) => &t.type_annotation,
                other => return other,
            };
        }
    }

    fn metadata_type(&self, node: &TSType<'a>) -> MetadataType {
        match node {
            TSType::TSVoidKeyword(_)
            | TSType::TSUndefinedKeyword(_)
            | TSType::TSNullKeyword(_)
            | TSType::TSNeverKeyword(_) => MetadataType::Void,
            TSType::TSFunctionType(_) | TSType::TSConstructorType(_) => MetadataType::Function,
            TSType::TSArrayType(_) | TSType::TSTupleType(_) => MetadataType::Array,
            TSType::TSTypePredicate(t) if t.asserts => MetadataType::Void,
            TSType::TSTypePredicate(_) | TSType::TSBooleanKeyword(_) => MetadataType::Boolean,
            TSType::TSTemplateLiteralType(_) | TSType::TSStringKeyword(_) => MetadataType::String,
            TSType::TSLiteralType(t) => Self::literal_type(&t.literal),
            TSType::TSNumberKeyword(_) => MetadataType::Number,
            TSType::TSBigIntKeyword(_) => MetadataType::BigInt,
            TSType::TSSymbolKeyword(_) => MetadataType::Symbol,
            TSType::TSIntersectionType(t) => self.common_type(t.types.iter(), true),
            TSType::TSUnionType(t) => self.common_type(t.types.iter(), false),
            TSType::TSConditionalType(t) => {
                self.common_type([&t.true_type, &t.false_type].into_iter(), false)
            }
            // Without a type checker, a reference inside a compound type falls back to Object.
            _ => MetadataType::Object,
        }
    }

    /// Serializes the type of a node for use with decorator type metadata.
    fn serialize_parameters_types_of_node(
        &self,
        params: &FormalParameters<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let mut elements = ArenaVec::with_capacity_in(params.parameters_count(), ctx);
        elements.extend(params.items.iter().map(|param| {
            ArrayExpressionElement::from(self.serialize_parameter_types_of_node(param, ctx))
        }));

        if let Some(rest) = &params.rest {
            elements.push(ArrayExpressionElement::from(
                self.serialize_type_annotation(rest.type_annotation.as_ref(), ctx),
            ));
        }
        Expression::new_array_expression(SPAN, elements, ctx)
    }

    fn serialize_parameter_types_of_node(
        &self,
        param: &FormalParameter<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let type_annotation = param.type_annotation.as_ref();
        self.serialize_type_annotation(type_annotation, ctx)
    }

    /// Serializes the return type of a node for use with decorator type metadata.
    fn serialize_return_type_of_node(
        &self,
        func: &Function<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        if func.r#async {
            MetadataType::Promise.into_expression(ctx)
        } else if let Some(return_type) = &func.return_type {
            self.serialize_type_node(&return_type.type_annotation, ctx)
        } else {
            Expression::new_void_0(SPAN, ctx)
        }
    }

    /// Serializes a type reference for `design:type` / `design:paramtypes` / `design:returntype`.
    ///
    /// Matches the emit shape used by SWC and Babel:
    ///
    /// - `X` → `typeof X === "undefined" ? Object : X`
    /// - `A.B` → `typeof A === "undefined" || typeof A.B === "undefined" ? Object : A.B`
    /// - `A.B.C` → `typeof A === "undefined" || typeof A.B === "undefined" || typeof A.B.C === "undefined" ? Object : A.B.C`
    ///
    /// Same-file enums, declared before or after the class, are pre-classified through
    /// [`Self::enum_types`] and emit `String` / `Number` / `Object` directly (matching SWC
    /// and tsc).
    /// Type-only references and `this`-typed entity names emit `Object` without a
    /// runtime check (matching tsc).
    ///
    /// See [issue #14740](https://github.com/oxc-project/oxc/issues/14740): the guard
    /// short-circuits to `Object` when the binding is missing, but evaluates to the
    /// actual runtime binding when present — including enum objects, so consumers like
    /// `type-graphql` and `typeorm` can introspect them via `Object.values()`.
    fn serialize_type_reference_node(
        &self,
        name: &TSTypeName<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let Some((root_ident, properties)) = Self::decompose_entity_name(name) else {
            // `this`-typed entity name — no runtime binding to check.
            return MetadataType::Object.into_expression(ctx);
        };

        let symbol_id = ctx.scoping().get_reference(root_ident.reference_id()).symbol_id();

        // Local enum fast path: classify by member shape and emit the primitive globally.
        if properties.is_empty()
            && let Some(symbol_id) = symbol_id
            && let Some(enum_type) = self.enum_types.get(&symbol_id)
        {
            return match enum_type {
                EnumType::String => MetadataType::String.into_expression(ctx),
                EnumType::Number => MetadataType::Number.into_expression(ctx),
                EnumType::Empty | EnumType::Object => MetadataType::Object.into_expression(ctx),
            };
        }

        // `ReadonlyArray<T>` is a TS-only utility type; tsc emits `Array`. Skip
        // when shadowed by any local declaration so the user's binding wins.
        if properties.is_empty() && root_ident.name == "ReadonlyArray" && symbol_id.is_none() {
            return MetadataType::Array.into_expression(ctx);
        }

        // An interface can merge with a class that supplies the runtime constructor.
        if let Some(id) = symbol_id {
            let flags = ctx.scoping().symbol_flags(id);
            if flags.is_type() && !flags.is_class() {
                return MetadataType::Object.into_expression(ctx);
            }
        }

        // A type reference can be unresolved even when a value with the same name
        // is in scope, e.g. `const C = class {}`. The guard reads the value.
        let runtime_id = symbol_id.or_else(|| {
            ctx.scoping()
                .find_binding(ctx.current_scope_id(), root_ident.name)
                .filter(|&id| ctx.scoping().has_runtime_declaration(id))
        });
        let binding = MaybeBoundIdentifier::new(root_ident.name, runtime_id);
        Self::build_undefined_guard(&binding, &properties, ctx)
    }

    /// Walk a [`TSTypeName`] from leaf to root, returning the root identifier and the
    /// ordered list of property names (root → leaf). Returns `None` if the entity name
    /// is rooted at a `this`-type, which has no static identifier to guard.
    fn decompose_entity_name<'b>(
        name: &'b TSTypeName<'a>,
    ) -> Option<(&'b IdentifierReference<'a>, Vec<&'b str>)> {
        let mut properties: Vec<&str> = vec![];
        let mut current = name;
        loop {
            match current {
                TSTypeName::IdentifierReference(ident) => {
                    properties.reverse();
                    return Some((ident, properties));
                }
                TSTypeName::QualifiedName(q) => {
                    properties.push(q.right.name.as_str());
                    current = &q.left;
                }
                TSTypeName::ThisExpression(_) => return None,
            }
        }
    }

    /// Build the SWC-style undefined-fallback guard for the given root + property path.
    ///
    /// OR-chains `typeof <prefix> === "undefined"` for every prefix from root to leaf.
    /// Left-to-right short-circuit keeps the chain safe even when an intermediate is
    /// undefined — the later `typeof <prefix>.foo` is never evaluated.
    fn build_undefined_guard(
        binding: &MaybeBoundIdentifier<'a>,
        properties: &[&str],
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let root_expr = binding.create_read_expression(ctx);
        let mut test = Self::typeof_undefined(root_expr, ctx);
        for i in 1..=properties.len() {
            let prefix = Self::build_path(binding, &properties[..i], ctx);
            let next = Self::typeof_undefined(prefix, ctx);
            test = Expression::new_logical_expression(SPAN, test, LogicalOperator::Or, next, ctx);
        }

        let alternate = Self::build_path(binding, properties, ctx);
        Expression::new_conditional_expression(
            SPAN,
            test,
            MetadataType::Object.into_expression(ctx),
            alternate,
            ctx,
        )
    }

    fn build_path(
        binding: &MaybeBoundIdentifier<'a>,
        properties: &[&str],
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let mut expr = binding.create_read_expression(ctx);
        for prop in properties {
            expr = create_property_access(SPAN, expr, prop, ctx);
        }
        expr
    }

    fn typeof_undefined(expr: Expression<'a>, ctx: &TraverseCtx<'a>) -> Expression<'a> {
        let typeof_expr = Expression::new_unary_expression(SPAN, UnaryOperator::Typeof, expr, ctx);
        let undefined_str = Expression::new_string_literal(SPAN, "undefined", None, ctx);
        Expression::new_binary_expression(
            SPAN,
            typeof_expr,
            BinaryOperator::StrictEquality,
            undefined_str,
            ctx,
        )
    }

    fn literal_type(literal: &TSLiteral<'a>) -> MetadataType {
        match literal {
            TSLiteral::BooleanLiteral(_) => MetadataType::Boolean,
            TSLiteral::NumericLiteral(_) => MetadataType::Number,
            TSLiteral::BigIntLiteral(_) => MetadataType::BigInt,
            TSLiteral::StringLiteral(_) | TSLiteral::TemplateLiteral(_) => MetadataType::String,
            TSLiteral::UnaryExpression(expr) => match expr.argument {
                Expression::NumericLiteral(_) => MetadataType::Number,
                Expression::BigIntLiteral(_) => MetadataType::BigInt,
                Expression::StringLiteral(_) => MetadataType::String,
                _ => unreachable!(),
            },
        }
    }

    fn common_type<'t>(
        &self,
        types: impl Iterator<Item = &'t TSType<'a>>,
        is_intersection: bool,
    ) -> MetadataType
    where
        'a: 't,
    {
        let mut common = None;
        for ty in types {
            let ty = Self::unwrap_type(ty);
            match ty {
                TSType::TSNeverKeyword(_) if is_intersection => return MetadataType::Void,
                TSType::TSNeverKeyword(_) => continue,
                TSType::TSNullKeyword(_) | TSType::TSUndefinedKeyword(_)
                    if !is_intersection && !self.strict_null_checks =>
                {
                    continue;
                }
                TSType::TSUnknownKeyword(_) if is_intersection => continue,
                _ => {}
            }
            let candidate = self.metadata_type(ty);
            if candidate == MetadataType::Object || common.is_some_and(|prev| prev != candidate) {
                return MetadataType::Object;
            }
            common = Some(candidate);
        }
        common.unwrap_or(MetadataType::Void)
    }

    // `_metadata(key, value)
    #[expect(clippy::unused_self)]
    fn create_metadata(
        &self,
        key: &'a str,
        value: Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let arguments = ArenaVec::from_array_in(
            [Argument::new_string_literal(SPAN, key, None, ctx), Argument::from(value)],
            ctx,
        );
        helper_call_expr(Helper::DecorateMetadata, arguments, ctx)
    }

    // `_metadata(key, value)
    fn create_metadata_decorate(
        &self,
        key: &'a str,
        value: Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Decorator<'a> {
        Decorator::new(SPAN, self.create_metadata(key, value, ctx), ctx)
    }

    /// `_metadata("design:type", type)`
    fn create_design_type_metadata(
        &self,
        type_annotation: Option<&ArenaBox<'a, TSTypeAnnotation<'a>>>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Decorator<'a> {
        let serialized_type = self.serialize_type_annotation(type_annotation, ctx);
        self.create_metadata_decorate("design:type", serialized_type, ctx)
    }
}
