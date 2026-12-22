use std::cell::Cell;

use oxc_ast_macros::ast_meta;
use oxc_estree::{
    Concat2, ConcatElement, ESTree, JsonSafeString, SequenceSerializer, Serializer,
    StructSerializer,
};
use oxc_span::{GetSpan, SPAN, Span};
use oxc_str::{Ident, static_ident};
use oxc_syntax::node::NodeId;

use crate::ast::*;

use super::{EmptyArray, Null};

/// Preserve ESTree's nullable `superClass` field while the Rust AST groups class heritage.
#[ast_meta]
#[estree(
    ts_type = "Expression | null",
    raw_deser = "DESER[Option<Expression>](POS_OFFSET.heritage, PARENT_NODE)"
)]
pub struct ClassSuperClass<'a, 'b>(pub &'b Class<'a>);

impl ESTree for ClassSuperClass<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        self.0.heritage_expression().serialize(serializer);
    }
}

/// Preserve TS-ESTree's nullable `superTypeArguments` field while the Rust AST groups class
/// heritage.
#[ast_meta]
#[estree(
    ts_type = "TSTypeParameterInstantiation | null",
    raw_deser = "THIS.superClass === null ? null : DESER[Option<Box<TSTypeParameterInstantiation>>]((POS + (OFFSET.heritage + OFFSET<ClassHeritage>.type_arguments)) | 0, PARENT_NODE)"
)]
#[ts]
pub struct ClassSuperTypeArguments<'a, 'b>(pub &'b Class<'a>);

impl ESTree for ClassSuperTypeArguments<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        self.0.heritage_type_arguments().serialize(serializer);
    }
}

// ----------------------------------------
// Meta properties
// ----------------------------------------

/// Serializer for `meta` field of [`ImportMeta`].
///
/// Field does not exist in Oxc AST.
/// In ESTree, is `import` identifier with span covering first 6 bytes of the [`ImportMeta`].
#[ast_meta]
#[estree(
    ts_type = "IdentifierName",
    raw_deser = "
        var importEnd = THIS.end === 0 ? 0 : ((THIS.start + 6) | 0);
        INLINING_BARRIER();
        var importIdent = {
            type: 'Identifier',
            ...(IS_TS && { decorators: [] }),
            name: 'import',
            ...(IS_TS && { optional: false, typeAnnotation: null }),
            start: THIS.start,
            end: importEnd,
            ...(RANGE && { range: [THIS.start, importEnd] }),
            ...(PARENT && { parent: PARENT_NODE }),
        };
        importIdent
    "
)]
pub struct ImportMetaMeta<'b>(pub &'b ImportMeta);

impl ESTree for ImportMetaMeta<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let mut span = self.0.span;
        if span != SPAN {
            span.end = span.start + 6;
        }

        serialize_meta_property_identifier(serializer, span, static_ident!("import"));
    }
}

/// Serializer for `property` field of [`ImportMeta`].
///
/// Field does not exist in Oxc AST.
/// In ESTree, is `meta` identifier with span covering last 4 bytes of the [`ImportMeta`].
#[ast_meta]
#[estree(
    ts_type = "IdentifierName",
    raw_deser = "
        var metaStart = THIS.end === 0 ? 0 : ((THIS.end - 4) | 0);
        INLINING_BARRIER();
        var metaIdent = {
            type: 'Identifier',
            ...(IS_TS && { decorators: [] }),
            name: 'meta',
            ...(IS_TS && { optional: false, typeAnnotation: null }),
            start: metaStart,
            end: THIS.end,
            ...(RANGE && { range: [metaStart, THIS.end] }),
            ...(PARENT && { parent: PARENT_NODE }),
        };
        metaIdent
    "
)]
pub struct ImportMetaProperty<'b>(pub &'b ImportMeta);

impl ESTree for ImportMetaProperty<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let mut span = self.0.span;
        if span != SPAN {
            span.start = span.end - 4;
        }

        serialize_meta_property_identifier(serializer, span, static_ident!("meta"));
    }
}

/// Serializer for `meta` field of [`NewTarget`].
///
/// Field does not exist in Oxc AST.
/// In ESTree, is `new` identifier with span covering first 3 bytes of the [`NewTarget`].
#[ast_meta]
#[estree(
    ts_type = "IdentifierName",
    raw_deser = "
        var newEnd = THIS.end === 0 ? 0 : ((THIS.start + 3) | 0);
        INLINING_BARRIER();
        var newIdent = {
            type: 'Identifier',
            ...(IS_TS && { decorators: [] }),
            name: 'new',
            ...(IS_TS && { optional: false, typeAnnotation: null }),
            start: THIS.start,
            end: newEnd,
            ...(RANGE && { range: [THIS.start, newEnd] }),
            ...(PARENT && { parent: PARENT_NODE }),
        };
        newIdent
    "
)]
pub struct NewTargetMeta<'b>(pub &'b NewTarget);

impl ESTree for NewTargetMeta<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let mut span = self.0.span;
        if span != SPAN {
            span.end = span.start + 3;
        }

        serialize_meta_property_identifier(serializer, span, static_ident!("new"));
    }
}

