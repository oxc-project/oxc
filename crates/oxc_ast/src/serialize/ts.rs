use std::cell::Cell;

use oxc_ast_macros::ast_meta;
use oxc_estree::{
    Concat2, ESTree, JsonSafeString, SequenceSerializer, Serializer, StructSerializer,
};
use oxc_syntax::node::NodeId;

use crate::ast::*;

use super::Null;

/// Serializer for `computed` field of `TSEnumMember`.
///
/// `true` if `id` field is one of the computed variants of `TSEnumMemberName`.
#[ast_meta]
#[estree(
    ts_type = "boolean",
    raw_deser = "DESER[u8](POS_OFFSET.id) >= DISCRIMINANT<TSEnumMemberName>(ComputedString)",
    raw_deser_inline
)]
pub struct TSEnumMemberComputed<'a, 'b>(pub &'b TSEnumMember<'a>);

impl ESTree for TSEnumMemberComputed<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        matches!(
            self.0.id,
            TSEnumMemberName::ComputedString(_) | TSEnumMemberName::ComputedTemplateString(_)
        )
        .serialize(serializer);
    }
}

/// Serializer for `directive` field of `ExpressionStatement`.
///
/// This field is always `null`, and only appears in the TS-ESTree AST, not JS ESTree.
#[ast_meta]
#[estree(ts_type = "string | null", raw_deser = "null", raw_deser_inline)]
#[ts]
pub struct ExpressionStatementDirective<'a, 'b>(
    #[expect(dead_code)] pub &'b ExpressionStatement<'a>,
);

impl ESTree for ExpressionStatementDirective<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        Null(()).serialize(serializer);
    }
}

/// Converter for [`TSExternalModuleDeclaration`].
#[ast_meta]
#[estree(raw_deser = "
    var start = DESER[i32](POS_OFFSET.span.start),
        end = DESER[i32](POS_OFFSET.span.end),
        declare = DESER[bool](POS_OFFSET.declare);

    var id = DESER[StringLiteral](POS_OFFSET.id, PARENT_NODE);
    var withClausePos = DESER[i32](POS_OFFSET.attributes);
    var attributes = withClausePos === 0
        ? null
        : DESER[Vec<ImportAttribute>]((withClausePos + OFFSET<WithClause>.with_entries) | 0, PARENT_NODE);
    var body = DESER[Option<Box<TSModuleBlock>>](POS_OFFSET.body, PARENT_NODE);

    // `attributes` and `body` fields are only present if they're not `null`.
    // Create object with one of several object literals, rather than spreading the fields into it,
    // because spread is slow. `attributes` are very rare, so that case does spread `body`.
    var node = attributes !== null
        ? {
            type: 'TSModuleDeclaration',
            id,
            attributes,
            ...(body !== null && { body }),
            kind: 'module',
            declare,
            global: false,
            start,
            end,
            ...(RANGE && { range: [start, end] }),
            ...(PARENT && { parent: PARENT_NODE }),
        }
        : body !== null
            ? {
                type: 'TSModuleDeclaration',
                id,
                body,
                kind: 'module',
                declare,
                global: false,
                start,
                end,
                ...(RANGE && { range: [start, end] }),
                ...(PARENT && { parent: PARENT_NODE }),
            }
            : {
                type: 'TSModuleDeclaration',
                id,
                kind: 'module',
                declare,
                global: false,
                start,
                end,
                ...(RANGE && { range: [start, end] }),
                ...(PARENT && { parent: PARENT_NODE }),
            };

    if (PARENT) {
        id.parent = node;

        if (attributes !== null) {
            for (var attribute of attributes) {
                attribute.parent = node;
            }
        }

        if (body !== null) body.parent = node;
    }

    node
")]
pub struct TSExternalModuleDeclarationConverter<'a, 'b>(pub &'b TSExternalModuleDeclaration<'a>);

