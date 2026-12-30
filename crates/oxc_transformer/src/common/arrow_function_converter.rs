//! Arrow Functions Converter
//!
//! This converter transforms arrow functions (`() => {}`) to function expressions (`function () {}`).
//!
//! ## Example
//!
//! Input:
//! ```js
//! var a = () => {};
//! var a = b => b;
//!
//! const double = [1, 2, 3].map(num => num * 2);
//! console.log(double); // [2,4,6]
//!
//! var bob = {
//!   name: "Bob",
//!   friends: ["Sally", "Tom"],
//!   printFriends() {
//!     this.friends.forEach(f => console.log(this.name + " knows " + f));
//!   },
//! };
//! console.log(bob.printFriends());
//! ```
//!
//! Output:
//! ```js
//! var a = function() {};
//! var a = function(b) { return b; };
//!
//! const double = [1, 2, 3].map(function(num) {
//!   return num * 2;
//! });
//! console.log(double); // [2,4,6]
//!
//! var bob = {
//!   name: "Bob",
//!   friends: ["Sally", "Tom"],
//!   printFriends() {
//!     var _this = this;
//!     this.friends.forEach(function(f) {
//!       return console.log(_this.name + " knows " + f);
//!     });
//!   },
//! };
//! console.log(bob.printFriends());
//! ```
//!
//! #### Example
//!
//! Using spec mode with the above example produces:
//!
//! ```js
//! var _this = this;
//!
//! var a = function a() {
//!   babelHelpers.newArrowCheck(this, _this);
//! }.bind(this);
//! var a = function a(b) {
//!   babelHelpers.newArrowCheck(this, _this);
//!   return b;
//! }.bind(this);
//!
//! const double = [1, 2, 3].map(
//!   function(num) {
//!     babelHelpers.newArrowCheck(this, _this);
//!     return num * 2;
//!   }.bind(this)
//! );
//! console.log(double); // [2,4,6]
//!
//! var bob = {
//!   name: "Bob",
//!   friends: ["Sally", "Tom"],
//!   printFriends() {
//!     var _this2 = this;
//!     this.friends.forEach(
//!       function(f) {
//!         babelHelpers.newArrowCheck(this, _this2);
//!         return console.log(this.name + " knows " + f);
//!       }.bind(this)
//!     );
//!   },
//! };
//! console.log(bob.printFriends());
//! ```
//!
//! The Implementation based on
//! <https://github.com/babel/babel/blob/d20b314c14533ab86351ecf6ca6b7296b66a57b3/packages/babel-traverse/src/path/conversion.ts#L170-L247>

use compact_str::CompactString;
use indexmap::IndexMap;
use rustc_hash::{FxBuildHasher, FxHashSet};

use oxc_allocator::{ArenaBox, ArenaVec, CloneIn, GetAllocator, ReplaceWith, TakeIn};
use oxc_ast::ast::*;
use oxc_ast_visit::{VisitJsMut, walk_js_mut::walk_expression};
use oxc_data_structures::stack::{NonEmptyStack, SparseStack};
use oxc_semantic::{ReferenceFlags, SymbolId};
use oxc_span::{GetSpan, SPAN};
use oxc_str::{Ident, static_ident};
use oxc_syntax::{
    scope::{ScopeFlags, ScopeId},
    symbol::SymbolFlags,
};
use oxc_traverse::{Ancestor, BoundIdentifier, Traverse, ast_operations::get_var_name_from_node};

use crate::{
    EnvOptions,
    common::{
        duplicate::duplicate_expression,
        helper_loader::{Helper, helper_call_expr},
        optional_chain::bind_call_receiver,
        var_declarations::VarDeclarationsStore,
    },
    utils::ast_builder::{
        arrow_function_body_as_function_body_mut, create_assignment,
        wrap_expression_in_arrow_function_iife,
    },
};
use crate::{context::TraverseCtx, state::TransformState};

type FxIndexMap<K, V> = IndexMap<K, V, FxBuildHasher>;

/// Mode for arrow function conversion
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrowFunctionConverterMode {
    /// Disable arrow function conversion
    Disabled,

    /// Convert all arrow functions to regular functions
    Enabled,

    /// Only convert async arrow functions
    AsyncOnly,
}

#[derive(PartialEq, Eq, Hash)]
struct SuperMethodKey<'a> {
    /// If it is true, the method should accept a value parameter.
    is_assignment: bool,
    /// Name of property getter/setter is for.
    /// Empty string for computed properties.
    property: &'a str,
}

struct SuperMethodInfo<'a> {
    binding: BoundIdentifier<'a>,
    super_expr: Expression<'a>,
    /// If it is true, the method should accept a prop parameter.
    is_computed: bool,
}

pub struct ArrowFunctionConverter<'a> {
    mode: ArrowFunctionConverterMode,
    async_to_generator_enabled: bool,
    async_generator_functions_enabled: bool,
    this_var_stack: SparseStack<BoundIdentifier<'a>>,
    arguments_var_stack: SparseStack<BoundIdentifier<'a>>,
    constructor_super_stack: NonEmptyStack<bool>,
    arguments_needs_transform_stack: NonEmptyStack<bool>,
    renamed_arguments_symbol_ids: FxHashSet<SymbolId>,
    // TODO(improve-on-babel): `FxHashMap` would suffice here. Iteration order is not important.
    // Only using `FxIndexMap` for predictable iteration order to match Babel's output.
    super_methods_stack: NonEmptyStack<FxIndexMap<SuperMethodKey<'a>, SuperMethodInfo<'a>>>,
    super_needs_transform_stack: NonEmptyStack<bool>,
}

impl ArrowFunctionConverter<'_> {
    pub fn new(env: &EnvOptions) -> Self {
        let async_to_generator_enabled = env.es2017.async_to_generator;
        let async_generator_functions_enabled = env.es2018.async_generator_functions;
        let mode = if env.es2015.arrow_function.is_some() {
            ArrowFunctionConverterMode::Enabled
        } else if async_to_generator_enabled || async_generator_functions_enabled {
            ArrowFunctionConverterMode::AsyncOnly
        } else {
            ArrowFunctionConverterMode::Disabled
        };
        // `SparseStack`s are created with 1 empty entry, for `Program`
        Self {
            mode,
            async_to_generator_enabled,
            async_generator_functions_enabled,
            this_var_stack: SparseStack::new(),
            arguments_var_stack: SparseStack::new(),
            constructor_super_stack: NonEmptyStack::new(false),
            arguments_needs_transform_stack: NonEmptyStack::new(false),
            renamed_arguments_symbol_ids: FxHashSet::default(),
            super_methods_stack: NonEmptyStack::new(FxIndexMap::default()),
            super_needs_transform_stack: NonEmptyStack::new(false),
        }
    }
}

impl<'a> Traverse<'a, TransformState<'a>> for ArrowFunctionConverter<'a> {
    // Note: No visitors for `TSModuleBlock` because `this` is not legal in TS module blocks.
    // <https://www.typescriptlang.org/play/?#code/HYQwtgpgzgDiDGEAEAxA9mpBvAsAKCSXjWCgBckANJAXiQAoBKWgPiTIAsBLKAbnwC++fGDQATAK4AbZACEQAJ2z5CxUhWp0mrdtz6D8QA>

