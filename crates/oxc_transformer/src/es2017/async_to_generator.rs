//! ES2017: Async / Await
//!
//! This plugin transforms async functions to generator functions
//! and wraps them with `asyncToGenerator` helper function.
//!
//! ## Example
//!
//! Input:
//! ```js
//! async function foo() {
//!   await bar();
//! }
//! const foo2 = async () => {
//!   await bar();
//! };
//! async () => {
//!   await bar();
//! }
//! ```
//!
//! Output:
//! ```js
//! function foo() {
//!   return _foo.apply(this, arguments);
//! }
//! function _foo() {
//!   _foo = babelHelpers.asyncToGenerator(function* () {
//!           yield bar();
//!   });
//!   return _foo.apply(this, arguments);
//! }
//! const foo2 = function() {
//!   var _ref = babelHelpers.asyncToGenerator(function* () {
//!           yield bar();
//!   });
//!   return function foo2() {
//!      return _ref.apply(this, arguments);
//!   };
//! }();
//! babelHelpers.asyncToGenerator(function* () {
//!   yield bar();
//! });
//! ```
//!
//! ## Implementation
//!
//! Implementation based on [@babel/plugin-transform-async-to-generator](https://babel.dev/docs/babel-plugin-transform-async-to-generator).
//!
//! Reference:
//! * Babel docs: <https://babeljs.io/docs/en/babel-plugin-transform-async-to-generator>
//! * Babel implementation: <https://github.com/babel/babel/blob/v7.26.2/packages/babel-plugin-transform-async-to-generator>
//! * Async / Await TC39 proposal: <https://github.com/tc39/proposal-async-await>

use std::mem;

use oxc_allocator::{ArenaBox, ArenaStringBuilder, ArenaVec, GetAllocator, TakeIn};
use oxc_ast::{StaticPropertyName, ast::*};
use oxc_ast_visit::VisitJs;
use oxc_semantic::{ReferenceFlags, ScopeFlags, ScopeId, SymbolFlags};
use oxc_span::{GetSpan, SPAN};
use oxc_str::{Ident, JSStr, static_ident};
use oxc_syntax::{
    identifier::{is_identifier_name, is_identifier_part, is_identifier_start},
    keyword::is_reserved_keyword,
};
use oxc_traverse::{Ancestor, BoundIdentifier, Traverse};

use crate::{
    common::helper_loader::{Helper, helper_call_expr},
    context::TraverseCtx,
    state::TransformState,
    utils::{
        ast_builder::arrow_function_body_as_function_body_mut, class_name::contextual_class_name,
        sync_function_symbol_flags,
    },
};

#[derive(Clone, Copy)]
enum InferredFunctionName<'a> {
    Identifier(Ident<'a>),
    NamedEvaluation(JSStr<'a>),
}

pub struct AsyncToGenerator<'a> {
    executor: AsyncGeneratorExecutor<'a>,
}

impl AsyncToGenerator<'_> {
    pub fn new() -> Self {
        Self { executor: AsyncGeneratorExecutor::new(Helper::AsyncToGenerator) }
    }
}

impl<'a> Traverse<'a, TransformState<'a>> for AsyncToGenerator<'a> {
    fn exit_expression(&mut self, expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let new_expr = match expr {
            Expression::AwaitExpression(await_expr) => {
                Self::transform_await_expression(await_expr, ctx)
            }
            Expression::FunctionExpression(func) => {
                if func.r#async && !func.generator && !func.is_typescript_syntax() {
                    Some(self.executor.transform_function_expression(func, ctx))
                } else {
                    None
                }
            }
            Expression::ArrowFunctionExpression(arrow) => {
                if arrow.r#async {
                    Some(self.executor.transform_arrow_function(arrow, ctx))
                } else {
                    None
                }
            }
            _ => None,
        };

        if let Some(new_expr) = new_expr {
            *expr = new_expr;
        }
    }

    fn exit_statement(&mut self, stmt: &mut Statement<'a>, ctx: &mut TraverseCtx<'a>) {
        let function = match stmt {
            Statement::FunctionDeclaration(func) => Some(func),
            Statement::ExportDefaultDeclaration(decl) => {
                if let ExportDefaultDeclarationKind::FunctionDeclaration(func) =
                    &mut decl.declaration
                {
                    Some(func)
                } else {
                    None
                }
            }
            Statement::ExportDeclaration(decl) => {
                if let Declaration::FunctionDeclaration(func) = &mut decl.declaration {
                    Some(func)
                } else {
                    None
                }
            }
            _ => None,
        };

        if let Some(function) = function
            && function.r#async
            && !function.generator
            && !function.is_typescript_syntax()
        {
            let new_statement = self.executor.transform_function_declaration(function, ctx);
            ctx.state.statement_injector.insert_after(stmt, new_statement);
        }
    }

    fn exit_function(&mut self, func: &mut Function<'a>, ctx: &mut TraverseCtx<'a>) {
        if func.r#async
            && !func.is_typescript_syntax()
            && AsyncGeneratorExecutor::is_class_method_like_ancestor(ctx.parent())
        {
            self.executor.transform_function_for_method_definition(func, ctx);
        }
    }
}