impl ESTree for TSExternalModuleDeclarationConverter<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let module = self.0;

        let mut state = serializer.serialize_struct();
        state.serialize_field("type", &JsonSafeString("TSModuleDeclaration"));
        state.serialize_field("id", &module.id);
        if let Some(attributes) = &module.attributes {
            state.serialize_field("attributes", &attributes.with_entries);
        }
        if let Some(body) = &module.body {
            state.serialize_field("body", body);
        }
        state.serialize_field("kind", &JsonSafeString("module"));
        state.serialize_field("declare", &module.declare);
        state.serialize_field("global", &false);
        state.serialize_span(module.span);
        state.end();
    }
}

/// Converter for [`TSNamespaceDeclaration`].
///
/// Our AST represents `module X.Y.Z {}` as 3 x nested `TSNamespaceDeclaration`s.
/// TS-ESTree represents it as a single `TSModuleDeclaration`, with a nested tree of
/// `TSQualifiedName`s as `id`.
#[ast_meta]
#[estree(raw_deser = "
    var start = DESER[i32](POS_OFFSET.span.start),
        end = DESER[i32](POS_OFFSET.span.end),
        declare = DESER[bool](POS_OFFSET.declare);

    // `id` and `body` are deserialized before creating the node, so `parent` doesn't need to be set
    // to the node while deserializing them. Their `parent` is set afterwards instead.
    var body = DESER[TSNamespaceDeclarationBody](POS_OFFSET.body, PARENT_NODE);
    var id = DESER[BindingIdentifier](POS_OFFSET.id, PARENT_NODE);
    var node;
    if (DESER[u8](POS_OFFSET.body) === DISCRIMINANT<TSNamespaceDeclarationBody>(TSModuleBlock)) {
        node = {
            type: 'TSModuleDeclaration',
            id,
            body,
            kind: DESER[TSNamespaceDeclarationKind](POS_OFFSET.kind),
            declare,
            global: false,
            start,
            end,
            ...(RANGE && { range: [start, end] }),
            ...(PARENT && { parent: PARENT_NODE }),
        };
        if (PARENT) id.parent = body.parent = node;
    } else {
        // Nested namespace e.g. `namespace X.Y {}`
        node = {
            type: 'TSModuleDeclaration',
            id: null,
            body: null,
            kind: DESER[TSNamespaceDeclarationKind](POS_OFFSET.kind),
            declare,
            global: false,
            start,
            end,
            ...(RANGE && { range: [start, end] }),
            ...(PARENT && { parent: PARENT_NODE }),
        };

        var innerId = body.id;
        if (innerId.type === 'Identifier') {
            var outerId = node.id = {
                type: 'TSQualifiedName',
                left: id,
                right: innerId,
                // Only store `start` and `end` if they're needed for `range`
                start: RANGE ? start = id.start : id.start,
                end: RANGE ? end = innerId.end : innerId.end,
                ...(RANGE && { range: [start, end] }),
                ...(PARENT && { parent: node }),
            };
            if (PARENT) id.parent = innerId.parent = outerId;
        } else {
            // Replace `left` of innermost `TSQualifiedName` with a nested `TSQualifiedName` with
            // `id` of this namespace on left, and previous `left` on right.
            node.id = innerId;
            if (PARENT) innerId.parent = node;

            start = id.start;
            while (true) {
                if (RANGE) {
                    innerId.start = innerId.range[0] = start;
                } else {
                    innerId.start = start;
                }
                if (innerId.left.type === 'Identifier') break;
                innerId = innerId.left;
            }

            var right = innerId.left;
            var left = innerId.left = {
                type: 'TSQualifiedName',
                left: id,
                right,
                start,
                // Only store `end` if it's needed for `range`
                end: RANGE ? end = right.end : right.end,
                ...(RANGE && { range: [start, end] }),
                ...(PARENT && { parent: innerId }),
            };
            if (PARENT) id.parent = right.parent = left;
        }

        body = body.body;
        node.body = body;
        if (PARENT) body.parent = node;
    }

    node
