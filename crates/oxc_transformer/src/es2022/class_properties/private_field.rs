//! ES2022: Class Properties
//! Transform of private property uses e.g. `this.#prop`.

use std::mem;

use oxc_allocator::{ArenaBox, ArenaVec, ReplaceWith, TakeIn};
use oxc_ast::ast::*;
use oxc_span::SPAN;
use oxc_str::static_ident;
use oxc_syntax::{reference::ReferenceId, symbol::SymbolId};
use oxc_traverse::{Ancestor, BoundIdentifier, ast_operations::get_var_name_from_node};

use crate::{
    common::{
        duplicate::{duplicate_expression, duplicate_expression_twice, expression_needs_temp_var},
        helper_loader::{Helper, helper_call_expr, helper_load},
        optional_chain::{bind_member_receiver, is_chain_callee},
        var_declarations::VarDeclarationsStore,
    },
    context::TraverseCtx,
    utils::ast_builder::{
        create_assignment, create_bind_call, create_call_call, create_member_callee,
        wrap_expression_in_arrow_function_iife,
    },
};

use super::{
    ClassProperties, ResolvedPrivateProp,
    class_details::ResolvedGetSetPrivateProp,
    utils::{
        create_underscore_ident_name, debug_assert_expr_is_not_parenthesis_or_typescript_syntax,
    },
};

impl<'a> ClassProperties<'a> {
    /// Whether the class owning private name `ident` stores private fields as properties.
    ///
    /// Only loose mode with standard decorators resolves the owning class: decorated classes opt
    /// out of loose storage, but no class opts in. Otherwise every class follows the option.
    #[inline]
    fn private_field_is_property(&mut self, ident: &PrivateIdentifier<'a>) -> bool {
        self.private_fields_as_properties
            && (!self.decorator_state.enabled()
                || self.classes_stack.private_fields_as_properties(ident))
    }

    /// Transform private field expression.
    ///
    /// Not loose:
    /// * Instance prop: `object.#prop` -> `_classPrivateFieldGet2(_prop, object)`
    /// * Static prop: `object.#prop` -> `_assertClassBrand(Class, object, _prop)._`
    /// * Instance method: `object.#method` -> `_assertClassBrand(_Class_brand, object, _prop)`
    /// * Static method: `object.#method` -> `_assertClassBrand(Class, object, _prop)`
    /// * Instance getter: `object.#getter` -> `get_getter.call(_assertClassBrand(_Class_brand, object))`
    /// * Static getter: `object.#getter` -> `get_getter.call(_assertClassBrand(Class, object))`
    /// * Instance setter: `object.#setter` -> `set_setter.bind(_assertClassBrand(_Class_brand, object))`
    /// * Static setter: `object.#setter` -> `set_setter.bind(_assertClassBrand(Class, object))`
    ///
    /// Loose: `object.#prop` -> `_classPrivateFieldLooseBase(object, _prop)[_prop]`
    //
    // `#[inline]` so that compiler sees that `expr` is an `Expression::PrivateFieldExpression`.
    #[inline]
    pub(super) fn transform_private_field_expression(
        &mut self,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let Expression::PrivateFieldExpression(field_expr) = expr else { unreachable!() };
        *expr = self.transform_private_field_expression_impl(field_expr, false, ctx);
    }

    fn transform_private_field_expression_impl(
        &mut self,
        field_expr: &mut PrivateFieldExpression<'a>,
        is_assignment: bool,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let span = field_expr.span;
        let object = field_expr.object.take_in(ctx);
        let resolved = if is_assignment {
            match self.classes_stack.find_writable_private_prop(&field_expr.field) {
                Some(prop) => prop,
                _ => {
                    // Early return for read-only error
                    return self.create_sequence_with_read_only_error(
                        &field_expr.field.name,
                        object,
                        None,
                        span,
                        ctx,
                    );
                }
            }
        } else {
            match self.classes_stack.find_readable_private_prop(&field_expr.field) {
                Some(prop) => prop,
                _ => {
                    // Early return for write-only error
                    return self.create_sequence_with_write_only_error(
                        &field_expr.field.name,
                        object,
                        span,
                        ctx,
                    );
                }
            }
        };

        let ResolvedPrivateProp {
            prop_binding,
            class_bindings,
            uses_static_lowering,
            is_method,
            is_accessor,
            is_declaration,
        } = resolved;

        if class_bindings.private_fields_as_properties() {
            // `_classPrivateFieldLooseBase(object, _prop)[_prop]`
            return Expression::from(Self::create_private_field_member_expr_loose(
                object,
                prop_binding,
                span,
                ctx,
            ));
        }

        let prop_ident = prop_binding.create_read_expression(ctx);

        if uses_static_lowering {
            // TODO: Ensure there are tests for nested classes with references to private static props
            // of outer class inside inner class, to make sure we're getting the right `class_bindings`.

            // If `object` is reference to class name, there's no need for the class brand assertion
            if let Some((class_symbol_id, object_reference_id)) = Self::shortcut_static_class(
                class_bindings.shortcut_class_symbol_id(is_declaration),
                &object,
                ctx,
            ) {
                if is_method {
                    if is_assignment {
                        // `toSetter(_prop.bind(object), [])._`
                        self.create_to_setter_for_bind_call(prop_ident, object, span, ctx)
                    } else if is_accessor {
                        // `_prop.call(object)`
                        create_call_call(prop_ident, object, span, ctx)
                    } else {
                        ctx.scoping_mut()
                            .delete_resolved_reference(class_symbol_id, object_reference_id);
                        // `_prop`
                        prop_ident
                    }
                } else {
                    ctx.scoping_mut()
                        .delete_resolved_reference(class_symbol_id, object_reference_id);
                    // `_prop._`
                    Self::create_underscore_member_expression(prop_ident, span, ctx)
                }
            } else {
                // `_assertClassBrand(Class, object, _prop)._`
                let class_binding = class_bindings.get_or_init_static_private_binding(ctx);
                let class_ident = class_binding.create_read_expression(ctx);
                if is_method {
                    if is_assignment {
                        // `toSetter(_prop.bind(object), [])._`
                        let object =
                            self.create_assert_class_brand_without_value(class_ident, object, ctx);
                        self.create_to_setter_for_bind_call(prop_ident, object, span, ctx)
                    } else if is_accessor {
                        // `_prop.bind(_assertClassBrand(Class, object))`
                        let object =
                            self.create_assert_class_brand_without_value(class_ident, object, ctx);
                        create_call_call(prop_ident, object, span, ctx)
                    } else {
                        self.create_assert_class_brand(class_ident, object, prop_ident, span, ctx)
                    }
                } else {
                    self.create_assert_class_brand_underscore(
                        class_ident,
                        object,
                        prop_ident,
                        span,
                        ctx,
                    )
                }
            }
        } else if is_method {
            let brand_ident = class_bindings.brand().create_read_expression(ctx);
            if is_assignment {
                // `_toSetter(_prop.call(_assertClassBrand(_Class_brand, object)))._`
                let object = self.create_assert_class_brand_without_value(brand_ident, object, ctx);
                self.create_to_setter_for_bind_call(prop_ident, object, span, ctx)
            } else if is_accessor {
                // `_prop.bind(_assertClassBrand(_Class_brand, object))`
                let object = self.create_assert_class_brand_without_value(brand_ident, object, ctx);
                create_call_call(prop_ident, object, span, ctx)
            } else {
                self.create_assert_class_brand(brand_ident, object, prop_ident, span, ctx)
            }
        } else if is_assignment {
            // `_toSetter(_classPrivateFieldSet2, [_prop, object])._`
            self.create_to_setter_for_private_field_set(prop_ident, object, span, ctx)
        } else {
            // `_classPrivateFieldGet2(_prop, object)`
            self.create_private_field_get(prop_ident, object, ctx)
        }
    }