impl<'a> AsyncToGenerator<'a> {
    /// Check whether the current node is inside an async function.
    fn is_inside_async_function(ctx: &TraverseCtx<'a>) -> bool {
        // Early return if current scope is top because we don't need to transform top-level await expression.
        if ctx.current_scope_flags().is_top() {
            return false;
        }

        for ancestor in ctx.ancestors() {
            match ancestor {
                Ancestor::FunctionBody(func) => return *func.r#async(),
                Ancestor::ArrowFunctionExpressionBody(func) => {
                    return *func.r#async();
                }
                _ => {}
            }
        }
        false
    }

    /// Transforms `await` expressions to `yield` expressions.
    /// Ignores top-level await expressions.
    fn transform_await_expression(
        expr: &mut AwaitExpression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        // We don't need to handle top-level await.
        if Self::is_inside_async_function(ctx) {
            Some(Expression::new_yield_expression(
                expr.span,
                false,
                Some(expr.argument.take_in(ctx)),
                ctx,
            ))
        } else {
            None
        }
    }
}

pub struct AsyncGeneratorExecutor<'a> {
    helper: Helper,
    _marker: std::marker::PhantomData<&'a ()>,
}

impl<'a> AsyncGeneratorExecutor<'a> {
    pub fn new(helper: Helper) -> Self {
        Self { helper, _marker: std::marker::PhantomData }
    }

    /// Transforms async method definitions to generator functions wrapped in asyncToGenerator.
    ///
    /// ## Example
    ///
    /// Input:
    /// ```js
    /// class A { async foo() { await bar(); } }
    /// ```
    ///
    /// Output:
    /// ```js
    /// class A {
    /// foo() {
    ///     return babelHelpers.asyncToGenerator(function* () {
    ///         yield bar();
    ///     })();
    /// }
    /// ```
    pub fn transform_function_for_method_definition(
        &self,
        func: &mut Function<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let Some(body) = func.body.take() else {
            return;
        };

        // If parameters could throw errors, we need to move them to the inner function,
        // because it is an async function, which should return a rejecting promise if
        // there is an error.
        let needs_move_parameters_to_inner_function =
            Self::could_throw_errors_parameters(&func.params);

        let (generator_scope_id, wrapper_scope_id) = {
            let new_scope_id = ctx.create_child_scope(ctx.current_scope_id(), ScopeFlags::Function);
            let scope_id = func.scope_id.replace(Some(new_scope_id)).unwrap();
            // We need to change the parent id to new scope id because we need to this function's body inside the wrapper function,
            // and then the new scope id will be wrapper function's scope id.
            Self::change_scope_parent_id(scope_id, new_scope_id, ctx);
            if !needs_move_parameters_to_inner_function {
                // We need to change formal parameters's scope back to the original scope,
                // because we only move out the function body.
                Self::move_formal_parameters_to_target_scope(new_scope_id, &func.params, ctx);
            }

            (scope_id, new_scope_id)
        };

        let params = if needs_move_parameters_to_inner_function {
            // Make sure to not change the value of the "length" property. This is
            // done by generating dummy arguments for the outer function equal to
            // the expected length of the function:
            //
            //   async function foo(a, b, c = d, ...e) {
            //   }
            //
            // This turns into:
            //
            //   function foo(_x, _x1) {
            //     return _asyncToGenerator(function* (a, b, c = d, ...e) {
            //     }).call(this, arguments);
            //   }
            //
            // The "_x" and "_x1" are dummy variables to ensure "foo.length" is 2.
            let new_params =
                Self::create_placeholder_params(&func.params, wrapper_scope_id, None, ctx);
            mem::replace(&mut func.params, new_params)
        } else {
            Self::create_empty_params(ctx)
        };

        let callee = self.create_async_to_generator_call(params, body, generator_scope_id, ctx);
        let (callee, arguments) = if needs_move_parameters_to_inner_function {
            // callee.apply(this, arguments)
            let property = IdentifierName::new(SPAN, "apply", ctx);
            let callee =
                Expression::new_static_member_expression(SPAN, callee, property, false, ctx);

            // this, arguments
            let this_argument = Argument::new_this_expression(SPAN, ctx);
            let arguments_argument = Argument::from(ctx.create_unbound_ident_expr(
                SPAN,
                static_ident!("arguments"),
                ReferenceFlags::Read,
            ));
            (callee, ArenaVec::from_array_in([this_argument, arguments_argument], ctx))
        } else {
            // callee()
            (callee, ArenaVec::new_in(ctx))
        };

        let expression = Expression::new_call_expression(SPAN, callee, None, arguments, false, ctx);
        let statement = Statement::new_return_statement(SPAN, Some(expression), ctx);

        // Modify the wrapper function
        func.r#async = false;
        func.generator = false;
        func.body = Some(FunctionBody::boxed(SPAN, [], [statement], ctx));
        func.scope_id.set(Some(wrapper_scope_id));
        sync_function_symbol_flags(func, ctx);
    }