/// Serializer for `property` field of [`NewTarget`].
///
/// Field does not exist in Oxc AST.
/// In ESTree, is `target` identifier with span covering last 6 bytes of the [`NewTarget`].
#[ast_meta]
#[estree(
    ts_type = "IdentifierName",
    raw_deser = "
        var targetStart = THIS.end === 0 ? 0 : ((THIS.end - 6) | 0);
        INLINING_BARRIER();
        var targetIdent = {
            type: 'Identifier',
            ...(IS_TS && { decorators: [] }),
            name: 'target',
            ...(IS_TS && { optional: false, typeAnnotation: null }),
            start: targetStart,
            end: THIS.end,
            ...(RANGE && { range: [targetStart, THIS.end] }),
            ...(PARENT && { parent: PARENT_NODE }),
        };
        targetIdent
    "
)]
pub struct NewTargetProperty<'b>(pub &'b NewTarget);

impl ESTree for NewTargetProperty<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let mut span = self.0.span;
        if span != SPAN {
            span.start = span.end - 6;
        }

        serialize_meta_property_identifier(serializer, span, static_ident!("target"));
    }
}

fn serialize_meta_property_identifier<S: Serializer>(serializer: S, span: Span, name: Ident<'_>) {
    IdentifierName { node_id: Cell::new(NodeId::DUMMY), span, name }.serialize(serializer);
}

// ----------------------------------------
// Binding patterns and function params
// ----------------------------------------

struct BindingPatternKindAndTsFields<'a, 'b> {
    kind: &'b BindingPattern<'a>,
    decorators: Option<&'b [Decorator<'a>]>,
    optional: bool,
    type_annotation: Option<&'b TSTypeAnnotation<'a>>,
    override_span: Option<Span>,
}

impl ESTree for BindingPatternKindAndTsFields<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let mut state = serializer.serialize_struct();

        let mut span = match &self.kind {
            BindingPattern::BindingIdentifier(ident) => {
                state.serialize_field("type", &JsonSafeString("Identifier"));
                if let Some(d) = &self.decorators {
                    state.serialize_ts_field("decorators", d);
                }
                state.serialize_field("name", &JsonSafeString(ident.name.as_str()));
                ident.span
            }
            BindingPattern::ObjectPattern(object) => {
                state.serialize_field("type", &JsonSafeString("ObjectPattern"));
                if let Some(d) = &self.decorators {
                    state.serialize_ts_field("decorators", d);
                }
                state.serialize_field("properties", &Concat2(&object.properties, &object.rest));
                object.span
            }
            BindingPattern::ArrayPattern(array) => {
                state.serialize_field("type", &JsonSafeString("ArrayPattern"));
                if let Some(d) = &self.decorators {
                    state.serialize_ts_field("decorators", d);
                }
                state.serialize_field("elements", &Concat2(&array.elements, &array.rest));
                array.span
            }
            BindingPattern::AssignmentPattern(assignment) => {
                state.serialize_field("type", &JsonSafeString("AssignmentPattern"));
                if let Some(d) = &self.decorators {
                    state.serialize_ts_field("decorators", d);
                }
                // Serialize left with decorators in TS mode
                state.serialize_field(
                    "left",
                    &BindingPatternKindAndTsFields {
                        kind: &assignment.left,
                        decorators: Some(&[]),
                        optional: false,
                        type_annotation: None,
                        override_span: None,
                    },
                );
                state.serialize_field("right", &assignment.right);
                assignment.span
            }
        };

        state.serialize_ts_field("optional", &self.optional);
        state.serialize_ts_field("typeAnnotation", &self.type_annotation);

        if let Some(override_span) = self.override_span {
            span = override_span;
        } else if state.include_ts_fields()
            && let Some(type_annotation) = self.type_annotation
        {
            span = span.merge(type_annotation.span);
        }

        state.serialize_span(span);

        state.end();
    }
}

/// Converter for `id` field of [`VariableDeclarator`].
///
/// Merges `type_annotation` from the parent into the binding pattern.
#[ast_meta]
#[estree(
    ts_type = "BindingPattern",
    raw_deser = "
        var pattern = DESER[BindingPattern](POS_OFFSET.id, PARENT_NODE);
        if (IS_TS) {
            // This is an `Option<Box<TSTypeAnnotation>>`. 0 means `None`.
            var typeAnnotationPtr = DESER[i32](POS_OFFSET.type_annotation);
            if (typeAnnotationPtr !== 0) {
                // Not called `previousParent`, as `VariableDeclarator`'s deserializer
                // has a var of that name
                var outerParent = PARENT_NODE;
                if (PARENT) PARENT_NODE = pattern;
                var typeAnnotation
                    = pattern.typeAnnotation
                    = DESER[TSTypeAnnotation](typeAnnotationPtr, pattern);
                if (RANGE) {
                    pattern.range[1] = pattern.end = typeAnnotation.end;
                } else {
                    pattern.end = typeAnnotation.end;
                }
                if (PARENT) PARENT_NODE = outerParent;
            }
        }
        pattern
    "
)]
pub struct VariableDeclaratorId<'a, 'b>(pub &'b VariableDeclarator<'a>);