")]
pub struct TSNamespaceDeclarationConverter<'a, 'b>(pub &'b TSNamespaceDeclaration<'a>);

impl ESTree for TSNamespaceDeclarationConverter<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let namespace = self.0;

        let mut state = serializer.serialize_struct();
        state.serialize_field("type", &JsonSafeString("TSModuleDeclaration"));

        match &namespace.body {
            TSNamespaceDeclarationBody::TSNamespaceDeclaration(inner_namespace) => {
                // Nested namespaces e.g. `module X.Y.Z {}`. Collect all IDs in source order and
                // get the innermost `TSModuleBlock`.
                let mut parts = Vec::with_capacity(4);
                parts.push(&namespace.id);

                let mut body = &inner_namespace.body;
                parts.push(&inner_namespace.id);
                loop {
                    match body {
                        TSNamespaceDeclarationBody::TSNamespaceDeclaration(inner_namespace) => {
                            parts.push(&inner_namespace.id);
                            body = &inner_namespace.body;
                        }
                        TSNamespaceDeclarationBody::TSModuleBlock(block) => {
                            state.serialize_field("id", &TSModuleDeclarationIdParts(&parts));
                            state.serialize_field("body", block);
                            break;
                        }
                    }
                }
            }
            TSNamespaceDeclarationBody::TSModuleBlock(block) => {
                state.serialize_field("id", &namespace.id);
                state.serialize_field("body", block);
            }
        }

        state.serialize_field("kind", &namespace.kind);
        state.serialize_field("declare", &namespace.declare);
        state.serialize_field("global", &false);
        state.serialize_span(namespace.span);
        state.end();
    }
}

struct TSModuleDeclarationIdParts<'a, 'b>(&'b [&'b BindingIdentifier<'a>]);

impl ESTree for TSModuleDeclarationIdParts<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let parts = self.0;
        assert!(!parts.is_empty());

        let (&last, rest) = parts.split_last().unwrap();

        let mut state = serializer.serialize_struct();
        state.serialize_field("type", &JsonSafeString("TSQualifiedName"));

        if rest.len() == 1 {
            // Only one part remaining (e.g. `X`). Serialize as `Identifier`.
            state.serialize_field("left", &rest[0]);
        } else {
            // Multiple parts remaining (e.g. `X.Y`). Recurse to serialize as `TSQualifiedName`.
            state.serialize_field("left", &TSModuleDeclarationIdParts(rest));
        }

        state.serialize_field("right", last);

        let span = Span::new(parts[0].span.start, last.span.end);
        state.serialize_span(span);

        state.end();
    }
}

/// Serializer for `id` field of `TSGlobalDeclaration`.
///
/// Contains an identifier `global`, with the span from `global_span` field.
#[ast_meta]
#[estree(
    ts_type = "IdentifierName",
    raw_deser = "
        var keywordStart, keywordEnd;
        var ident = {
            type: 'Identifier',
            ...(IS_TS && { decorators: [] }),
            name: 'global',
            ...(IS_TS && {
                optional: false,
                typeAnnotation: null,
            }),
            start: keywordStart = DESER[i32](POS_OFFSET.global_span.start),
            end: keywordEnd = DESER[i32](POS_OFFSET.global_span.end),
            ...(RANGE && { range: [keywordStart, keywordEnd] }),
            ...(PARENT && { parent: PARENT_NODE }),
        };
        ident
    "
)]
pub struct TSGlobalDeclarationId<'a, 'b>(pub &'b TSGlobalDeclaration<'a>);

impl ESTree for TSGlobalDeclarationId<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let ident = IdentifierName {
            span: self.0.global_span,
            node_id: Cell::new(NodeId::DUMMY),
            name: Str::from("global").into(),
        };
        ident.serialize(serializer);
    }
}