    /// Transforms [`Function`] whose type is [`FunctionType::FunctionExpression`] to a generator function
    /// and wraps it in asyncToGenerator helper function.
    pub fn transform_function_expression(
        &self,
        wrapper_function: &mut Function<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let span = wrapper_function.span;
        let body = wrapper_function.body.take().unwrap();
        let params = wrapper_function.params.take_in_box(ctx);
        let id = wrapper_function.id.take();
        let has_function_id = id.is_some();
        let inferred_name =
            if id.is_none() { Self::infer_function_name_from_parent_node(ctx) } else { None };

        if !has_function_id
            && inferred_name.is_none()
            && !Self::is_function_length_affected(&params)
        {
            return self.create_async_to_generator_call(
                params,
                body,
                wrapper_function.scope_id.take().unwrap(),
                ctx,
            );
        }

        let (generator_scope_id, wrapper_scope_id) = {
            let wrapper_scope_id =
                ctx.create_child_scope(ctx.current_scope_id(), ScopeFlags::Function);
            let scope_id = wrapper_function.scope_id.replace(Some(wrapper_scope_id)).unwrap();
            // Change the parent scope of the function scope with the current scope.
            Self::change_scope_parent_id(scope_id, wrapper_scope_id, ctx);
            // If there is an id, then we will use it as the name of caller_function,
            // and the caller_function is inside the wrapper function.
            // so we need to move the id to the new scope.
            if let Some(id) = id.as_ref() {
                Self::move_binding_identifier_to_target_scope(wrapper_scope_id, id, ctx);
                let symbol_id = id.symbol_id();
                *ctx.scoping_mut().symbol_flags_mut(symbol_id) = SymbolFlags::Function;
            }
            (scope_id, wrapper_scope_id)
        };

        let inferred_ident = match inferred_name {
            Some(InferredFunctionName::Identifier(name)) => Some(name),
            _ => None,
        };

        let bound_ident = Self::create_bound_identifier(
            id.as_ref(),
            wrapper_scope_id,
            SymbolFlags::FunctionScopedVariable,
            inferred_ident,
            ctx,
        );

        let caller_function = {
            let scope_id = ctx.create_child_scope(wrapper_scope_id, ScopeFlags::Function);
            let params = Self::create_placeholder_params(&params, scope_id, inferred_ident, ctx);
            let statements =
                ArenaVec::from_value_in(Self::create_apply_call_statement(&bound_ident, ctx), ctx);
            let body = FunctionBody::boxed(SPAN, [], statements, ctx);
            let (r#type, id) = if id.is_some() {
                // Caller is emitted as a function declaration inside the wrapper; its binding
                // was already moved to `wrapper_scope_id` above.
                (FunctionType::FunctionDeclaration, id)
            } else {
                // Caller is emitted as a named function expression; per the JS spec, its name
                // binds only inside the function itself — place the inferred id's binding in
                // the caller's own scope, not the wrapper scope.
                let id = inferred_ident.map(|name| {
                    ctx.generate_binding(name, scope_id, SymbolFlags::Function)
                        .create_binding_identifier(ctx)
                });
                (FunctionType::FunctionExpression, id)
            };
            Self::create_function(r#type, id, params, body, scope_id, ctx)
        };

        {
            // Modify the wrapper function to add new body, params, and scope_id.
            let async_to_gen_decl = self.create_async_to_generator_declaration(
                &bound_ident,
                params,
                body,
                generator_scope_id,
                ctx,
            );
            let statements = if has_function_id {
                let id = caller_function.id.as_ref().unwrap();
                // If the function has an id, then we need to return the id.
                // `function foo() { ... }` -> `function foo() {} return foo;`
                let reference = ctx.create_bound_ident_expr(
                    SPAN,
                    id.name,
                    id.symbol_id(),
                    ReferenceFlags::Read,
                );
                let func_decl = Statement::FunctionDeclaration(caller_function);
                let statement_return = Statement::new_return_statement(SPAN, Some(reference), ctx);
                ArenaVec::from_array_in([async_to_gen_decl, func_decl, statement_return], ctx)
            } else {
                // If the function doesn't have an id, then we need to return the function itself.
                // `function() { ... }` -> `return function() { ... };`
                let function = Expression::FunctionExpression(caller_function);
                let returned_function = match inferred_name {
                    Some(InferredFunctionName::NamedEvaluation(name)) => {
                        Self::create_named_function_expression(function, name, ctx)
                    }
                    _ => function,
                };
                let statement_return =
                    Statement::new_return_statement(SPAN, Some(returned_function), ctx);
                ArenaVec::from_array_in([async_to_gen_decl, statement_return], ctx)
            };
            debug_assert!(wrapper_function.body.is_none());
            wrapper_function.r#async = false;
            wrapper_function.generator = false;
            wrapper_function.body.replace(FunctionBody::boxed(SPAN, [], statements, ctx));
        }

        // Construct the IIFE
        let callee = Expression::FunctionExpression(wrapper_function.take_in_box(ctx));
        Expression::new_call_expression_with_pure(span, callee, None, [], false, true, ctx)
    }

    /// Transforms async function declarations into generator functions wrapped in the asyncToGenerator helper.
    pub fn transform_function_declaration(
        &self,
        wrapper_function: &mut Function<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Statement<'a> {
        let (generator_scope_id, wrapper_scope_id) = {
            let wrapper_scope_id =
                ctx.create_child_scope(ctx.current_scope_id(), ScopeFlags::Function);
            let scope_id = wrapper_function.scope_id.replace(Some(wrapper_scope_id)).unwrap();
            // Change the parent scope of the function scope with the current scope.
            ctx.scoping_mut().change_scope_parent_id(scope_id, Some(wrapper_scope_id));
            (scope_id, wrapper_scope_id)
        };
        let body = wrapper_function.body.take().unwrap();
        let params =
            Self::create_placeholder_params(&wrapper_function.params, wrapper_scope_id, None, ctx);
        let params = mem::replace(&mut wrapper_function.params, params);

        let function_binding_scope_id =
            Self::function_declaration_binding_scope_id(wrapper_function.id.as_ref(), ctx);
        if function_binding_scope_id != ctx.current_scope_id()
            && let Some(id) = &wrapper_function.id
        {
            Self::move_binding_identifier_to_target_scope(function_binding_scope_id, id, ctx);
        }

        let bound_ident = Self::create_bound_identifier(
            wrapper_function.id.as_ref(),
            Self::function_declaration_binding_scope_id(None, ctx),
            SymbolFlags::Function,
            None,
            ctx,
        );

        // Modify the wrapper function
        {
            wrapper_function.r#async = false;
            wrapper_function.generator = false;
            sync_function_symbol_flags(wrapper_function, ctx);
            let statements =
                ArenaVec::from_value_in(Self::create_apply_call_statement(&bound_ident, ctx), ctx);
            debug_assert!(wrapper_function.body.is_none());
            wrapper_function.body.replace(FunctionBody::boxed(SPAN, [], statements, ctx));
        }

        // function _name() { _ref.apply(this, arguments); }
        {
            let statements = ArenaVec::from_array_in(
                [
                    self.create_async_to_generator_assignment(
                        &bound_ident,
                        params,
                        body,
                        generator_scope_id,
                        ctx,
                    ),
                    Self::create_apply_call_statement(&bound_ident, ctx),
                ],
                ctx,
            );
            let body = FunctionBody::boxed(SPAN, [], statements, ctx);

            let scope_id = ctx.create_child_scope(ctx.current_scope_id(), ScopeFlags::Function);
            // The generator function will move to this function, so we need
            // to change the parent scope of the generator function to the scope of this function.
            Self::change_scope_parent_id(generator_scope_id, scope_id, ctx);

            let params = Self::create_empty_params(ctx);
            let id = Some(bound_ident.create_binding_identifier(ctx));
            let caller_function = Self::create_function(
                FunctionType::FunctionDeclaration,
                id,
                params,
                body,
                scope_id,
                ctx,
            );
            Statement::FunctionDeclaration(caller_function)
        }
    }

    /// Returns the binding scope a rebuilt semantic tree would use for a plain function
    /// declaration emitted at the current position.
    fn function_declaration_binding_scope_id(
        id: Option<&BindingIdentifier<'a>>,
        ctx: &TraverseCtx<'a>,
    ) -> ScopeId {
        if ctx.state.source_type.is_typescript() {
            return ctx.current_scope_id();
        }

        let scope_flags = ctx.current_scope_flags();
        if scope_flags.is_var() || scope_flags.is_strict_mode() {
            return ctx.current_scope_id();
        }

        let hoist_scope_id = ctx.current_hoist_scope_id();
        if let Some(id) = id
            && ctx.scoping().scope_has_binding(hoist_scope_id, id.name)
        {
            ctx.current_scope_id()
        } else {
            hoist_scope_id
        }
    }

    /// Transforms async arrow functions into generator functions wrapped in the asyncToGenerator helper.
    pub(self) fn transform_arrow_function(
        &self,
        arrow: &mut ArrowFunctionExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let arrow_span = arrow.span;
        let body = arrow_function_body_as_function_body_mut(&mut arrow.body, ctx).take_in_box(ctx);

        let params = arrow.params.take_in_box(ctx);
        let generator_function_id = arrow.scope_id();
        ctx.scoping_mut().scope_flags_mut(generator_function_id).remove(ScopeFlags::Arrow);
        let function_name = Self::infer_function_name_from_parent_node(ctx);

        if function_name.is_none() && !Self::is_function_length_affected(&params) {
            return self.create_async_to_generator_call(params, body, generator_function_id, ctx);
        }

        let function_name_ident = match function_name {
            Some(InferredFunctionName::Identifier(name)) => Some(name),
            _ => None,
        };

        let wrapper_scope_id = ctx.create_child_scope(ctx.current_scope_id(), ScopeFlags::Function);

        // The generator function will move to inside wrapper, so we need
        // to change the parent scope of the generator function to the wrapper function.
        Self::change_scope_parent_id(generator_function_id, wrapper_scope_id, ctx);

        let bound_ident = Self::create_bound_identifier(
            None,
            wrapper_scope_id,
            SymbolFlags::FunctionScopedVariable,
            function_name_ident,
            ctx,
        );

        let caller_function = {
            let scope_id = ctx.create_child_scope(wrapper_scope_id, ScopeFlags::Function);
            let params =
                Self::create_placeholder_params(&params, scope_id, function_name_ident, ctx);
            let statements =
                ArenaVec::from_value_in(Self::create_apply_call_statement(&bound_ident, ctx), ctx);
            let body = FunctionBody::boxed(SPAN, [], statements, ctx);
            let id = function_name_ident.map(|name| {
                ctx.generate_binding(name, scope_id, SymbolFlags::Function)
                    .create_binding_identifier(ctx)
            });
            let function = Self::create_function(
                FunctionType::FunctionExpression,
                id,
                params,
                body,
                scope_id,
                ctx,
            );
            let function = Expression::FunctionExpression(function);
            let returned_function = match function_name {
                Some(InferredFunctionName::NamedEvaluation(name)) => {
                    Self::create_named_function_expression(function, name, ctx)
                }
                _ => function,
            };
            let argument = Some(returned_function);
            Statement::new_return_statement(SPAN, argument, ctx)
        };

        // Wrapper function
        {
            let statement = self.create_async_to_generator_declaration(
                &bound_ident,
                params,
                body,
                generator_function_id,
                ctx,
            );
            let body = FunctionBody::boxed(SPAN, [], [statement, caller_function], ctx);
            let params = Self::create_empty_params(ctx);
            let wrapper_function = Self::create_function(
                FunctionType::FunctionExpression,
                None,
                params,
                body,
                wrapper_scope_id,
                ctx,
            );
            // Construct the IIFE
            let callee = Expression::FunctionExpression(wrapper_function);
            Expression::new_call_expression(arrow_span, callee, None, [], false, ctx)
        }
    }

    /// Infers the function name from the surrounding NamedEvaluation context.
    fn infer_function_name_from_parent_node(
        ctx: &TraverseCtx<'a>,
    ) -> Option<InferredFunctionName<'a>> {
        let ancestor = ctx.ancestors().find(|ancestor| {
            !matches!(
                ancestor,
                Ancestor::ParenthesizedExpressionExpression(_)
                    | Ancestor::TSAsExpressionExpression(_)
                    | Ancestor::TSSatisfiesExpressionExpression(_)
                    | Ancestor::TSNonNullExpressionExpression(_)
                    | Ancestor::TSTypeAssertionExpression(_)
            )
        })?;

        match ancestor {
            // infer `foo` from `({ foo: async function() {} })`
            Ancestor::ObjectPropertyValue(property) => {
                // `{ __proto__: async function() {} }` sets the prototype, without
                // NamedEvaluation. `{ ["__proto__"]: ... }` is a normal property.
                if property.key().is_specific_literal_name("__proto__") {
                    return None;
                }
                property.key().static_name().map(|key| {
                    InferredFunctionName::Identifier(Self::normalize_function_name(key, ctx))
                })
            }
            // `export default` of an async arrow or parenthesized async function expression.
            Ancestor::ExportDefaultDeclarationDeclaration(_) => {
                Some(InferredFunctionName::NamedEvaluation(JSStr::from("default")))
            }
            ancestor => contextual_class_name(&ancestor).map(|name| {
                let name = name.as_str();
                if Self::can_use_identifier_name(name) {
                    InferredFunctionName::Identifier(Ident::from(name))
                } else {
                    InferredFunctionName::NamedEvaluation(JSStr::from(name))
                }
            }),
        }
    }