    /// Check if can use shorter version of static private prop transform.
    ///
    /// Can if all of:
    /// 1. Class is a declaration, not an expression.
    /// 2. Class has a name.
    /// 3. `object` is an `IdentifierReference` referring to class name binding.
    ///
    /// If can use shorter version, returns `SymbolId` and `ReferenceId` of the `IdentifierReference`.
    //
    // TODO(improve-on-babel): No reason not to use the short version for class expressions too.
    // TODO: Take `&ClassBindings` instead of `Option<SymbolId>`.
    fn shortcut_static_class(
        class_symbol_id: Option<SymbolId>,
        object: &Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<(SymbolId, ReferenceId)> {
        if let Some(class_symbol_id) = class_symbol_id
            && let Expression::Identifier(ident) = object
        {
            let reference_id = ident.reference_id();
            if let Some(symbol_id) = ctx.scoping().get_reference(reference_id).symbol_id()
                && symbol_id == class_symbol_id
            {
                return Some((class_symbol_id, reference_id));
            }
        }

        None
    }

    /// Transform call expression where callee is private field.
    ///
    /// Not loose:
    /// * Instance prop: `object.#prop(arg)` -> `_classPrivateFieldGet2(_prop, object).call(object, arg)`
    /// * Static prop: `object.#prop(arg)` -> `_assertClassBrand(Class, object, _prop)._.call(object, arg)`
    /// * Instance method: `object.#method(arg)` -> `_assertClassBrand(_Class_brand, object, _prop).call(object, arg)`
    /// * Static method: `object.#method(arg)` -> `_assertClassBrand(Class, object, _prop).call(object, arg)`
    ///
    /// Loose: `object.#prop(arg)` -> `_classPrivateFieldLooseBase(object, _prop)[_prop](arg)`
    ///
    /// Output in all cases contains a `CallExpression`, so mutate existing `CallExpression`
    /// rather than creating a new one.
    //
    // `#[inline]` so that compiler sees that `expr` is an `Expression::CallExpression`
    #[inline]
    pub(super) fn transform_call_expression(
        &mut self,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let Expression::CallExpression(call_expr) = expr else { unreachable!() };
        if self.needs_local_receiver(&call_expr.callee, ctx) {
            *expr = wrap_expression_in_arrow_function_iife(expr.take_in(ctx), ctx);
        } else if matches!(
            call_expr.callee.get_inner_expression(),
            Expression::PrivateFieldExpression(_)
        ) {
            self.transform_call_expression_impl(call_expr, ctx);
        }
    }

    fn transform_call_expression_impl(
        &mut self,
        call_expr: &mut CallExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        // Unfortunately no way to make compiler see that this branch is provably unreachable.
        // This function is much too large to inline.
        let Expression::PrivateFieldExpression(field_expr) =
            call_expr.callee.get_inner_expression_mut()
        else {
            unreachable!()
        };

        if self.private_field_is_property(&field_expr.field) {
            // `object.#prop(arg)` -> `_classPrivateFieldLooseBase(object, _prop)[_prop](arg)`
            call_expr.callee.get_inner_expression_mut().replace_with(|callee| {
                let Expression::PrivateFieldExpression(field_expr) = callee else { unreachable!() };

                let prop_binding =
                    self.classes_stack.find_private_prop(&field_expr.field).prop_binding;
                let field_expr = field_expr.unbox();
                Expression::from(Self::create_private_field_member_expr_loose(
                    field_expr.object,
                    prop_binding,
                    field_expr.span,
                    ctx,
                ))
            });
            return;
        }

        let (callee, object) = self.transform_private_field_callee(field_expr, ctx);
        Self::substitute_callee_and_insert_context(call_expr, callee, object, ctx);
    }

    /// Substitute callee and add object as first argument to call expression.
    ///
    /// Non-Optional:
    ///  * `callee(...arguments)` -> `callee.call(object, ...arguments)`
    ///
    /// Optional:
    ///  * `callee?.(...arguments)` -> `callee?.call(object, ...arguments)`
    fn substitute_callee_and_insert_context(
        call_expr: &mut CallExpression<'a>,
        callee: Expression<'a>,
        context: Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) {
        // Substitute `<callee>.call` as callee of call expression
        call_expr.callee = Expression::new_static_member_expression(
            SPAN,
            callee,
            IdentifierName::new(SPAN, "call", ctx),
            // Make sure the `callee` can access `call` safely. i.e `callee?.()` -> `callee?.call()`
            mem::replace(&mut call_expr.optional, false),
            ctx,
        );
        // Insert `context` to call arguments
        call_expr.arguments.insert(0, Argument::from(context));
    }

    /// Transform [`CallExpression::callee`] or [`TaggedTemplateExpression::tag`] that is a private field.
    ///
    /// Returns two expressions for `callee` and `object`:
    ///
    /// Instance prop:
    /// * `this.#prop` ->
    ///   callee: `_classPrivateFieldGet(_prop, this)`
    ///   object: `this`
    /// * `this.obj.#prop` ->
    ///   callee: `_classPrivateFieldGet(_prop, _this$obj = this.obj);`
    ///   object: `_this$obj`
    ///
    /// Static prop:
    /// * `this.#prop` ->
    ///   callee: `_assertClassBrand(Class, this, _prop)._`
    ///   object: `this`
    /// * `this.obj.#prop` ->
    ///   callee: `_assertClassBrand(Class, (_this$obj = this.obj), _prop)._`
    ///   object: `_this$obj`
    fn transform_private_field_callee(
        &mut self,
        field_expr: &mut PrivateFieldExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> (Expression<'a>, Expression<'a>) {
        let span = field_expr.span;
        // `(object.#method)()`
        //  ^^^^^^^^^^^^^^^^ is a parenthesized expression
        let object = field_expr.object.get_inner_expression_mut().take_in(ctx);

        let Some(ResolvedPrivateProp {
            prop_binding,
            class_bindings,
            uses_static_lowering,
            is_method,
            is_accessor,
            is_declaration,
        }) = self.classes_stack.find_readable_private_prop(&field_expr.field)
        else {
            let (object1, object2) = self.duplicate_object(object, ctx);
            return (
                self.create_sequence_with_write_only_error(
                    &field_expr.field.name,
                    object1,
                    span,
                    ctx,
                ),
                object2,
            );
        };

        let prop_ident = prop_binding.create_read_expression(ctx);

        // Capture mutable receivers before an accessor runs. The getter can reassign
        // the binding before the returned function receives its `this` argument.

        if uses_static_lowering {
            // `object.#prop(arg)` -> `_assertClassBrand(Class, object, _prop)._.call(object, arg)`
            // or shortcut `_prop._.call(object, arg)`

            // TODO: Ensure there are tests for nested classes with references to private static props
            // of outer class inside inner class, to make sure we're getting the right `class_bindings`.

            // If `object` is reference to class name, there's no need for the class brand assertion
            // TODO: Combine this check with `duplicate_object`. Both check if `object` is an identifier,
            // and look up the `SymbolId`
            if Self::shortcut_static_class(
                class_bindings.shortcut_class_symbol_id(is_declaration),
                &object,
                ctx,
            )
            .is_some()
            {
                if is_method && !is_accessor {
                    // (`_prop`, object)
                    (prop_ident, object)
                } else if is_accessor {
                    // `(_prop.call(object), object)`
                    let (object1, object2) = duplicate_expression(object, is_accessor, ctx);
                    let callee = create_call_call(prop_ident, object1, span, ctx);
                    (callee, object2)
                } else {
                    // (`_prop._`, object)
                    (Self::create_underscore_member_expression(prop_ident, span, ctx), object)
                }
            } else {
                let class_binding = class_bindings.get_or_init_static_private_binding(ctx);
                let class_ident = class_binding.create_read_expression(ctx);

                // Make 2 copies of `object`
                let (object1, object2) = duplicate_expression(object, is_accessor, ctx);

                let assert_obj = if is_method {
                    if is_accessor {
                        // `_prop.call(_assertClassBrand(Class, object))`
                        let object =
                            self.create_assert_class_brand_without_value(class_ident, object1, ctx);
                        create_call_call(prop_ident, object, span, ctx)
                    } else {
                        // `_assertClassBrand(Class, object, _prop)`
                        self.create_assert_class_brand(class_ident, object1, prop_ident, span, ctx)
                    }
                } else {
                    // `_assertClassBrand(Class, object, _prop)._`
                    self.create_assert_class_brand_underscore(
                        class_ident,
                        object1,
                        prop_ident,
                        span,
                        ctx,
                    )
                };

                (assert_obj, object2)
            }
        } else if is_method {
            let brand_binding = class_bindings.brand();
            let brand_ident = brand_binding.create_read_expression(ctx);
            // `object.#method(arg)` -> `_assetClassBrand(_Class_brand, _prop, object).call(object, arg)`
            // Make 2 copies of `object`
            let (object1, object2) = duplicate_expression(object, is_accessor, ctx);

            // `(_Class_brand, this)`
            let callee = if is_accessor {
                // `_prop.call(_assertClassBrand(_Class_brand, object))`
                let object =
                    self.create_assert_class_brand_without_value(brand_ident, object1, ctx);
                create_call_call(prop_ident, object, span, ctx)
            } else {
                // `_assertClassBrand(_Class_brand, object, _prop)`
                self.create_assert_class_brand(brand_ident, object1, prop_ident, span, ctx)
            };
            (callee, object2)
        } else {
            // `object.#prop(arg)` -> `_classPrivateFieldGet2(_prop, object).call(object, arg)`
            // Make 2 copies of `object`
            let (object1, object2) = self.duplicate_object(object, ctx);

            // `_classPrivateFieldGet2(_prop, object)`
            (self.create_private_field_get(prop_ident, object1, ctx), object2)
        }
    }

    fn in_parameter_pattern(ctx: &TraverseCtx<'a>) -> bool {
        ctx.ancestors()
            .take_while(|ancestor| {
                !matches!(
                    ancestor,
                    Ancestor::FunctionBodyStatements(_) | Ancestor::ArrowFunctionExpressionBody(_)
                )
            })
            .any(|ancestor| {
                matches!(
                    ancestor,
                    Ancestor::FormalParametersItems(_) | Ancestor::FormalParametersRest(_)
                )
            })
    }

    // A getter may recursively evaluate the same parameter before the call
    // consumes its saved receiver. An outer-scope temporary would be shared.
    fn needs_local_receiver(&mut self, callee: &Expression<'a>, ctx: &TraverseCtx<'a>) -> bool {
        if ctx.state.var_declarations.parameter_depth == 0 {
            return false;
        }
        let field = match callee.get_inner_expression() {
            Expression::PrivateFieldExpression(field) => field,
            Expression::ChainExpression(chain) => {
                let ChainElement::PrivateFieldExpression(field) = &chain.expression else {
                    return self.chain_needs_local_receiver(chain, ctx);
                };
                field
            }
            _ => return false,
        };
        expression_needs_temp_var(field.object.get_inner_expression(), true, ctx)
            && Self::in_parameter_pattern(ctx)
            && self.private_field_needs_lowering(&field.field)
            && !self.private_field_is_property(&field.field)
            && self.classes_stack.find_private_prop(&field.field).is_accessor
    }

    fn chain_needs_local_receiver(
        &mut self,
        chain: &ChainExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        let mut current = match &chain.expression {
            ChainElement::CallExpression(call) => {
                if self.needs_local_receiver(&call.callee, ctx) {
                    return true;
                }
                &call.callee
            }
            ChainElement::TSNonNullExpression(non_null) => &non_null.expression,
            member => member.to_member_expression().object(),
        };
        loop {
            current = match current {
                Expression::CallExpression(call) => {
                    if self.needs_local_receiver(&call.callee, ctx) {
                        return true;
                    }
                    &call.callee
                }
                match_member_expression!(Expression) => current.to_member_expression().object(),
                _ => return false,
            };
        }
    }

    /// Transform assignment to private field.
    ///
    /// Not loose:
    /// * Instance: See [`ClassProperties::transform_instance_assignment_expression`].
    /// * Static: See [`ClassProperties::transform_static_assignment_expression`].
    ///
    /// Loose: `object.#prop = value` -> `_classPrivateFieldLooseBase(object, _prop)[_prop] = value`.
    //
    // `#[inline]` so that compiler sees that `expr` is an `Expression::AssignmentExpression`
    #[inline]
    pub(super) fn transform_assignment_expression(
        &mut self,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let Expression::AssignmentExpression(assign_expr) = expr else { unreachable!() };
        if let AssignmentTarget::PrivateFieldExpression(field) = &assign_expr.left {
            if assign_expr.operator.to_logical_operator().is_some()
                && !self.private_field_is_property(&field.field)
                && Self::in_parameter_pattern(ctx)
            {
                // Keep receiver temporaries local to each parameter evaluation, including
                // recursive calls from getters. The assignment is transformed in the IIFE.
                *expr = wrap_expression_in_arrow_function_iife(expr.take_in(ctx), ctx);
                return;
            }
            self.transform_assignment_expression_impl(expr, ctx);
        }
    }

    fn transform_assignment_expression_impl(
        &mut self,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        // Unfortunately no way to make compiler see that these branches are provably unreachable.
        // This function is much too large to inline, because `transform_static_assignment_expression`
        // and `transform_instance_assignment_expression` are inlined into it.
        let Expression::AssignmentExpression(assign_expr) = expr else { unreachable!() };
        let AssignmentTarget::PrivateFieldExpression(field_expr) = &mut assign_expr.left else {
            unreachable!()
        };

        let ResolvedGetSetPrivateProp {
            get_binding,
            set_binding,
            class_bindings,
            uses_static_lowering,
            is_declaration,
            is_method,
            is_accessor,
        } = self.classes_stack.find_get_set_private_prop(&field_expr.field);

        if class_bindings.private_fields_as_properties() {
            // `object.#prop = value` -> `_classPrivateFieldLooseBase(object, _prop)[_prop] = value`
            // Same for all other assignment operators e.g. `+=`, `&&=`, `??=`.
            assign_expr.left.replace_with(|left| {
                let AssignmentTarget::PrivateFieldExpression(field_expr) = left else {
                    unreachable!()
                };

                let field_expr = field_expr.unbox();
                let replacement = Self::create_private_field_member_expr_loose(
                    field_expr.object,
                    // At least one of `get_binding` or `set_binding` is always present.
                    get_binding.unwrap_or_else(|| set_binding.as_ref().unwrap()),
                    field_expr.span,
                    ctx,
                );
                AssignmentTarget::from(replacement)
            });
            return;
        }

        // Note: `transform_static_assignment_expression` and `transform_instance_assignment_expression`
        // are marked `#[inline]`, so hopefully compiler will see that clones of `BoundIdentifier`s
        // can be elided.
        // Can't break this up into separate functions otherwise, as `&BoundIdentifier`s keep `&self` ref
        // taken by `lookup_private_property` alive.
        // TODO: Try to find a way around this.
        if uses_static_lowering && !is_method {
            // TODO: No temp var is required if able to use shortcut version, so want to skip calling
            // `class_bindings.get_or_init_temp_binding(ctx)` if shortcut can be used.
            // But can't pass `class_bindings` as a `&mut ClassBinding` into
            // `transform_static_assignment_expression` due to borrow-checker restrictions.
            // If clone it, then any update to `temp` field is not stored globally, so that doesn't work.
            // Solution will have to be to break up `transform_static_assignment_expression` into 2 methods
            // for shortcut/no shortcut and do the "can we shortcut?" check here.
            // Then only create temp var for the "no shortcut" branch, and clone the resulting binding
            // before passing it to the "no shortcut" method. What a palaver!
            let class_binding = class_bindings.get_or_init_static_private_binding(ctx);
            let class_binding = class_binding.clone();
            let class_symbol_id = class_bindings.shortcut_class_symbol_id(is_declaration);
            // Unwrap is safe because `is_method` is false, then static private prop is always have a `get_binding`
            // and `set_binding` and they are always are the same.
            let prop_binding = get_binding.cloned().unwrap();

            self.transform_static_assignment_expression(
                expr,
                &prop_binding,
                &class_binding,
                class_symbol_id,
                ctx,
            );
        } else if !is_method || !assign_expr.operator.is_assign() || set_binding.is_none() {
            let class_binding = is_method.then(|| {
                if uses_static_lowering {
                    class_bindings.get_or_init_static_private_binding(ctx).clone()
                } else {
                    class_bindings.brand().clone()
                }
            });
            let get_binding = get_binding.cloned();
            let set_binding = set_binding.cloned();

            self.transform_instance_assignment_expression(
                expr,
                get_binding.as_ref(),
                set_binding.as_ref(),
                class_binding.as_ref(),
                is_accessor,
                ctx,
            );
        } else {
            // `object.#setter = object.#setter2 = value`
            // Leave this to `transform_assignment_target` to handle
            // TODO: After we have alternative to `classPrivateSetter` helper,
            // we can handle this here.
        }
    }

    /// Transform assignment expression with static private prop as assignee.
    ///
    /// * `object.#prop = value`
    ///   -> `_prop._ = _assertClassBrand(Class, object, value)`
    /// * `object.#prop += value`
    ///   -> `_prop._ = _assertClassBrand(Class, object, _assertClassBrand(Class, object, _prop)._ + value)`
    /// * `object.#prop &&= value`
    ///   -> `_assertClassBrand(Class, object, _prop)._ && (_prop._ = _assertClassBrand(Class, object, value))`
    ///
    /// Output in some cases contains an `AssignmentExpression`, so mutate existing `AssignmentExpression`
    /// rather than creating a new one when possible.
    //
    // `#[inline]` so that compiler sees `expr` is an `Expression::AssignmentExpression` with
    // `AssignmentTarget::PrivateFieldExpression` on left, and that clones in
    // `transform_assignment_expression` can be elided.
    #[inline]
    fn transform_static_assignment_expression(
        &self,
        expr: &mut Expression<'a>,
        prop_binding: &BoundIdentifier<'a>,
        class_binding: &BoundIdentifier<'a>,
        class_symbol_id: Option<SymbolId>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let Expression::AssignmentExpression(assign_expr) = expr else { unreachable!() };
        let operator = assign_expr.operator;
        let AssignmentTarget::PrivateFieldExpression(field_expr) = &mut assign_expr.left else {
            unreachable!()
        };

        // Check if object (`object` in `object.#prop`) is a reference to class name
        // TODO: Combine this check with `duplicate_object`. Both check if `object` is an identifier,
        // and look up the `SymbolId`.
        let object_reference =
            Self::shortcut_static_class(class_symbol_id, &field_expr.object, ctx);

        // If `object` is reference to class name, there's no need for the class brand assertion.
        // `Class.#prop = value` -> `_prop._ = value`
        // `Class.#prop += value` -> `_prop._ = _prop._ + value`
        // `Class.#prop &&= value` -> `_prop._ && (_prop._ = 1)`
        // TODO(improve-on-babel): These shortcuts could be shorter - just swap `Class.#prop` for `_prop._`.
        // Or does that behave slightly differently if `Class.#prop` is an object with `valueOf` method?
        if let Some((class_symbol_id, object_reference_id)) = object_reference {
            // Replace left side of assignment with `_prop._`
            let field_expr_span = field_expr.span;
            assign_expr.left = Self::create_underscore_member_expr_target(
                prop_binding.create_read_expression(ctx),
                field_expr_span,
                ctx,
            );

            // Delete reference for `object` as `object.#prop` has been removed
            ctx.scoping_mut().delete_resolved_reference(class_symbol_id, object_reference_id);

            if operator == AssignmentOperator::Assign {
                // `Class.#prop = value` -> `_prop._ = value`
                // Left side already replaced with `_prop._`. Nothing further to do.
            } else {
                let prop_obj = Self::create_underscore_member_expression(
                    prop_binding.create_read_expression(ctx),
                    field_expr_span,
                    ctx,
                );

                if let Some(operator) = operator.to_binary_operator() {
                    // `Class.#prop += value` -> `_prop._ = _prop._ + value`
                    assign_expr.operator = AssignmentOperator::Assign;
                    assign_expr.right.replace_with(|value| {
                        Expression::new_binary_expression(SPAN, prop_obj, operator, value, ctx)
                    });
                } else if let Some(operator) = operator.to_logical_operator() {
                    // `Class.#prop &&= value` -> `_prop._ && (_prop._ = value)`
                    let span = assign_expr.span;
                    assign_expr.span = SPAN;
                    assign_expr.operator = AssignmentOperator::Assign;
                    expr.replace_with(|right| {
                        Expression::new_logical_expression(span, prop_obj, operator, right, ctx)
                    });
                } else {
                    // The above covers all types of `AssignmentOperator`
                    unreachable!();
                }
            }
        } else {
            // Substitute left side of assignment with `_prop._`, and get owned `object` from old left side
            let assignee = Self::create_underscore_member_expr_target(
                prop_binding.create_read_expression(ctx),
                SPAN,
                ctx,
            );
            let old_assignee = mem::replace(&mut assign_expr.left, assignee);
            let field_expr = match old_assignee {
                AssignmentTarget::PrivateFieldExpression(field_expr) => field_expr.unbox(),
                _ => unreachable!(),
            };
            let object = field_expr.object.into_inner_expression();

            let class_ident = class_binding.create_read_expression(ctx);
            let value = assign_expr.right.take_in(ctx);

            if operator == AssignmentOperator::Assign {
                // Replace right side of assignment with `_assertClassBrand(Class, object, _prop)`
                // TODO: Ensure there are tests for nested classes with references to private static props
                // of outer class inside inner class, to make sure we're getting the right `class_binding`.
                assign_expr.right =
                    self.create_assert_class_brand(class_ident, object, value, SPAN, ctx);
            } else {
                // Make 2 copies of `object`
                let (object1, object2) = self.duplicate_object(object, ctx);

                let prop_ident = prop_binding.create_read_expression(ctx);
                let class_ident2 = class_binding.create_read_expression(ctx);

                if let Some(operator) = operator.to_binary_operator() {
                    // `object.#prop += value`
                    // -> `_prop._ = _assertClassBrand(Class, object, _assertClassBrand(Class, object, _prop)._ + value)`

                    // TODO(improve-on-babel): Are 2 x `_assertClassBrand` calls required?
                    // Wouldn't `_prop._ = _assertClassBrand(Class, object, _prop)._ + value` do the same?

                    // `_assertClassBrand(Class, object, _prop)._`
                    let get_expr = self.create_assert_class_brand_underscore(
                        class_ident,
                        object2,
                        prop_ident,
                        SPAN,
                        ctx,
                    );
                    // `_assertClassBrand(Class, object, _prop)._ + value`
                    let value =
                        Expression::new_binary_expression(SPAN, get_expr, operator, value, ctx);
                    // `_assertClassBrand(Class, object, _assertClassBrand(Class, object, _prop)._ + value)`
                    assign_expr.operator = AssignmentOperator::Assign;
                    assign_expr.right =
                        self.create_assert_class_brand(class_ident2, object1, value, SPAN, ctx);
                } else if let Some(operator) = operator.to_logical_operator() {
                    // `object.#prop &&= value`
                    // -> `_assertClassBrand(Class, object, _prop)._ && (_prop._ = _assertClassBrand(Class, object, value))`

                    // TODO(improve-on-babel): Are 2 x `_assertClassBrand` calls required?
                    // Wouldn't `_assertClassBrand(Class, object, _prop)._ && _prop._ = value` do the same?

                    // `_assertClassBrand(Class, object, _prop)._`
                    let left = self.create_assert_class_brand_underscore(
                        class_ident,
                        object1,
                        prop_ident,
                        SPAN,
                        ctx,
                    );
                    // Mutate existing assignment expression to `_prop._ = _assertClassBrand(Class, object, value)`
                    // and take ownership of it
                    let span = assign_expr.span;
                    assign_expr.span = SPAN;
                    assign_expr.operator = AssignmentOperator::Assign;
                    assign_expr.right =
                        self.create_assert_class_brand(class_ident2, object2, value, SPAN, ctx);
                    // `_assertClassBrand(Class, object, _prop)._ && (_prop._ = _assertClassBrand(Class, object, value))`
                    expr.replace_with(|right| {
                        Expression::new_logical_expression(span, left, operator, right, ctx)
                    });
                } else {
                    // The above covers all types of `AssignmentOperator`
                    unreachable!();
                }
            }
        }
    }

    /// Transform assignment expression with instance private prop as assignee.
    ///
    /// * `object.#prop = value`
    ///   -> `_classPrivateFieldSet2(_prop, object, value)`
    /// * `object.#prop += value`
    ///   -> `_classPrivateFieldSet2(_prop, object, _classPrivateFieldGet2(_prop, object) + value)`
    /// * `object.#prop &&= value`
    ///   -> `_classPrivateFieldGet2(_prop, object) && _classPrivateFieldSet2(_prop, object, value)`
    ///
    /// A setter's return value is not the value of the assignment. If `#prop` is an accessor and
    /// the value is used, assign to the setter instead of calling it:
    ///
    /// * `object.#prop += value`
    ///   -> `_toSetter(_set_prop.bind(_assertClassBrand(Class, object)))._ = _get_prop.call(_assertClassBrand(Class, object)) + value`
    //
    // `#[inline]` so that compiler sees `expr` is an `Expression::AssignmentExpression` with
    // `AssignmentTarget::PrivateFieldExpression` on left, and that clones in
    // `transform_assignment_expression` can be elided.
    #[inline]
    fn transform_instance_assignment_expression(
        &self,
        expr: &mut Expression<'a>,
        get_binding: Option<&BoundIdentifier<'a>>,
        set_binding: Option<&BoundIdentifier<'a>>,
        class_binding: Option<&BoundIdentifier<'a>>,
        is_accessor: bool,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let is_value_used = Self::is_value_used(ctx);

        expr.replace_with(|expr| {
            let Expression::AssignmentExpression(assign_expr) = expr else {
                unreachable!();
            };
            let AssignmentExpression { span, operator, right: value, left, .. } =
                assign_expr.unbox();
            let AssignmentTarget::PrivateFieldExpression(field_expr) = left else { unreachable!() };
            let PrivateFieldExpression { field, object, .. } = field_expr.unbox();

            if operator == AssignmentOperator::Assign {
                // `object.#prop = value` -> `_classPrivateFieldSet2(_prop, object, value)`
                return self.create_private_setter(
                    &field.name,
                    class_binding,
                    set_binding,
                    object,
                    value,
                    span,
                    ctx,
                );
            }

            // Logical assignment reads before preparing the setter. A getter can reassign
            // the receiver binding, so preserve its original value for the subsequent write.
            let (object1, object2) = duplicate_expression(
                object.into_inner_expression(),
                operator.to_logical_operator().is_some(),
                ctx,
            );

            if let Some(operator) = operator.to_binary_operator() {
                // `object.#prop += value`
                // -> `_classPrivateFieldSet2(_prop, object, _classPrivateFieldGet2(_prop, object) + value)`

                // `_classPrivateFieldGet2(_prop, object)`
                let get_call = self.create_private_getter(
                    &field.name,
                    class_binding,
                    get_binding,
                    is_accessor,
                    object2,
                    SPAN,
                    ctx,
                );

                // `_classPrivateFieldGet2(_prop, object) + value`
                let value = Expression::new_binary_expression(SPAN, get_call, operator, value, ctx);

                // `_classPrivateFieldSet2(_prop, object, _classPrivateFieldGet2(_prop, object) + value)`
                self.create_private_setter_with_value(
                    &field.name,
                    class_binding,
                    set_binding,
                    object1,
                    value,
                    is_value_used,
                    span,
                    ctx,
                )
            } else if let Some(operator) = operator.to_logical_operator() {
                // `object.#prop &&= value`
                // -> `_classPrivateFieldGet2(_prop, object) && _classPrivateFieldSet2(_prop, object, value)`

                // `_classPrivateFieldGet2(_prop, object)`
                let get_call = self.create_private_getter(
                    &field.name,
                    class_binding,
                    get_binding,
                    is_accessor,
                    object1,
                    SPAN,
                    ctx,
                );

                // `_classPrivateFieldSet2(_prop, object, value)`
                let set_call = self.create_private_setter_with_value(
                    &field.name,
                    class_binding,
                    set_binding,
                    object2,
                    value,
                    is_value_used,
                    SPAN,
                    ctx,
                );

                // `_classPrivateFieldGet2(_prop, object) && _classPrivateFieldSet2(_prop, object, value)`
                Expression::new_logical_expression(span, get_call, operator, set_call, ctx)
            } else {
                // The above covers all types of `AssignmentOperator`
                unreachable!();
            }
        });
    }

    /// Transform update expression (`++` or `--`) where argument is private field.
    ///
    /// Instance prop (not loose):
    ///
    /// * `++object.#prop` ->
    /// ```js
    /// _classPrivateFieldSet(
    ///   _prop, object,
    ///   (_object$prop = _classPrivateFieldGet(_prop, object), ++_object$prop)
    /// ),
    /// ```
    ///
    /// * `object.#prop++` ->
    /// ```js
    /// (
    ///   _classPrivateFieldSet(
    ///     _prop, object,
    ///     (
    ///       _object$prop = _classPrivateFieldGet(_prop, object),
    ///       _object$prop2 = _object$prop++,
    ///       _object$prop
    ///     )
    ///   ),
    ///   _object$prop2
    /// )
    /// ```
    ///
    /// Static prop (not loose):
    ///
    /// * `++object.#prop` ->
    /// ```js
    /// _prop._ = _assertClassBrand(
    ///   Class, object,
    ///   (_object$prop = _assertClassBrand(Class, object, _prop)._, ++_object$prop)
    /// )
    /// ```
    ///
    /// * `object.#prop++` ->
    /// ```js
    /// (
    ///   _prop._ = _assertClassBrand(
    ///     Class, object,
    ///     (
    ///       _object$prop = _assertClassBrand(Class, object, _prop)._,
    ///       _object$prop2 = _object$prop++,
    ///       _object$prop
    ///     )
    ///   ),
    ///   _object$prop2
    /// )
    /// ```
    ///
    /// Loose:
    /// `++object.#prop` -> `++_classPrivateFieldLooseBase(object, _prop)[_prop]`
    /// `object.#prop++` -> `_classPrivateFieldLooseBase(object, _prop)[_prop]++`
    ///
    /// Output in all cases contains an `UpdateExpression`, so mutate existing `UpdateExpression`
    /// rather than creating a new one.
    //
    // `#[inline]` so that compiler sees that `expr` is an `Expression::UpdateExpression`
    #[inline]
    pub(super) fn transform_update_expression(
        &mut self,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let Expression::UpdateExpression(update_expr) = expr else { unreachable!() };
        if matches!(&update_expr.argument, SimpleAssignmentTarget::PrivateFieldExpression(_)) {
            self.transform_update_expression_impl(expr, ctx);
        }
    }

    // TODO: Split up this function into 2 halves for static and instance props
    fn transform_update_expression_impl(
        &mut self,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        // Unfortunately no way to make compiler see that these branches are provably unreachable.
        // This function is much too large to inline.
        let Expression::UpdateExpression(update_expr) = expr else { unreachable!() };
        let field_expr = match &mut update_expr.argument {
            SimpleAssignmentTarget::PrivateFieldExpression(field_expr) => field_expr.as_mut(),
            _ => unreachable!(),
        };

        if self.private_field_is_property(&field_expr.field) {
            // `object.#prop++` -> `_classPrivateFieldLooseBase(object, _prop)[_prop]++`
            update_expr.argument.replace_with(|argument| {
                let SimpleAssignmentTarget::PrivateFieldExpression(field_expr) = argument else {
                    unreachable!()
                };

                let prop_binding =
                    self.classes_stack.find_private_prop(&field_expr.field).prop_binding;
                let field_expr = field_expr.unbox();
                let replacement = Self::create_private_field_member_expr_loose(
                    field_expr.object,
                    prop_binding,
                    field_expr.span,
                    ctx,
                );
                SimpleAssignmentTarget::from(replacement)
            });
            return;
        }

        let ResolvedGetSetPrivateProp {
            get_binding,
            set_binding,
            class_bindings,
            uses_static_lowering,
            is_method,
            is_declaration,
            is_accessor,
        } = self.classes_stack.find_get_set_private_prop(&field_expr.field);

        let temp_var_name_base = get_var_name_from_node(field_expr);

        // TODO(improve-on-babel): Could avoid `move_expression` here and replace `update_expr.argument` instead.
        // Only doing this first to match the order Babel creates temp vars.
        let object = field_expr.object.get_inner_expression_mut().take_in(ctx);

        if uses_static_lowering && !is_method {
            // Unwrap is safe because `is_method` is false, then private prop is always have a `get_binding`
            // and `set_binding` and they are always are the same.
            let prop_binding = get_binding.unwrap();
            let prop_ident = prop_binding.create_read_expression(ctx);
            let prop_ident2 = prop_binding.create_read_expression(ctx);
            // If `object` is reference to class name, and class is declaration, use shortcuts:
            // `++Class.#prop` -> `_prop._ = ((_Class$prop = _prop._), ++_Class$prop)`
            // `Class.#prop++` -> `_prop._ = (_Class$prop = _prop._, _Class$prop2 = _Class$prop++, _Class$prop), _Class$prop2`

            // TODO(improve-on-babel): These shortcuts could be shorter - just `_prop._++` / `++_prop._`.
            // Or does that behave slightly differently if `Class.#prop` is an object with `valueOf` method?
            // TODO(improve-on-babel): No reason not to apply these shortcuts for class expressions too.

            // ```
            // _prop._ = _assertClassBrand(
            //   Class, object,
            //   (_object$prop = _assertClassBrand(Class, object, _prop)._, ++_object$prop)
            // )
            // ```

            // TODO(improve-on-babel): Are 2 x `_assertClassBrand` calls required?
            // Wouldn't `++_assertClassBrand(C, object, _prop)._` do the same?

            // Check if object (`object` in `object.#prop`) is a reference to class name
            // TODO: Combine this check with `duplicate_object`. Both check if `object` is an identifier,
            // and look up the `SymbolId`.
            let object_reference = Self::shortcut_static_class(
                class_bindings.shortcut_class_symbol_id(is_declaration),
                &object,
                ctx,
            );

            // `_assertClassBrand(Class, object, _prop)._` or `_prop._`
            let (get_expr, object, class_ident) = if let Some(object_reference) = object_reference {
                // Delete reference for `object` as `object.#prop` is being removed
                let (class_symbol_id, object_reference_id) = object_reference;
                ctx.scoping_mut().delete_resolved_reference(class_symbol_id, object_reference_id);

                // `_prop._`
                let get_expr = Self::create_underscore_member_expression(prop_ident, SPAN, ctx);
                (get_expr, object, None)
            } else {
                let class_binding = class_bindings.get_or_init_static_private_binding(ctx);
                let class_ident = class_binding.create_read_expression(ctx);
                let class_ident2 = class_binding.create_read_expression(ctx);

                // Make 2 copies of `object`
                let (object1, object2) = self.duplicate_object(object, ctx);

                // `_assertClassBrand(Class, object, _prop)._`
                let get_call = self.create_assert_class_brand_underscore(
                    class_ident,
                    object2,
                    prop_ident,
                    SPAN,
                    ctx,
                );
                (get_call, object1, Some(class_ident2))
            };

            // `_object$prop = _assertClassBrand(Class, object, _prop)._`
            let temp_binding = VarDeclarationsStore::create_uid_var(&temp_var_name_base, ctx);
            let assignment = create_assignment(&temp_binding, get_expr, SPAN, ctx);

            // `++_object$prop` / `_object$prop++` (reusing existing `UpdateExpression`)
            let UpdateExpression { span, prefix, .. } = **update_expr;
            update_expr.span = SPAN;
            update_expr.argument = temp_binding.create_read_write_simple_target(ctx);
            expr.replace_with(|update_expr| {
                if prefix {
                    // Source = `++object.#prop` (prefix `++`)

                    // `(_object$prop = _assertClassBrand(Class, object, _prop)._, ++_object$prop)`
                    let mut value =
                        Expression::new_sequence_expression(SPAN, [assignment, update_expr], ctx);

                    // If no shortcut, wrap in `_assertClassBrand(Class, object, <value>)`
                    if let Some(class_ident) = class_ident {
                        value =
                            self.create_assert_class_brand(class_ident, object, value, SPAN, ctx);
                    }

                    // `_prop._ = <value>`
                    Expression::new_assignment_expression(
                        span,
                        AssignmentOperator::Assign,
                        Self::create_underscore_member_expr_target(prop_ident2, SPAN, ctx),
                        value,
                        ctx,
                    )
                } else {
                    // Source = `object.#prop++` (postfix `++`)

                    // `_object$prop2 = _object$prop++`
                    let temp_binding2 =
                        VarDeclarationsStore::create_uid_var(&temp_var_name_base, ctx);
                    let assignment2 = create_assignment(&temp_binding2, update_expr, SPAN, ctx);

                    // `(_object$prop = _assertClassBrand(Class, object, _prop)._, _object$prop2 = _object$prop++, _object$prop)`
                    let mut value = Expression::new_sequence_expression(
                        SPAN,
                        [assignment, assignment2, temp_binding.create_read_expression(ctx)],
                        ctx,
                    );

                    // If no shortcut, wrap in `_assertClassBrand(Class, object, <value>)`
                    if let Some(class_ident) = class_ident {
                        value =
                            self.create_assert_class_brand(class_ident, object, value, SPAN, ctx);
                    }

                    // `_prop._ = <value>`
                    let assignment3 = Expression::new_assignment_expression(
                        SPAN,
                        AssignmentOperator::Assign,
                        Self::create_underscore_member_expr_target(prop_ident2, SPAN, ctx),
                        value,
                        ctx,
                    );

                    // `(_prop._ = <value>, _object$prop2)`
                    // TODO(improve-on-babel): Final `_object$prop2` is only needed if this expression
                    // is consumed (i.e. not in an `ExpressionStatement`)
                    Expression::new_sequence_expression(
                        span,
                        [assignment3, temp_binding2.create_read_expression(ctx)],
                        ctx,
                    )
                }
            });
        } else {
            // Clone as borrow restrictions.
            // TODO: Try to find a way to avoid this.
            let class_binding = is_method.then(|| {
                if uses_static_lowering {
                    class_bindings.get_or_init_static_private_binding(ctx).clone()
                } else {
                    class_bindings.brand().clone()
                }
            });
            let get_binding = get_binding.cloned();
            let set_binding = set_binding.cloned();
            let private_name = field_expr.field.name;

            // Make 2 copies of `object`
            let (object1, object2) = self.duplicate_object(object, ctx);

            // `_classPrivateFieldGet(_prop, object)`
            let get_call = self.create_private_getter(
                &private_name,
                class_binding.as_ref(),
                get_binding.as_ref(),
                is_accessor,
                object2,
                SPAN,
                ctx,
            );

            // `_object$prop = _classPrivateFieldGet(_prop, object)`
            let temp_binding = VarDeclarationsStore::create_uid_var(&temp_var_name_base, ctx);
            let assignment = create_assignment(&temp_binding, get_call, SPAN, ctx);

            // `++_object$prop` / `_object$prop++` (reusing existing `UpdateExpression`)
            let UpdateExpression { span, prefix, .. } = **update_expr;
            update_expr.span = SPAN;
            update_expr.argument = temp_binding.create_read_write_simple_target(ctx);
            let is_value_used = Self::is_value_used(ctx);
            expr.replace_with(|update_expr| {
                if prefix {
                    // Source = `++object.#prop` (prefix `++`)
                    // `(_object$prop = _classPrivateFieldGet(_prop, object), ++_object$prop)`
                    let value =
                        Expression::new_sequence_expression(SPAN, [assignment, update_expr], ctx);
                    // `_classPrivateFieldSet(_prop, object, <value>)`
                    self.create_private_setter_with_value(
                        &private_name,
                        class_binding.as_ref(),
                        set_binding.as_ref(),
                        object1,
                        value,
                        is_value_used,
                        span,
                        ctx,
                    )
                } else {
                    // Source = `object.#prop++` (postfix `++`)
                    // `_object$prop2 = _object$prop++`
                    let temp_binding2 =
                        VarDeclarationsStore::create_uid_var(&temp_var_name_base, ctx);
                    let assignment2 = create_assignment(&temp_binding2, update_expr, SPAN, ctx);

                    // `(_object$prop = _classPrivateFieldGet(_prop, object), _object$prop2 = _object$prop++, _object$prop)`
                    let value = Expression::new_sequence_expression(
                        SPAN,
                        [assignment, assignment2, temp_binding.create_read_expression(ctx)],
                        ctx,
                    );

                    // `_classPrivateFieldSet(_prop, object, <value>)`
                    let set_call = self.create_private_setter(
                        &private_name,
                        class_binding.as_ref(),
                        set_binding.as_ref(),
                        object1,
                        value,
                        span,
                        ctx,
                    );
                    // `(_classPrivateFieldSet(_prop, object, <value>), _object$prop2)`
                    // TODO(improve-on-babel): Final `_object$prop2` is only needed if this expression
                    // is consumed (i.e. not in an `ExpressionStatement`)
                    Expression::new_sequence_expression(
                        span,
                        [set_call, temp_binding2.create_read_expression(ctx)],
                        ctx,
                    )
                }
            });
        }
    }

    /// Transform chain expression where includes a private field.
    //
    // `#[inline]` so that compiler sees that `expr` is an `Expression::ChainExpression`
    #[inline]
    pub(super) fn transform_chain_expression(
        &mut self,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if ctx.state.var_declarations.parameter_depth != 0
            && let Expression::ChainExpression(chain) = expr
            && self.chain_needs_local_receiver(chain, ctx)
        {
            *expr = wrap_expression_in_arrow_function_iife(expr.take_in(ctx), ctx);
            return;
        }
        if let Some((result, mut chain_expr)) = self.transform_chain_expression_impl(expr, ctx) {
            // A conditional loses the reference needed by a parenthesized method call.
            if matches!(
                chain_expr,
                Expression::StaticMemberExpression(_) | Expression::ComputedMemberExpression(_)
            ) && is_chain_callee(ctx)
            {
                chain_expr = bind_member_receiver(chain_expr.into_member_expression(), ctx);
            }
            *expr = Self::wrap_conditional_check(result, chain_expr, ctx);
        }
    }

    fn transform_chain_expression_impl(
        &mut self,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<(Expression<'a>, Expression<'a>)> {
        let Expression::ChainExpression(chain_expr) = expr else { unreachable!() };

        let element = &mut chain_expr.expression;
        if let ChainElement::PrivateFieldExpression(field) = element
            && self.private_field_needs_lowering(&field.field)
        {
            // The PrivateFieldExpression must be transformed, so we can convert it to a normal expression here.
            let mut chain_expr = Self::convert_chain_expression_to_expression(expr, ctx);
            let bind_context =
                match ctx.ancestors().find(|ancestor| !ancestor.is_parenthesized_expression()) {
                    Some(Ancestor::CallExpressionCallee(call)) => Some(*call.optional()),
                    Some(Ancestor::TaggedTemplateExpressionTag(_)) => Some(false),
                    _ => None,
                };
            let result = self
                .transform_private_field_expression_of_chain_expression(&mut chain_expr, bind_context, ctx)
                .expect("The ChainExpression must contain at least one optional expression, so it can never be `None` here.");
            Some((result, chain_expr))
        } else if let Some(result) = self.transform_chain_expression_element(element, ctx) {
            let receiver = if matches!(ctx.ancestor(1), Ancestor::CallExpressionCallee(_))
                && let ChainElement::PrivateFieldExpression(field) = element
            {
                // A native private method can follow a lowered private field in the same chain.
                let (object, receiver) = self.duplicate_object(field.object.take_in(ctx), ctx);
                field.object = object;
                Some(receiver)
            } else {
                None
            };
            let mut chain_expr = Self::convert_chain_expression_to_expression(expr, ctx);
            if let Some(receiver) = receiver {
                let optional = matches!(ctx.ancestor(1), Ancestor::CallExpressionCallee(call) if *call.optional());
                let callee = Expression::new_static_member_expression(
                    SPAN,
                    chain_expr,
                    IdentifierName::new(SPAN, "bind", ctx),
                    optional,
                    ctx,
                );
                let call = Expression::new_call_expression(
                    SPAN,
                    callee,
                    None,
                    [Argument::from(receiver)],
                    false,
                    ctx,
                );
                chain_expr =
                    Self::ensure_optional_expression_wrapped_by_chain_expression(call, ctx);
            }
            Some((result, chain_expr))
        } else {
            // "Entering this branch indicates that the chain element has been changed and updated directly in
            // `element` or do nothing because haven't found any private field."
            None
        }
    }

    /// Transform non-private field expression of chain element.
    ///
    /// [`ChainElement::PrivateFieldExpression`] is handled in [`Self::transform_chain_expression`].
    fn transform_chain_expression_element(
        &mut self,
        element: &mut ChainElement<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        match element {
            expression @ match_member_expression!(ChainElement) => self
                .transform_member_expression_of_chain_expression(
                    expression.to_member_expression_mut(),
                    ctx,
                ),
            ChainElement::CallExpression(call) => {
                self.transform_call_expression_of_chain_expression(call, ctx)
            }
            ChainElement::TSNonNullExpression(non_null) => {
                self.transform_chain_element_recursively(&mut non_null.expression, ctx)
            }
        }
    }

    /// Recursively find the first private field expression in the chain element and transform it.
    fn transform_chain_element_recursively(
        &mut self,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        match expr {
            Expression::PrivateFieldExpression(field)
                if self.private_field_needs_lowering(&field.field) =>
            {
                self.transform_private_field_expression_of_chain_expression(expr, None, ctx)
            }
            match_member_expression!(Expression) => self
                .transform_member_expression_of_chain_expression(
                    expr.to_member_expression_mut(),
                    ctx,
                ),
            Expression::CallExpression(call) => {
                self.transform_call_expression_of_chain_expression(call, ctx)
            }
            _ => {
                debug_assert_expr_is_not_parenthesis_or_typescript_syntax(
                    expr,
                    &ctx.state.source_path,
                );
                None
            }
        }
    }

    /// Go through the part of chain element and transform the object/callee of first encountered optional member/call.
    ///
    /// Ident:
    ///  * `Foo?.bar`:
    ///      - Passed-in `expr` will be mutated to `Foo.bar`
    ///      - Returns `Foo === null || Foo === void 0 ? void 0`
    ///
    /// MemberExpression:
    ///  * `Foo?.bar?.baz`:
    ///     - Passed-in `expr` will be mutated to `_Foo$bar.baz`
    ///     - Returns `Foo === null || Foo === void 0 ? void 0`
    ///
    /// CallExpression:
    ///  See [`Self::transform_call_expression_to_bind_proper_context`]
    ///
    fn transform_first_optional_expression(
        &mut self,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let object = match expr {
            Expression::CallExpression(call) => {
                if call.optional {
                    call.optional = false;
                    if call.callee.is_member_expression() {
                        // Special case for call expression because we need to make sure it has a proper context
                        return Some(
                            self.transform_call_expression_to_bind_proper_context(expr, ctx),
                        );
                    }
                    &mut call.callee
                } else {
                    return self.transform_first_optional_expression(&mut call.callee, ctx);
                }
            }
            Expression::StaticMemberExpression(member) => {
                if member.optional {
                    member.optional = false;
                    &mut member.object
                } else {
                    return self.transform_first_optional_expression(&mut member.object, ctx);
                }
            }
            Expression::ComputedMemberExpression(member) => {
                if member.optional {
                    member.optional = false;
                    &mut member.object
                } else {
                    return self.transform_first_optional_expression(&mut member.object, ctx);
                }
            }
            Expression::PrivateFieldExpression(member) => {
                if member.optional {
                    member.optional = false;
                    &mut member.object
                } else {
                    return self.transform_first_optional_expression(&mut member.object, ctx);
                }
            }
            _ => return None,
        };

        let result = self.transform_expression_to_wrap_nullish_check(object, ctx);
        Some(result)
    }

    /// Transform private field expression of chain expression.
    ///
    /// Returns `None` if the `expr` doesn't contain any optional expression.
    fn transform_private_field_expression_of_chain_expression(
        &mut self,
        expr: &mut Expression<'a>,
        bind_context: Option<bool>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let Expression::PrivateFieldExpression(field_expr) = expr else { unreachable!() };

        let is_optional = field_expr.optional;
        let object = &mut field_expr.object;

        let result = if is_optional {
            Some(self.transform_expression_to_wrap_nullish_check(object, ctx))
        } else {
            self.transform_first_optional_expression(object, ctx)
        };

        if let Some(optional) = bind_context {
            // `(Foo?.#m)();` -> `(Foo === null || Foo === void 0 ? void 0 : _m._.bind(Foo))();`
            // Only bind when the private field is the chain's result, not an intermediate object.
            *expr = self.transform_bindable_private_field(field_expr, optional, ctx);
        } else {
            self.transform_private_field_expression(expr, ctx);
        }

        result
    }

    fn transform_member_expression_of_chain_expression(
        &mut self,
        member: &mut MemberExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let is_optional = member.optional();
        let object = member.object_mut().get_inner_expression_mut();
        let result = self.transform_chain_element_recursively(object, ctx)?;
        if is_optional && !object.is_identifier_reference() {
            // `o?.Foo.#self.self?.self.unicorn;` -> `(result ? void 0 : object)?.self.unicorn`
            //  ^^^^^^^^^^^^^^^^^ the object has transformed, if the current member is optional,
            //                    then we need to wrap it to a conditional expression
            object.replace_with(|owned_object| {
                Self::wrap_conditional_check(result, owned_object, ctx)
            });
            None
        } else {
            Some(result)
        }
    }

    fn transform_call_expression_of_chain_expression(
        &mut self,
        call_expr: &mut CallExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let is_optional = call_expr.optional;

        let callee = call_expr.callee.get_inner_expression_mut();
        if let Expression::PrivateFieldExpression(field) = callee
            && self.private_field_needs_lowering(&field.field)
        {
            let result = self.transform_first_optional_expression(callee, ctx);
            // If the `callee` has no optional expression, we need to transform it using `transform_call_expression_impl` directly.
            // `Foo.bar.#m?.();` -> `_assertClassBrand(Foo, _Foo$bar = Foo.bar, _m)._?.call(_Foo$bar);`
            //          ^^^^ only the private field is optional
            // Move out parenthesis and typescript syntax
            call_expr.callee = callee.take_in(ctx);
            self.transform_call_expression_impl(call_expr, ctx);
            return result;
        }

        if !is_optional {
            return self.transform_chain_element_recursively(callee, ctx);
        }

        // `(a?.#o.m)?.()` can continue the inner chain like `a?.#o.m?.()`.
        // Keep the final member available for receiver capture below.
        let result = if let Expression::ChainExpression(chain) = callee
            && matches!(
                chain.expression,
                ChainElement::StaticMemberExpression(_) | ChainElement::ComputedMemberExpression(_)
            ) {
            let result = self.transform_chain_expression_element(&mut chain.expression, ctx)?;
            *callee = Self::convert_chain_expression_to_expression(callee, ctx);
            result
        } else {
            self.transform_chain_element_recursively(callee, ctx)?
        };

        // Capture the receiver before the conditional turns the member into a value.
        let object = callee.to_member_expression_mut().object_mut();
        let (assignment, context) = self.duplicate_object(object.take_in(ctx), ctx);
        *object = assignment;
        let callee = call_expr.callee.take_in(ctx);
        let callee = Self::wrap_conditional_check(result, callee, ctx);
        Self::substitute_callee_and_insert_context(call_expr, callee, context, ctx);

        None
    }

    /// Transform expression to wrap nullish check.
    ///
    /// Returns:
    ///   * Bound Identifier: `A` -> `A === null || A === void 0`
    ///   * `this`: `this` -> `this === null || this === void 0`
    ///   * Unbound Identifier or anything else: `A.B` -> `(_A$B = A.B) === null || _A$B === void 0`
    ///
    /// NOTE: This method will mutate the passed-in `object` to a second copy of
    /// [`Self::duplicate_object_twice`]'s return.
    fn transform_expression_to_wrap_nullish_check(
        &mut self,
        object: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let mut owned_object = object.get_inner_expression_mut().take_in(ctx);

        let owned_object = if let Some(result) =
            self.transform_chain_element_recursively(&mut owned_object, ctx)
        {
            // If the `object` contains PrivateFieldExpression, we need to transform it first.
            Self::wrap_conditional_check(result, owned_object, ctx)
        } else {
            Self::ensure_optional_expression_wrapped_by_chain_expression(owned_object, ctx)
        };

        let (assignment, reference1, reference2) = self.duplicate_object_twice(owned_object, ctx);
        *object = reference1;
        self.wrap_nullish_check(assignment, reference2, ctx)
    }

    /// Converts chain expression to expression
    ///
    /// - [ChainElement::CallExpression] -> [Expression::CallExpression]
    /// - [ChainElement::StaticMemberExpression] -> [Expression::StaticMemberExpression]
    /// - [ChainElement::ComputedMemberExpression] -> [Expression::ComputedMemberExpression]
    /// - [ChainElement::PrivateFieldExpression] -> [Expression::PrivateFieldExpression]
    /// - [ChainElement::TSNonNullExpression] -> [TSNonNullExpression::expression]
    //
    // `#[inline]` so that compiler sees that `expr` is an [`Expression::ChainExpression`].
    #[inline]
    fn convert_chain_expression_to_expression(
        expr: &mut Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Expression<'a> {
        let Expression::ChainExpression(chain_expr) = expr.take_in(ctx) else { unreachable!() };
        match chain_expr.unbox().expression {
            element @ match_member_expression!(ChainElement) => {
                Expression::from(element.into_member_expression())
            }
            ChainElement::CallExpression(call) => Expression::CallExpression(call),
            ChainElement::TSNonNullExpression(non_null) => non_null.unbox().expression,
        }
    }

    /// Ensure that the expression is wrapped by a chain expression.
    ///
    /// If the given expression contains optional expression, it will be wrapped by
    /// a chain expression, this way we can ensure the remain optional expression can
    /// be handled by optional-chaining plugin correctly.
    fn ensure_optional_expression_wrapped_by_chain_expression(
        expr: Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Expression<'a> {
        if Self::has_optional_expression(&expr) {
            let chain_element = match expr {
                Expression::CallExpression(call) => ChainElement::CallExpression(call),
                expr @ match_member_expression!(Expression) => {
                    ChainElement::from(expr.into_member_expression())
                }
                _ => unreachable!(),
            };
            Expression::new_chain_expression(SPAN, chain_element, ctx)
        } else {
            expr
        }
    }

    /// Recursively check if the expression has optional expression.
    #[inline]
    fn has_optional_expression(expr: &Expression<'a>) -> bool {
        let mut expr = expr;
        loop {
            match expr {
                Expression::CallExpression(call) => {
                    if call.optional {
                        return true;
                    }
                    expr = call.callee.get_inner_expression();
                }
                Expression::StaticMemberExpression(member) => {
                    if member.optional {
                        return true;
                    }
                    expr = &member.object;
                }
                Expression::ComputedMemberExpression(member) => {
                    if member.optional {
                        return true;
                    }
                    expr = &member.object;
                }
                Expression::PrivateFieldExpression(member) => {
                    if member.optional {
                        return true;
                    }
                    expr = &member.object;
                }
                _ => return false,
            }
        }
    }

    /// Transform call expression to bind a proper context.
    ///
    /// * Callee without a private field:
    ///   `Foo?.bar()?.zoo?.().#x;`
    ///   ->
    ///   `(_Foo$bar$zoo = (_Foo$bar = Foo?.bar())?.zoo) === null || _Foo$bar$zoo === void 0 ? void 0
    ///   : babelHelpers.assertClassBrand(Foo, _Foo$bar$zoo.call(_Foo$bar), _x)._;`
    ///
    /// * Callee has a private field:
    ///   `o?.Foo.#self.getSelf?.().#m?.();`
    ///   ->
    ///   `(_ref = o === null || o === void 0 ? void 0 : (_babelHelpers$assertC =
    ///   babelHelpers.assertClassBrand(Foo, o.Foo, _self)._).getSelf) === null ||
    ///   _ref === void 0 ? void 0 : babelHelpers.assertClassBrand(Foo, _ref$call
    ///   = _ref.call(_babelHelpers$assertC), _m)._?.call(_ref$call);`
    fn transform_call_expression_to_bind_proper_context(
        &mut self,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let Expression::CallExpression(call) = expr else { unreachable!() };

        // `Foo?.bar()?.zoo?.()`
        // ^^^^^^^^^^^ object
        // ^^^^^^^^^^^^^^^^^ callee is a member expression
        let callee = &mut call.callee;
        let callee_member = callee.to_member_expression_mut();
        let is_optional_callee = callee_member.optional();
        let object = callee_member.object_mut().get_inner_expression_mut();

        let context = if let Some(result) = self.transform_chain_element_recursively(object, ctx) {
            if is_optional_callee {
                // `o?.Foo.#self?.getSelf?.().#x;` -> `(_ref$getSelf = (_ref2 = _ref = o === null || o === void 0 ?
                //              ^^ is optional         void 0 : babelHelpers.assertClassBrand(Foo, o.Foo, _self)._)`
                object.replace_with(|object| Self::wrap_conditional_check(result, object, ctx));
                let (assignment, context) = self.duplicate_object(object.take_in(ctx), ctx);
                *object = assignment;
                context
            } else {
                // `o?.Foo.#self.getSelf?.().#m?.();` -> `(_ref = o === null || o === void 0 ? void 0 : (_babelHelpers$assertC =
                //                                        babelHelpers.assertClassBrand(Foo, o.Foo, _self)._).getSelf)`
                // ^^^^^^^^^^^^^^^^^^^^^^ to make sure get `getSelf` call has a proper context, we need to assign
                //                        the parent of callee (i.e `o?.Foo.#self`) to a temp variable,
                //                        and then use it as a first argument of `_ref.call`.
                let (assignment, context) = self.duplicate_object(object.take_in(ctx), ctx);
                *object = assignment;
                callee.replace_with(|callee| Self::wrap_conditional_check(result, callee, ctx));
                context
            }
        } else {
            // `Foo?.bar()?.zoo?.().#x;` -> `(_Foo$bar$zoo = (_Foo$bar = Foo?.bar())?.zoo)`
            // ^^^^^^^^^^^^^^^^ this is a optional function call, to make sure it has a proper context,
            //                  we also need to assign `Foo?.bar()` to a temp variable, and then use
            //                  it as a first argument of `_Foo$bar$zoo`.
            let (assignment, context) = self.duplicate_object(object.take_in(ctx), ctx);
            *object = assignment;
            context
        };

        // After the below transformation, the `callee` will be a temp variable.
        let result = self.transform_expression_to_wrap_nullish_check(callee, ctx);
        let owned_callee = callee.take_in(ctx);
        Self::substitute_callee_and_insert_context(call, owned_callee, context, ctx);
        result
    }

    /// Returns `left === null`
    #[expect(clippy::unused_self)]
    fn wrap_null_check(&self, left: Expression<'a>, ctx: &TraverseCtx<'a>) -> Expression<'a> {
        let operator = if ctx.state.assumptions.no_document_all {
            BinaryOperator::Equality
        } else {
            BinaryOperator::StrictEquality
        };
        Expression::new_binary_expression(
            SPAN,
            left,
            operator,
            Expression::new_null_literal(SPAN, ctx),
            ctx,
        )
    }

    /// Returns `left === void 0`
    fn wrap_void0_check(left: Expression<'a>, ctx: &TraverseCtx<'a>) -> Expression<'a> {
        let operator = BinaryOperator::StrictEquality;
        Expression::new_binary_expression(
            SPAN,
            left,
            operator,
            Expression::new_void_0(SPAN, ctx),
            ctx,
        )
    }

    /// Returns `left1 === null || left2 === void 0`
    fn wrap_nullish_check(
        &self,
        left1: Expression<'a>,
        left2: Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Expression<'a> {
        let null_check = self.wrap_null_check(left1, ctx);
        if ctx.state.assumptions.no_document_all {
            null_check
        } else {
            let void0_check = Self::wrap_void0_check(left2, ctx);
            Expression::new_logical_expression(
                SPAN,
                null_check,
                LogicalOperator::Or,
                void0_check,
                ctx,
            )
        }
    }

    /// Returns `test ? void 0 : alternative`
    fn wrap_conditional_check(
        test: Expression<'a>,
        alternative: Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Expression<'a> {
        Expression::new_conditional_expression(
            SPAN,
            test,
            Expression::new_void_0(SPAN, ctx),
            alternative,
            ctx,
        )
    }

    /// Transform chain expression inside unary expression.
    ///
    /// Instance prop:
    /// * `delete object?.#prop.xyz`
    ///   -> `object === null || object === void 0 ? true : delete _classPrivateFieldGet(_prop, object).xyz;`
    /// * `delete object?.#prop?.xyz;`
    ///   -> `delete (object === null || object === void 0 ? void 0 : _classPrivateFieldGet(_prop, object))?.xyz;`
    ///
    /// Static prop:
    /// * `delete object?.#prop.xyz`
    ///   -> `object === null || object === void 0 ? true : delete _assertClassBrand(Foo, object, _prop)._.xyz;`
    /// * `delete object?.#prop?.xyz;`
    ///   -> `delete (object === null || object === void 0 ? void 0 : _assertClassBrand(Foo, object, _prop)._)?.xyz;`
    //
    // `#[inline]` so that compiler sees that `expr` is an `Expression::UnaryExpression`,
    // and make bailing out if is not `delete <chain expression>` (it rarely will be) a fast path without
    // cost of a function call.
    #[inline]
    pub(super) fn transform_unary_expression(
        &mut self,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let Expression::UnaryExpression(unary_expr) = expr else { unreachable!() };

        if unary_expr.operator == UnaryOperator::Delete
            && matches!(unary_expr.argument.get_inner_expression(), Expression::ChainExpression(_))
        {
            // Leave any remaining optional accesses visible to the optional chaining transform.
            unary_expr.argument = unary_expr.argument.take_in(ctx).into_inner_expression();
            self.transform_unary_expression_impl(expr, ctx);
        }
    }

    fn transform_unary_expression_impl(
        &mut self,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let Expression::UnaryExpression(unary_expr) = expr else { unreachable!() };
        debug_assert_eq!(unary_expr.operator, UnaryOperator::Delete);
        debug_assert!(matches!(unary_expr.argument, Expression::ChainExpression(_)));

        if let Some((result, chain_expr)) =
            self.transform_chain_expression_impl(&mut unary_expr.argument, ctx)
        {
            let span = unary_expr.span;

            // We still need this unary expr, but it needs to be used as the alternative of the conditional
            unary_expr.argument = chain_expr;

            expr.replace_with(|expr| {
                Expression::new_conditional_expression(
                    span,
                    result,
                    Expression::new_boolean_literal(SPAN, true, ctx),
                    expr,
                    ctx,
                )
            });
        }
    }

    /// Transform tagged template expression where tag is a private field.
    ///
    /// Instance prop (not loose):
    /// * "object.#prop`xyz`"
    ///   -> "_classPrivateFieldGet(_prop, object).bind(object)`xyz`"
    /// * "object.obj.#prop`xyz`"
    ///   -> "_classPrivateFieldGet(_prop, _object$obj = object.obj).bind(_object$obj)`xyz`"
    ///
    /// Static prop (not loose):
    /// * "object.#prop`xyz`"
    ///   -> "_assertClassBrand(Class, object, _prop)._.bind(object)`xyz`"
    /// * "object.obj.#prop`xyz`"
    ///   -> "_assertClassBrand(Class, (_object$obj = object.obj), _prop)._.bind(_object$obj)`xyz`"
    ///
    /// Loose:
    /// ```js
    /// object.#prop`xyz`
    /// ```
    /// ->
    /// ```js
    /// _classPrivateFieldLooseBase(object, _prop)[_prop]`xyz`
    /// ```
    //
    // `#[inline]` so that compiler sees that `expr` is an `Expression::TaggedTemplateExpression`
    #[inline]
    pub(super) fn transform_tagged_template_expression(
        &mut self,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let Expression::TaggedTemplateExpression(tagged_temp_expr) = expr else { unreachable!() };
        if self.needs_local_receiver(&tagged_temp_expr.tag, ctx) {
            *expr = wrap_expression_in_arrow_function_iife(expr.take_in(ctx), ctx);
            return;
        }
        let Expression::PrivateFieldExpression(field_expr) =
            tagged_temp_expr.tag.get_inner_expression_mut()
        else {
            return;
        };

        tagged_temp_expr.tag = self.transform_tagged_template_expression_impl(field_expr, ctx);
    }

    fn transform_tagged_template_expression_impl(
        &mut self,
        field_expr: &mut PrivateFieldExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        if self.private_field_is_property(&field_expr.field) {
            // "object.#prop`xyz`" -> "_classPrivateFieldLooseBase(object, _prop)[_prop]`xyz`"
            //
            // Babel adds an additional `.bind(object)`:
            // ```js
            // _classPrivateFieldLooseBase(object, _prop)[_prop].bind(object)`xyz`"
            // //                                               ^^^^^^^^^^^^^
            // ```
            // But this is not needed, so we omit it.
            let prop_binding = self.classes_stack.find_private_prop(&field_expr.field).prop_binding;

            let object = field_expr.object.take_in(ctx);
            let replacement = Self::create_private_field_member_expr_loose(
                object,
                prop_binding,
                field_expr.span,
                ctx,
            );
            Expression::from(replacement)
        } else {
            self.transform_bindable_private_field(field_expr, false, ctx)
        }
    }

    fn transform_bindable_private_field(
        &mut self,
        field_expr: &mut PrivateFieldExpression<'a>,
        optional: bool,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let (callee, context) = self.transform_private_field_callee(field_expr, ctx);

        // Return `<callee>.bind(object)` for use as a tagged template's tag or the callee of
        // `(object?.#prop)()`.
        let callee = Expression::new_static_member_expression(
            SPAN,
            callee,
            IdentifierName::new(SPAN, "bind", ctx),
            optional,
            ctx,
        );
        let arguments = ArenaVec::from_value_in(Argument::from(context), ctx);
        let call =
            Expression::new_call_expression(field_expr.span, callee, None, arguments, false, ctx);
        Self::ensure_optional_expression_wrapped_by_chain_expression(call, ctx)
    }

    /// Transform private field in assignment pattern.
    ///
    /// Instance prop:
    /// * `[object.#prop] = arr` -> `[_toSetter(_classPrivateFieldSet, [_prop, object])._] = arr`
    /// * `({x: object.#prop} = obj)` -> `({ x: _toSetter(_classPrivateFieldSet, [_prop, object])._ } = obj)`
    ///
    /// Static prop:
    /// (same as `Expression::PrivateFieldExpression` is transformed to)
    /// * `[object.#prop] = arr` -> `[_assertClassBrand(Class, object, _prop)._] = arr`
    /// * `({x: object.#prop} = obj)` -> `({ x: _assertClassBrand(Class, object, _prop)._ } = obj)`
    //
    // `#[inline]` because most `AssignmentTarget`s are not `PrivateFieldExpression`s.
    // So we want to bail out in that common case without the cost of a function call.
    // Transform of `PrivateFieldExpression`s in broken out into `transform_assignment_target_impl` to
    // keep this function as small as possible.
    #[inline]
    pub(super) fn transform_assignment_target(
        &mut self,
        target: &mut AssignmentTarget<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        // `object.#prop` in assignment pattern.
        // Must be in assignment pattern, as `enter_expression` already transformed `AssignmentExpression`s.
        if matches!(target, AssignmentTarget::PrivateFieldExpression(_)) {
            self.transform_assignment_target_impl(target, ctx);
        }
    }

    fn transform_assignment_target_impl(
        &mut self,
        target: &mut AssignmentTarget<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let AssignmentTarget::PrivateFieldExpression(private_field) = target else {
            unreachable!()
        };
        let replacement = self.transform_private_field_expression_impl(private_field, true, ctx);
        *target = AssignmentTarget::from(replacement.into_member_expression());
    }

    /// Transform private field in expression.
    ///
    /// * Static prop
    ///   `#prop in object` -> `_checkInRHS(object) === Class && !!_prop`
    ///
    /// * Static method
    ///   `#method in object` -> `_checkInRHS(object) === Class`
    ///
    /// * Decorated static method or accessor
    ///   `#method in object` -> `_static_brand.has(_checkInRHS(object))`
    ///
    /// * Instance prop
    ///   `#prop in object` -> `_prop.has(_checkInRHS(object))`
    ///
    /// * Instance method
    ///   `#method in object` -> `_Class_brand.has(_checkInRHS(object))`
    ///
    // `#[inline]` so that compiler sees that `expr` is an `Expression::PrivateFieldExpression`
    #[inline]
    pub(super) fn transform_private_in_expression(
        &mut self,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        expr.replace_with(|expr| {
            let Expression::PrivateInExpression(private_in) = expr else {
                unreachable!();
            };
            self.transform_private_in_expression_impl(private_in, ctx)
        });
    }

    fn transform_private_in_expression_impl(
        &mut self,
        private_field: ArenaBox<'a, PrivateInExpression<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let PrivateInExpression { left, right, span, .. } = private_field.unbox();

        let ResolvedPrivateProp {
            class_bindings,
            prop_binding,
            is_method,
            uses_static_lowering,
            is_accessor,
            ..
        } = self.classes_stack.find_private_prop(&left);

        if uses_static_lowering && class_bindings.identity.static_brand().is_none() {
            let as_properties = class_bindings.private_fields_as_properties();
            let class_binding = class_bindings.get_or_init_static_private_binding(ctx);
            let class_ident = class_binding.create_read_expression(ctx);
            let initialized = if is_method || is_accessor || as_properties {
                None
            } else {
                let storage = prop_binding.create_read_expression(ctx);
                let uninitialized =
                    Expression::new_unary_expression(SPAN, UnaryOperator::LogicalNot, storage, ctx);
                Some(Expression::new_unary_expression(
                    SPAN,
                    UnaryOperator::LogicalNot,
                    uninitialized,
                    ctx,
                ))
            };
            let left = self.create_check_in_rhs(right, ctx);
            let brand_check = Expression::new_binary_expression(
                span,
                left,
                BinaryOperator::StrictEquality,
                class_ident,
                ctx,
            );
            return if let Some(initialized) = initialized {
                Expression::new_logical_expression(
                    span,
                    brand_check,
                    LogicalOperator::And,
                    initialized,
                    ctx,
                )
            } else {
                brand_check
            };
        }

        let callee = if uses_static_lowering {
            class_bindings.identity.static_brand().unwrap().create_read_expression(ctx)
        } else if is_method {
            class_bindings.brand().create_read_expression(ctx)
        } else {
            prop_binding.create_read_expression(ctx)
        };
        let callee = create_member_callee(callee, static_ident!("has"), span, ctx);
        let argument = Argument::from(self.create_check_in_rhs(right, ctx));
        Expression::new_call_expression(span, callee, None, [argument], false, ctx)
    }

    /// Duplicate object to be used in get/set pair.
    ///
    /// If `object` may have side effects, create a temp var `_object` and assign to it.
    ///
    /// * `this` -> `this`, `this`
    /// * Bound identifier `object` -> `object`, `object`
    /// * Unbound identifier `object` -> `_object = object`, `_object`
    /// * Anything else `foo()` -> `_foo = foo()`, `_foo`
    ///
    /// Returns 2 `Expression`s. The first must be inserted into output first.
    #[expect(clippy::unused_self)]
    pub(super) fn duplicate_object(
        &self,
        object: Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> (Expression<'a>, Expression<'a>) {
        debug_assert_expr_is_not_parenthesis_or_typescript_syntax(&object, &ctx.state.source_path);
        duplicate_expression(object, false, ctx)
    }

    /// Duplicate object to be used in triple.
    ///
    /// If `object` may have side effects, create a temp var `_object` and assign to it.
    ///
    /// * `this` -> `this`, `this`, `this`
    /// * Bound identifier `object` -> `object`, `object`, `object`
    /// * Unbound identifier `object` -> `_object = object`, `_object`, `_object`
    /// * Anything else `foo()` -> `_foo = foo()`, `_foo`, `_foo`
    ///
    /// Returns 3 `Expression`s. The first must be inserted into output first.
    #[expect(clippy::unused_self)]
    fn duplicate_object_twice(
        &self,
        object: Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> (Expression<'a>, Expression<'a>, Expression<'a>) {
        debug_assert_expr_is_not_parenthesis_or_typescript_syntax(&object, &ctx.state.source_path);
        duplicate_expression_twice(object, false, ctx)
    }

    /// `_classPrivateFieldLooseBase(object, _prop)[_prop]`.
    ///
    /// This is a static method instead of taking `&self` to allow passing a `&BoundIdentifier<'a>`
    /// returned by `self.private_props_stack.find()`, which takes a partial mut borrow of `self`.
    fn create_private_field_member_expr_loose(
        object: Expression<'a>,
        prop_binding: &BoundIdentifier<'a>,
        span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) -> MemberExpression<'a> {
        let call_expr = helper_call_expr(
            Helper::ClassPrivateFieldLooseBase,
            ArenaVec::from_array_in(
                [Argument::from(object), Argument::from(prop_binding.create_read_expression(ctx))],
                ctx,
            ),
            ctx,
        );
        MemberExpression::new_computed_member_expression(
            span,
            call_expr,
            prop_binding.create_read_expression(ctx),
            false,
            ctx,
        )
    }

    /// `_classPrivateFieldGet2(_prop, object)`
    #[expect(clippy::unused_self)]
    fn create_private_field_get(
        &self,
        prop_ident: Expression<'a>,
        object: Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        helper_call_expr(
            Helper::ClassPrivateFieldGet2,
            ArenaVec::from_array_in([Argument::from(prop_ident), Argument::from(object)], ctx),
            ctx,
        )
    }

    /// `_classPrivateFieldSet2(_prop, object, value)`
    #[expect(clippy::unused_self)]
    fn create_private_field_set(
        &self,
        prop_ident: Expression<'a>,
        object: Expression<'a>,
        value: Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        helper_call_expr(
            Helper::ClassPrivateFieldSet2,
            ArenaVec::from_array_in(
                [Argument::from(prop_ident), Argument::from(object), Argument::from(value)],
                ctx,
            ),
            ctx,
        )
    }

    /// `_toSetter(_classPrivateFieldSet2, [_prop, object])._`
    #[expect(clippy::unused_self)]
    fn create_to_setter_for_private_field_set(
        &self,
        prop_ident: Expression<'a>,
        object: Expression<'a>,
        span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let arguments = Expression::new_array_expression(
            SPAN,
            [ArrayExpressionElement::from(prop_ident), ArrayExpressionElement::from(object)],
            ctx,
        );
        let arguments = ArenaVec::from_array_in(
            [
                Argument::from(helper_load(Helper::ClassPrivateFieldSet2, ctx)),
                Argument::from(arguments),
            ],
            ctx,
        );
        let call = helper_call_expr(Helper::ToSetter, arguments, ctx);
        Self::create_underscore_member_expression(call, span, ctx)
    }

    /// `_toSetter(_prop.bind(object))._`
    #[expect(clippy::unused_self)]
    fn create_to_setter_for_bind_call(
        &self,
        prop_ident: Expression<'a>,
        object: Expression<'a>,
        span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let prop_call = create_bind_call(prop_ident, object, span, ctx);
        let arguments = ArenaVec::from_array_in([Argument::from(prop_call)], ctx);
        let call = helper_call_expr(Helper::ToSetter, arguments, ctx);
        Self::create_underscore_member_expression(call, span, ctx)
    }

    /// `_assertClassBrand(Class, object, value)` or `_assertClassBrand(Class, object, _prop)`
    #[expect(clippy::unused_self)]
    fn create_assert_class_brand(
        &self,
        class_ident: Expression<'a>,
        object: Expression<'a>,
        value_or_prop_ident: Expression<'a>,
        _span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        helper_call_expr(
            Helper::AssertClassBrand,
            ArenaVec::from_array_in(
                [
                    Argument::from(class_ident),
                    Argument::from(object),
                    Argument::from(value_or_prop_ident),
                ],
                ctx,
            ),
            ctx,
        )
    }

    /// `_assertClassBrand(Class, object)`
    #[expect(clippy::unused_self)]
    fn create_assert_class_brand_without_value(
        &self,
        class_ident: Expression<'a>,
        object: Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let arguments =
            ArenaVec::from_array_in([Argument::from(class_ident), Argument::from(object)], ctx);
        helper_call_expr(Helper::AssertClassBrand, arguments, ctx)
    }

    /// `_assertClassBrand(Class, object, _prop)._`
    fn create_assert_class_brand_underscore(
        &self,
        class_ident: Expression<'a>,
        object: Expression<'a>,
        prop_ident: Expression<'a>,
        span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let func_call = self.create_assert_class_brand(class_ident, object, prop_ident, SPAN, ctx);
        Self::create_underscore_member_expression(func_call, span, ctx)
    }

    /// Create `<object>._` assignment target.
    fn create_underscore_member_expr_target(
        object: Expression<'a>,
        span: Span,
        ctx: &TraverseCtx<'a>,
    ) -> AssignmentTarget<'a> {
        AssignmentTarget::from(Self::create_underscore_member_expr(object, span, ctx))
    }

    /// Create `<object>._` expression.
    fn create_underscore_member_expression(
        object: Expression<'a>,
        span: Span,
        ctx: &TraverseCtx<'a>,
    ) -> Expression<'a> {
        Expression::from(Self::create_underscore_member_expr(object, span, ctx))
    }

