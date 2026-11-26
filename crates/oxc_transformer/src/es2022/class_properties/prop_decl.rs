//! ES2022: Class Properties
//! Transform of class property declarations (instance or static properties).

use oxc_allocator::{ArenaBox, ArenaVec, CloneIn, GetAllocator, TakeIn};
use oxc_ast::ast::*;
use oxc_span::{SPAN, Span};
use oxc_str::static_ident;
use oxc_syntax::reference::ReferenceFlags;

use crate::{
    common::{
        computed_key::key_needs_temp_var,
        duplicate::duplicate_expression,
        helper_loader::{Helper, helper_call},
    },
    context::TraverseCtx,
    utils::ast_builder::{
        create_assignment, create_variable_declaration, take_literal_property_key,
    },
};

use super::{ClassProperties, utils::create_underscore_ident_name};

// Instance properties
impl<'a> ClassProperties<'a> {
    /// Convert instance property to initialization expression.
    /// Property `prop = 123;` -> Expression `this.prop = 123` or `_defineProperty(this, "prop", 123)`.
    pub(super) fn convert_instance_property(
        &mut self,
        prop: &mut PropertyDefinition<'a>,
        instance_inits: &mut Vec<Expression<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        // Get value
        let value = prop.value.take();

        let span = prop.span;
        let init_expr = if let PropertyKey::PrivateIdentifier(ident) = &mut prop.key {
            let value = value.unwrap_or_else(|| Expression::new_void_0(SPAN, ctx));
            self.create_private_instance_init_assignment(ident, value, span, ctx)
        } else {
            let value = match value {
                Some(value) => value,
                // Do not need to convert property to `assignee.prop = void 0` if no initializer exists when
                // `set_public_class_fields` and `remove_class_fields_without_initializer`
                // are both true.
                // This is to align `TypeScript` with `useDefineForClassFields: false`.
                None if self.set_public_class_fields
                    && self.remove_class_fields_without_initializer =>
                {
                    return;
                }
                None => Expression::new_void_0(SPAN, ctx),
            };

            // Convert to assignment or `_defineProperty` call, depending on `loose` option
            let this = Expression::new_this_expression(SPAN, ctx);
            self.create_init_assignment(prop, value, this, false, ctx)
        };
        instance_inits.push(init_expr);
    }

    /// Create init assignment for private instance prop, to be inserted into class constructor.
    ///
    /// Loose: `Object.defineProperty(this, _prop, {writable: true, value: value})`
    /// Not loose: `_classPrivateFieldInitSpec(this, _prop, value)`
    fn create_private_instance_init_assignment(
        &self,
        ident: &PrivateIdentifier<'a>,
        value: Expression<'a>,
        span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let this = Expression::new_this_expression(SPAN, ctx);
        if self.current_class().bindings.private_fields_as_properties() {
            self.create_private_init_assignment_loose(ident, value, this, span, ctx)
        } else {
            self.create_private_field_init_assignment_not_loose(ident, this, value, span, ctx)
        }
    }

    /// `_classPrivateFieldInitSpec(receiver, _prop, value)`
    fn create_private_field_init_assignment_not_loose(
        &self,
        ident: &PrivateIdentifier<'a>,
        receiver: Expression<'a>,
        value: Expression<'a>,
        span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let private_props = self.current_class().private_props.lowered().unwrap();
        let prop = &private_props[&ident.name];
        let arguments = ArenaVec::from_array_in(
            [
                Argument::from(receiver),
                Argument::from(prop.binding.create_read_expression(ctx)),
                Argument::from(value),
            ],
            ctx,
        );
        let mut call = helper_call(Helper::ClassPrivateFieldInitSpec, arguments, ctx);
        call.span = span;
        Expression::CallExpression(call)
    }
}