    /// Returns `true` if `name` can be used directly as a function expression's binding identifier.
    fn can_use_identifier_name(name: &str) -> bool {
        is_identifier_name(name)
            && !Self::is_invalid_binding_name(name)
            && !matches!(name, "yield" | "await")
    }

    /// `{ name: function() {} }.name`, or `{ "na-me": function() {} }["na-me"]`.
    fn create_named_function_expression(
        function: Expression<'a>,
        name: JSStr<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Expression<'a> {
        let create_object = |key| {
            let property = ObjectPropertyKind::new_object_property(SPAN, key, function, false, ctx);
            Expression::new_object_expression(SPAN, [property], ctx)
        };

        if let Some(ident_name) =
            name.as_str().filter(|name| *name != "__proto__" && is_identifier_name(name))
        {
            // `{ name: function() {} }.name`
            let key = PropertyKey::new_static_identifier(SPAN, ident_name, ctx);
            let object = create_object(key);
            let property = IdentifierName::new(SPAN, ident_name, ctx);
            Expression::new_static_member_expression(SPAN, object, property, false, ctx)
        } else {
            // `{ "na-me": function() {} }["na-me"]`.
            // `{ ["__proto__"]: function() {} }` is a normal property, unlike `{ __proto__: ... }`.
            let key = if name == "__proto__" {
                PropertyKey::new_string_literal(SPAN, name, None, ctx)
            } else {
                PropertyKey::new_static_string_literal(SPAN, name, None, ctx)
            };
            let object = create_object(key);
            let key = Expression::new_string_literal(SPAN, name, None, ctx);
            Expression::new_computed_member_expression(SPAN, object, key, false, ctx)
        }
    }