impl ESTree for VariableDeclaratorId<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        BindingPatternKindAndTsFields {
            kind: &self.0.id,
            decorators: Some(&[]),
            optional: false,
            type_annotation: self.0.type_annotation.as_deref(),
            override_span: None,
        }
        .serialize(serializer);
    }
}

/// Converter for [`CatchParameter`].
///
/// Serializes as the pattern with type annotation if in TS mode.
#[ast_meta]
#[estree(
    ts_type = "BindingPattern",
    raw_deser = "
        var pattern = DESER[BindingPattern](POS_OFFSET.pattern, PARENT_NODE);
        if (IS_TS) {
            // This is an `Option<Box<TSTypeAnnotation>>`. 0 means `None`.
            var typeAnnotationPtr = DESER[i32](POS_OFFSET.type_annotation);
            if (typeAnnotationPtr !== 0) {
                var previousParent = PARENT_NODE;
                if (PARENT) PARENT_NODE = pattern;
                var typeAnnotation
                    = pattern.typeAnnotation
                    = DESER[TSTypeAnnotation](typeAnnotationPtr, pattern);
                if (RANGE) {
                    pattern.range[1] = pattern.end = typeAnnotation.end;
                } else {
                    pattern.end = typeAnnotation.end;
                }
                if (PARENT) PARENT_NODE = previousParent;
            }
        }
        pattern
    "
)]
pub struct CatchParameterConverter<'a, 'b>(pub &'b CatchParameter<'a>);

impl ESTree for CatchParameterConverter<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        BindingPatternKindAndTsFields {
            kind: &self.0.pattern,
            decorators: Some(&[]),
            optional: false,
            type_annotation: self.0.type_annotation.as_deref(),
            override_span: None,
        }
        .serialize(serializer);
    }
}

/// Converter for `FormalParameters`.
///
/// Combine `items` and `rest` fields. Convert `rest` field.
#[ast_meta]
#[estree(
    ts_type = "ParamPattern[]",
    raw_deser = "
        var params = DESER[Vec<FormalParameter>](POS_OFFSET.items, PARENT_NODE);
        pos = DESER[i32](POS_OFFSET.rest);
        if (pos !== 0) {
            var start, end, decorators,
                previousParent = PARENT_NODE,
                rest = PARENT_NODE = {
                    type: 'RestElement',
                    ...(IS_TS && { decorators: [] }),
                    argument: null,
                    ...(IS_TS && {
                        optional: false,
                        typeAnnotation: null,
                        value: null,
                    }),
                    start: start = DESER[i32]( POS_OFFSET<FormalParameterRest>.rest.span.start ),
                    end: end = DESER[i32]( POS_OFFSET<FormalParameterRest>.rest.span.end ),
                    ...(RANGE && { range: [start, end] }),
                    ...(PARENT && { parent: previousParent }),
                };
            rest.argument = DESER[BindingPattern]( POS_OFFSET<FormalParameterRest>.rest.argument, rest );
            if (IS_TS) {
                // `rest` already has `decorators: []`. Only replace it if there are any decorators.
                if (DESER[i32](POS_OFFSET<FormalParameterRest>.decorators.len) !== 0) {
                    decorators = rest.decorators = DESER[Vec<Decorator>](
                        POS_OFFSET<FormalParameterRest>.decorators, rest
                    );
                    if (RANGE) {
                        rest.range[0] = rest.start = decorators[0].start;
                    } else {
                        rest.start = decorators[0].start;
                    }
                }
                // This is an `Option<Box<TSTypeAnnotation>>`. 0 means `None`.
                var typeAnnotationPtr = DESER[i32](POS_OFFSET<FormalParameterRest>.type_annotation);
                if (typeAnnotationPtr !== 0) {
                    var typeAnnotation
                        = rest.typeAnnotation
                        = DESER[TSTypeAnnotation](typeAnnotationPtr, rest);
                    if (RANGE) {
                        rest.range[1] = rest.end = typeAnnotation.end;
                    } else {
                        rest.end = typeAnnotation.end;
                    }
                }
            }
            params.push(rest);
            if (PARENT) PARENT_NODE = previousParent;
        }
        params
    "
)]
pub struct FormalParametersConverter<'a, 'b>(pub &'b FormalParameters<'a>);

impl ESTree for FormalParametersConverter<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let mut seq = serializer.serialize_sequence();
        self.0.push_to_sequence(&mut seq);
        seq.end();
    }
}

impl ConcatElement for FormalParameters<'_> {
    fn push_to_sequence<S: SequenceSerializer>(&self, seq: &mut S) {
        self.items.push_to_sequence(seq);
        if let Some(rest) = &self.rest {
            seq.serialize_element(rest.as_ref());
        }
    }
}

