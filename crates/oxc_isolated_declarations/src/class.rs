use oxc_allocator::{Allocator, ArenaBox, ArenaVec, CloneIn, GetAllocator};
use oxc_ast::{StaticPropertyName, ast::*};
use oxc_span::{ContentEq, GetSpan, SPAN};
use oxc_syntax::{node::NodeId, number::ToJsString};

use crate::{
    IsolatedDeclarations,
    diagnostics::{
        accessor_must_have_explicit_return_type, array_inferred, computed_property_name,
        extends_clause_expression, method_must_have_explicit_return_type,
        property_must_have_explicit_type,
    },
};

struct AccessorAnnotation<'a> {
    setter: Option<ArenaBox<'a, TSTypeAnnotation<'a>>>,
    getter: Option<(NodeId, ArenaBox<'a, TSTypeAnnotation<'a>>)>,
}

impl<'a> AccessorAnnotation<'a> {
    fn infer_annotation(
        &self,
        method: &MethodDefinition<'a>,
        allocator: &'a Allocator,
    ) -> Option<ArenaBox<'a, TSTypeAnnotation<'a>>> {
        if let Some(setter) = &self.setter {
            return Some(setter.clone_in(allocator));
        }
        let (owner, getter) = self.getter.as_ref()?;
        Some(if *owner == method.node_id() {
            getter.clone_in_with_semantic_ids(allocator)
        } else {
            getter.clone_in(allocator)
        })
    }
}

impl<'a> IsolatedDeclarations<'a> {
    /// Check whether two accessor keys refer to the same property.
    ///
    /// Follow TypeScript's binder (`getDeclarationName`), including the sign of
    /// signed numeric literals: `[-1]` matches `"-1"`, but `[-0]` does not match `0`.
    /// Keep structural equality as a fallback for supported non-static keys such
    /// as `Symbol.iterator`.
    pub(crate) fn accessor_keys_match(left: &PropertyKey<'a>, right: &PropertyKey<'a>) -> bool {
        match (left, right) {
            #[expect(clippy::float_cmp, reason = "Numeric property keys require exact equality.")]
            (
                PropertyKey::StaticNumericLiteral(left) | PropertyKey::NumericLiteral(left),
                PropertyKey::StaticNumericLiteral(right) | PropertyKey::NumericLiteral(right),
            ) => left.value == right.value,
            _ => {
                Self::accessor_key_name(left)
                    .zip(Self::accessor_key_name(right))
                    .is_some_and(|(left, right)| left == right)
                    || left.content_eq(right)
            }
        }
    }