    /// Normalizes the function name.
    ///
    /// Based on Babel's [`ensureFunctionName`] and [`toIdentifier`].
    ///
    /// Examples:
    ///
    /// * Valid: `foo` -> `foo`
    /// * Contains space or `/`: `foo bar` -> `foo_bar`, `a/b` -> `a_b`
    /// * Starts with digits: `12a` -> `a`, `12` -> `_`
    /// * Reserved keyword: `this` -> `_this`
    /// * Not allowed as a binding name in strict mode: `arguments` -> `_arguments`,
    ///   `eval` -> `_eval`
    ///
    /// [`ensureFunctionName`]: https://github.com/babel/babel/blob/16a2d6718c7905bedab7324677b9b9881a00b954/packages/babel-traverse/src/path/conversion.ts#L922
    /// [`toIdentifier`]: https://github.com/babel/babel/blob/16a2d6718c7905bedab7324677b9b9881a00b954/packages/babel-types/src/converters/toIdentifier.ts#L13-L14
    fn normalize_function_name(input: StaticPropertyName<'a>, ctx: &TraverseCtx<'a>) -> Ident<'a> {
        let input_str = input.into_js_str_in(ctx);
        if let Some(name) = input_str.as_str()
            && !Self::is_invalid_binding_name(name)
            && is_identifier_name(name)
        {
            return Ident::from(name);
        }

