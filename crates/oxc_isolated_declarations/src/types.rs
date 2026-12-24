use oxc_allocator::{ArenaVec, CloneIn, GetAllocator};
use oxc_ast::ast::{
    ArrayExpression, ArrayExpressionElement, ArrowFunctionExpression, Expression, Function,
    ObjectExpression, ObjectMethodKind, ObjectPropertyKind, PropertyKey, TSLiteral,
    TSMethodSignatureKind, TSSignature, TSTupleElement, TSType, TSTypeAnnotation,
    TSTypeOperatorOperator,
};
use oxc_span::{GetSpan, SPAN, Span};
use oxc_syntax::identifier::is_identifier_name;

use crate::{
    IsolatedDeclarations,
    diagnostics::{
        arrays_with_spread_elements, function_must_have_explicit_return_type,
        inferred_type_of_expression, method_must_have_explicit_return_type,
        object_with_spread_assignments, shorthand_property,
    },
    function::get_function_span,
};

impl<'a> IsolatedDeclarations<'a> {
    pub(crate) fn transform_function_to_ts_type(&self, func: &Function<'a>) -> Option<TSType<'a>> {
        let return_type = self.infer_function_return_type(func);
        if return_type.is_none() {
            self.error(function_must_have_explicit_return_type(get_function_span(func)));
        }

        let params = self.transform_formal_parameters(&func.params, false);

        return_type.map(|return_type| {
            let function = TSType::new_ts_function_type(
                func.span,
                func.type_parameters.clone_in_with_semantic_ids(self.allocator()),
                func.this_param.clone_in_with_semantic_ids(self.allocator()),
                params,
                return_type,
                self,
            );
            function.set_node_id(func.node_id());
            function
        })
    }

    pub(crate) fn transform_arrow_function_to_ts_type(
        &self,
        func: &ArrowFunctionExpression<'a>,
    ) -> Option<TSType<'a>> {
        let return_type = self.infer_arrow_function_return_type(func);

        if return_type.is_none() {
            self.error(function_must_have_explicit_return_type(Span::new(
                func.params.span.start,
                func.body.span().start + 1,
            )));
        }

        let params = self.transform_formal_parameters(&func.params, false);

        return_type.map(|return_type| {
            let function = TSType::new_ts_function_type(
                func.span,
                func.type_parameters.clone_in_with_semantic_ids(self.allocator()),
                None,
                params,
                return_type,
                self,
            );
            function.set_node_id(func.node_id());
            function
        })
    }