impl ESTree for FormalParameterRest<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let rest = self;
        let mut state = serializer.serialize_struct();
        state.serialize_field("type", &JsonSafeString("RestElement"));
        state.serialize_ts_field("decorators", &rest.decorators);
        state.serialize_field("argument", &rest.rest.argument);
        state.serialize_ts_field("optional", &false);
        state.serialize_ts_field("typeAnnotation", &rest.type_annotation);
        state.serialize_ts_field("value", &Null(()));
        state.serialize_span(rest.span);
        state.end();
    }
}

/// Converter for `FormalParameter`.
///
/// In TS-ESTree AST, if `accessibility` is `Some`, or `readonly` or `override` is `true`,
/// is serialized as `TSParameterProperty` instead, which has a different object shape.
#[ast_meta]
#[estree(
    ts_type = "FormalParameter | TSParameterProperty",
    raw_deser = "
        // Variables used only in TS or only in JS AST are declared here, not in the blocks
        // which use them, so the minifier can remove them when it removes those blocks
        var param, start, end, accessibility, readonly, override, optional, leftTypeAnnotation,
            typeAnnotation, pattern, initializer, assignStart, assignEnd, assignParam,
            patternTypeAnnotation, paramOptional, paramTypeAnnotation;
        var previousParent = PARENT_NODE;
        var hasInitializer = DESER[i32](POS_OFFSET.initializer) !== 0;

        // In TS AST, patterns already have `decorators: []`, `optional: false` and
        // `typeAnnotation: null`. Only set those fields on a pattern if they have other values.
        // `type_annotation` is an `Option<Box<TSTypeAnnotation>>`. 0 means `None`.
        // Read the pointer, rather than deserializing the `Option`, so `parent` is only set
        // if there's a type annotation.
        if (IS_TS) {
            accessibility = DESER[Option<TSAccessibility>](POS_OFFSET.accessibility);
            readonly = DESER[bool](POS_OFFSET.readonly);
            override = DESER[bool](POS_OFFSET.override);
            if (accessibility === null && !readonly && !override) {
                optional = DESER[bool](POS_OFFSET.optional);

                if (hasInitializer) {
                    param = PARENT_NODE = {
                        type: 'AssignmentPattern',
                        decorators: null,
                        left: null,
                        right: null,
                        optional,
                        typeAnnotation: null,
                        start: start = DESER[i32]( POS_OFFSET.span.start ),
                        end: end = DESER[i32]( POS_OFFSET.span.end ),
                        ...(RANGE && { range: [start, end] }),
                        ...(PARENT && { parent: previousParent }),
                    };
                    param.decorators = DESER[Vec<Decorator>](POS_OFFSET.decorators, param);
                    pattern = param.left = DESER[BindingPattern](POS_OFFSET.pattern, param);
                    var typeAnnotationPtr = DESER[i32](POS_OFFSET.type_annotation);
                    if (typeAnnotationPtr !== 0) {
                        if (PARENT) PARENT_NODE = pattern;
                        leftTypeAnnotation
                            = pattern.typeAnnotation
                            = DESER[TSTypeAnnotation](typeAnnotationPtr, pattern);
                        if (RANGE) {
                            pattern.range[1] = pattern.end = leftTypeAnnotation.end;
                        } else {
                            pattern.end = leftTypeAnnotation.end;
                        }
                        if (PARENT) PARENT_NODE = param;
                    }
                    param.right = DESER[Option<Box<Expression>>](POS_OFFSET.initializer, param);
                } else {
                    param = DESER[BindingPattern](POS_OFFSET.pattern, PARENT_NODE);
                    if (DESER[i32](POS_OFFSET.decorators.len) !== 0) {
                        if (PARENT) PARENT_NODE = param;
                        param.decorators = DESER[Vec<Decorator>](POS_OFFSET.decorators, param);
                        if (PARENT) PARENT_NODE = previousParent;
                    }
                    param.optional = optional;
                    var typeAnnotationPtr = DESER[i32](POS_OFFSET.type_annotation);
                    if (typeAnnotationPtr !== 0) {
                        if (PARENT) PARENT_NODE = param;
                        typeAnnotation
                            = param.typeAnnotation
                            = DESER[TSTypeAnnotation](typeAnnotationPtr, param);
                        if (RANGE) {
                            param.range[1] = param.end = typeAnnotation.end;
                        } else {
                            param.end = typeAnnotation.end;
                        }
                        if (PARENT) PARENT_NODE = previousParent;
                    } else if (optional) {
                        if (RANGE) {
                            param.range[1] = param.end = DESER[i32]( POS_OFFSET.span.end );
                        } else {
                            param.end = DESER[i32]( POS_OFFSET.span.end );
                        }
                    }
                }
            } else {
                param = PARENT_NODE = {
                    type: 'TSParameterProperty',
                    accessibility,
                    decorators: null,
                    override,
                    parameter: null,
                    readonly,
                    static: false,
                    start: start = DESER[i32]( POS_OFFSET.span.start ),
                    end: end = DESER[i32]( POS_OFFSET.span.end ),
                    ...(RANGE && { range: [start, end] }),
                    ...(PARENT && { parent: previousParent }),
                };
                param.decorators = DESER[Vec<Decorator>](POS_OFFSET.decorators, param);
                if (hasInitializer) {
                    pattern = DESER[BindingPattern](POS_OFFSET.pattern, param);
                    initializer = DESER[Option<Box<Expression>>](POS_OFFSET.initializer, param);
                    assignParam = PARENT_NODE = {
                        type: 'AssignmentPattern',
                        decorators: [],
                        left: null,
                        right: null,
                        optional: false,
                        typeAnnotation: null,
                        start: assignStart = pattern.start,
                        end: assignEnd = initializer.end,
                        ...(RANGE && { range: [assignStart, assignEnd] }),
                        ...(PARENT && { parent: param }),
                    };
                    assignParam.left = pattern;
                    if (PARENT) pattern.parent = assignParam;
                    var typeAnnotationPtr = DESER[i32](POS_OFFSET.type_annotation);
                    if (typeAnnotationPtr !== 0) {
                        if (PARENT) PARENT_NODE = pattern;
                        patternTypeAnnotation
                            = pattern.typeAnnotation
                            = DESER[TSTypeAnnotation](typeAnnotationPtr, pattern);
                        if (RANGE) {
                            pattern.range[1] = pattern.end = patternTypeAnnotation.end;
                        } else {
                            pattern.end = patternTypeAnnotation.end;
                        }
                        if (PARENT) PARENT_NODE = assignParam;
                    }
                    assignParam.right = initializer;
                    if (PARENT && initializer !== null) initializer.parent = assignParam;
                    param.parameter = assignParam;
                } else {
                    pattern = param.parameter = DESER[BindingPattern](POS_OFFSET.pattern, param);
                    paramOptional = DESER[bool](POS_OFFSET.optional);
                    pattern.optional = paramOptional;
                    var typeAnnotationPtr = DESER[i32](POS_OFFSET.type_annotation);
                    if (typeAnnotationPtr !== 0) {
                        if (PARENT) PARENT_NODE = pattern;
                        paramTypeAnnotation
                            = pattern.typeAnnotation
                            = DESER[TSTypeAnnotation](typeAnnotationPtr, pattern);
                        if (RANGE) {
                            pattern.range[1] = pattern.end = paramTypeAnnotation.end;
                        } else {
                            pattern.end = paramTypeAnnotation.end;
                        }
                        if (PARENT) PARENT_NODE = param;
                    } else if (paramOptional) {
                        if (RANGE) {
                            pattern.range[1] = pattern.end = DESER[i32]( POS_OFFSET.span.end );
                        } else {
                            pattern.end = DESER[i32]( POS_OFFSET.span.end );
                        }
                    }
                }
            }
        } else {
            if (hasInitializer) {
                param = PARENT_NODE = {
                    type: 'AssignmentPattern',
                    left: null,
                    right: null,
                    start: start = DESER[i32]( POS_OFFSET.span.start ),
                    end: end = DESER[i32]( POS_OFFSET.span.end ),
                    ...(RANGE && { range: [start, end] }),
                    ...(PARENT && { parent: previousParent }),
                };
                param.left = DESER[BindingPattern](POS_OFFSET.pattern, param);
                param.right = DESER[Option<Box<Expression>>](POS_OFFSET.initializer, param);
            } else {
                param = DESER[BindingPattern](POS_OFFSET.pattern, PARENT_NODE);
            }
        }
        if (PARENT) PARENT_NODE = previousParent;
        param
    "
)]
pub struct FormalParameterConverter<'a, 'b>(pub &'b FormalParameter<'a>);