        let mut name = ArenaStringBuilder::with_capacity_in(input_str.len() + 1, ctx.allocator());
        let mut capitalize_next = false;

        // Like Babel, first change each space and `/` to `_`. Then remove the leading ASCII digits
        // and the leading characters that cannot be part of an identifier. A `_` from a space or
        // `/` does not make the next letter uppercase: `a- b` -> `a_b`.
        let becomes_underscore = |c: char| c == ' ' || c == '/';
        let chars = input_str.chars().skip_while(|ch| {
            ch.to_char().is_none_or(|c| {
                !becomes_underscore(c) && (c.is_ascii_digit() || !is_identifier_part(c))
            })
        });

        for ch in chars {
            let Some(c) = ch.to_char() else {
                capitalize_next = true;
                continue;
            };
            if becomes_underscore(c) {
                name.push('_');
                capitalize_next = false;
            } else if !is_identifier_part(c) {
                capitalize_next = true;
            } else if capitalize_next {
                name.push(c.to_ascii_uppercase());
                capitalize_next = false;
            } else {
                name.push(c);
            }
        }

        if name.is_empty() {
            return static_ident!("_");
        }

        // The name can still start with a character that cannot start an identifier,
        // such as U+0661 (ARABIC-INDIC DIGIT ONE) from `"\u0661a"`.
        let starts_identifier = name.as_str().chars().next().is_some_and(is_identifier_start);
        if !starts_identifier || Self::is_invalid_binding_name(name.as_str()) {
            name.push_ascii_byte_start(b'_');
        }