/// Serializer for `optional` field of `TSMappedType`.
///
/// `None` is serialized as `false`.
#[ast_meta]
#[estree(
    ts_type = "TSMappedTypeModifierOperator | false",
    raw_deser = "
        var optional = DESER[Option<TSMappedTypeModifierOperator>](POS_OFFSET.optional);
        if (optional === null) optional = false;
        optional
    ",
    raw_deser_inline
)]
pub struct TSMappedTypeOptional<'a, 'b>(pub &'b TSMappedType<'a>);

impl ESTree for TSMappedTypeOptional<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        if let Some(optional) = self.0.optional {
            optional.serialize(serializer);
        } else {
            false.serialize(serializer);
        }
    }
}

/// Serializer for `expression` field of `TSClassImplements`.
///
/// Our AST represents `X.Y` in `class C implements X.Y {}` as a `TSQualifiedName`.
/// TS-ESTree represents `X.Y` as a `MemberExpression`.
///
/// Where there are more parts e.g. `class C implements X.Y.Z {}`, the `TSQualifiedName`s (Oxc)
/// or `MemberExpression`s (TS-ESTree) are nested.
#[ast_meta]
#[estree(
    ts_type = "IdentifierReference | ThisExpression | MemberExpression",
    raw_deser = "
        var expression = DESER[TSTypeName](POS_OFFSET.expression, PARENT_NODE);
        if (DESER[u8](POS_OFFSET.expression) === DISCRIMINANT<TSTypeName>(QualifiedName)) {
            var object = expression.left;
            var { right } = expression;
            // Not called `start` and `end`, as the struct's deserializer has vars of those names
            var memberStart, memberEnd;
            var previous = expression = {
                type: 'MemberExpression',
                object,
                property: right,
                optional: false,
                computed: false,
                start: memberStart = expression.start,
                end: memberEnd = expression.end,
                ...(RANGE && { range: [memberStart, memberEnd] }),
                ...(PARENT && { parent: PARENT_NODE }),
            };

            var left;

            if (PARENT) right.parent = previous;

            while (true) {
                if (object.type !== 'TSQualifiedName') {
                    if (PARENT) object.parent = previous;
                    break;
                }

                left = object.left;
                right = object.right;
                previous = previous.object = {
                    type: 'MemberExpression',
                    object: left,
                    property: right,
                    optional: false,
                    computed: false,
                    start: memberStart = object.start,
                    end: memberEnd = object.end,
                    ...(RANGE && { range: [memberStart, memberEnd] }),
                    ...(PARENT && { parent: previous }),
                };

                if (PARENT) right.parent = previous;

                object = left;
            }
        }
        expression
    "
)]
pub struct TSClassImplementsExpression<'a, 'b>(pub &'b TSClassImplements<'a>);

impl ESTree for TSClassImplementsExpression<'_, '_> {
    #[inline] // Because it just delegates
    fn serialize<S: Serializer>(&self, serializer: S) {
        TSTypeNameAsMemberExpression(&self.0.expression).serialize(serializer);
    }
}