    /// Convert a computed property key to a static property key when possible
    fn transform_property_key(&self, key: &PropertyKey<'a>) -> PropertyKey<'a> {
        match key {
            // ["string"] -> string
            PropertyKey::StaticStringLiteral(literal) | PropertyKey::StringLiteral(literal)
                if let Some(value) = literal.value.as_str()
                    && is_identifier_name(value) =>
            {
                PropertyKey::new_static_identifier(literal.span, value, self)
            }
            // ["a-b"] -> "a-b"
            PropertyKey::StringLiteral(literal) => PropertyKey::StaticStringLiteral(
                literal.clone_in_with_semantic_ids(self.allocator()),
            ),
            // [`string`] -> string
            PropertyKey::TemplateLiteral(literal)
                if is_identifier_name(&literal.quasis[0].value.raw) =>
            {
                PropertyKey::new_static_identifier(*literal.span, literal.quasis[0].value.raw, self)
            }
            // [100] -> 100
            PropertyKey::NumericLiteral(literal) if literal.value.is_finite() => {
                PropertyKey::StaticNumericLiteral(
                    literal.clone_in_with_semantic_ids(self.allocator()),
                )
            }
            _ => key.clone_in_with_semantic_ids(self.allocator()),
        }
    }

    /// Transform object expression to TypeScript type
    /// ```ts
    /// export const obj = {
    ///  doThing<K extends string>(_k: K): Foo<K> {
    ///    return {} as any;
    ///  },
    /// };
    /// // to
    /// export declare const obj: {
    ///   doThing<K extends string>(_k: K): Foo<K>;
    /// };
    /// ```
    pub fn transform_object_expression_to_ts_type(
        &self,
        expr: &ObjectExpression<'a>,
        is_const: bool,
    ) -> TSType<'a> {
        // The span of accessors that cannot infer the type.
        let mut accessor_spans = Vec::new();
        // If either a setter or getter is inferred, the PropertyKey will be added.
        // Use `Vec` rather than `HashSet` because the `PropertyKey` doesn't support
        // `Hash` trait, fortunately, the number of accessors is small.
        let mut accessor_inferred: Vec<&PropertyKey<'a>> = Vec::new();

        let members = ArenaVec::from_iter_in(
            expr.properties.iter().filter_map(|property| match property {
                ObjectPropertyKind::ObjectProperty(object) => {
                    if object.key.is_computed() && self.report_property_key(&object.key) {
                        return None;
                    }

                    if object.shorthand {
                        self.error(shorthand_property(object.span));
                        return None;
                    }

                    let type_annotation = if is_const {
                        self.transform_const_expression_to_ts_type(&object.value)
                    } else {
                        self.infer_type_from_expression(&object.value)
                    };
                    let Some(type_annotation) = type_annotation else {
                        self.error(inferred_type_of_expression(object.value.span()));
                        return None;
                    };

                    let type_annotation = TSTypeAnnotation::boxed(SPAN, type_annotation, self);
                    let key = self.transform_property_key(&object.key);
                    let signature = TSSignature::new_ts_property_signature(
                        object.span,
                        false,
                        is_const,
                        key,
                        Some(type_annotation),
                        self,
                    );
                    signature.set_node_id(object.node_id());
                    Some(signature)
                }
                ObjectPropertyKind::MethodProperty(object) => {
                    if object.key.is_computed() && self.report_property_key(&object.key) {
                        return None;
                    }

                    let key = &object.key;
                    let function = &object.value;

                    let (type_annotation, readonly) = match object.kind {
                        ObjectMethodKind::Method if !is_const => {
                            let return_type = self.infer_function_return_type(function);
                            if return_type.is_none() {
                                self.error(method_must_have_explicit_return_type(key.span()));
                            }
                            let params = self.transform_formal_parameters(&function.params, false);
                            let key = self.transform_property_key(key);

                            let signature = TSSignature::new_ts_method_signature(
                                object.span,
                                key,
                                false,
                                TSMethodSignatureKind::Method,
                                function
                                    .type_parameters
                                    .clone_in_with_semantic_ids(self.allocator()),
                                function.this_param.clone_in_with_semantic_ids(self.allocator()),
                                params,
                                return_type,
                                self,
                            );
                            signature.set_node_id(object.node_id());
                            return Some(signature);
                        }
                        ObjectMethodKind::Method => {
                            let Some(type_annotation) =
                                self.transform_function_to_ts_type(function)
                            else {
                                self.error(inferred_type_of_expression(function.span));
                                return None;
                            };
                            (Some(TSTypeAnnotation::boxed(SPAN, type_annotation, self)), true)
                        }
                        ObjectMethodKind::Get => {
                            if accessor_inferred.iter().any(|k| Self::accessor_keys_match(k, key)) {
                                return None;
                            }

                            let annotation = self.infer_function_return_type(function);
                            if annotation.is_none() {
                                accessor_spans.push((key, key.span()));
                                return None;
                            }

                            accessor_inferred.push(key);
                            let readonly = !expr.properties.iter().any(|property| {
                                matches!(property, ObjectPropertyKind::MethodProperty(property)
                                    if property.kind == ObjectMethodKind::Set
                                        && Self::accessor_keys_match(&property.key, key))
                            });
                            (annotation, readonly)
                        }
                        ObjectMethodKind::Set => {
                            if accessor_inferred.iter().any(|k| Self::accessor_keys_match(k, key)) {
                                return None;
                            }

                            let annotation = function.params.items.first().and_then(|param| {
                                param.type_annotation.clone_in_with_semantic_ids(self.allocator())
                            });
                            if annotation.is_none() {
                                accessor_spans.push((key, function.params.span));
                                return None;
                            }

                            accessor_inferred.push(key);
                            (annotation, false)
                        }
                    };

                    let key = self.transform_property_key(key);
                    let signature = TSSignature::new_ts_property_signature(
                        object.span,
                        false,
                        readonly,
                        key,
                        type_annotation,
                        self,
                    );
                    signature.set_node_id(object.node_id());
                    Some(signature)
                }
                ObjectPropertyKind::SpreadProperty(spread) => {
                    self.error(object_with_spread_assignments(spread.span));
                    None
                }
            }),
            self,
        );

        // Report an error if the type of neither the setter nor the getter is inferred.
        for (key, span) in accessor_spans {
            if !accessor_inferred.iter().any(|k| Self::accessor_keys_match(k, key)) {
                self.error(inferred_type_of_expression(span));
            }
        }

        let literal = TSType::new_ts_type_literal(SPAN, members, self);
        literal.set_node_id(expr.node_id());
        literal
    }