// Static properties
impl<'a> ClassProperties<'a> {
    /// Convert static property to initialization expression.
    /// Property `static prop = 123;` -> Expression `C.prop = 123` or `_defineProperty(C, "prop", 123)`.
    pub(super) fn convert_static_property(
        &mut self,
        prop: &mut PropertyDefinition<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        // Get value.
        // Transform it to replace `this` and references to class name with temp var for class.
        // Also transform `super`.
        let value = prop.value.take().map(|mut value| {
            self.transform_static_initializer(&mut value, ctx);
            value
        });

        let span = prop.span;
        if let PropertyKey::PrivateIdentifier(ident) = &mut prop.key {
            let value = value.unwrap_or_else(|| Expression::new_void_0(SPAN, ctx));
            self.insert_private_static_init_assignment(ident, value, span, ctx);
        } else {
            let value = match value {
                Some(value) => value,
                // Do not need to convert property to `assignee.prop = void 0` if no initializer exists when
                // `set_public_class_fields` and `remove_class_fields_without_initializer`
                // are both true.
                // This is to align `TypeScript` with `useDefineForClassFields: false`.
                None if self.set_public_class_fields
                    && self.remove_class_fields_without_initializer =>
                {
                    return self.extract_computed_key(prop, ctx);
                }
                None => Expression::new_void_0(SPAN, ctx),
            };

            // Convert to assignment or `_defineProperty` call, depending on `loose` option
            let class_details = self.current_class();
            let class_binding = if class_details.is_declaration {
                // Class declarations always have a name except `export default class {}`.
                // For default export, binding is created when static prop found in 1st pass.
                class_details.bindings.name.as_ref().unwrap()
            } else {
                // Binding is created when static prop found in 1st pass.
                class_details.bindings.temp.as_ref().unwrap()
            };

            let assignee = class_binding.create_read_expression(ctx);
            let init_expr = self.create_init_assignment(prop, value, assignee, true, ctx);
            self.insert_expr_after_class(init_expr, ctx);
        }
    }

    /// Insert after class:
    ///
    /// Not loose:
    /// * Class declaration: `var _prop = {_: value};`
    /// * Class expression: `_prop = {_: value}`
    ///
    /// Loose:
    /// `Object.defineProperty(Class, _prop, {writable: true, value: value});`
    fn insert_private_static_init_assignment(
        &mut self,
        ident: &PrivateIdentifier<'a>,
        value: Expression<'a>,
        span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let class_details = self.current_class();
        let private_prop = &class_details.private_props.lowered().unwrap()[&ident.name];
        if private_prop.uses_weakmap {
            let class_binding = if class_details.is_declaration {
                class_details.bindings.name.as_ref().unwrap()
            } else {
                class_details.bindings.temp.as_ref().unwrap()
            };
            let receiver = class_binding.create_read_expression(ctx);
            let init = self
                .create_private_field_init_assignment_not_loose(ident, receiver, value, span, ctx);
            self.insert_expr_after_class(init, ctx);
        } else if class_details.bindings.private_fields_as_properties() {
            self.insert_private_static_init_assignment_loose(ident, value, span, ctx);
        } else {
            self.insert_private_static_init_assignment_not_loose(ident, value, span, ctx);
        }
    }

    /// Insert after class:
    /// `Object.defineProperty(Class, _prop, {writable: true, value: value});`
    fn insert_private_static_init_assignment_loose(
        &mut self,
        ident: &PrivateIdentifier<'a>,
        value: Expression<'a>,
        span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) {
        // TODO: This logic appears elsewhere. De-duplicate it.
        let class_details = self.current_class();
        let class_binding = if class_details.is_declaration {
            // Class declarations always have a name except `export default class {}`.
            // For default export, binding is created when static prop found in 1st pass.
            class_details.bindings.name.as_ref().unwrap()
        } else {
            // Binding is created when static prop found in 1st pass.
            class_details.bindings.temp.as_ref().unwrap()
        };

        let assignee = class_binding.create_read_expression(ctx);
        let assignment =
            self.create_private_init_assignment_loose(ident, value, assignee, span, ctx);
        self.insert_expr_after_class(assignment, ctx);
    }

    /// Insert after class:
    ///
    /// * Class declaration: `var _prop = {_: value};`
    /// * Class expression: `_prop = {_: value}`
    fn insert_private_static_init_assignment_not_loose(
        &mut self,
        ident: &PrivateIdentifier<'a>,
        value: Expression<'a>,
        span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) {
        // `_prop = {_: value}`
        let property = ObjectPropertyKind::new_object_property(
            SPAN,
            PropertyKey::StaticIdentifier(ArenaBox::new_in(create_underscore_ident_name(ctx), ctx)),
            value,
            false,
            ctx,
        );
        let obj = Expression::new_object_expression(SPAN, [property], ctx);

        // Insert after class
        let class_details = self.current_class();
        let private_props = class_details.private_props.lowered().unwrap();
        let prop_binding = &private_props[&ident.name].binding;

        if class_details.is_declaration {
            // `var _prop = {_: value};`
            let var_decl = create_variable_declaration(prop_binding, obj, span, ctx);
            self.insert_after_stmts.push(var_decl);
        } else {
            // `_prop = {_: value}`
            let assignment = create_assignment(prop_binding, obj, span, ctx);
            self.insert_after_exprs.push(assignment);
        }
    }
}