    /// Create `<object>._` member expression.
    fn create_underscore_member_expr(
        object: Expression<'a>,
        span: Span,
        ctx: &TraverseCtx<'a>,
    ) -> MemberExpression<'a> {
        MemberExpression::new_static_member_expression(
            span,
            object,
            create_underscore_ident_name(ctx),
            false,
            ctx,
        )
    }

    /// * Getter: `_prop.call(_assertClassBrand(Class, object))`
    /// * Method: `_assertClassBrand(Class, object, _prop)`
    /// * Prop: `_privateFieldGet(_prop, object)`
    /// * Prop binding is `None`: `_writeOnlyError("#method")`
    fn create_private_getter(
        &self,
        private_name: &str,
        class_binding: Option<&BoundIdentifier<'a>>,
        prop_binding: Option<&BoundIdentifier<'a>>,
        is_accessor: bool,
        object: Expression<'a>,
        span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let Some(prop_binding) = prop_binding else {
            // `_writeOnlyError("#method")`
            return self.create_sequence_with_write_only_error(private_name, object, span, ctx);
        };
        let prop_ident = prop_binding.create_read_expression(ctx);
        if let Some(class_binding) = class_binding {
            let class_ident = class_binding.create_read_expression(ctx);
            if is_accessor {
                let object = self.create_assert_class_brand_without_value(class_ident, object, ctx);
                // `_prop.call(_assertClassBrand(Class, object))`
                create_call_call(prop_ident, object, span, ctx)
            } else {
                // `_assertClassBrand(Class, object, _prop)`
                self.create_assert_class_brand(class_ident, object, prop_ident, span, ctx)
            }
        } else {
            // `_privateFieldGet(_prop, object)`
            self.create_private_field_get(prop_ident, object, ctx)
        }
    }

    /// * Setter: `_prop.call(_assertClassBrand(Class, object), value)`
    /// * Prop: `_privateFieldSet(_prop, object, value)`
    /// * Prop binding is `None`: `_writeOnlyError("#method")`
    fn create_private_setter(
        &self,
        private_name: &str,
        class_binding: Option<&BoundIdentifier<'a>>,
        prop_binding: Option<&BoundIdentifier<'a>>,
        object: Expression<'a>,
        value: Expression<'a>,
        span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        self.create_private_setter_with_value(
            private_name,
            class_binding,
            prop_binding,
            object,
            value,
            false,
            span,
            ctx,
        )
    }

    /// Same as [`Self::create_private_setter`], but if `is_value_used` is `true`, the expression
    /// evaluates to `value`, not to the return value of a setter:
    ///
    /// `_toSetter(_prop.bind(_assertClassBrand(Class, object)))._ = value`
    fn create_private_setter_with_value(
        &self,
        private_name: &str,
        class_binding: Option<&BoundIdentifier<'a>>,
        prop_binding: Option<&BoundIdentifier<'a>>,
        object: Expression<'a>,
        value: Expression<'a>,
        is_value_used: bool,
        span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let Some(prop_binding) = prop_binding else {
            // `_writeOnlyError("#method")`
            return self.create_sequence_with_read_only_error(
                private_name,
                object,
                Some(value),
                span,
                ctx,
            );
        };
        let prop_ident = prop_binding.create_read_expression(ctx);
        if let Some(class_binding) = class_binding {
            let class_ident = class_binding.create_read_expression(ctx);
            let object = self.create_assert_class_brand_without_value(class_ident, object, ctx);
            if is_value_used {
                let target = self.create_to_setter_for_bind_call(prop_ident, object, SPAN, ctx);
                return Expression::new_assignment_expression(
                    span,
                    AssignmentOperator::Assign,
                    AssignmentTarget::from(target.into_member_expression()),
                    value,
                    ctx,
                );
            }
            let arguments =
                ArenaVec::from_array_in([Argument::from(object), Argument::from(value)], ctx);
            let callee = create_member_callee(prop_ident, static_ident!("call"), span, ctx);
            // `_prop.call(_assertClassBrand(Class, object), value)`
            Expression::new_call_expression(span, callee, None, arguments, false, ctx)
        } else {
            // `_privateFieldSet(_prop, object, value)`
            self.create_private_field_set(prop_ident, object, value, ctx)
        }
    }

    /// Whether the value of the current expression is used.
    fn is_value_used(ctx: &TraverseCtx<'a>) -> bool {
        !matches!(ctx.parent(), Ancestor::ExpressionStatementExpression(_))
    }

    /// * [`Helper::ReadOnlyError`][]: `_readOnlyError("#method")`
    /// * [`Helper::WriteOnlyError`][]: `_writeOnlyError("#method")`
    #[expect(clippy::unused_self)]
    fn create_throw_error(
        &self,
        helper: Helper,
        private_name: &str,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let message = Str::from_strs_array_in(["#", private_name], ctx);
        let message = Expression::new_string_literal(SPAN, message, None, ctx);
        helper_call_expr(helper, ArenaVec::from_value_in(Argument::from(message), ctx), ctx)
    }

    /// `object, value, _readOnlyError("#method")`
    fn create_sequence_with_read_only_error(
        &self,
        private_name: &str,
        object: Expression<'a>,
        value: Option<Expression<'a>>,
        span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let has_value = value.is_some();
        let error = self.create_throw_error(Helper::ReadOnlyError, private_name, ctx);
        let expressions = if let Some(value) = value {
            ArenaVec::from_array_in([object, value, error], ctx)
        } else {
            ArenaVec::from_array_in([object, error], ctx)
        };
        let expr = Expression::new_sequence_expression(span, expressions, ctx);
        if has_value {
            expr
        } else {
            Expression::from(Self::create_underscore_member_expr(expr, span, ctx))
        }
    }

    /// `object, _writeOnlyError("#method")`
    fn create_sequence_with_write_only_error(
        &self,
        private_name: &str,
        object: Expression<'a>,
        span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let error = self.create_throw_error(Helper::WriteOnlyError, private_name, ctx);
        Expression::new_sequence_expression(span, [object, error], ctx)
    }

    /// _checkInRHS(object)
    #[expect(clippy::unused_self)]
    fn create_check_in_rhs(
        &self,
        object: Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        helper_call_expr(
            Helper::CheckInRHS,
            ArenaVec::from_value_in(Argument::from(object), ctx),
            ctx,
        )
    }
}
