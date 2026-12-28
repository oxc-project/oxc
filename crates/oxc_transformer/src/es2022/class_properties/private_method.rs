//! ES2022: Class Properties
//! Transform of private method uses e.g. `this.#method()`.

use std::cell::Cell;

use oxc_allocator::{ArenaVec, TakeIn};
use oxc_ast::ast::*;
use oxc_ast_visit::{VisitMut, walk_mut};
use oxc_semantic::{ScopeFlags, ScopeId};
use oxc_span::SPAN;
use oxc_traverse::Ancestor;

use crate::{
    Helper, common::helper_loader::helper_call_expr, context::TraverseCtx,
    utils::sync_function_symbol_flags,
};

use super::{
    ClassProperties,
    super_converter::{ClassPropertiesSuperConverter, ClassPropertiesSuperConverterMode},
};

impl<'a> ClassProperties<'a> {
    /// Convert method definition where the key is a private identifier and
    /// insert it after the class.
    ///
    /// ```js
    /// class C {
    ///    #method() {}
    ///    set #prop(value) {}
    ///    get #prop() { return 0; }
    /// }
    /// ```
    ///
    /// ->
    ///
    /// ```js
    /// class C {}
    /// function _method() {}
    /// function _set_prop(value) {}
    /// function _get_prop() { return 0; }
    /// ```
    ///
    /// Returns `true` if the method was converted.
    pub(super) fn convert_private_method(
        &mut self,
        method: &mut MethodDefinition<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Statement<'a>> {
        let MethodDefinition { key, value, span, kind, r#static, .. } = method;
        let PropertyKey::PrivateIdentifier(ident) = &key else {
            return None;
        };

        let mut function = value.take_in_box(ctx);

        let resolved_private_prop = if *kind == MethodDefinitionKind::Set {
            self.classes_stack.find_writable_private_prop(ident)
        } else {
            self.classes_stack.find_readable_private_prop(ident)
        };
        let temp_binding = resolved_private_prop.unwrap().prop_binding;

        let symbol_id = temp_binding.symbol_id;
        function.span = *span;
        function.id = Some(temp_binding.create_binding_identifier(ctx));
        function.r#type = FunctionType::FunctionDeclaration;
        let helper_in_class_sequence =
            self.current_class().private_method_helpers_in_class_sequence;
        if !helper_in_class_sequence {
            sync_function_symbol_flags(&function, ctx);
        }

        // A declaration is injected after the containing statement. A function expression
        // in a class sequence stays at the class's lexical location.
        let scope_id = function.scope_id();
        let new_parent_id = if helper_in_class_sequence {
            ctx.current_scope_id()
        } else {
            ctx.scoping().symbol_scope_id(symbol_id)
        };
        ctx.scoping.move_scope(scope_id, new_parent_id);
        let parent_flags = ctx.scoping().scope_flags(new_parent_id);
        let make_sloppy_mode = !parent_flags.is_strict_mode();

        // Match Annex B in the output JS binder. Only the binding of a plain block function
        // moves to the var scope. Its closure still captures the block.
        if !helper_in_class_sequence
            && make_sloppy_mode
            && !parent_flags.is_var()
            && !function.r#async
            && !function.generator
        {
            let var_scope_id = ctx.state.var_declarations.var_scope_id(ctx);
            ctx.scoping_mut().move_binding_by_symbol_id(new_parent_id, var_scope_id, symbol_id);
        }

        let flags = ctx.scoping_mut().scope_flags_mut(scope_id);
        *flags -= ScopeFlags::GetAccessor | ScopeFlags::SetAccessor;

        PrivateMethodVisitor::new(*r#static, make_sloppy_mode, self, ctx)
            .visit_function(&mut function, ScopeFlags::Function);

        Some(Statement::FunctionDeclaration(function))
    }

    /// Whether private method helpers need to be part of the class expression itself.
    ///
    /// A concise arrow or an unbraced statement has no list where a function
    /// declaration can be injected. Keep the helpers in the class sequence there.
    pub(super) fn should_emit_private_method_helpers_in_class_sequence(
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        ctx.ancestors()
            .find(|ancestor| {
                ancestor.is_parent_of_statement()
                    || matches!(ancestor, Ancestor::ArrowFunctionExpressionBody(_))
            })
            .is_some_and(|ancestor| {
                !matches!(
                    ancestor,
                    Ancestor::ProgramBody(_)
                        | Ancestor::BlockStatementBody(_)
                        | Ancestor::SwitchCaseConsequent(_)
                        | Ancestor::FunctionBodyStatements(_)
                        | Ancestor::StaticBlockBody(_)
                        | Ancestor::TSModuleBlockBody(_)
                )
            })
    }

    // `_classPrivateMethodInitSpec(this, brand)`
    pub(super) fn create_class_private_method_init_spec(
        &self,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let brand = self.classes_stack.last().bindings.brand.as_ref().unwrap();
        let arguments = ArenaVec::from_array_in(
            [
                Argument::new_this_expression(SPAN, ctx),
                Argument::from(brand.create_read_expression(ctx)),
            ],
            ctx,
        );
        helper_call_expr(Helper::ClassPrivateMethodInitSpec, arguments, ctx)
    }
}

/// Visitor to transform private methods.
///
/// Almost the same as `super::static_block_and_prop_init::StaticVisitor`,
/// but only does following:
///
/// 1. Reference to class name to class temp var.
/// 2. Transform `super` expressions.
struct PrivateMethodVisitor<'a, 'v> {
    super_converter: ClassPropertiesSuperConverter<'a, 'v>,
    make_sloppy_mode: bool,
    strict_scope_depth: u32,
    /// `TransCtx` object.
    ctx: &'v mut TraverseCtx<'a>,
}

impl<'a, 'v> PrivateMethodVisitor<'a, 'v> {
    fn new(
        is_static: bool,
        make_sloppy_mode: bool,
        class_properties: &'v mut ClassProperties<'a>,
        ctx: &'v mut TraverseCtx<'a>,
    ) -> Self {
        let mode = if is_static {
            ClassPropertiesSuperConverterMode::StaticPrivateMethod
        } else {
            ClassPropertiesSuperConverterMode::PrivateMethod
        };
        Self {
            super_converter: ClassPropertiesSuperConverter::new(
                mode,
                ctx.current_scope_id(),
                class_properties,
            ),
            make_sloppy_mode,
            strict_scope_depth: 0,
            ctx,
        }
    }
}

impl<'a> VisitMut<'a> for PrivateMethodVisitor<'a, '_> {
    #[inline]
    fn visit_expression(&mut self, expr: &mut Expression<'a>) {
        match expr {
            // `super.prop`
            Expression::StaticMemberExpression(_) => {
                self.super_converter.transform_static_member_expression(expr, self.ctx);
            }
            // `super[prop]`
            Expression::ComputedMemberExpression(_) => {
                self.super_converter.transform_computed_member_expression(expr, self.ctx);
            }
            // `super.prop()`
            Expression::CallExpression(call_expr) => {
                self.super_converter
                    .transform_call_expression_for_super_member_expr(call_expr, self.ctx);
            }
            Expression::TaggedTemplateExpression(template) => {
                self.super_converter.transform_super_tag(&mut template.tag, self.ctx);
            }
            // `super.prop = value`, `super.prop += value`, `super.prop ??= value`
            Expression::AssignmentExpression(_) => {
                self.super_converter
                    .transform_assignment_expression_for_super_assignment_target(expr, self.ctx);
            }
            // `super.prop++`, `--super.prop`
            Expression::UpdateExpression(_) => {
                self.super_converter
                    .transform_update_expression_for_super_assignment_target(expr, self.ctx);
            }
            _ => {}
        }
        walk_mut::walk_expression(self, expr);
    }

    /// Transform reference to class name to temp var
    fn visit_identifier_reference(&mut self, ident: &mut IdentifierReference<'a>) {
        self.super_converter.class_properties.replace_class_name_with_temp_var(ident, self.ctx);
        let scope_id = self.super_converter.scope_id;
        self.ctx.scoping_mut().get_reference_mut(ident.reference_id()).set_scope_id(scope_id);
    }

    #[inline]
    fn visit_class(&mut self, _class: &mut Class<'a>) {
        // Ignore because we don't need to transform `super` for other classes.
        // Nested classes are strict mode, so keep their scopes' strict flags.

        // TODO: Actually we do need to transform `super` in:
        // 1. Class decorators
        // 2. Class `extends` clause
        // 3. Class property/method/accessor computed keys
        // 4. Class property/method/accessor decorators
        //    (or does `super` in a decorator refer to inner class?)
    }

    #[inline]
    fn enter_scope(&mut self, flags: ScopeFlags, scope_id: &Cell<Option<ScopeId>>) {
        self.super_converter.scope_id = scope_id.get().unwrap();
        if !self.make_sloppy_mode {
            return;
        }

        if self.strict_scope_depth > 0 || flags.is_strict_mode() {
            self.strict_scope_depth += 1;
        } else {
            *self.ctx.scoping_mut().scope_flags_mut(scope_id.get().unwrap()) -=
                ScopeFlags::StrictMode;
        }
    }

    #[inline]
    fn leave_scope(&mut self) {
        self.super_converter.scope_id =
            self.ctx.scoping().scope_parent_id(self.super_converter.scope_id).unwrap();
        self.strict_scope_depth = self.strict_scope_depth.saturating_sub(1);
    }
}