    /// Insert `var _this = this;` for the global scope.
    fn exit_program(&mut self, program: &mut Program<'a>, ctx: &mut TraverseCtx<'a>) {
        if self.is_disabled() {
            return;
        }

        let this_var = self.this_var_stack.take_last();
        let arguments_var = self.arguments_var_stack.take_last();
        self.insert_variable_statement_at_the_top_of_statements(
            program.scope_id(),
            &mut program.body,
            this_var,
            arguments_var,
            // `super()` Only allowed in class constructor
            None,
            ctx,
        );

        debug_assert!(self.this_var_stack.is_exhausted());
        debug_assert!(self.this_var_stack.first().is_none());
        debug_assert!(self.arguments_var_stack.is_exhausted());
        debug_assert!(self.arguments_var_stack.first().is_none());
        debug_assert!(self.constructor_super_stack.is_exhausted());
        // TODO: This assertion currently failing because we don't handle `super` in arrow functions
        // in class static properties correctly.
        // e.g. `class C { static f = () => super.prop; }`
        // debug_assert!(self.constructor_super_stack.first() == &false);
        debug_assert!(self.super_methods_stack.is_exhausted());
        debug_assert!(self.super_methods_stack.first().is_empty());
        debug_assert!(self.super_needs_transform_stack.is_exhausted());
        debug_assert_eq!(self.super_needs_transform_stack.first(), &false);
    }