impl ESTree for FormalParameterConverter<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let param = self.0;

        if serializer.include_ts_fields() {
            if param.has_modifier() {
                let mut state = serializer.serialize_struct();
                state.serialize_field("type", &JsonSafeString("TSParameterProperty"));
                state.serialize_field("accessibility", &param.accessibility);
                state.serialize_field("decorators", &param.decorators);
                state.serialize_field("override", &param.r#override);

                if let Some(init) = &param.initializer {
                    let pattern_span = param.pattern.span();
                    let left_span_end =
                        param.type_annotation.as_ref().map_or(pattern_span.end, |ta| ta.span.end);
                    let assignment_span = Span::new(pattern_span.start, init.span().end);

                    state.serialize_field(
                        "parameter",
                        &TSParameterPropertyAssignmentPattern {
                            param,
                            init,
                            left_span: Span::new(pattern_span.start, left_span_end),
                            assignment_span,
                        },
                    );
                } else {
                    let override_span = if param.optional {
                        let pattern_span = param.pattern.span();
                        let end =
                            param.type_annotation.as_ref().map_or(param.span.end, |ta| ta.span.end);
                        Some(Span::new(pattern_span.start, end))
                    } else {
                        None
                    };
                    state.serialize_field(
                        "parameter",
                        &BindingPatternKindAndTsFields {
                            kind: &param.pattern,
                            decorators: Some(&[]),
                            optional: param.optional,
                            type_annotation: param.type_annotation.as_deref(),
                            override_span,
                        },
                    );
                }

                state.serialize_field("readonly", &param.readonly);
                state.serialize_field("static", &false);
                state.serialize_span(param.span);
                state.end();
            } else if let Some(init) = &param.initializer {
                let mut state = serializer.serialize_struct();
                state.serialize_field("type", &JsonSafeString("AssignmentPattern"));
                state.serialize_field("decorators", &param.decorators);
                state.serialize_field(
                    "left",
                    &BindingPatternKindAndTsFields {
                        kind: &param.pattern,
                        decorators: Some(&[]),
                        optional: false,
                        type_annotation: param.type_annotation.as_deref(),
                        override_span: None,
                    },
                );
                state.serialize_field("right", init);
                state.serialize_field("optional", &param.optional);
                state.serialize_field("typeAnnotation", &Null(()));
                state.serialize_span(param.span);
                state.end();
            } else {
                BindingPatternKindAndTsFields {
                    kind: &param.pattern,
                    decorators: Some(&param.decorators),
                    optional: param.optional,
                    type_annotation: param.type_annotation.as_deref(),
                    override_span: if param.optional { Some(param.span) } else { None },
                }
                .serialize(serializer);
            }
        } else if let Some(init) = &param.initializer {
            let mut state = serializer.serialize_struct();
            state.serialize_field("type", &JsonSafeString("AssignmentPattern"));
            state.serialize_field("left", &param.pattern);
            state.serialize_field("right", init);
            state.serialize_span(param.span);
            state.end();
        } else {
            param.pattern.serialize(serializer);
        }
    }
}