/// Serializer for `expression` field of `TSInterfaceHeritage`.
///
/// Our AST represents `X.Y` in `interface I extends X.Y {}` as a `TSQualifiedName`.
/// TS-ESTree represents `X.Y` as a `MemberExpression`.
///
/// Where there are more parts e.g. `interface I extends X.Y.Z {}`, the `TSQualifiedName`s (Oxc)
/// or `MemberExpression`s (TS-ESTree) are nested.
#[ast_meta]
#[estree(
    ts_type = "Expression",
    raw_deser = "
        var expression = DESER[TSTypeName](POS_OFFSET.type_name, PARENT_NODE);
        if (DESER[u8](POS_OFFSET.type_name) === DISCRIMINANT<TSTypeName>(QualifiedName)) {
            var object = expression.left;
            var { right } = expression;
            // Not called `start` and `end`, as the struct's deserializer has vars of those names
            var memberStart, memberEnd;
            var previous = expression = {
                type: 'MemberExpression',
                object,
                property: right,
                optional: false,
                computed: false,
                start: memberStart = expression.start,
                end: memberEnd = expression.end,
                ...(RANGE && { range: [memberStart, memberEnd] }),
                ...(PARENT && { parent: PARENT_NODE }),
            };

            var left;

            if (PARENT) right.parent = previous;

            while (true) {
                if (object.type !== 'TSQualifiedName') {
                    if (PARENT) object.parent = previous;
                    break;
                }

                left = object.left;
                right = object.right;
                previous = previous.object = {
                    type: 'MemberExpression',
                    object: left,
                    property: right,
                    optional: false,
                    computed: false,
                    start: memberStart = object.start,
                    end: memberEnd = object.end,
                    ...(RANGE && { range: [memberStart, memberEnd] }),
                    ...(PARENT && { parent: previous }),
                };

                if (PARENT) right.parent = previous;

                object = left;
            }
        }
        expression
    "
)]
pub struct TSInterfaceHeritageExpression<'a, 'b>(pub &'b TSInterfaceHeritage<'a>);

impl ESTree for TSInterfaceHeritageExpression<'_, '_> {
    #[inline] // Because it just delegates
    fn serialize<S: Serializer>(&self, serializer: S) {
        TSTypeNameAsMemberExpression(&self.0.type_name).serialize(serializer);
    }
}

struct TSTypeNameAsMemberExpression<'a, 'b>(&'b TSTypeName<'a>);

impl ESTree for TSTypeNameAsMemberExpression<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        match self.0 {
            TSTypeName::IdentifierReference(ident) => {
                ident.serialize(serializer);
            }
            TSTypeName::QualifiedName(name) => {
                // Convert to `TSQualifiedName` to `MemberExpression`.
                // Recursively convert `left` to `MemberExpression` too if it's a `TSQualifiedName`.
                let mut state = serializer.serialize_struct();
                state.serialize_field("type", &JsonSafeString("MemberExpression"));
                state.serialize_field("object", &TSTypeNameAsMemberExpression(&name.left));
                state.serialize_field("property", &name.right);
                state.serialize_field("optional", &false);
                state.serialize_field("computed", &false);
                state.serialize_span(name.span);
                state.end();
            }
            TSTypeName::ThisExpression(e) => {
                e.serialize(serializer);
            }
        }
    }
}

/// Serializer for `parameters` field of `TSIndexSignature`.
///
/// The Rust AST stores the single parameter required by the TypeScript grammar directly, while
/// TS-ESTree represents it as a one-element array.
#[ast_meta]
#[estree(
    ts_type = "Array<TSIndexSignatureName>",
    raw_deser = "[DESER[TSIndexSignatureName](POS_OFFSET.parameter, PARENT_NODE)]"
)]
pub struct TSIndexSignatureParameters<'a, 'b>(pub &'b TSIndexSignature<'a>);

impl ESTree for TSIndexSignatureParameters<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let mut seq = serializer.serialize_sequence();
        seq.serialize_element(&self.0.parameter);
        seq.end();
    }
}

/// Serializer for `params` field of `TSCallSignatureDeclaration`.
///
/// Add `this_param` to start of the `params` array.
#[ast_meta]
#[estree(
    ts_type = "ParamPattern[]",
    raw_deser = "
        var params = DESER[Box<FormalParameters>](POS_OFFSET.params, PARENT_NODE);
        // This is an `Option<Box<TSThisParameter>>`. 0 means `None`.
        var thisParamPtr = DESER[i32](POS_OFFSET.this_param);
        if (thisParamPtr !== 0) params.unshift(DESER[TSThisParameter](thisParamPtr, PARENT_NODE));
        params
    "
)]
pub struct TSCallSignatureDeclarationParams<'a, 'b>(pub &'b TSCallSignatureDeclaration<'a>);