    fn enter_function(&mut self, func: &mut Function<'a>, ctx: &mut TraverseCtx<'a>) {
        if self.is_disabled() || func.body.is_none() {
            return;
        }

        self.this_var_stack.push(None);
        self.arguments_var_stack.push(None);
        self.constructor_super_stack.push(false);

        if Self::is_class_method_like_ancestor(ctx.parent()) {
            self.super_methods_stack.push(FxIndexMap::default());
            self.super_needs_transform_stack
                .push(self.will_transform_async_function(func.r#async, func.generator));
        }
    }

    /// ```ts
    /// function a(){
    ///   return () => console.log(this);
    /// }
    /// // to
    /// function a(){
    ///   var _this = this;
    ///   return function() { return console.log(_this); };
    /// }
    /// ```
    /// Insert the var _this = this; statement outside the arrow function
    fn exit_function(&mut self, func: &mut Function<'a>, ctx: &mut TraverseCtx<'a>) {
        if self.is_disabled() {
            return;
        }

        let scope_id = func.scope_id();
        let Some(body) = &mut func.body else {
            return;
        };
        let this_var = self.this_var_stack.pop();
        let arguments_var = self.arguments_var_stack.pop();
        let super_methods = Self::is_class_method_like_ancestor(ctx.parent()).then(|| {
            self.super_needs_transform_stack.pop();
            self.super_methods_stack.pop()
        });

        self.insert_variable_statement_at_the_top_of_statements(
            scope_id,
            &mut body.statements,
            this_var,
            arguments_var,
            super_methods,
            ctx,
        );
        self.constructor_super_stack.pop();
    }

    fn enter_arrow_function_expression(
        &mut self,
        arrow: &mut ArrowFunctionExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if self.is_async_only() {
            let previous = *self.arguments_needs_transform_stack.last();
            self.arguments_needs_transform_stack
                .push(previous || self.will_transform_async_function(arrow.r#async, false));

            if Self::in_class_property_definition_value(ctx) {
                self.this_var_stack.push(None);
                self.super_methods_stack.push(FxIndexMap::default());
            }
            self.super_needs_transform_stack.push(
                self.will_transform_async_function(arrow.r#async, false)
                    || *self.super_needs_transform_stack.last(),
            );
        }
    }

    fn exit_arrow_function_expression(
        &mut self,
        arrow: &mut ArrowFunctionExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if self.is_async_only() {
            if Self::in_class_property_definition_value(ctx) {
                let this_var = self.this_var_stack.pop();
                let super_methods = self.super_methods_stack.pop();
                let scope_id = arrow.scope_id();
                let body = arrow_function_body_as_function_body_mut(&mut arrow.body, ctx);
                self.insert_variable_statement_at_the_top_of_statements(
                    scope_id,
                    &mut body.statements,
                    this_var,
                    None,
                    Some(super_methods),
                    ctx,
                );
            }

            self.super_needs_transform_stack.pop();
        }
    }

    fn enter_function_body(&mut self, _body: &mut FunctionBody<'a>, ctx: &mut TraverseCtx<'a>) {
        if self.is_async_only() {
            // Ignore arrow functions
            if let Ancestor::FunctionBody(func) = ctx.parent() {
                let is_async_method = self
                    .will_transform_async_function(*func.r#async(), *func.generator())
                    && Self::is_class_method_like_ancestor(ctx.ancestor(1));
                self.arguments_needs_transform_stack.push(is_async_method);
            }
        }
    }

    fn exit_function_body(&mut self, _body: &mut FunctionBody<'a>, ctx: &mut TraverseCtx<'a>) {
        if self.is_async_only() && matches!(ctx.parent(), Ancestor::FunctionBody(_)) {
            self.arguments_needs_transform_stack.pop();
        }
    }

    fn exit_arrow_function_body(
        &mut self,
        _body: &mut ArrowFunctionBody<'a>,
        _ctx: &mut TraverseCtx<'a>,
    ) {
        if self.is_async_only() {
            self.arguments_needs_transform_stack.pop();
        }
    }

    fn enter_static_block(&mut self, _block: &mut StaticBlock<'a>, _ctx: &mut TraverseCtx<'a>) {
        if self.is_disabled() {
            return;
        }

        self.this_var_stack.push(None);
        self.super_methods_stack.push(FxIndexMap::default());
    }

    fn exit_static_block(&mut self, block: &mut StaticBlock<'a>, ctx: &mut TraverseCtx<'a>) {
        if self.is_disabled() {
            return;
        }

        let this_var = self.this_var_stack.pop();
        let super_methods = self.super_methods_stack.pop();
        self.insert_variable_statement_at_the_top_of_statements(
            block.scope_id(),
            &mut block.body,
            this_var,
            // `arguments` is not allowed to be used in static blocks
            None,
            Some(super_methods),
            ctx,
        );
    }

    fn enter_jsx_element_name(
        &mut self,
        element_name: &mut JSXElementName<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if self.is_disabled() {
            return;
        }

        if let JSXElementName::ThisExpression(this) = element_name
            && let Some(ident) = self.get_this_identifier(this.span, ctx)
        {
            *element_name = JSXElementName::IdentifierReference(ident);
        }
    }

    fn enter_jsx_member_expression_object(
        &mut self,
        object: &mut JSXMemberExpressionObject<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if self.is_disabled() {
            return;
        }

        if let JSXMemberExpressionObject::ThisExpression(this) = object
            && let Some(ident) = self.get_this_identifier(this.span, ctx)
        {
            *object = JSXMemberExpressionObject::IdentifierReference(ident);
        }
    }

    fn enter_expression(&mut self, expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        if self.is_disabled() {
            return;
        }

        let new_expr = match expr {
            Expression::ThisExpression(this) => {
                self.get_this_identifier(this.span, ctx).map(Expression::Identifier)
            }
            Expression::Super(_) => {
                *self.constructor_super_stack.last_mut() = true;
                return;
            }
            Expression::CallExpression(call) => self.transform_call_expression_for_super(call, ctx),
            Expression::AssignmentExpression(assignment) => {
                self.transform_assignment_expression_for_super(assignment, ctx)
            }
            Expression::UpdateExpression(update) => {
                self.transform_update_expression_for_super(update, ctx)
            }
            Expression::TaggedTemplateExpression(template) => {
                self.transform_tagged_template_for_super(template, ctx);
                return;
            }
            match_member_expression!(Expression) => {
                self.transform_member_expression_for_super(expr, None, ctx)
            }
            Expression::ArrowFunctionExpression(arrow)
                // TODO: If the async arrow function without `this` or `super` usage, we can skip this step.
                if self.is_async_only()
                    && self.will_transform_async_function(arrow.r#async, false)
                    && Self::in_class_property_definition_value(ctx)
                => {
                    // Inside class property definition value, since async arrow function will be
                    // converted to a generator function by `AsyncToGenerator` plugin, ensure
                    // `_this = this` and `super` methods are inserted correctly. We need to
                    // wrap the async arrow function with an normal arrow function IIFE.
                    //
                    // ```js
                    // class A {
                    //   prop = async () => {}
                    // }
                    // // to
                    // class A {
                    //   prop = (() => { return async () => {} })();
                    // }
                    // ```
                    Some(wrap_expression_in_arrow_function_iife(expr.take_in(ctx), ctx))
                }
            _ => return,
        };

        if let Some(new_expr) = new_expr {
            *expr = new_expr;
        }
    }

    /// Transform a `super` member expression which is a destructuring target,
    /// or the target of a `for` loop.
    ///
    /// Targets of assignment expressions were replaced in [`Self::enter_expression`].
    ///
    /// * `[super.prop] = value` -> `[_toSetter(_superprop_setProp)._] = value`
    /// * `[super[prop]] = value` -> `[_toSetter(_superprop_set, [prop])._] = value`
    #[inline]
    fn enter_assignment_target(
        &mut self,
        target: &mut AssignmentTarget<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if *self.super_needs_transform_stack.last()
            && target.as_member_expression().is_some_and(|member| member.object().is_super())
            && self.is_super_moved(ctx)
        {
            self.transform_assignment_target_for_super(target, ctx);
        }
    }

    #[inline]
    fn exit_expression(&mut self, expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        if self.is_disabled() {
            return;
        }

        if let Expression::ArrowFunctionExpression(arrow_function_expr) = expr {
            // TODO: Here should return early as long as the async-to-generator plugin is enabled,
            // but currently we don't know which plugin is enabled.
            if self.is_async_only() || arrow_function_expr.r#async {
                return;
            }

            Self::transform_arrow_function_expression_on_exit(expr, ctx);
        }
    }

    // `#[inline]` because this is a hot path
    #[inline]
    fn enter_identifier_reference(
        &mut self,
        ident: &mut IdentifierReference<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        // Do this check here rather than in `transform_identifier_reference_for_arguments`
        // so that the fast path for "no transform required" doesn't require a function call
        let arguments_needs_transform = *self.arguments_needs_transform_stack.last();
        if arguments_needs_transform {
            self.transform_identifier_reference_for_arguments(ident, ctx);
        }
    }

    // `#[inline]` because this is a hot path
    #[inline]
    fn enter_binding_identifier(
        &mut self,
        ident: &mut BindingIdentifier<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        // Do this check here rather than in `transform_binding_identifier_for_arguments`
        // so that the fast path for "no transform required" doesn't require a function call
        let arguments_needs_transform = *self.arguments_needs_transform_stack.last();
        if arguments_needs_transform {
            self.transform_binding_identifier_for_arguments(ident, ctx);
        }
    }
}

impl<'a> ArrowFunctionConverter<'a> {
    #[inline(never)]
    fn transform_arrow_function_expression_on_exit(
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        expr.replace_with(|expr| {
            let Expression::ArrowFunctionExpression(arrow_function_expr) = expr else {
                unreachable!()
            };
            Self::transform_arrow_function_expression(arrow_function_expr, ctx)
        });
    }

    /// Check if arrow function conversion is disabled
    fn is_disabled(&self) -> bool {
        self.mode == ArrowFunctionConverterMode::Disabled
    }

    /// Check if arrow function conversion has enabled for transform async arrow functions
    #[inline]
    fn is_async_only(&self) -> bool {
        self.mode == ArrowFunctionConverterMode::AsyncOnly
    }

    #[inline]
    fn will_transform_async_function(&self, r#async: bool, generator: bool) -> bool {
        r#async
            && if generator {
                self.async_generator_functions_enabled
            } else {
                self.async_to_generator_enabled
            }
    }

    fn get_this_identifier(
        &mut self,
        span: Span,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<ArenaBox<'a, IdentifierReference<'a>>> {
        // Find arrow function we are currently in (if we are)
        let arrow_scope_id = self.get_scope_id_from_this_affected_block(ctx)?;

        // TODO(improve-on-babel): We create a new UID for every scope. This is pointless, as only one
        // `this` can be in scope at a time. We could create a single `_this` UID and reuse it in each
        // scope. But this does not match output for some of Babel's test cases.
        // <https://github.com/oxc-project/oxc/pull/5840>
        let this_var = self.this_var_stack.last_or_init(|| {
            let target_scope_id = ctx
                .scoping()
                .scope_ancestors(arrow_scope_id)
                // Skip arrow function scope
                .skip(1)
                .find(|&scope_id| {
                    let scope_flags = ctx.scoping().scope_flags(scope_id);
                    scope_flags.intersects(
                        ScopeFlags::Function | ScopeFlags::Top | ScopeFlags::ClassStaticBlock,
                    ) && !scope_flags.contains(ScopeFlags::Arrow)
                })
                .unwrap();
            ctx.generate_uid("this", target_scope_id, SymbolFlags::FunctionScopedVariable)
        });
        // TODO: Add `BoundIdentifier::create_spanned_read_reference_boxed` method (and friends)
        // for this use case, so we can avoid `alloc()` call here.
        // I (@overlookmotel) doubt it'd make a perf difference, but it'd be cleaner code.
        Some(ArenaBox::new_in(this_var.create_spanned_read_reference(span, ctx), ctx))
    }

    /// Traverses upward through ancestor nodes to find the `ScopeId` of the block
    /// that potential affects the `this` expression.
    fn get_scope_id_from_this_affected_block(&self, ctx: &TraverseCtx<'a>) -> Option<ScopeId> {
        // `this` inside a class resolves to `this` *outside* the class in:
        // * `extends` clause
        // * Computed method key
        // * Computed property key
        // * Computed accessor property key (but `this` in this position is not legal TS)
        //
        // ```js
        // // All these `this` refer to global `this`
        // class C extends this {
        //     [this] = 123;
        //     static [this] = 123;
        //     [this]() {}
        //     static [this]() {}
        //     accessor [this] = 123;
        //     static accessor [this] = 123;
        // }
        // ```
        //
        // `this` resolves to the class / class instance (i.e. `this` defined *within* the class) in:
        // * Method body
        // * Method param
        // * Property value
        // * Static block
        //
        // ```js
        // // All these `this` refer to `this` defined within the class
        // class C {
        //     a = this;
        //     static b = this;
        //     #c = this;
        //     d() { this }
        //     static e() { this }
        //     #f() { this }
        //     g(x = this) {}
        //     accessor h = this;
        //     static accessor i = this;
        //     static { this }
        // }
        // ```
        //
        // So in this loop, we only exit when we encounter one of the above.
        let mut ancestors = ctx.ancestors();
        while let Some(ancestor) = ancestors.next() {
            match ancestor {
                // Top level
                Ancestor::ProgramBody(_)
                // Function params
                | Ancestor::FunctionParams(_)
                // Class property body
                | Ancestor::PropertyDefinitionValue(_)
                // Class accessor property body
                | Ancestor::AccessorPropertyValue(_)
                // Class static block
                | Ancestor::StaticBlockBody(_) => return None,
                // Arrow function
                Ancestor::ArrowFunctionExpressionParams(func) => {
                    return if self.is_async_only()
                        && !self.will_transform_async_function(*func.r#async(), false)
                    {
                        // Continue checking the parent to see if it's inside an async function.
                        continue;
                    } else {
                        Some(func.scope_id().get().unwrap())
                    };
                }
                Ancestor::ArrowFunctionExpressionBody(func) => {
                    return if self.is_async_only()
                        && !self.will_transform_async_function(*func.r#async(), false)
                    {
                        // Continue checking the parent to see if it's inside an async function.
                        continue;
                    } else {
                        Some(func.scope_id().get().unwrap())
                    };
                }
                // Function body (includes class method or object method)
                Ancestor::FunctionBody(func) => {
                    // If we're inside a class async method or an object async method, and an
                    // async transform will move the method body into a new generator function,
                    // `this` will point to the wrong context.
                    // To prevent this issue, we replace `this` with `_this`, treating it similarly
                    // to how we handle arrow functions. Therefore, we return the `ScopeId` of the function.
                    return if self
                        .will_transform_async_function(*func.r#async(), *func.generator())
                        && Self::is_class_method_like_ancestor(ancestors.next().unwrap())
                    {
                        Some(func.scope_id().get().unwrap())
                    } else {
                        None
                    };
                }
                _ => {}
            }
        }
        unreachable!();
    }

    fn transform_arrow_function_expression(
        arrow_function_expr: ArenaBox<'a, ArrowFunctionExpression<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let arrow_function_expr = arrow_function_expr.unbox();
        let scope_id = arrow_function_expr.scope_id();
        let flags = ctx.scoping_mut().scope_flags_mut(scope_id);
        *flags &= !ScopeFlags::Arrow;

        let body = match arrow_function_expr.body {
            ArrowFunctionBody::FunctionBody(body) => body,
            body => {
                let expression = body.into_expression();
                let span = expression.span();
                let return_statement = Statement::new_return_statement(span, Some(expression), ctx);
                FunctionBody::boxed(span, [], [return_statement], ctx)
            }
        };

        Expression::new_function_expression_with_scope_id_and_pure_and_pife(
            arrow_function_expr.span,
            FunctionType::FunctionExpression,
            None,
            false,
            arrow_function_expr.r#async,
            false,
            arrow_function_expr.type_parameters,
            None,
            arrow_function_expr.params,
            arrow_function_expr.return_type,
            Some(body),
            scope_id,
            false,
            false,
            ctx,
        )
    }

    /// Check whether the given [`Ancestor`] is a class method-like node.
    fn is_class_method_like_ancestor(ancestor: Ancestor) -> bool {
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

    /// Check whether `super` at the current position is moved into a generator function.
    ///
    /// [`Self::super_needs_transform_stack`] also covers classes and objects nested in an async
    /// function. Their field initializers, static blocks and accessors have their own `super`,
    /// and stay where they are.
    ///
    /// ```js
    /// async function f() {
    ///   class C extends D {
    ///     static prop = super.prop;
    ///   }
    ///   return { get prop() { return super.prop; } };
    /// }
    /// ```
    fn is_super_moved(&self, ctx: &TraverseCtx<'a>) -> bool {
        for ancestor in ctx.ancestors() {
            match ancestor {
                Ancestor::ArrowFunctionExpressionParams(arrow) => {
                    if self.will_transform_async_function(*arrow.r#async(), false) {
                        return true;
                    }
                }
                Ancestor::ArrowFunctionExpressionBody(arrow) => {
                    if self.will_transform_async_function(*arrow.r#async(), false) {
                        return true;
                    }
                }
                Ancestor::FunctionParams(func) => {
                    return self.will_transform_async_function(*func.r#async(), *func.generator());
                }
                Ancestor::FunctionBody(func) => {
                    return self.will_transform_async_function(*func.r#async(), *func.generator());
                }
                Ancestor::PropertyDefinitionValue(_)
                | Ancestor::AccessorPropertyValue(_)
                | Ancestor::StaticBlockBody(_)
                | Ancestor::ProgramBody(_) => return false,
                _ => {}
            }
        }
        false
    }

    /// Check whether currently in a class property initializer.
    /// e.g. `x` in `class C { prop = [foo(x)]; }`
    fn in_class_property_definition_value(ctx: &TraverseCtx<'a>) -> bool {
        for ancestor in ctx.ancestors() {
            if ancestor.is_parent_of_statement() {
                return false;
            } else if matches!(ancestor, Ancestor::PropertyDefinitionValue(_)) {
                return true;
            }
        }
        unreachable!()
    }

    /// Transforms a `MemberExpression` whose object is a `super` expression.
    ///
    /// In the [`AsyncToGenerator`](crate::es2017::AsyncToGenerator) and
    /// [`AsyncGeneratorFunctions`](crate::es2018::AsyncGeneratorFunctions) plugins,
    /// we move the body of an async method to a new generator function. This can cause
    /// `super` expressions to appear in unexpected places, leading to syntax errors.
    ///
    /// ## How it works
    ///
    /// To correctly handle `super` expressions, we need to ensure that they remain
    /// within the async method's body.
    ///
    /// This function modifies the `super` expression to call a new arrow function
    /// whose body includes the original `super` expression. The arrow function's name
    /// is generated based on the property name, such as `_superprop_getProperty`.
    ///
    /// The `super` expressions are temporarily stored in [`Self::super_methods_stack`]
    /// and eventually inserted by [`Self::insert_variable_statement_at_the_top_of_statements`].`
    ///
    /// ## Example
    ///
    /// Before:
    /// ```js
    /// super.property;
    /// super['property']
    /// ```
    ///
    /// After:
    /// ```js
    /// var _superprop_getProperty = () => super.property, _superprop_get = (_prop) => super[_prop];
    /// _superprop_getProperty();
    /// _superprop_get('property')
    /// ```
    fn transform_member_expression_for_super(
        &mut self,
        expr: &mut Expression<'a>,
        assign_value: Option<&mut Expression<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        if !*self.super_needs_transform_stack.last() {
            return None;
        }

        if !expr.as_member_expression().is_some_and(|member| member.object().is_super())
            || !self.is_super_moved(ctx)
        {
            return None;
        }

        let (callee, property) = self.get_super_method(expr, assign_value.is_some(), ctx)?;
        let mut arguments = ArenaVec::with_capacity_in(
            usize::from(assign_value.is_some()) + usize::from(property.is_some()),
            ctx,
        );
        // _prop
        if let Some(property) = property {
            arguments.push(Argument::from(property));
        }
        // _value
        if let Some(assign_value) = assign_value {
            arguments.push(Argument::from(assign_value.take_in(ctx)));
        }
        let call =
            Expression::new_call_expression(expr.span(), callee, None, arguments, false, ctx);
        Some(call)
    }

    /// Get the method which reads or writes a `super` member expression, creating it if needed.
    ///
    /// Returns a reference to the method, and the property to pass to it if it's computed.
    fn get_super_method(
        &mut self,
        expr: &mut Expression<'a>,
        is_assignment: bool,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<(Expression<'a>, Option<Expression<'a>>)> {
        let super_methods = self.super_methods_stack.last_mut();

        let mut argument = None;
        let mut property = "";
        let init = match expr.to_member_expression_mut() {
            MemberExpression::ComputedMemberExpression(computed_member) => {
                if !computed_member.object.is_super() {
                    return None;
                }

                // The property will as a parameter to pass to the new arrow function.
                // `super[property]` to `_superprop_get(property)`
                argument = Some(computed_member.expression.take_in(ctx));
                computed_member.object.take_in(ctx)
            }
            MemberExpression::StaticMemberExpression(static_member) => {
                if !static_member.object.is_super() {
                    return None;
                }

                // Used to generate the name of the arrow function.
                property = static_member.property.name.as_str();
                expr.take_in(ctx)
            }
            MemberExpression::PrivateFieldExpression(_) => {
                // Private fields can't be accessed by `super`.
                return None;
            }
        };

        let key = SuperMethodKey { is_assignment, property };
        let super_info = super_methods.entry(key).or_insert_with(|| {
            let binding_name = Self::generate_super_binding_name(is_assignment, property);
            let binding = ctx
                .generate_uid_in_current_scope(&binding_name, SymbolFlags::FunctionScopedVariable);
            SuperMethodInfo { binding, super_expr: init, is_computed: argument.is_some() }
        });

        Some((super_info.binding.create_read_expression(ctx), argument))
    }

    /// Transform a `CallExpression` whose callee is a `super` member expression.
    ///
    /// This function modifies calls to `super` methods within arrow functions
    /// to ensure the correct `this` context is maintained after transformation.
    ///
    /// ## Example
    ///
    /// Before:
    /// ```js
    /// super.method(a, b);
    /// ```
    ///
    /// After:
    /// ```js
    /// var _superprop_getMethod = () => super.method;
    /// _superprop_getMethod.call(this, a, b);
    /// ```
    #[inline]
    fn transform_call_expression_for_super(
        &mut self,
        call: &mut CallExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        if !*self.super_needs_transform_stack.last() {
            return None;
        }
        // Parentheses and type assertions don't change the receiver: `(super.method)()`.
        let callee = call.callee.get_inner_expression_mut();
        let object = self.transform_member_expression_for_super(callee, None, ctx)?;
        // Add `this` as the first argument and original arguments as the rest.
        let mut arguments = ArenaVec::with_capacity_in(call.arguments.len() + 1, ctx);
        arguments.push(Argument::new_this_expression(SPAN, ctx));
        arguments.extend(call.arguments.take_in(ctx));

        let property = IdentifierName::new(SPAN, "call", ctx);
        let callee =
            MemberExpression::new_static_member_expression(SPAN, object, property, false, ctx);
        let callee = Expression::from(callee);
        Some(Expression::new_call_expression(call.span, callee, None, arguments, false, ctx))
    }

    /// Transform a `TaggedTemplateExpression` whose tag is a `super` member expression.
    ///
    /// The template must stay a tagged template, so bind `this` instead of using `call`.
    ///
    /// ## Example
    ///
    /// Before:
    /// ```js
    /// super.method`text`;
    /// ```
    ///
    /// After:
    /// ```js
    /// var _superprop_getMethod = () => super.method;
    /// (() => {}).call.bind(_superprop_getMethod(), this)`text`;
    /// ```
    fn transform_tagged_template_for_super(
        &mut self,
        template: &mut TaggedTemplateExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if !*self.super_needs_transform_stack.last() {
            return;
        }
        let tag = template.tag.get_inner_expression_mut();
        if let Some(method) = self.transform_member_expression_for_super(tag, None, ctx) {
            let this = Expression::new_this_expression(SPAN, ctx);
            template.tag = bind_call_receiver(method, this, ctx.current_scope_id(), ctx);
        }
    }

    /// Transform an `AssignmentExpression` whose assignment target is a `super` member expression.
    ///
    /// In this function, we replace assignments to call a new arrow function whose body includes
    /// [AssignmentExpression::left], and use [AssignmentExpression::right] as arguments for the call expression.
    ///
    /// ## Example
    ///
    /// Before:
    /// ```js
    /// super.value = true;
    /// super.value += 1;
    /// super.value ??= 1;
    /// ```
    ///
    /// After:
    /// ```js
    /// var _superprop_setValue = (_value) => super.value = _value,
    ///   _superprop_getValue = () => super.value;
    /// _superprop_setValue(true);
    /// _superprop_setValue(_superprop_getValue() + 1);
    /// _superprop_getValue() ?? _superprop_setValue(1);
    /// ```
    fn transform_assignment_expression_for_super(
        &mut self,
        assignment: &mut AssignmentExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        if !*self.super_needs_transform_stack.last() {
            return None;
        }
        let target = assignment.left.as_simple_assignment_target_mut()?;
        let mut target = self.take_super_member_expression(target, ctx)?;
        let value = &mut assignment.right;
        if assignment.operator == AssignmentOperator::Assign {
            return self.transform_member_expression_for_super(&mut target, Some(value), ctx);
        }

        if let Some(operator) = assignment.operator.to_logical_operator() {
            // Logical assignments evaluate the getter before preparing the setter.
            // The getter can reassign the binding used as the computed key.
            let (mut get, mut set) = Self::duplicate_super_member_expression(target, true, ctx);
            let get = self.transform_member_expression_for_super(&mut get, None, ctx)?;
            let set = self.transform_member_expression_for_super(&mut set, Some(value), ctx)?;
            Some(Expression::new_logical_expression(assignment.span, get, operator, set, ctx))
        } else {
            let operator = assignment.operator.to_binary_operator()?;
            let (mut set, mut get) = Self::duplicate_super_member_expression(target, false, ctx);
            let get = self.transform_member_expression_for_super(&mut get, None, ctx)?;
            let mut value =
                Expression::new_binary_expression(SPAN, get, operator, value.take_in(ctx), ctx);
            self.transform_member_expression_for_super(&mut set, Some(&mut value), ctx)
        }
    }

    /// Transform an `UpdateExpression` whose argument is a `super` member expression.
    ///
    /// ## Example
    ///
    /// Before:
    /// ```js
    /// ++super.value;
    /// super.value--;
    /// ```
    ///
    /// After:
    /// ```js
    /// var _superprop_setValue = (_value) => super.value = _value,
    ///   _superprop_getValue = () => super.value;
    /// _superprop_setValue((_super$value = _superprop_getValue(), ++_super$value));
    /// _superprop_setValue((
    ///   _super$value2 = _superprop_getValue(),
    ///   _super$value3 = _super$value2--,
    ///   _super$value2
    /// )), _super$value3;
    /// ```
    fn transform_update_expression_for_super(
        &mut self,
        update: &mut UpdateExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        if !*self.super_needs_transform_stack.last() {
            return None;
        }
        let target = self.take_super_member_expression(&mut update.argument, ctx)?;
        let temp_var_name = get_var_name_from_node(&target);
        let (mut set, mut get) = Self::duplicate_super_member_expression(target, false, ctx);

        // `_super$value = _superprop_getValue()`
        let get = self.transform_member_expression_for_super(&mut get, None, ctx)?;
        let temp_binding = VarDeclarationsStore::create_uid_var(&temp_var_name, ctx);
        let assignment = create_assignment(&temp_binding, get, SPAN, ctx);

        // `++_super$value` or `_super$value++`
        let updated = Expression::new_update_expression(
            SPAN,
            update.operator,
            update.prefix,
            temp_binding.create_read_write_simple_target(ctx),
            ctx,
        );

        if update.prefix {
            let mut value = Expression::new_sequence_expression(SPAN, [assignment, updated], ctx);
            return self.transform_member_expression_for_super(&mut set, Some(&mut value), ctx);
        }

        // The value before the update is the result of the whole expression.
        let result_binding = VarDeclarationsStore::create_uid_var(&temp_var_name, ctx);
        let result_assignment = create_assignment(&result_binding, updated, SPAN, ctx);
        let mut value = Expression::new_sequence_expression(
            SPAN,
            [assignment, result_assignment, temp_binding.create_read_expression(ctx)],
            ctx,
        );
        let set = self.transform_member_expression_for_super(&mut set, Some(&mut value), ctx)?;
        Some(Expression::new_sequence_expression(
            update.span,
            [set, result_binding.create_read_expression(ctx)],
            ctx,
        ))
    }

    /// Replace a `super` member expression with a property whose setter calls the super method.
    fn transform_assignment_target_for_super(
        &mut self,
        target: &mut AssignmentTarget<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let span = target.span();
        let mut member = Expression::from(target.take_in(ctx).into_member_expression());
        let Some((setter, property)) = self.get_super_method(&mut member, true, ctx) else {
            return;
        };

        // `_toSetter(_superprop_setProp)` or `_toSetter(_superprop_set, [prop])`
        let mut arguments = ArenaVec::with_capacity_in(1 + usize::from(property.is_some()), ctx);
        arguments.push(Argument::from(setter));
        if let Some(property) = property {
            let property = ArrayExpressionElement::from(property);
            arguments.push(Argument::from(Expression::new_array_expression(SPAN, [property], ctx)));
        }
        let object = helper_call_expr(Helper::ToSetter, arguments, ctx);

        let property = IdentifierName::new(SPAN, "_", ctx);
        *target = AssignmentTarget::from(MemberExpression::new_static_member_expression(
            span, object, property, false, ctx,
        ));
    }

    /// Take a `super` member expression out of an assignment target, if it needs to be transformed.
    ///
    /// The target may still have type assertions: `super.prop! += value`.
    fn take_super_member_expression(
        &self,
        target: &mut SimpleAssignmentTarget<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        let member = match target.get_expression() {
            Some(expr) => expr.get_inner_expression().as_member_expression(),
            None => target.as_member_expression(),
        };
        if !member.is_some_and(|member| member.object().is_super()) || !self.is_super_moved(ctx) {
            return None;
        }

        Some(match target.get_expression_mut() {
            Some(expr) => expr.get_inner_expression_mut().take_in(ctx),
            None => Expression::from(target.take_in(ctx).into_member_expression()),
        })
    }

    /// Duplicate a `super` member expression, so it can be both read and written.
    ///
    /// * `super.prop` -> `super.prop`, `super.prop`
    /// * `super[prop()]` -> `super[_prop = prop()]`, `super[_prop]`
    ///
    /// The first must be evaluated first.
    fn duplicate_super_member_expression(
        member: Expression<'a>,
        mutated_symbol_needs_temp_var: bool,
        ctx: &mut TraverseCtx<'a>,
    ) -> (Expression<'a>, Expression<'a>) {
        let Expression::ComputedMemberExpression(mut member) = member else {
            // The only parts are `super` and the property name.
            let duplicate = member.clone_in(ctx.allocator());
            return (member, duplicate);
        };

        let property = member.expression.get_inner_expression_mut().take_in(ctx);
        let (property1, property2) =
            duplicate_expression(property, mutated_symbol_needs_temp_var, ctx);
        member.expression = property1;
        let duplicate = Expression::new_computed_member_expression(
            member.span,
            Expression::new_super(SPAN, ctx),
            property2,
            false,
            ctx,
        );
        (Expression::ComputedMemberExpression(member), duplicate)
    }

    /// Adjust the scope of the binding.
    ///
    /// Since scope can be moved or deleted, we need to ensure the scope of the binding
    /// same as the target scope, if it's mismatch, we need to move the binding to the target scope.
    fn adjust_binding_scope(
        target_scope_id: ScopeId,
        binding: &BoundIdentifier<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let original_scope_id = ctx.scoping().symbol_scope_id(binding.symbol_id);
        if target_scope_id != original_scope_id {
            ctx.scoping_mut().move_binding_by_symbol_id(
                original_scope_id,
                target_scope_id,
                binding.symbol_id,
            );
        }
    }

    /// Generate a variable declarator for the super method by the given [`SuperMethodInfo`].
    fn generate_super_method(
        target_scope_id: ScopeId,
        super_method: SuperMethodInfo<'a>,
        is_assignment: bool,
        ctx: &mut TraverseCtx<'a>,
    ) -> VariableDeclarator<'a> {
        let SuperMethodInfo { binding, super_expr: mut init, is_computed } = super_method;

        Self::adjust_binding_scope(target_scope_id, &binding, ctx);
        let scope_id =
            ctx.create_child_scope(target_scope_id, ScopeFlags::Arrow | ScopeFlags::Function);

        let mut items =
            ArenaVec::with_capacity_in(usize::from(is_computed) + usize::from(is_assignment), ctx);

        // Create a parameter for the prop if it's a computed member expression.
        if is_computed {
            // TODO(improve-on-babel): No need for UID here. Just `prop` would be fine as there's nothing
            // in `prop => super[prop]` or `(prop, value) => super[prop] = value` which can clash.
            let param_binding =
                ctx.generate_uid("prop", scope_id, SymbolFlags::FunctionScopedVariable);
            let param =
                FormalParameter::new_plain(SPAN, param_binding.create_binding_pattern(ctx), ctx);
            items.push(param);

            // `super` -> `super[prop]`
            init = Expression::new_computed_member_expression(
                SPAN,
                init,
                param_binding.create_read_expression(ctx),
                false,
                ctx,
            );
        }

        // Create a parameter for the value if it's an assignment.
        if is_assignment {
            // TODO(improve-on-babel): No need for UID here. Just `value` would be fine as there's nothing
            // in `value => super.prop = value` or `(prop, value) => super[prop] = value` which can clash.
            let param_binding =
                ctx.generate_uid("value", scope_id, SymbolFlags::FunctionScopedVariable);
            let param =
                FormalParameter::new_plain(SPAN, param_binding.create_binding_pattern(ctx), ctx);
            items.push(param);

            // `super[prop]` -> `super[prop] = value`
            let left = SimpleAssignmentTarget::from(init.into_member_expression());
            let left = AssignmentTarget::from(left);
            let right = param_binding.create_read_expression(ctx);
            init = Expression::new_assignment_expression(
                SPAN,
                AssignmentOperator::Assign,
                left,
                right,
                ctx,
            );
        }

        let params = FormalParameters::boxed(
            SPAN,
            FormalParameterKind::ArrowFormalParameters,
            items,
            None,
            ctx,
        );
        let init = Expression::new_arrow_function_expression_with_scope_id_and_pure_and_pife(
            SPAN,
            false,
            None,
            params,
            None,
            ArrowFunctionBody::from(init),
            scope_id,
            false,
            false,
            ctx,
        );
        VariableDeclarator::new(
            SPAN,
            binding.create_binding_pattern(ctx),
            None,
            Some(init),
            false,
            ctx,
        )
    }

    /// Generate a binding name for the super method, like `superprop_getXXX`.
    fn generate_super_binding_name(is_assignment: bool, property: &str) -> CompactString {
        let mut name = if is_assignment {
            CompactString::const_new("superprop_set")
        } else {
            CompactString::const_new("superprop_get")
        };

        let Some(&first_byte) = property.as_bytes().first() else {
            return name;
        };

        // Capitalize the first letter of the property name.
        // Fast path for ASCII (very common case).
        // TODO(improve-on-babel): We could just use format `superprop_get_prop` and avoid capitalizing.
        if first_byte.is_ascii() {
            // We know `IdentifierName`s begin with `a-z`, `A-Z`, `_` or `$` if ASCII,
            // so can use a slightly cheaper conversion than `u8::to_ascii_uppercase`.
            // Adapted from `u8::to_ascii_uppercase`'s implementation.
            // https://godbolt.org/z/5Txa6Pv9z
            #[inline]
            fn ascii_ident_first_char_uppercase(b: u8) -> u8 {
                const ASCII_CASE_MASK: u8 = 0b0010_0000;
                let is_lower_case = b >= b'a';
                b ^ (u8::from(is_lower_case) * ASCII_CASE_MASK)
            }

            name.push(ascii_ident_first_char_uppercase(first_byte) as char);
            if property.len() > 1 {
                name.push_str(&property[1..]);
            }
        } else {
            #[cold]
            #[inline(never)]
            fn push_unicode(property: &str, name: &mut CompactString) {
                let mut chars = property.chars();
                let first_char = chars.next().unwrap();
                name.extend(first_char.to_uppercase());
                name.push_str(chars.as_str());
            }
            push_unicode(property, &mut name);
        }

        name
    }

    /// Rename the `arguments` symbol to a new name.
    fn rename_arguments_symbol(symbol_id: SymbolId, name: Ident<'a>, ctx: &mut TraverseCtx<'a>) {
        let scope_id = ctx.scoping().symbol_scope_id(symbol_id);
        ctx.scoping_mut().rename_symbol(symbol_id, scope_id, name);
    }

    /// Transform the identifier reference for `arguments` if it's affected after transformation.
    ///
    /// See [`Self::transform_member_expression_for_super`] for the reason.
    fn transform_identifier_reference_for_arguments(
        &mut self,
        ident: &mut IdentifierReference<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if &ident.name != "arguments" {
            return;
        }

        let reference_id = ident.reference_id();
        let symbol_id = ctx.scoping().get_reference(reference_id).symbol_id();

        let binding = self.arguments_var_stack.last_or_init(|| {
            if let Some(symbol_id) = symbol_id {
                let arguments_name = ctx.generate_uid_name("arguments");
                Self::rename_arguments_symbol(symbol_id, arguments_name, ctx);
                // Record the symbol ID as a renamed `arguments` variable.
                self.renamed_arguments_symbol_ids.insert(symbol_id);
                BoundIdentifier::new(arguments_name, symbol_id)
            } else {
                // We cannot determine the final scope ID of the `arguments` variable insertion,
                // because the `arguments` variable will be inserted to a new scope which haven't been created yet,
                // so we temporary use root scope id as the fake target scope ID.
                let target_scope_id = ctx.scoping().root_scope_id();
                ctx.generate_uid("arguments", target_scope_id, SymbolFlags::FunctionScopedVariable)
            }
        });

        // If no symbol ID, it means there is no variable named `arguments` in the scope.
        // The following code is just to sync semantics.
        if symbol_id.is_none() {
            ctx.rebind_reference(reference_id, ident.name, binding.symbol_id);
        }

        ident.name = binding.name;
    }

    /// Transform the binding identifier for `arguments` if it's affected after transformation.
    ///
    /// The main work is to rename the `arguments` binding identifier to a new name.
    fn transform_binding_identifier_for_arguments(
        &mut self,
        ident: &mut BindingIdentifier<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        // `arguments` is not allowed to be defined in strict mode.
        // Check if strict mode first to avoid the more expensive string comparison check if possible.
        if ctx.current_scope_flags().is_strict_mode() || &ident.name != "arguments" {
            return;
        }

        self.arguments_var_stack.last_or_init(|| {
            let arguments_name = ctx.generate_uid_name("arguments");
            ident.name = arguments_name;
            let symbol_id = ident.symbol_id();
            Self::rename_arguments_symbol(symbol_id, arguments_name, ctx);
            // Record the symbol ID as a renamed `arguments` variable.
            self.renamed_arguments_symbol_ids.insert(symbol_id);
            BoundIdentifier::new(arguments_name, symbol_id)
        });
    }

    /// Create a variable declarator looks like `_arguments = arguments;`.
    fn create_arguments_var_declarator(
        &self,
        target_scope_id: ScopeId,
        arguments_var: Option<BoundIdentifier<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<VariableDeclarator<'a>> {
        let arguments_var = arguments_var?;

        // Just a renamed `arguments` variable, we don't need to create a new variable declaration.
        if self.renamed_arguments_symbol_ids.contains(&arguments_var.symbol_id) {
            return None;
        }

        Self::adjust_binding_scope(target_scope_id, &arguments_var, ctx);

        let mut init =
            ctx.create_unbound_ident_expr(SPAN, static_ident!("arguments"), ReferenceFlags::Read);

        // Top level may not have `arguments`, so we need to check it.
        // `typeof arguments === "undefined" ? void 0 : arguments;`
        if ctx.scoping().root_scope_id() == target_scope_id {
            let argument = ctx.create_unbound_ident_expr(
                SPAN,
                static_ident!("arguments"),
                ReferenceFlags::Read,
            );
            let typeof_arguments =
                Expression::new_unary_expression(SPAN, UnaryOperator::Typeof, argument, ctx);
            let undefined_literal = Expression::new_string_literal(SPAN, "undefined", None, ctx);
            let test = Expression::new_binary_expression(
                SPAN,
                typeof_arguments,
                BinaryOperator::StrictEquality,
                undefined_literal,
                ctx,
            );
            init = Expression::new_conditional_expression(
                SPAN,
                test,
                Expression::new_void_0(SPAN, ctx),
                init,
                ctx,
            );
        }

        Some(VariableDeclarator::new(
            SPAN,
            arguments_var.create_binding_pattern(ctx),
            None,
            Some(init),
            false,
            ctx,
        ))
    }

    /// Insert variable statement at the top of the statements.
    fn insert_variable_statement_at_the_top_of_statements(
        &self,
        target_scope_id: ScopeId,
        statements: &mut ArenaVec<'a, Statement<'a>>,
        this_var: Option<BoundIdentifier<'a>>,
        arguments_var: Option<BoundIdentifier<'a>>,
        super_methods: Option<FxIndexMap<SuperMethodKey, SuperMethodInfo<'a>>>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        // `_arguments = arguments;`
        let arguments = self.create_arguments_var_declarator(target_scope_id, arguments_var, ctx);

        let super_method_count = super_methods.as_ref().map_or(0, FxIndexMap::len);
        let declarations_count =
            usize::from(arguments.is_some()) + super_method_count + usize::from(this_var.is_some());

        // Exit if no declarations to be inserted
        if declarations_count == 0 {
            return;
        }

        let mut declarations = ArenaVec::with_capacity_in(declarations_count, ctx);

        if let Some(arguments) = arguments {
            declarations.push(arguments);
        }

        // `_superprop_getSomething = () => super.something;`
        // `_superprop_setSomething = _value => super.something = _value;`
        // `_superprop_set = (_prop, _value) => super[_prop] = _value;`
        if let Some(super_methods) = super_methods {
            declarations.extend(super_methods.into_iter().map(|(key, super_method)| {
                Self::generate_super_method(target_scope_id, super_method, key.is_assignment, ctx)
            }));
        }

        // `_this = this;`
        if let Some(this_var) = this_var {
            let is_constructor = ctx.scoping().scope_flags(target_scope_id).is_constructor();
            let init = if is_constructor && *self.constructor_super_stack.last() {
                // `super()` is called in the constructor body, so we need to insert `_this = this;`
                // after `super()` call. Because `this` is not available before `super()` call.
                ConstructorBodyThisAfterSuperInserter::new(&this_var, ctx)
                    .visit_statements(statements);
                None
            } else {
                Some(Expression::new_this_expression(SPAN, ctx))
            };
            Self::adjust_binding_scope(target_scope_id, &this_var, ctx);
            let variable_declarator = VariableDeclarator::new(
                SPAN,
                this_var.create_binding_pattern(ctx),
                None,
                init,
                false,
                ctx,
            );
            declarations.push(variable_declarator);
        }

        debug_assert_eq!(declarations_count, declarations.len());

        let stmt = VariableDeclaration::boxed(
            SPAN,
            VariableDeclarationKind::Var,
            declarations,
            false,
            ctx,
        );

        let stmt = Statement::VariableDeclaration(stmt);

        statements.insert(0, stmt);
    }
}

/// Visitor for inserting `this` after `super` in constructor body.
struct ConstructorBodyThisAfterSuperInserter<'a, 'v> {
    this_var_binding: &'v BoundIdentifier<'a>,
    ctx: &'v mut TraverseCtx<'a>,
}

impl<'a, 'v> ConstructorBodyThisAfterSuperInserter<'a, 'v> {
    fn new(this_var_binding: &'v BoundIdentifier<'a>, ctx: &'v mut TraverseCtx<'a>) -> Self {
        Self { this_var_binding, ctx }
    }
}

impl<'a> VisitJsMut<'a> for ConstructorBodyThisAfterSuperInserter<'a, '_> {
    fn visit_class(&mut self, class: &mut Class<'a>) {
        // Only need to transform `super()` in:
        //
        // 1. Class decorators
        // 2. Class `extends` clause
        // 3. Class property decorators and computed key
        // 4. Class method decorators and computed key
        // 5. Class accessor decorators and computed key
        //
        // Because the `super()` points to the parent class, not the current class.

        // `@(super()) class Inner {}`
        //    ^^^^^^^
        self.visit_decorators(&mut class.decorators);

        // `class Inner extends super() {}`
        //                      ^^^^^^^
        if let Some(heritage) = &mut class.heritage {
            self.visit_expression(&mut heritage.expression);
        }

        for element in &mut class.body.body {
            match element {
                // `class Inner { @(super()) [super()]() {} }`
                //                  ^^^^^^^   ^^^^^^^
                ClassElement::MethodDefinition(method) if method.key.is_computed() => {
                    self.visit_decorators(&mut method.decorators);
                    self.visit_property_key(&mut method.key);
                }
                // `class Inner { @(super()) [super()] = 123; }`
                //                  ^^^^^^^   ^^^^^^^
                ClassElement::PropertyDefinition(prop) if prop.key.is_computed() => {
                    self.visit_decorators(&mut prop.decorators);
                    self.visit_property_key(&mut prop.key);
                }
                // `class Inner { @(super()) accessor [super()] = 123; }`
                //                  ^^^^^^^            ^^^^^^^
                ClassElement::AccessorProperty(prop) if prop.key.is_computed() => {
                    self.visit_decorators(&mut prop.decorators);
                    self.visit_property_key(&mut prop.key);
                }
                _ => {}
            }
        }
    }

    #[inline] // `#[inline]` because is a no-op
    fn visit_function(&mut self, _func: &mut Function<'a>, _flags: ScopeFlags) {
        // `super()` can't appear in a nested function
    }

    /// `super();` -> `super(); _this = this;`
    fn visit_statements(&mut self, statements: &mut ArenaVec<'a, Statement<'a>>) {
        for (index, stmt) in statements.iter_mut().enumerate() {
            if let Statement::ExpressionStatement(expr_stmt) = stmt
                && let Expression::CallExpression(call_expr) = &mut expr_stmt.expression
                && matches!(&call_expr.callee, Expression::Super(_))
            {
                // Visit arguments in `super(x, y, z)` call.
                // Required to handle edge case `super(super(), f = () => this)`.
                self.visit_arguments(&mut call_expr.arguments);

                // Insert `_this = this;` after `super();`
                let assignment = self.create_assignment_to_this_temp_var();
                let assignment = Statement::new_expression_statement(SPAN, assignment, self.ctx);
                statements.insert(index + 1, assignment);

                // `super();` found as top-level statement in this block of statements.
                // No need to continue visiting later statements, because `_this` is definitely
                // assigned to at this point - no need to assign to it again.
                // This means we don't visit the whole constructor in the common case where
                // `super();` appears as a top-level statement early in class constructor
                // `constructor() { super(); blah; blah; blah; }`.
                break;
            }

            self.visit_statement(stmt);
        }
    }

    /// `const A = super()` -> `const A = (super(), _this = this);`
    // `#[inline]` to avoid a function call for all `Expressions` which are not `super()` (vast majority)
    #[inline]
    fn visit_expression(&mut self, expr: &mut Expression<'a>) {
        if expr.is_super_call_expression() {
            self.transform_super_call_expression(expr);
        } else {
            walk_expression(self, expr);
        }
    }
}

impl<'a> ConstructorBodyThisAfterSuperInserter<'a, '_> {
    /// `super()` -> `(super(), _this = this)`
    fn transform_super_call_expression(&mut self, expr: &mut Expression<'a>) {
        let assignment = self.create_assignment_to_this_temp_var();
        let span = expr.span();
        expr.replace_with(|expr| {
            Expression::new_sequence_expression(span, [expr, assignment], self.ctx)
        });
    }

    /// `_this = this`
    fn create_assignment_to_this_temp_var(&mut self) -> Expression<'a> {
        Expression::new_assignment_expression(
            SPAN,
            AssignmentOperator::Assign,
            self.this_var_binding.create_write_target(self.ctx),
            Expression::new_this_expression(SPAN, self.ctx),
            self.ctx,
        )
    }
}