    pub(crate) fn transform_array_expression_to_ts_type(
        &self,
        expr: &ArrayExpression<'a>,
        is_const: bool,
    ) -> TSType<'a> {
        let element_types = ArenaVec::from_iter_in(
            expr.elements.iter().filter_map(|element| match element {
                ArrayExpressionElement::SpreadElement(spread) => {
                    self.error(arrays_with_spread_elements(spread.span));
                    None
                }
                ArrayExpressionElement::Elision(elision) => {
                    Some(TSTupleElement::new_ts_undefined_keyword(elision.span, self))
                }
                _ => self
                    .transform_expression_to_ts_type_with_const_context(
                        element.to_expression(),
                        is_const,
                    )
                    .map(TSTupleElement::from)
                    .or_else(|| {
                        self.error(inferred_type_of_expression(element.span()));
                        None
                    }),
            }),
            self,
        );

        let ts_type = TSType::new_ts_tuple_type(SPAN, element_types, self);
        if is_const {
            TSType::new_ts_type_operator_type(SPAN, TSTypeOperatorOperator::Readonly, ts_type, self)
        } else {
            ts_type
        }
    }

    // https://www.typescriptlang.org/docs/handbook/release-notes/typescript-3-4.html#const-assertions
    pub(crate) fn transform_expression_to_ts_type(
        &self,
        expr: &Expression<'a>,
    ) -> Option<TSType<'a>> {
        self.transform_expression_to_ts_type_with_const_context(expr, false)
    }

    pub(crate) fn transform_const_expression_to_ts_type(
        &self,
        expr: &Expression<'a>,
    ) -> Option<TSType<'a>> {
        self.transform_expression_to_ts_type_with_const_context(expr, true)
    }

    fn transform_expression_to_ts_type_with_const_context(
        &self,
        expr: &Expression<'a>,
        is_const: bool,
    ) -> Option<TSType<'a>> {
        match expr {
            Expression::BooleanLiteral(lit) => Some(TSType::new_ts_literal_type(
                SPAN,
                TSLiteral::BooleanLiteral(lit.clone_in_with_semantic_ids(self.allocator())),
                self,
            )),
            Expression::NumericLiteral(lit) => Some(TSType::new_ts_literal_type(
                SPAN,
                TSLiteral::NumericLiteral(lit.clone_in_with_semantic_ids(self.allocator())),
                self,
            )),
            Expression::BigIntLiteral(lit) => Some(TSType::new_ts_literal_type(
                SPAN,
                TSLiteral::BigIntLiteral(lit.clone_in_with_semantic_ids(self.allocator())),
                self,
            )),
            Expression::StringLiteral(lit) => Some(TSType::new_ts_literal_type(
                SPAN,
                TSLiteral::StringLiteral(lit.clone_in_with_semantic_ids(self.allocator())),
                self,
            )),
            Expression::NullLiteral(lit) => Some(TSType::new_ts_null_keyword(lit.span, self)),
            Expression::Identifier(ident) => match ident.name.as_str() {
                "undefined" => Some(TSType::new_ts_undefined_keyword(ident.span, self)),
                _ => None,
            },
            Expression::TemplateLiteral(lit) => {
                self.transform_template_to_string(lit).map(|string| {
                    TSType::new_ts_literal_type(*lit.span, TSLiteral::StringLiteral(string), self)
                })
            }
            Expression::UnaryExpression(expr) => {
                if Self::can_infer_unary_expression(expr) {
                    Some(TSType::new_ts_literal_type(
                        SPAN,
                        TSLiteral::UnaryExpression(
                            expr.clone_in_with_semantic_ids(self.allocator()),
                        ),
                        self,
                    ))
                } else {
                    None
                }
            }
            Expression::ArrayExpression(expr) => {
                Some(self.transform_array_expression_to_ts_type(expr, is_const))
            }
            Expression::ObjectExpression(expr) => {
                Some(self.transform_object_expression_to_ts_type(expr, is_const))
            }
            Expression::FunctionExpression(func) => self.transform_function_to_ts_type(func),
            Expression::ArrowFunctionExpression(func) => {
                self.transform_arrow_function_to_ts_type(func)
            }
            Expression::TSAsExpression(expr) => {
                if expr.type_annotation.is_const_type_reference() {
                    self.transform_const_expression_to_ts_type(&expr.expression)
                } else {
                    Some(expr.type_annotation.clone_in_with_semantic_ids(self.allocator()))
                }
            }
            Expression::TSTypeAssertion(expr) => {
                if expr.type_annotation.is_const_type_reference() {
                    self.transform_const_expression_to_ts_type(&expr.expression)
                } else {
                    Some(expr.type_annotation.clone_in_with_semantic_ids(self.allocator()))
                }
            }
            Expression::ParenthesizedExpression(expr) => {
                self.transform_expression_to_ts_type_with_const_context(&expr.expression, is_const)
            }
            _ => None,
        }
    }
}