struct TSParameterPropertyAssignmentPattern<'a, 'b> {
    param: &'b FormalParameter<'a>,
    init: &'b Expression<'a>,
    left_span: Span,
    assignment_span: Span,
}

impl ESTree for TSParameterPropertyAssignmentPattern<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let mut state = serializer.serialize_struct();
        state.serialize_field("type", &JsonSafeString("AssignmentPattern"));
        state.serialize_field("decorators", &EmptyArray(()));
        state.serialize_field(
            "left",
            &BindingPatternKindAndTsFields {
                kind: &self.param.pattern,
                decorators: Some(&[]),
                optional: false,
                type_annotation: self.param.type_annotation.as_deref(),
                override_span: Some(self.left_span),
            },
        );
        state.serialize_field("right", self.init);
        state.serialize_field("optional", &false);
        state.serialize_field("typeAnnotation", &Null(()));
        state.serialize_span(self.assignment_span);
        state.end();
    }
}

/// Serializer for `params` field of `Function`.
///
/// In TS-ESTree, this adds `this_param` to start of the `params` array.
#[ast_meta]
#[estree(
    ts_type = "ParamPattern[]",
    raw_deser = "
        var params = DESER[Box<FormalParameters>](POS_OFFSET.params, PARENT_NODE);
        if (IS_TS) {
            // This is an `Option<Box<TSThisParameter>>`. 0 means `None`.
            var thisParamPtr = DESER[i32](POS_OFFSET.this_param);
            if (thisParamPtr !== 0) params.unshift(DESER[TSThisParameter](thisParamPtr, PARENT_NODE));
        }
        params
    "
)]
pub struct FunctionParams<'a, 'b>(pub &'b Function<'a>);

impl ESTree for FunctionParams<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let func = self.0;
        if serializer.include_ts_fields() {
            Concat2(&func.this_param, func.params.as_ref()).serialize(serializer);
        } else {
            func.params.serialize(serializer);
        }
    }
}

// ----------------------------------------
// Import / export
// ----------------------------------------

/// Serializer for `specifiers` field of `ImportDeclaration`.
///
/// Serialize `specifiers` as an empty array if it's `None`.
#[ast_meta]
#[estree(
    ts_type = "Array<ImportDeclarationSpecifier>",
    raw_deser = "
        // This is an `Option<Vec<ImportDeclarationSpecifier>>`. 0 means `None`.
        DESER[i32](POS_OFFSET.specifiers) === 0 ? [] : DESER[Vec<ImportDeclarationSpecifier>](POS_OFFSET.specifiers, PARENT_NODE)
    "
)]
pub struct ImportDeclarationSpecifiers<'a, 'b>(pub &'b ImportDeclaration<'a>);

impl ESTree for ImportDeclarationSpecifiers<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        if let Some(specifiers) = &self.0.specifiers {
            specifiers.serialize(serializer);
        } else {
            EmptyArray(()).serialize(serializer);
        }
    }
}

// Serializers for `with_clause` field of `ImportDeclaration`, `ExportFromDeclaration`,
// and `ExportAllDeclaration` (which are renamed to `attributes` in ESTree AST).
//
// Serialize only the `with_entries` field of `WithClause`, and serialize `None` as empty array (`[]`).
//
// https://github.com/estree/estree/blob/master/es2025.md#importdeclaration
// https://github.com/estree/estree/blob/master/es2025.md#exportnameddeclaration