    fn accessor_key_name(key: &PropertyKey<'a>) -> Option<StaticPropertyName<'a>> {
        match key {
            PropertyKey::StaticNumericLiteral(number) | PropertyKey::NumericLiteral(number) => {
                Some(StaticPropertyName::Owned(number.value.to_js_string().into()))
            }
            PropertyKey::UnaryExpression(expr)
                if expr.operator.is_arithmetic()
                    && let Expression::NumericLiteral(number) = &expr.argument =>
            {
                // Normalize the operand, but retain both `-` and `+`, just as
                // TypeScript's binder does for computed signed numeric names.
                Some(StaticPropertyName::Owned(
                    format!("{}{}", expr.operator.as_str(), number.value.to_js_string()).into(),
                ))
            }
            _ => key.static_name(),
        }
    }

    pub(crate) fn is_literal_key(key: &PropertyKey<'a>) -> bool {
        match key {
            PropertyKey::StringLiteral(_) | PropertyKey::NumericLiteral(_) => true,
            PropertyKey::TemplateLiteral(l) => l.expressions.is_empty(),
            PropertyKey::UnaryExpression(expr) => {
                expr.operator.is_arithmetic() && expr.argument.is_number_literal()
            }
            _ => false,
        }
    }

    /// Check whether the property key is `Symbol.iterator` or `globalThis.Symbol.iterator`.
    pub(crate) fn is_global_symbol(key: &PropertyKey<'a>) -> bool {
        let PropertyKey::StaticMemberExpression(member) = key else {
            return false;
        };

        match &member.object {
            // `Symbol.iterator`
            Expression::Identifier(ident) => ident.name == "Symbol",
            // `globalThis.Symbol.iterator`
            Expression::StaticMemberExpression(expr) => {
                expr.property.name == "Symbol"
                    && matches!(
                        &expr.object, Expression::Identifier(ident)
                        if ident.name == "globalThis"
                    )
            }
            _ => false,
        }
    }

    pub(crate) fn is_valid_property_key(key: &PropertyKey<'a>) -> bool {
        Self::is_literal_key(key) || Self::is_global_symbol(key)
    }

    pub(crate) fn report_property_key(&self, key: &PropertyKey<'a>) -> bool {
        if Self::is_valid_property_key(key) {
            false
        } else {
            self.error(computed_property_name(key.span()));
            true
        }
    }

    pub(crate) fn transform_accessibility(
        accessibility: Option<TSAccessibility>,
    ) -> Option<TSAccessibility> {
        if accessibility.is_none_or(|a| a == TSAccessibility::Public) {
            None
        } else {
            accessibility
        }
    }

    fn transform_class_property_definition(
        &self,
        property: &PropertyDefinition<'a>,
    ) -> ClassElement<'a> {
        let mut type_annotation = None;
        let mut value = None;

        if property.accessibility.is_none_or(|a| !a.is_private()) {
            if property.type_annotation.is_some() {
                type_annotation =
                    property.type_annotation.clone_in_with_semantic_ids(self.allocator());
            } else if let Some(expr) = property.value.as_ref() {
                let ts_type = if property.readonly {
                    // Keep literal initializers without const assertions to match TS d.ts emit.
                    if let Some(initializer) =
                        self.get_literal_initializer_without_const_assertion(expr)
                    {
                        value = Some(initializer);
                        None
                    } else if Self::is_non_const_array_literal(expr) {
                        self.error(array_inferred(expr.span()));
                        Some(TSType::new_ts_unknown_keyword(expr.span(), self))
                    } else {
                        self.transform_expression_to_ts_type(expr)
                    }
                } else {
                    self.infer_type_from_expression(expr)
                };

                type_annotation = ts_type.map(|t| TSTypeAnnotation::boxed(SPAN, t, self));
            }

            if type_annotation.is_none() && value.is_none() {
                self.error(property_must_have_explicit_type(property.key.span()));
            }
        }

        let element = ClassElement::new_property_definition(
            property.span,
            property.r#type,
            [],
            property.key.clone_in_with_semantic_ids(self.allocator()),
            type_annotation,
            value,
            property.r#static,
            false,
            property.r#override,
            property.optional,
            false,
            property.readonly,
            Self::transform_accessibility(property.accessibility),
            self,
        );
        element.set_node_id(property.node_id());
        element
    }

    fn is_non_const_array_literal(expr: &Expression<'a>) -> bool {
        match expr {
            Expression::ArrayExpression(_) => true,
            Expression::ParenthesizedExpression(expr) => {
                Self::is_non_const_array_literal(&expr.expression)
            }
            _ => false,
        }
    }

    fn transform_class_method_definition(
        &self,
        definition: &MethodDefinition<'a>,
        params: ArenaBox<'a, FormalParameters<'a>>,
        return_type: Option<ArenaBox<'a, TSTypeAnnotation<'a>>>,
    ) -> ClassElement<'a> {
        let function = &definition.value;

        let value = Function::boxed(
            function.span,
            FunctionType::TSEmptyBodyFunctionExpression,
            function.id.clone_in_with_semantic_ids(self.allocator()),
            false,
            false,
            false,
            function.type_parameters.clone_in_with_semantic_ids(self.allocator()),
            function.this_param.clone_in_with_semantic_ids(self.allocator()),
            params,
            return_type,
            None,
            self,
        );
        value.set_node_id(function.node_id());