impl ESTree for TSCallSignatureDeclarationParams<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let decl = self.0;
        Concat2(&decl.this_param, decl.params.as_ref()).serialize(serializer);
    }
}

/// Serializer for `params` field of `TSMethodSignature`.
///
/// Add `this_param` to start of the `params` array.
#[ast_meta]
#[estree(
    ts_type = "ParamPattern[]",
    raw_deser = "
        var params = DESER[Box<FormalParameters>](POS_OFFSET.params, PARENT_NODE);
        // This is an `Option<Box<TSThisParameter>>`. 0 means `None`.
        var thisParamPtr = DESER[i32](POS_OFFSET.this_param);
        if (thisParamPtr !== 0) params.unshift(DESER[TSThisParameter](thisParamPtr, PARENT_NODE));
        params
    "
)]
pub struct TSMethodSignatureParams<'a, 'b>(pub &'b TSMethodSignature<'a>);

impl ESTree for TSMethodSignatureParams<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let sig = self.0;
        Concat2(&sig.this_param, sig.params.as_ref()).serialize(serializer);
    }
}

/// Serializer for `params` field of `TSFunctionType`.
///
/// Add `this_param` to start of the `params` array.
#[ast_meta]
#[estree(
    ts_type = "ParamPattern[]",
    raw_deser = "
        var params = DESER[Box<FormalParameters>](POS_OFFSET.params, PARENT_NODE);
        // This is an `Option<Box<TSThisParameter>>`. 0 means `None`.
        var thisParamPtr = DESER[i32](POS_OFFSET.this_param);
        if (thisParamPtr !== 0) params.unshift(DESER[TSThisParameter](thisParamPtr, PARENT_NODE));
        params
    "
)]
pub struct TSFunctionTypeParams<'a, 'b>(pub &'b TSFunctionType<'a>);

impl ESTree for TSFunctionTypeParams<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let fn_type = self.0;
        Concat2(&fn_type.this_param, fn_type.params.as_ref()).serialize(serializer);
    }
}

/// Converter for [`TSParenthesizedType`].
///
/// In raw transfer, do not produce a `TSParenthesizedType` node in AST if `PRESERVE_PARENS` is false.
///
/// Not useful in `oxc-parser`, as can use parser option `preserve_parens`.
/// Required for `oxlint` plugins where we run parser with `preserve_parens` set to `true`,
/// to preserve them on Rust side, but need to remove them on JS side.
///
/// ESTree implementation is unchanged from the auto-generated version.
#[ast_meta]
#[estree(raw_deser = "
    var start, end, previousParent, node;
    if (PRESERVE_PARENS) {
        previousParent = PARENT_NODE;
        node = PARENT_NODE = {
            type: 'TSParenthesizedType',
            typeAnnotation: null,
            start: start = DESER[i32]( POS_OFFSET.span.start ),
            end: end = DESER[i32]( POS_OFFSET.span.end ),
            ...(RANGE && { range: [start, end] }),
            ...(PARENT && { parent: PARENT_NODE }),
        };
        node.typeAnnotation = DESER[TSType](POS_OFFSET.type_annotation, node);
        if (PARENT) PARENT_NODE = previousParent;
    } else {
        node = DESER[TSType](POS_OFFSET.type_annotation, PARENT_NODE);
    }
    node
")]
pub struct TSParenthesizedTypeConverter<'a, 'b>(pub &'b TSParenthesizedType<'a>);

impl ESTree for TSParenthesizedTypeConverter<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let paren_type = self.0;
        let mut state = serializer.serialize_struct();
        state.serialize_field("type", &JsonSafeString("TSParenthesizedType"));
        state.serialize_field("typeAnnotation", &paren_type.type_annotation);
        state.serialize_span(paren_type.span);
        state.end();
    }
}