#[ast_meta]
#[estree(
    ts_type = "Array<ImportAttribute>",
    raw_deser = "
        var withClausePos = DESER[i32](POS_OFFSET.with_clause);
        withClausePos === 0 ? [] : DESER[Vec<ImportAttribute>]((withClausePos + OFFSET<WithClause>.with_entries) | 0, PARENT_NODE)
    "
)]
pub struct ImportDeclarationWithClause<'a, 'b>(pub &'b ImportDeclaration<'a>);

impl ESTree for ImportDeclarationWithClause<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        if let Some(with_clause) = &self.0.with_clause {
            with_clause.with_entries.serialize(serializer);
        } else {
            EmptyArray(()).serialize(serializer);
        }
    }
}

#[ast_meta]
#[estree(
    ts_type = "Array<ImportAttribute>",
    raw_deser = "
        var withClausePos = DESER[i32](POS_OFFSET.with_clause);
        withClausePos === 0 ? [] : DESER[Vec<ImportAttribute>]((withClausePos + OFFSET<WithClause>.with_entries) | 0, PARENT_NODE)
    "
)]
pub struct ExportFromDeclarationWithClause<'a, 'b>(pub &'b ExportFromDeclaration<'a>);

impl ESTree for ExportFromDeclarationWithClause<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        if let Some(with_clause) = &self.0.with_clause {
            with_clause.with_entries.serialize(serializer);
        } else {
            EmptyArray(()).serialize(serializer);
        }
    }
}

/// Serializer for the derived `exportKind` field of [`ExportDeclaration`].
///
/// `TSTypeAliasDeclaration`s and `TSInterfaceDeclaration`s are always type exports.
/// Other declarations are type exports if they have `declare` modifier.
///
/// Raw transfer deserializer identifies `TSTypeAliasDeclaration`s and `TSInterfaceDeclaration`s
/// by `Declaration`'s discriminant, rather than reading `type` of the node,
/// because reading a property of objects of many different shapes is slow.
/// `TSImportEqualsDeclaration` has no `declare` field, so its `declare` is `undefined`.
///
/// The deserializer has no preamble (variables or comments), because the field is only in TS AST,
/// and the preamble would be included in the JS deserializer too.
#[ast_meta]
#[estree(
    ts_type = "ImportOrExportKind",
    raw_deser = "(DESER[u8](POS_OFFSET.declaration) === DISCRIMINANT<Declaration>(TSTypeAliasDeclaration) || DESER[u8](POS_OFFSET.declaration) === DISCRIMINANT<Declaration>(TSInterfaceDeclaration) || THIS.declaration.declare === true) ? 'type' : 'value'"
)]
#[ts]
pub struct ExportDeclarationExportKind<'a, 'b>(pub &'b ExportDeclaration<'a>);

impl ESTree for ExportDeclarationExportKind<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        self.0.export_kind().serialize(serializer);
    }
}

#[ast_meta]
#[estree(
    ts_type = "Array<ImportAttribute>",
    raw_deser = "
        var withClausePos = DESER[i32](POS_OFFSET.with_clause);
        withClausePos === 0 ? [] : DESER[Vec<ImportAttribute>]((withClausePos + OFFSET<WithClause>.with_entries) | 0, PARENT_NODE)
    "
)]
pub struct ExportAllDeclarationWithClause<'a, 'b>(pub &'b ExportAllDeclaration<'a>);

impl ESTree for ExportAllDeclarationWithClause<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        if let Some(with_clause) = &self.0.with_clause {
            with_clause.with_entries.serialize(serializer);
        } else {
            EmptyArray(()).serialize(serializer);
        }
    }
}

// ----------------------------------------
// Misc
// ----------------------------------------

/// Serializer for the derived `expression` field of [`ArrowFunctionExpression`].
#[ast_meta]
#[estree(
    ts_type = "boolean",
    raw_deser = "DESER[u8](POS_OFFSET.body) !== DISCRIMINANT<ArrowFunctionBody>(FunctionBody)",
    raw_deser_inline
)]
pub struct ArrowFunctionExpressionExpression<'a>(pub &'a ArrowFunctionExpression<'a>);

impl ESTree for ArrowFunctionExpressionExpression<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        self.0.is_expression().serialize(serializer);
    }
}

/// Serializer for the derived `computed` field of nodes with a [`PropertyKey`] `key` field.
///
/// Computed keys are the variants of [`PropertyKey`] inherited from [`Expression`],
/// whose discriminants are all below the discriminants of [`PropertyKey`]'s own variants.
#[ast_meta]
#[estree(
    ts_type = "boolean",
    raw_deser = "DESER[u8](POS_OFFSET.key) < DISCRIMINANT<PropertyKey>(StaticIdentifier)",
    raw_deser_inline,
    raw_deser_lazy
)]
pub struct PropertyKeyComputed<T>(pub T);

macro_rules! impl_property_key_computed {
    ($($ty:ident),+ $(,)?) => {
        $(
            impl ESTree for PropertyKeyComputed<&$ty<'_>> {
                fn serialize<S: Serializer>(&self, serializer: S) {
                    self.0.key.is_computed().serialize(serializer);
                }
            }
        )+
    };
}