        let element = ClassElement::new_method_definition(
            definition.span,
            definition.r#type,
            [],
            definition.key.clone_in_with_semantic_ids(self.allocator()),
            value,
            definition.kind,
            definition.r#static,
            definition.r#override,
            definition.optional,
            Self::transform_accessibility(definition.accessibility),
            self,
        );
        element.set_node_id(definition.node_id());
        element
    }

    fn transform_formal_parameter_to_class_property(
        &self,
        param: &FormalParameter<'a>,
        type_annotation: Option<ArenaBox<'a, TSTypeAnnotation<'a>>>,
    ) -> Option<ClassElement<'a>> {
        let Some(ident_name) = param.pattern.get_identifier_name() else {
            // A parameter property may not be declared using a binding pattern.(1187)
            return None;
        };
        let key = PropertyKey::new_static_identifier(SPAN, ident_name, self);
        let property = ClassElement::new_property_definition(
            param.span,
            PropertyDefinitionType::PropertyDefinition,
            [],
            key,
            type_annotation,
            None,
            false,
            false,
            param.r#override,
            param.optional,
            false,
            param.readonly,
            Self::transform_accessibility(param.accessibility),
            self,
        );
        self.extra_jsdoc_owners.borrow_mut().insert(param.node_id(), property.node_id());
        Some(property)
    }

    fn transform_private_modifier_method(&self, method: &MethodDefinition<'a>) -> ClassElement<'a> {
        match method.kind {
            MethodDefinitionKind::Method => {
                let r#type = match method.r#type {
                    MethodDefinitionType::MethodDefinition => {
                        PropertyDefinitionType::PropertyDefinition
                    }
                    MethodDefinitionType::TSAbstractMethodDefinition => {
                        PropertyDefinitionType::TSAbstractPropertyDefinition
                    }
                };
                let property = ClassElement::new_property_definition(
                    method.span,
                    r#type,
                    [],
                    method.key.clone_in_with_semantic_ids(self.allocator()),
                    None,
                    None,
                    method.r#static,
                    false,
                    method.r#override,
                    false,
                    false,
                    false,
                    Self::transform_accessibility(method.accessibility),
                    self,
                );
                property.set_node_id(method.node_id());
                property
            }
            MethodDefinitionKind::Get | MethodDefinitionKind::Constructor => {
                let params =
                    FormalParameters::boxed(SPAN, FormalParameterKind::Signature, [], None, self);
                self.transform_class_method_definition(method, params, None)
            }
            MethodDefinitionKind::Set => {
                let params = self.create_formal_parameters(BindingPattern::new_binding_identifier(
                    SPAN, "value", self,
                ));
                self.transform_class_method_definition(method, params, None)
            }
        }
    }

    /// Infer reusable parameter-property types once so transforming the constructor and the
    /// generated property cannot report the same inference diagnostic twice.
    fn infer_constructor_parameter_property_types(
        &self,
        params: &ArenaBox<'a, FormalParameters<'a>>,
    ) -> Option<ArenaBox<'a, FormalParameters<'a>>> {
        let mut inferred_params = None;

        for (index, param) in params.items.iter().enumerate() {
            if param.has_modifier()
                && !param.accessibility.is_some_and(TSAccessibility::is_private)
                && param.initializer.is_some()
                && param.type_annotation.is_none()
                && let Some(ts_type) = self.infer_type_from_formal_parameter(param)
            {
                let inferred_params = inferred_params
                    .get_or_insert_with(|| params.clone_in_with_semantic_ids(self.allocator()));
                inferred_params.items[index].type_annotation =
                    Some(TSTypeAnnotation::boxed(SPAN, ts_type, self));
            }
        }

        inferred_params
    }

    /// Transform constructor parameters to class properties.
    ///
    /// For example:
    ///
    /// `class C { constructor(public x: string) {} }`
    ///
    /// to
    ///
    /// `class C { public x: string; constructor(x: string) {} }`
    fn transform_constructor_parameter_properties(
        &self,
        params: &FormalParameters<'a>,
        typed_params: &FormalParameters<'a>,
        emit_params: bool,
    ) -> ArenaVec<'a, ClassElement<'a>> {
        ArenaVec::from_iter_in(
            params
                .items
                .iter()
                .filter(|param| {
                    // To follow up `transform_formal_parameters`'s behavior
                    typed_params.items.len() == params.items.len() || param.has_modifier()
                })
                .enumerate()
                .filter_map(|(index, param)| {
                    if !param.has_modifier() {
                        return None;
                    }
                    let type_annotation =
                        if param.accessibility.is_some_and(TSAccessibility::is_private) {
                            None
                        } else if param.initializer.is_some() {
                            param.type_annotation.as_ref()
                        } else {
                            // transformed params will definitely have type annotation
                            typed_params.items[index].type_annotation.as_ref()
                        };
                    let type_annotation = type_annotation.map(|annotation| {
                        if emit_params {
                            annotation.clone_in(self.allocator())
                        } else {
                            annotation.clone_in_with_semantic_ids(self.allocator())
                        }
                    });
                    self.transform_formal_parameter_to_class_property(param, type_annotation)
                }),
            self,
        )
    }

    /// Collect return_type of getter and first parma type of setter
    ///
    /// ### Getter
    ///
    /// 1. If it has return type, use it
    /// 2. If it has no return type, infer it from the function body
    ///
    /// ### Setter
    ///
    /// 1. If it has no parameter type, infer it from the getter method's return type
    fn collect_accessor_annotations(
        &self,
        decl: &Class<'a>,
    ) -> Vec<(PropertyKey<'a>, bool, AccessorAnnotation<'a>)> {
        let mut method_annotations: Vec<(PropertyKey<'_>, bool, AccessorAnnotation<'_>)> =
            Vec::new();
        for element in &decl.body.body {
            if let ClassElement::MethodDefinition(method) = element {
                // Note: do not skip `private`-modifier accessors. Their types are still
                // valid sources for pair-based inference on a public/protected counterpart
                // (e.g. untyped getter paired with a `private set(v: T)`).
                if method.key.is_private_identifier()
                    || (method.key.is_computed() && !Self::is_valid_property_key(&method.key))
                {
                    continue;
                }

                match method.kind {
                    MethodDefinitionKind::Set => {
                        let Some(first_param) = method.value.params.items.first() else {
                            continue;
                        };
                        if let Some(annotation) =
                            first_param.type_annotation.clone_in(self.allocator())
                        {
                            if let Some(entry) =
                                method_annotations.iter_mut().find(|(key, is_static, _)| {
                                    method.r#static == *is_static
                                        && Self::accessor_keys_match(&method.key, key)
                                })
                            {
                                entry.2.setter = Some(annotation);
                            } else {
                                method_annotations.push((
                                    method.key.clone_in(self.allocator()),
                                    method.r#static,
                                    AccessorAnnotation { setter: Some(annotation), getter: None },
                                ));
                            }
                        }
                    }
                    MethodDefinitionKind::Get => {
                        let function = &method.value;
                        // For a private getter, only collect an explicit return type. Running
                        // body inference here would surface errors (e.g. TS9038) that are not
                        // relevant, since the private accessor itself is emitted as a
                        // type-erased class member.
                        let annotation =
                            if method.accessibility.is_some_and(TSAccessibility::is_private) {
                                function.return_type.clone_in(self.allocator())
                            } else {
                                self.infer_function_return_type(function)
                            };
                        if let Some(annotation) = annotation {
                            let getter = Some((method.node_id(), annotation));
                            if let Some(entry) =
                                method_annotations.iter_mut().find(|(key, is_static, _)| {
                                    method.r#static == *is_static
                                        && Self::accessor_keys_match(&method.key, key)
                                })
                            {
                                entry.2.getter = getter;
                            } else {
                                method_annotations.push((
                                    method.key.clone_in(self.allocator()),
                                    method.r#static,
                                    AccessorAnnotation { setter: None, getter },
                                ));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }

        method_annotations
    }

    fn has_matching_getter(decl: &Class<'a>, setter: &MethodDefinition<'a>) -> bool {
        decl.body.body.iter().any(|element| {
            let ClassElement::MethodDefinition(getter) = element else {
                return false;
            };
            getter.kind == MethodDefinitionKind::Get
                && getter.r#static == setter.r#static
                && !getter.key.is_private_identifier()
                && (Self::is_valid_property_key(&getter.key) || !getter.key.is_computed())
                && Self::accessor_keys_match(&getter.key, &setter.key)
                && !getter.accessibility.is_some_and(TSAccessibility::is_private)
        })
    }

    pub(crate) fn transform_class(
        &self,
        decl: &Class<'a>,
        declare: Option<bool>,
    ) -> ArenaBox<'a, Class<'a>> {
        if let Some(super_class) = decl.heritage_expression() {
            let is_not_allowed = match super_class {
                Expression::Identifier(_) => false,
                Expression::StaticMemberExpression(expr) => {
                    !expr.get_first_object().is_identifier_reference()
                }
                _ => true,
            };
            if is_not_allowed {
                self.error(extends_clause_expression(super_class.span()));
            }
        }

        let accessor_annotations = self.collect_accessor_annotations(decl);
        let mut has_private_key = false;
        let mut elements = ArenaVec::new_in(self);
        let mut is_function_overloads = false;
        for element in &decl.body.body {
            match element {
                ClassElement::StaticBlock(_) => {}
                ClassElement::MethodDefinition(method) => {
                    if self.has_internal_annotation(method.span) {
                        continue;
                    }
                    if !(
                        // `abstract` methods are always allowed to have no body
                        method.r#type.is_abstract()
                        // optional methods are allowed to have no body
                        || method.optional
                    ) && method.value.body.is_none()
                    {
                        is_function_overloads = true;
                    } else if is_function_overloads && !method.kind.is_constructor() {
                        // Skip implementation of function overloads
                        is_function_overloads = false;
                        continue;
                    }
                    if method.key.is_private_identifier() {
                        has_private_key = true;
                        continue;
                    }
                    if method.key.is_computed() && self.report_property_key(&method.key) {
                        continue;
                    }

                    let function = &method.value;
                    let params = match method.kind {
                        MethodDefinitionKind::Set => {
                            if method.accessibility.is_some_and(TSAccessibility::is_private) {
                                elements.push(self.transform_private_modifier_method(method));
                                continue;
                            }
                            let params = &method.value.params;
                            if params.items.is_empty() {
                                self.create_formal_parameters(
                                    BindingPattern::new_binding_identifier(SPAN, "value", self),
                                )
                            } else {
                                let mut params =
                                    params.clone_in_with_semantic_ids(self.allocator());
                                let param = &mut params.items[0];
                                if param.type_annotation.is_none() {
                                    param.type_annotation = accessor_annotations.iter().find_map(
                                        |(key, is_static, annotation)| {
                                            if method.r#static == *is_static
                                                && Self::accessor_keys_match(&method.key, key)
                                            {
                                                annotation
                                                    .infer_annotation(method, self.allocator())
                                            } else {
                                                None
                                            }
                                        },
                                    );
                                    if param.type_annotation.is_none()
                                        && !Self::has_matching_getter(decl, method)
                                    {
                                        self.error(accessor_must_have_explicit_return_type(
                                            method.key.span(),
                                        ));
                                    }
                                }
                                params
                            }
                        }
                        MethodDefinitionKind::Constructor => {
                            let is_private =
                                method.accessibility.is_some_and(TSAccessibility::is_private);

                            let inferred_params =
                                self.infer_constructor_parameter_property_types(&function.params);
                            let function_params =
                                inferred_params.as_ref().unwrap_or(&function.params);
                            let params =
                                self.transform_formal_parameters(function_params, is_private);
                            let is_implementation =
                                is_function_overloads && function.body.is_some();
                            elements.splice(
                                0..0,
                                self.transform_constructor_parameter_properties(
                                    function_params,
                                    &params,
                                    !is_private && !is_implementation,
                                ),
                            );

                            if is_implementation {
                                is_function_overloads = false;
                                continue;
                            }

                            if is_private {
                                elements.push(self.transform_private_modifier_method(method));
                                continue;
                            }

                            params
                        }
                        _ => {
                            let is_private =
                                method.accessibility.is_some_and(TSAccessibility::is_private);
                            if is_private {
                                elements.push(self.transform_private_modifier_method(method));
                                continue;
                            }
                            self.transform_formal_parameters(&function.params, is_private)
                        }
                    };

                    let return_type = match method.kind {
                        MethodDefinitionKind::Method => {
                            let rt = self.infer_function_return_type(function);
                            if rt.is_none() {
                                self.error(method_must_have_explicit_return_type(
                                    method.key.span(),
                                ));
                            }
                            rt
                        }
                        MethodDefinitionKind::Get if function.return_type.is_some() => {
                            function.return_type.clone_in_with_semantic_ids(self.allocator())
                        }
                        MethodDefinitionKind::Get => {
                            let rt = accessor_annotations.iter().find_map(
                                |(key, is_static, annotation)| {
                                    if method.r#static == *is_static
                                        && Self::accessor_keys_match(&method.key, key)
                                    {
                                        // No explicit return type for getter, should infer it from the first parameter of setter, if not exists,
                                        // use the inferred return type of getter.
                                        annotation.infer_annotation(method, self.allocator())
                                    } else {
                                        None
                                    }
                                },
                            );
                            if rt.is_none() {
                                self.error(accessor_must_have_explicit_return_type(
                                    method.key.span(),
                                ));
                            }
                            rt
                        }
                        MethodDefinitionKind::Set | MethodDefinitionKind::Constructor => None,
                    };
                    let new_element =
                        self.transform_class_method_definition(method, params, return_type);
                    elements.push(new_element);
                }
                ClassElement::PropertyDefinition(property) => {
                    if self.has_internal_annotation(property.span) {
                        continue;
                    }

                    if property.key.is_computed() && self.report_property_key(&property.key) {
                        continue;
                    }

                    if property.key.is_private_identifier() {
                        has_private_key = true;
                    } else {
                        elements.push(self.transform_class_property_definition(property));
                    }
                }
                ClassElement::AccessorProperty(property) => {
                    if self.has_internal_annotation(property.span) {
                        continue;
                    }

                    if property.key.is_computed() && self.report_property_key(&property.key) {
                        continue;
                    }

                    if property.key.is_private_identifier() {
                        has_private_key = true;
                        continue;
                    }

                    let type_annotation =
                        if property.accessibility.is_some_and(TSAccessibility::is_private) {
                            None
                        } else {
                            let annotation = property
                                .type_annotation
                                .clone_in_with_semantic_ids(self.allocator())
                                .or_else(|| {
                                    property.value.as_ref().and_then(|value| {
                                        self.infer_type_from_expression(value)
                                            .map(|ty| TSTypeAnnotation::boxed(SPAN, ty, self))
                                    })
                                });
                            if annotation.is_none() {
                                self.error(property_must_have_explicit_type(property.key.span()));
                            }
                            annotation
                        };

                    // FIXME: missing many fields
                    let new_element = ClassElement::new_accessor_property(
                        property.span,
                        property.r#type,
                        [],
                        property.key.clone_in_with_semantic_ids(self.allocator()),
                        type_annotation,
                        None,
                        property.r#static,
                        property.r#override,
                        false,
                        Self::transform_accessibility(property.accessibility),
                        self,
                    );
                    new_element.set_node_id(property.node_id());
                    elements.push(new_element);
                }
                ClassElement::TSIndexSignature(signature) => elements.push({
                    if self.has_internal_annotation(signature.span) {
                        continue;
                    }

                    element.clone_in_with_semantic_ids(self.allocator())
                }),
            }
        }

        if has_private_key {
            // <https://github.com/microsoft/TypeScript/blob/64d2eeea7b9c7f1a79edf42cb99f302535136a2e/src/compiler/transformers/declarations.ts#L1699-L1709>
            // When the class has at least one private identifier, create a unique constant identifier to retain the nominal typing behavior
            // Prevents other classes with the same public members from being used in place of the current class
            let ident = PropertyKey::new_private_identifier(SPAN, "private", self);
            let r#type = PropertyDefinitionType::PropertyDefinition;
            let element = ClassElement::new_property_definition(
                SPAN,
                r#type,
                [],
                ident,
                None,
                None,
                false,
                false,
                false,
                false,
                false,
                false,
                None,
                self,
            );

            elements.insert(0, element);
        }

        let body = ClassBody::boxed(decl.body.span, elements, self);
        body.set_node_id(decl.body.node_id());

        let class = Class::boxed(
            decl.span,
            decl.r#type,
            [],
            decl.id.clone_in_with_semantic_ids(self.allocator()),
            decl.type_parameters.clone_in_with_semantic_ids(self.allocator()),
            decl.heritage.clone_in_with_semantic_ids(self.allocator()),
            decl.implements.clone_in_with_semantic_ids(self.allocator()),
            body,
            decl.r#abstract,
            declare.unwrap_or_else(|| self.is_declare()),
            self,
        );
        class.set_node_id(decl.node_id());
        class
    }

    pub(crate) fn create_formal_parameters(
        &self,
        kind: BindingPattern<'a>,
    ) -> ArenaBox<'a, FormalParameters<'a>> {
        let parameter = FormalParameter::new_plain(SPAN, kind, self);
        FormalParameters::boxed(SPAN, FormalParameterKind::Signature, [parameter], None, self)
    }
}