        Ident::from(name)
    }

    /// Returns `true` if `name` is a reserved keyword, or `eval` or `arguments`, which strict mode
    /// code does not allow as binding names.
    fn is_invalid_binding_name(name: &str) -> bool {
        is_reserved_keyword(name) || matches!(name, "eval" | "arguments")
    }

    /// Creates a [`Function`] with the specified params, body and scope_id.
    #[inline]
    fn create_function(
        r#type: FunctionType,
        id: Option<BindingIdentifier<'a>>,
        params: ArenaBox<'a, FormalParameters<'a>>,
        body: ArenaBox<'a, FunctionBody<'a>>,
        scope_id: ScopeId,
        ctx: &mut TraverseCtx<'a>,
    ) -> ArenaBox<'a, Function<'a>> {
        let function = Function::boxed_with_scope_id(
            SPAN,
            r#type,
            id,
            false,
            false,
            false,
            None,
            None,
            params,
            None,
            Some(body),
            scope_id,
            ctx,
        );
        sync_function_symbol_flags(&function, ctx);
        function
    }

    fn change_scope_parent_id(
        scope_id: ScopeId,
        parent_scope_id: ScopeId,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let has_direct_eval = ctx.scoping().scope_flags(scope_id).contains_direct_eval();
        ctx.scoping_mut().change_scope_parent_id(scope_id, Some(parent_scope_id));
        if has_direct_eval {
            ctx.scoping_mut().scope_flags_mut(parent_scope_id).insert(ScopeFlags::DirectEval);
        }
    }

    /// Creates a [`Statement`] that calls the `apply` method on the bound identifier.
    ///
    /// The generated code structure is:
    /// ```js
    /// bound_ident.apply(this, arguments);
    /// ```
    fn create_apply_call_statement(
        bound_ident: &BoundIdentifier<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Statement<'a> {
        let arguments_ident = Argument::from(ctx.create_unbound_ident_expr(
            SPAN,
            static_ident!("arguments"),
            ReferenceFlags::Read,
        ));

        // (this, arguments)
        let this = Argument::new_this_expression(SPAN, ctx);
        let arguments = ArenaVec::from_array_in([this, arguments_ident], ctx);
        // _ref.apply
        let callee = Expression::new_static_member_expression(
            SPAN,
            bound_ident.create_read_expression(ctx),
            IdentifierName::new(SPAN, "apply", ctx),
            false,
            ctx,
        );
        let argument = Expression::new_call_expression(SPAN, callee, None, arguments, false, ctx);
        Statement::new_return_statement(SPAN, Some(argument), ctx)
    }

    /// Creates an [`Expression`] that calls the [`AsyncGeneratorExecutor::helper`] helper function.
    ///
    /// This function constructs the helper call with arguments derived from the provided
    /// parameters, body, and scope_id.
    ///
    /// The generated code structure is:
    /// ```js
    /// asyncToGenerator(function* (PARAMS) {
    ///    BODY
    /// });
    /// ```
    fn create_async_to_generator_call(
        &self,
        params: ArenaBox<'a, FormalParameters<'a>>,
        body: ArenaBox<'a, FunctionBody<'a>>,
        scope_id: ScopeId,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let mut function = Self::create_function(
            FunctionType::FunctionExpression,
            None,
            params,
            body,
            scope_id,
            ctx,
        );
        function.generator = true;
        let arguments = ArenaVec::from_value_in(Argument::FunctionExpression(function), ctx);
        helper_call_expr(self.helper, arguments, ctx)
    }

    /// Creates a helper declaration statement for async-to-generator transformation.
    ///
    /// This function generates code that looks like:
    /// ```js
    /// var _ref = asyncToGenerator(function* (PARAMS) {
    ///   BODY
    /// });
    /// ```
    fn create_async_to_generator_declaration(
        &self,
        bound_ident: &BoundIdentifier<'a>,
        params: ArenaBox<'a, FormalParameters<'a>>,
        body: ArenaBox<'a, FunctionBody<'a>>,
        scope_id: ScopeId,
        ctx: &mut TraverseCtx<'a>,
    ) -> Statement<'a> {
        let init = self.create_async_to_generator_call(params, body, scope_id, ctx);
        let declarations = ArenaVec::from_value_in(
            VariableDeclarator::new(
                SPAN,
                bound_ident.create_binding_pattern(ctx),
                None,
                Some(init),
                false,
                ctx,
            ),
            ctx,
        );
        Statement::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Var,
            declarations,
            false,
            ctx,
        )
    }

    /// Creates a helper assignment statement for async-to-generator transformation.
    ///
    /// This function generates code that looks like:
    /// ```js
    /// _ref = asyncToGenerator(function* (PARAMS) {
    ///   BODY
    /// });
    /// ```
    fn create_async_to_generator_assignment(
        &self,
        bound: &BoundIdentifier<'a>,
        params: ArenaBox<'a, FormalParameters<'a>>,
        body: ArenaBox<'a, FunctionBody<'a>>,
        scope_id: ScopeId,
        ctx: &mut TraverseCtx<'a>,
    ) -> Statement<'a> {
        let right = self.create_async_to_generator_call(params, body, scope_id, ctx);
        let expression = Expression::new_assignment_expression(
            SPAN,
            AssignmentOperator::Assign,
            bound.create_write_target(ctx),
            right,
            ctx,
        );
        Statement::new_expression_statement(SPAN, expression, ctx)
    }

    /// Creates placeholder [`FormalParameters`] which named `_x` based on the passed-in parameters.
    /// `function p(x, y, z, d = 0, ...rest) {}` -> `function* (_x, _x1, _x2) {}`
    ///
    /// No parameter is named `caller_name`. See [`Self::generate_uid_except`].
    fn create_placeholder_params(
        params: &FormalParameters<'a>,
        scope_id: ScopeId,
        caller_name: Option<Ident<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) -> ArenaBox<'a, FormalParameters<'a>> {
        let mut parameters = ArenaVec::with_capacity_in(params.items.len(), ctx);
        for param in &params.items {
            if param.initializer.is_some() {
                break;
            }
            let binding = Self::generate_uid_except(
                "x",
                scope_id,
                SymbolFlags::FunctionScopedVariable,
                caller_name,
                ctx,
            );
            parameters.push(FormalParameter::new_plain(
                param.span(),
                binding.create_binding_pattern(ctx),
                ctx,
            ));
        }

        FormalParameters::boxed(SPAN, FormalParameterKind::FormalParameter, parameters, None, ctx)
    }

    /// Creates an empty [FormalParameters] with [FormalParameterKind::FormalParameter].
    #[inline]
    fn create_empty_params(ctx: &TraverseCtx<'a>) -> ArenaBox<'a, FormalParameters<'a>> {
        FormalParameters::boxed(SPAN, FormalParameterKind::FormalParameter, [], None, ctx)
    }

    /// Creates a [`BoundIdentifier`] for the id of the function.
    ///
    /// The name is not `caller_name`. See [`Self::generate_uid_except`].
    #[inline]
    fn create_bound_identifier(
        id: Option<&BindingIdentifier<'a>>,
        scope_id: ScopeId,
        flags: SymbolFlags,
        caller_name: Option<Ident<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) -> BoundIdentifier<'a> {
        let name = id.as_ref().map_or_else(|| "ref", |id| id.name.as_str());
        Self::generate_uid_except(name, scope_id, flags, caller_name, ctx)
    }

    /// Generates a UID binding whose name is not `caller_name`.
    ///
    /// The UID generator does not know names that come from property keys, such as `_ref` in
    /// `{ _ref: async (x) => x }`.
    fn generate_uid_except(
        name: &str,
        scope_id: ScopeId,
        flags: SymbolFlags,
        caller_name: Option<Ident<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) -> BoundIdentifier<'a> {
        let mut uid = ctx.generate_uid_name(name);
        if caller_name == Some(uid) {
            // The UID generator never returns the same name twice.
            uid = ctx.generate_uid_name(name);
        }
        ctx.generate_binding(uid, scope_id, flags)
    }

    /// Check whether the given [`Ancestor`] is a class method-like node.
    pub(crate) fn is_class_method_like_ancestor(ancestor: Ancestor) -> bool {
        match ancestor {
            // `class A { async foo() {} }`
            Ancestor::MethodDefinitionValue(_) => true,
            // Only `({ async foo() {} })` does not include non-method like `({ foo: async function() {} })`,
            // because it's just a property with a function value
            Ancestor::ObjectMethodPropertyValue(property) => {
                *property.kind() == ObjectMethodKind::Method
            }
            _ => false,
        }
    }

    /// Checks if the function length is affected by the parameters.
    ///
    /// TODO: Needs to handle `ignoreFunctionLength` assumption.
    // <https://github.com/babel/babel/blob/3bcfee232506a4cebe410f02042fb0f0adeeb0b1/packages/babel-helper-wrap-function/src/index.ts#L164>
    #[inline]
    fn is_function_length_affected(params: &FormalParameters<'_>) -> bool {
        params.items.first().is_some_and(|param| param.initializer.is_none())
    }

    /// Check whether the function parameters could throw errors.
    #[inline]
    fn could_throw_errors_parameters(params: &FormalParameters<'a>) -> bool {
        params.items.iter().any(|param| {
            param
                .initializer
                .as_ref()
                .is_some_and(|init| Self::could_potentially_throw_error_expression(init))
        })
    }

    /// Check whether the expression could potentially throw an error.
    #[inline]
    fn could_potentially_throw_error_expression(expr: &Expression<'a>) -> bool {
        !(matches!(
            expr,
            Expression::NullLiteral(_)
                | Expression::BooleanLiteral(_)
                | Expression::NumericLiteral(_)
                | Expression::StringLiteral(_)
                | Expression::BigIntLiteral(_)
                | Expression::ArrowFunctionExpression(_)
                | Expression::FunctionExpression(_)
        ) || expr.is_undefined())
    }

    #[inline]
    fn move_formal_parameters_to_target_scope(
        target_scope_id: ScopeId,
        params: &FormalParameters<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        BindingMover::new(target_scope_id, ctx).visit_formal_parameters(params);
    }

    #[inline]
    fn move_binding_identifier_to_target_scope(
        target_scope_id: ScopeId,
        ident: &BindingIdentifier<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        BindingMover::new(target_scope_id, ctx).visit_binding_identifier(ident);
    }
}