impl_property_key_computed!(
    ObjectProperty,
    ObjectMethodProperty,
    BindingProperty,
    MethodDefinition,
    PropertyDefinition,
    AccessorProperty,
    TSPropertySignature,
    TSMethodSignature,
);

/// Serializer for the derived `method` field of [`ObjectMethodProperty`].
#[ast_meta]
#[estree(
    ts_type = "boolean",
    raw_deser = "DESER[u8](POS_OFFSET.kind) === 0",
    raw_deser_inline,
    raw_deser_lazy
)]
pub struct ObjectMethodPropertyMethod<'a, 'b>(pub &'b ObjectMethodProperty<'a>);

impl ESTree for ObjectMethodPropertyMethod<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        (self.0.kind == ObjectMethodKind::Method).serialize(serializer);
    }
}

/// Serializer for the derived `computed` field of [`AssignmentTargetPropertyProperty`].
///
/// See [`PropertyKeyComputed`].
#[ast_meta]
#[estree(
    ts_type = "boolean",
    raw_deser = "DESER[u8](POS_OFFSET.name) < DISCRIMINANT<PropertyKey>(StaticIdentifier)",
    raw_deser_inline,
    raw_deser_lazy
)]
pub struct AssignmentTargetPropertyPropertyComputed<'a, 'b>(
    pub &'b AssignmentTargetPropertyProperty<'a>,
);

impl ESTree for AssignmentTargetPropertyPropertyComputed<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        self.0.name.is_computed().serialize(serializer);
    }
}

/// Serializer for `init` field of `AssignmentTargetPropertyIdentifier`
/// (which is renamed to `value` in ESTree AST).
#[ast_meta]
#[estree(
    ts_type = "IdentifierReference | AssignmentTargetWithDefault",
    raw_deser = "
        // Clone `key`
        var keyStart, keyEnd;
        var value = {
            type: 'Identifier',
            ...(IS_TS && { decorators: [] }),
            name: THIS.key.name,
            ...(IS_TS && {
                optional: false,
                typeAnnotation: null,
            }),
            start: keyStart = THIS.key.start,
            end: keyEnd = THIS.key.end,
            ...(RANGE && { range: [keyStart, keyEnd] }),
            ...(PARENT && { parent: PARENT_NODE }),
        };
        var init = DESER[Option<Expression>](POS_OFFSET.init, PARENT_NODE);
        if (init !== null) {
            var left = value;
            value = {
                type: 'AssignmentPattern',
                ...(IS_TS && { decorators: [] }),
                left,
                right: init,
                ...(IS_TS && {
                    optional: false,
                    typeAnnotation: null,
                }),
                start: THIS.start,
                end: THIS.end,
                ...(RANGE && { range: [THIS.start, THIS.end] }),
                ...(PARENT && { parent: PARENT_NODE }),
            };
            if (PARENT) {
                left.parent = value;
                init.parent = value;
            }
        }
        value
    "
)]
pub struct AssignmentTargetPropertyIdentifierInit<'a>(
    pub &'a AssignmentTargetPropertyIdentifier<'a>,
);

impl ESTree for AssignmentTargetPropertyIdentifierInit<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        if let Some(init) = &self.0.init {
            let mut state = serializer.serialize_struct();
            state.serialize_field("type", &JsonSafeString("AssignmentPattern"));
            state.serialize_ts_field("decorators", &EmptyArray(()));
            state.serialize_field("left", &self.0.binding);
            state.serialize_field("right", init);
            state.serialize_ts_field("optional", &false);
            state.serialize_ts_field("typeAnnotation", &Null(()));
            state.serialize_span(self.0.span);
            state.end();
        } else {
            self.0.binding.serialize(serializer);
        }
    }
}

/// Converter for [`ParenthesizedExpression`].
///
/// In raw transfer, do not produce a `ParenthesizedExpression` node in AST if `PRESERVE_PARENS` is false.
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
            type: 'ParenthesizedExpression',
            expression: null,
            start: start = DESER[i32]( POS_OFFSET.span.start ),
            end: end = DESER[i32]( POS_OFFSET.span.end ),
            ...(RANGE && { range: [start, end] }),
            ...(PARENT && { parent: PARENT_NODE }),
        };
        node.expression = DESER[Expression](POS_OFFSET.expression, node);
        if (PARENT) PARENT_NODE = previousParent;
    } else {
        node = DESER[Expression](POS_OFFSET.expression, PARENT_NODE);
    }
    node
")]
pub struct ParenthesizedExpressionConverter<'a, 'b>(pub &'b ParenthesizedExpression<'a>);

impl ESTree for ParenthesizedExpressionConverter<'_, '_> {
    fn serialize<S: Serializer>(&self, serializer: S) {
        let paren_expr = self.0;
        let mut state = serializer.serialize_struct();
        state.serialize_field("type", &JsonSafeString("ParenthesizedExpression"));
        state.serialize_field("expression", &paren_expr.expression);
        state.serialize_span(paren_expr.span);
        state.end();
    }
}