// Used for both instance and static properties
impl<'a> ClassProperties<'a> {
    /// Whether the property key must be left in place when the initializer is moved out of the
    /// class, so that another transform can still read it.
    ///
    /// Legacy decorators lower a decorated field of a class declaration on class exit, passing
    /// the field's key to `_decorate`. This transform takes instance field initializers out on
    /// class body entry, before the decorators transform runs, so a decorated field must keep a
    /// readable copy of its key. Static fields are only converted on class exit, by which time
    /// legacy decorators have taken the decorators off the field, so this never applies to them.
    fn keep_key_for_legacy_decorators(
        &self,
        prop: &PropertyDefinition<'a>,
        is_static: bool,
    ) -> bool {
        !is_static
            && self.legacy_decorators
            && self.current_class().is_declaration
            && !prop.decorators.is_empty()
    }

    /// Clone a static literal property key as an `Expression`, leaving the key in place.
    ///
    /// The key is side-effect free, so the copy can be used in the initializer assignment.
    fn clone_literal_property_key(key: &PropertyKey<'a>, ctx: &TraverseCtx<'a>) -> Expression<'a> {
        // `take_literal_property_key` on a clone, rather than on the key itself,
        // so the original key stays on the field.
        let mut cloned_key = key.clone_in(ctx.allocator());
        take_literal_property_key(&mut cloned_key, ctx).unwrap()
    }

    /// Duplicate a side-effect free computed property key, leaving the original key in place.
    ///
    /// The key is left on the field for legacy decorators to read, and the copy is used in the
    /// initializer assignment.
    fn clone_computed_property_key(
        key: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let (original_key, new_key) = duplicate_expression(key.take_in(ctx), false, ctx);
        *key = original_key;
        new_key
    }

    /// `assignee.prop = value` or `_defineProperty(assignee, "prop", value)`
    /// `#[inline]` because the caller has been checked `self.set_public_class_fields`.
    /// After inlining, the two `self.set_public_class_fields` checks may be folded into one.
    #[inline]
    fn create_init_assignment(
        &mut self,
        prop: &mut PropertyDefinition<'a>,
        value: Expression<'a>,
        assignee: Expression<'a>,
        is_static: bool,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        if self.set_public_class_fields {
            // `assignee.prop = value`
            self.create_init_assignment_loose(prop, value, assignee, is_static, ctx)
        } else {
            // `_defineProperty(assignee, "prop", value)`
            self.create_init_assignment_not_loose(prop, value, assignee, is_static, ctx)
        }
    }

    /// `this.prop = value` or `_Class.prop = value`
    fn create_init_assignment_loose(
        &mut self,
        prop: &mut PropertyDefinition<'a>,
        value: Expression<'a>,
        assignee: Expression<'a>,
        is_static: bool,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        // In-built static props `name` and `length` need to be set with `_defineProperty`
        let needs_define = |name: &str| is_static && (name == "name" || name == "length");
        let keep_key = self.keep_key_for_legacy_decorators(prop, is_static);

        let left = match &mut prop.key {
            PropertyKey::StaticIdentifier(ident) => {
                if needs_define(&ident.name) {
                    return self
                        .create_init_assignment_not_loose(prop, value, assignee, is_static, ctx);
                }
                MemberExpression::new_static_member_expression(
                    SPAN,
                    assignee,
                    ident.as_ref().clone(),
                    false,
                    ctx,
                )
            }
            PropertyKey::StaticStringLiteral(str_lit) | PropertyKey::StringLiteral(str_lit)
                if str_lit.value.as_str().is_some_and(needs_define) =>
            {
                return self
                    .create_init_assignment_not_loose(prop, value, assignee, is_static, ctx);
            }
            key @ (PropertyKey::StaticStringLiteral(_)
            | PropertyKey::StaticNumericLiteral(_)
            | PropertyKey::StaticBigIntLiteral(_)) => {
                // `class C { 'x' = true; 123 = false; }`
                let key = if keep_key {
                    Self::clone_literal_property_key(key, ctx)
                } else {
                    take_literal_property_key(key, ctx).unwrap()
                };
                MemberExpression::new_computed_member_expression(SPAN, assignee, key, false, ctx)
            }
            key @ match_expression!(PropertyKey) => {
                let key = key.to_expression_mut();
                let key = if keep_key && !key_needs_temp_var(key, ctx) {
                    Self::clone_computed_property_key(key, ctx)
                } else {
                    self.create_computed_key_temp_var_if_required(key, is_static, ctx)
                };
                MemberExpression::new_computed_member_expression(SPAN, assignee, key, false, ctx)
            }
            PropertyKey::PrivateIdentifier(_) => {
                // Handled in `convert_instance_property` and `convert_static_property`
                unreachable!();
            }
        };

        Expression::new_assignment_expression(
            prop.span,
            AssignmentOperator::Assign,
            AssignmentTarget::from(left),
            value,
            ctx,
        )
    }

    /// `_defineProperty(this, "prop", value)` or `_defineProperty(_Class, "prop", value)`
    fn create_init_assignment_not_loose(
        &mut self,
        prop: &mut PropertyDefinition<'a>,
        value: Expression<'a>,
        assignee: Expression<'a>,
        is_static: bool,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let keep_key = self.keep_key_for_legacy_decorators(prop, is_static);
        let key = match &mut prop.key {
            PropertyKey::StaticIdentifier(ident) => {
                Expression::new_string_literal(ident.span, ident.name, None, ctx)
            }
            key @ (PropertyKey::StaticStringLiteral(_)
            | PropertyKey::StaticNumericLiteral(_)
            | PropertyKey::StaticBigIntLiteral(_)) => {
                // `class C { 'x' = true; 123 = false; }`
                if keep_key {
                    Self::clone_literal_property_key(key, ctx)
                } else {
                    take_literal_property_key(key, ctx).unwrap()
                }
            }
            key @ match_expression!(PropertyKey) => {
                let key = key.to_expression_mut();
                if keep_key && !key_needs_temp_var(key, ctx) {
                    Self::clone_computed_property_key(key, ctx)
                } else {
                    self.create_computed_key_temp_var_if_required(key, is_static, ctx)
                }
            }
            PropertyKey::PrivateIdentifier(_) => {
                // Handled in `convert_instance_property` and `convert_static_property`
                unreachable!();
            }
        };

        let arguments = ArenaVec::from_array_in(
            [Argument::from(assignee), Argument::from(key), Argument::from(value)],
            ctx,
        );
        // Map the call to the property, as the assignment in loose mode is.
        let mut call = helper_call(Helper::DefineProperty, arguments, ctx);
        call.span = prop.span;
        Expression::CallExpression(call)
    }

    /// `Object.defineProperty(<assignee>, _prop, {writable: true, value: value})`
    fn create_private_init_assignment_loose(
        &self,
        ident: &PrivateIdentifier<'a>,
        value: Expression<'a>,
        assignee: Expression<'a>,
        span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        // `Object.defineProperty`
        let object_name = static_ident!("Object");
        let object_symbol_id = ctx.scoping().find_binding(ctx.current_scope_id(), object_name);
        let object =
            ctx.create_ident_expr(SPAN, object_name, object_symbol_id, ReferenceFlags::Read);
        let property = IdentifierName::new(SPAN, "defineProperty", ctx);
        let callee = Expression::new_static_member_expression(SPAN, object, property, false, ctx);

        // `{writable: true, value: <value>}`
        let prop_def = Expression::new_object_expression(
            SPAN,
            [
                ObjectPropertyKind::new_object_property(
                    SPAN,
                    PropertyKey::new_static_identifier(SPAN, "writable", ctx),
                    Expression::new_boolean_literal(SPAN, true, ctx),
                    false,
                    ctx,
                ),
                ObjectPropertyKind::new_object_property(
                    SPAN,
                    PropertyKey::new_static_identifier(SPAN, "value", ctx),
                    value,
                    false,
                    ctx,
                ),
            ],
            ctx,
        );

        let private_props = self.current_class().private_props.lowered().unwrap();
        let prop_binding = &private_props[&ident.name].binding;
        let arguments = ArenaVec::from_array_in(
            [
                Argument::from(assignee),
                Argument::from(prop_binding.create_read_expression(ctx)),
                Argument::from(prop_def),
            ],
            ctx,
        );
        Expression::new_call_expression(span, callee, None, arguments, false, ctx)
    }
}