/// Moves the bindings from original scope to target scope.
struct BindingMover<'a, 'ctx> {
    ctx: &'ctx mut TraverseCtx<'a>,
    target_scope_id: ScopeId,
}

impl<'a, 'ctx> BindingMover<'a, 'ctx> {
    fn new(target_scope_id: ScopeId, ctx: &'ctx mut TraverseCtx<'a>) -> Self {
        Self { ctx, target_scope_id }
    }

    fn move_scope_to_target(&mut self, scope_id: ScopeId) {
        self.ctx.scoping_mut().change_scope_parent_id(scope_id, Some(self.target_scope_id));
    }
}

impl<'a> VisitJs<'a> for BindingMover<'a, '_> {
    fn visit_formal_parameter(&mut self, param: &FormalParameter<'a>) {
        // Move the parameter binding itself, then only reparent direct scopes from the initializer.
        // Initializer expressions can contain function/class bindings that must stay in their own
        // scopes, so they are not binding-moved.
        self.visit_binding_pattern(&param.pattern);
        if let Some(initializer) = &param.initializer {
            self.visit_expression(initializer);
        }
    }

    fn visit_formal_parameter_rest(&mut self, param: &FormalParameterRest<'a>) {
        // Rest parameters have no initializer, so the binding rest element is the only binding
        // position that needs to be moved.
        self.visit_binding_rest_element(&param.rest);
    }

    fn visit_assignment_pattern(&mut self, pattern: &AssignmentPattern<'a>) {
        // Move only the left-hand binding. The right-hand default is an expression, so only direct
        // scopes inside it are reparented; bindings declared inside those scopes stay there.
        self.visit_binding_pattern(&pattern.left);
        self.visit_expression(&pattern.right);
    }

    fn visit_binding_property(&mut self, property: &BindingProperty<'a>) {
        // Computed keys are expressions, not binding positions. They can still contain direct
        // scopes that moved with the parameter list.
        if property.key.is_computed() {
            self.visit_property_key(&property.key);
        }
        self.visit_binding_pattern(&property.value);
    }

    #[inline]
    fn visit_function(&mut self, func: &Function<'a>, _flags: ScopeFlags) {
        self.move_scope_to_target(func.scope_id());
    }

    #[inline]
    fn visit_arrow_function_expression(&mut self, func: &ArrowFunctionExpression<'a>) {
        self.move_scope_to_target(func.scope_id());
    }

    #[inline]
    fn visit_class(&mut self, class: &Class<'a>) {
        // Decorators are evaluated outside the class scope and may contain direct scopes of their
        // own, so visit them before stopping at the class scope boundary.
        self.visit_decorators(&class.decorators);
        self.move_scope_to_target(class.scope_id());
    }

    /// Visits a binding identifier and moves it to the target scope.
    fn visit_binding_identifier(&mut self, ident: &BindingIdentifier<'a>) {
        let symbol_id = ident.symbol_id();
        let current_scope_id = self.ctx.scoping().symbol_scope_id(symbol_id);
        self.ctx.scoping_mut().move_binding_by_symbol_id(
            current_scope_id,
            self.target_scope_id,
            symbol_id,
        );
    }
}
