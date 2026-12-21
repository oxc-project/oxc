//! ES2020: Optional Chaining
//!
//! This plugin transforms [`ChainExpression`] into a series of `null` and `void 0` checks,
//! resulting in a conditional expression.
//!
//! > This plugin is included in `preset-env`, in ES2020.
//!
//! ## Example
//!
//! Input:
//! ```js
//! const foo = {};
//! // Read
//! foo?.bar?.bar;
//! // Call
//! foo?.bar?.baz?.();
//! // Delete
//! delete foo?.bar?.baz;
//! ```
//!
//! Output:
//! ```js
//! var _foo$bar, _foo$bar2, _foo$bar2$baz, _foo$bar3;
//! const foo = {};
//! // Read
//! foo === null || foo === void 0 || (_foo$bar = foo.bar) === null ||
//!   _foo$bar === void 0 ? void 0 : _foo$bar.bar;
//! // Call
//! foo === null || foo === void 0 || (_foo$bar2 = foo.bar) === null ||
//!   _foo$bar2 === void 0 || (_foo$bar2$baz = _foo$bar2.baz) === null ||
//!   _foo$bar2$baz === void 0 ? void 0 : _foo$bar2$baz.call(_foo$bar2);
//! // Delete
//! foo === null || foo === void 0 || (_foo$bar3 = foo.bar) === null ||
//!   _foo$bar3 === void 0 ? true : delete _foo$bar3.baz;
//! ```
//!
//! ## Implementation
//!
//! Due to the different architecture, we found it hard to port the implementation from Babel directly;
//! however, our implementation is written based on Babel’s transformed output.
//!
//! Nevertheless, our outputs still have some differences from Babel’s output.
//!
//! ## References
//!
//! * Babel docs: <https://babeljs.io/docs/en/babel-plugin-proposal-optional-chaining>
//! * Babel implementation: <https://github.com/babel/babel/tree/v7.26.2/packages/babel-plugin-transform-optional-chaining>
//! * Optional chaining TC39 proposal: <https://github.com/tc39/proposal-optional-chaining>

use std::mem;

use oxc_allocator::{ReplaceWith, TakeIn};
use oxc_ast::ast::*;
use oxc_ast_visit::{Visit, walk};
use oxc_semantic::{ScopeFlags, ScopeId};
use oxc_span::{GetSpan, SPAN, Span};
use oxc_traverse::{Ancestor, BoundIdentifier, MaybeBoundIdentifier, Traverse};

use crate::{
    common::var_declarations::VarDeclarationsStore, context::TraverseCtx, state::TransformState,
    utils::ast_builder::wrap_expression_in_arrow_function_iife,
};

#[derive(Debug)]
enum CallContext<'a> {
    /// `new.target?.()`
    None,
    /// `super.method?.()`
    This,
    /// All other cases
    Binding(MaybeBoundIdentifier<'a>),
}

pub struct OptionalChaining<'a> {
    // states
    callee_iife_scope_id: Option<ScopeId>,
    temp_binding: Option<BoundIdentifier<'a>>,
    /// .call(context)
    ///       ^^^^^^^
    call_context: CallContext<'a>,
}

impl OptionalChaining<'_> {
    pub fn new() -> Self {
        Self { callee_iife_scope_id: None, temp_binding: None, call_context: CallContext::None }
    }
}

impl<'a> Traverse<'a, TransformState<'a>> for OptionalChaining<'a> {
    // `#[inline]` because this is a hot path
    #[inline]
    fn enter_expression(&mut self, expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        match expr {
            Expression::ChainExpression(_) => self.transform_chain_expression(expr, ctx),
            Expression::UnaryExpression(unary_expr)
                if unary_expr.operator == UnaryOperator::Delete
                    && matches!(unary_expr.argument, Expression::ChainExpression(_)) =>
            {
                self.transform_update_expression(expr, ctx);
            }
            _ => {}
        }
    }
}

impl<'a> OptionalChaining<'a> {
    fn needs_parameter_scope(expr: &Expression<'a>, ctx: &TraverseCtx<'a>) -> bool {
        for ancestor in ctx.ancestors() {
            match ancestor {
                Ancestor::FormalParametersItems(_) | Ancestor::FormalParametersRest(_) => {
                    let flags = ctx.scoping().scope_flags(ctx.current_scope_id());
                    if flags.is_strict_mode() || !flags.contains_direct_eval() {
                        return true;
                    }

                    // A wrapper would hide bindings introduced by sloppy direct eval from
                    // later parameters and the function body. Only check the expression we move.
                    let mut finder = DirectEvalFinder { found: false };
                    finder.visit_expression(expr);
                    return !finder.found;
                }
                Ancestor::FunctionBody(_)
                | Ancestor::ArrowFunctionExpressionBody(_)
                | Ancestor::BlockStatementBody(_)
                | Ancestor::StaticBlockBody(_)
                | Ancestor::ProgramBody(_) => return false,
                _ => {}
            }
        }
        false
    }

    /// Lower a single optional chain on behalf of another transform.
    ///
    /// Unlike the traversal hooks, this lowers `chain` regardless of the target, and it must not
    /// be called inside function parameters, where temporaries would be declared in the
    /// function body. Decorator lowering uses it to capture a decorator's receiver after the
    /// chain's checks have succeeded; a decorated class in a parameter initializer is wrapped in
    /// its own function first.
    pub fn lower_chain_expression(chain: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        debug_assert!(matches!(chain, Expression::ChainExpression(_)));
        debug_assert!(
            !ctx.ancestors()
                .take_while(|ancestor| !matches!(
                    ancestor,
                    Ancestor::FunctionBodyStatements(_) | Ancestor::ArrowFunctionExpressionBody(_)
                ))
                .any(|ancestor| matches!(ancestor, Ancestor::FormalParametersItems(_))),
            "optional chain lowered inside function parameters"
        );
        *chain = Self::new().transform_chain_expression_impl(false, chain, ctx);
    }

    fn set_temp_binding(&mut self, binding: BoundIdentifier<'a>) {
        self.temp_binding.replace(binding);
    }

    fn set_binding_context(&mut self, binding: MaybeBoundIdentifier<'a>) {
        self.call_context = CallContext::Binding(binding);
    }

    fn set_this_context(&mut self) {
        self.call_context = CallContext::This;
    }

    /// Get the call context from [`Self::call_context`]
    fn get_call_context(&self, ctx: &mut TraverseCtx<'a>) -> Argument<'a> {
        debug_assert!(!matches!(self.call_context, CallContext::None));
        Argument::from(if let CallContext::Binding(binding) = &self.call_context {
            binding.create_read_expression(ctx)
        } else {
            Expression::new_this_expression(SPAN, ctx)
        })
    }

    /// Given an IdentifierReference which is [`CallExpression::callee`] to compare with the collected context
    fn should_specify_context(
        &self,
        ident: &IdentifierReference<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> bool {
        match &self.call_context {
            CallContext::None => false,
            CallContext::This => true,
            CallContext::Binding(binding) => {
                binding.name != ident.name
                    || binding.symbol_id.is_some_and(|symbol_id| {
                        ctx.scoping()
                            .get_reference(ident.reference_id())
                            .symbol_id()
                            .is_some_and(|id| id != symbol_id)
                    })
            }
        }
    }

    /// Check if we should create a temp variable for the identifier.
    ///
    /// Except for `eval`, we should create a temp variable for all global references.
    ///
    /// If no temp variable required, returns `MaybeBoundIdentifier` for existing variable/global.
    /// If temp variable is required, returns `None`.
    #[expect(clippy::unused_self)]
    fn get_existing_binding_for_identifier(
        &self,
        ident: &IdentifierReference<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Option<MaybeBoundIdentifier<'a>> {
        let binding = MaybeBoundIdentifier::from_identifier_reference(ident, ctx);
        if ctx.state.assumptions.pure_getters
            || binding.to_bound_identifier().is_some()
            || ident.name == "eval"
        {
            Some(binding)
        } else {
            None
        }
    }

    /// Return `left === null`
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

    /// Return `left === void 0`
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

    /// Return `left1 === null || left2 === void 0`
    fn wrap_optional_check(
        &self,
        left1: Expression<'a>,
        left2: Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Expression<'a> {
        let null_check = self.wrap_null_check(left1, ctx);
        let void0_check = Self::wrap_void0_check(left2, ctx);
        Self::create_logical_expression(null_check, void0_check, ctx)
    }

    /// Return `left || right`
    fn create_logical_expression(
        left: Expression<'a>,
        right: Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Expression<'a> {
        Expression::new_logical_expression(SPAN, left, LogicalOperator::Or, right, ctx)
    }

    /// Return `left ? void 0 : alternative`
    ///
    /// The [`ConditionalExpression::consequent`] depends on whether
    /// `is_delete` is true or false.
    fn create_conditional_expression(
        is_delete: bool,
        test: Expression<'a>,
        alternate: Expression<'a>,
        span: Span,
        ctx: &TraverseCtx<'a>,
    ) -> Expression<'a> {
        let consequent = if is_delete {
            Expression::new_boolean_literal(SPAN, true, ctx)
        } else {
            Expression::new_void_0(SPAN, ctx)
        };
        Expression::new_conditional_expression(span, test, consequent, alternate, ctx)
    }

    /// Convert chain expression to expression
    ///
    /// - [ChainElement::CallExpression] -> [Expression::CallExpression]
    /// - [ChainElement::StaticMemberExpression] -> [Expression::StaticMemberExpression]
    /// - [ChainElement::ComputedMemberExpression] -> [Expression::ComputedMemberExpression]
    /// - [ChainElement::PrivateFieldExpression] -> [Expression::PrivateFieldExpression]
    /// - [ChainElement::TSNonNullExpression] -> [TSNonNullExpression::expression]
    ///
    /// `#[inline]` so that compiler sees that `expr` is an [`Expression::ChainExpression`].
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

    /// Return `left = right`
    fn create_assignment_expression(
        left: AssignmentTarget<'a>,
        right: Expression<'a>,
        ctx: &TraverseCtx<'a>,
    ) -> Expression<'a> {
        Expression::new_assignment_expression(SPAN, AssignmentOperator::Assign, left, right, ctx)
    }

    /// Transform chain expression
    fn transform_chain_expression(&mut self, expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        *expr = if Self::needs_parameter_scope(expr, ctx) {
            // To insert the temp binding in the correct scope, we wrap the expression with
            // an arrow function. During the chain expression transformation, the temp binding
            // will be inserted into the arrow function's body.
            let is_callee = Self::is_chain_callee(ctx);
            let wrapped = wrap_expression_in_arrow_function_iife(expr.take_in(ctx), ctx);
            if is_callee {
                let Expression::CallExpression(call) = &wrapped else { unreachable!() };
                let Expression::ArrowFunctionExpression(arrow) = &call.callee else {
                    unreachable!()
                };
                self.callee_iife_scope_id = arrow.scope_id.get();
            }
            wrapped
        } else {
            self.transform_chain_expression_impl(false, expr, ctx)
        }
    }

    /// Transform update expression
    fn transform_update_expression(
        &mut self,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        *expr = if Self::needs_parameter_scope(expr, ctx) {
            // Same as the above `transform_chain_expression` explanation
            wrap_expression_in_arrow_function_iife(expr.take_in(ctx), ctx)
        } else {
            // Unfortunately no way to get compiler to see that this branch is provably unreachable.
            // We don't want to inline this function, to keep `enter_expression` as small as possible.
            let Expression::UnaryExpression(unary_expr) = expr else { unreachable!() };
            self.transform_chain_expression_impl(true, &mut unary_expr.argument, ctx)
        }
    }

    /// Transform chain expression to conditional expression which contains a lot of checks
    ///
    /// This is the root transform function for chain expressions. It calls
    /// [`Self::transform_chain_element_recursion`] to transform the chain expression elements,
    /// and then joins the transformed elements with the conditional expression.
    fn transform_chain_expression_impl(
        &mut self,
        is_delete: bool,
        chain_expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let is_callee = if self.callee_iife_scope_id == Some(ctx.current_scope_id()) {
            self.callee_iife_scope_id = None;
            true
        } else {
            Self::is_chain_callee(ctx)
        };
        let span = chain_expr.span();
        let mut chain_expr = Self::convert_chain_expression_to_expression(chain_expr, ctx);
        //      ^^^^^^^^^^ After the recursive transformation, the chain_expr will be transformed into
        //                 a pure non-optional expression and it's the last part of the chain expression.

        let left = self
            .transform_chain_element_recursion(false, &mut chain_expr, ctx)
            .unwrap_or_else(|| {
                unreachable!(
                    "Given chain expression certainly contains at least one optional expression,
                 so it must return a transformed expression"
                )
            });

        // If the chain expression is an argument of a UnaryExpression and its operator is `delete`,
        // we need to wrap the last part with a `delete` unary expression
        // `delete foo?.bar` -> `... || delete _Foo.bar;`
        //                              ^^^^^^ ^^^^^^^^ Here we will wrap the right part with a `delete` unary expression
        if is_delete {
            chain_expr =
                Expression::new_unary_expression(SPAN, UnaryOperator::Delete, chain_expr, ctx);
        }

        if is_callee {
            chain_expr = match chain_expr {
                expr @ match_member_expression!(Expression) => {
                    Self::transform_member_to_bind_context(expr.into_member_expression(), ctx)
                }
                expr => expr,
            };
        }
        // Clear states
        self.temp_binding = None;
        self.call_context = CallContext::None;

        Self::create_conditional_expression(is_delete, left, chain_expr, span, ctx)
    }

    fn is_chain_callee(ctx: &TraverseCtx<'a>) -> bool {
        matches!(
            ctx.ancestors().find(|ancestor| !ancestor.is_parenthesized_expression()),
            Some(Ancestor::CallExpressionCallee(_))
        )
    }

    /// Bind the intrinsic call so non-callable values are checked after their arguments.
    fn transform_member_to_bind_context(
        mut member: MemberExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        let object = member.object_mut().get_inner_expression_mut();
        let receiver = if matches!(object, Expression::Super(_) | Expression::ThisExpression(_)) {
            Expression::new_this_expression(SPAN, ctx)
        } else {
            let binding = VarDeclarationsStore::create_uid_var_based_on_node(object, ctx);
            let target = binding.create_write_target(ctx);
            object.replace_with(|object| Self::create_assignment_expression(target, object, ctx));
            binding.create_read_expression(ctx)
        };

        let scope_id = ctx.create_child_scope_of_current(ScopeFlags::Arrow | ScopeFlags::Function);
        let params = FormalParameters::boxed(
            SPAN,
            FormalParameterKind::ArrowFormalParameters,
            [],
            None,
            ctx,
        );
        let body = FunctionBody::boxed(SPAN, [], [], ctx);
        let function = Expression::new_arrow_function_expression_with_scope_id_and_pure_and_pife(
            SPAN,
            false,
            None,
            params,
            None,
            ArrowFunctionBody::FunctionBody(body),
            scope_id,
            false,
            false,
            ctx,
        );
        let intrinsic_call = Expression::new_static_member_expression(
            SPAN,
            function,
            IdentifierName::new(SPAN, "call", ctx),
            false,
            ctx,
        );
        let bind = Expression::new_static_member_expression(
            SPAN,
            intrinsic_call,
            IdentifierName::new(SPAN, "bind", ctx),
            false,
            ctx,
        );
        let arguments = [Argument::from(Expression::from(member)), Argument::from(receiver)];
        Expression::new_call_expression(SPAN, bind, None, arguments, false, ctx)
    }

    /// Recursively transform chain expression elements
    ///
    /// ## Depth-first transformation
    ///
    /// Start from the given [`Expression`] which is converted from [`ChainExpression::expression`]
    /// by [`Self::convert_chain_expression_to_expression`], and dive into the deepest
    /// expression, until it reaches the end of the chain expression and starts to transform.
    ///
    /// ### Demonstration
    ///
    /// For the given expression `foo?.bar?.baz?.()`
    ///
    /// > NOTE: Here assume that `foo` is defined somewhere.
    ///
    /// 1. Start from the root expression `foo?.bar?.baz?.()`
    ///
    /// 2. Recurse and go into the deepest optional expression `foo?.bar`
    ///
    /// 3. The `foo?.bar` is an optional [`StaticMemberExpression`], so transform `foo` to
    ///    `foo === null || foo === void 0` and return the transformed expression back to the parent
    ///
    /// 4. Got to here, we now have a left expression as the above transformed expression, and the current expression
    ///    is `foo.bar?.baz`, and it's also an optional [`StaticMemberExpression`], so transform `foo.bar` to
    ///    `(_foo$bar = foo.bar) === null || _foo$bar === void 0` and join it with the left expression, and return
    ///    the joined expression back to the parent.
    ///
    /// > NOTE: The callee(`foo.bar`) is assigned to a temp binding(`_foo$bar`), so the original callee is also replaced with
    /// > the temp binding(`_foo$bar`)
    ///
    /// 5. Repeat the above steps until back to the root expression, and the final expression will be
    ///
    /// ```js
    /// foo === null || foo === void 0 || (_foo$bar = foo.bar) === null || _foo$bar === void 0 ||
    /// (_foo$bar$baz = _foo$bar.baz) === null || _foo$bar$baz === void 0;
    /// ```
    ///
    /// After transformation, the passed-in expression will be replaced with `_foo$bar$baz.call(_foo$bar)`,
    /// and it will be used to construct the final conditional expression in [`Self::transform_chain_expression`]
    fn transform_chain_element_recursion(
        &mut self,
        can_merge_chain: bool,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Expression<'a>> {
        // Skip parenthesized expression or other TS-syntax expressions
        let expr = expr.get_inner_expression_mut();
        match expr {
            // `(foo?.bar)?.baz`
            //  ^^^^^^^^^^ The nested chain expression is under the ParenthesizedExpression
            Expression::ChainExpression(_) if can_merge_chain => {
                *expr = Self::convert_chain_expression_to_expression(expr, ctx);
                self.transform_chain_element_recursion(true, expr, ctx)
            }
            // `foo?.bar?.baz`
            Expression::StaticMemberExpression(member) => {
                let left = self.transform_chain_element_recursion(
                    member.optional,
                    &mut member.object,
                    ctx,
                );
                if member.optional {
                    member.optional = false;
                    Some(self.transform_optional_expression(false, left, &mut member.object, ctx))
                } else {
                    left
                }
            }
            // `foo?.[bar]?.[baz]`
            Expression::ComputedMemberExpression(member) => {
                let left = self.transform_chain_element_recursion(
                    member.optional,
                    &mut member.object,
                    ctx,
                );
                if member.optional {
                    member.optional = false;
                    Some(self.transform_optional_expression(false, left, &mut member.object, ctx))
                } else {
                    left
                }
            }
            // `this?.#foo?.bar`
            Expression::PrivateFieldExpression(member) => {
                let left = self.transform_chain_element_recursion(
                    member.optional,
                    &mut member.object,
                    ctx,
                );
                if member.optional {
                    member.optional = false;
                    Some(self.transform_optional_expression(false, left, &mut member.object, ctx))
                } else {
                    left
                }
            }
            // `foo?.bar?.bar?.()`
            Expression::CallExpression(call) => {
                let left =
                    self.transform_chain_element_recursion(call.optional, &mut call.callee, ctx);
                if call.optional {
                    call.optional = false;
                    let callee = call.callee.get_inner_expression_mut();
                    let left = Some(self.transform_optional_expression(true, left, callee, ctx));

                    if !ctx.state.assumptions.pure_getters {
                        // After transformation of the callee, this call expression may lose the original context,
                        // so we need to check if we need to specify the context.
                        if let Expression::Identifier(ident) = callee
                            && self.should_specify_context(ident, ctx)
                        {
                            // `foo$bar(...)` -> `foo$bar.call(context, ...)`
                            let callee = callee.take_in(ctx);
                            let property = IdentifierName::new(SPAN, "call", ctx);
                            let member = MemberExpression::new_static_member_expression(
                                SPAN, callee, property, false, ctx,
                            );
                            call.callee = Expression::from(member);
                            call.arguments.insert(0, self.get_call_context(ctx));
                        }
                    }

                    left
                } else {
                    left
                }
            }
            _ => None,
        }
    }

    /// Transform optional expressions
    ///
    /// - `foo` -> `foo === null || foo === void 0`
    /// - `foo.bar` -> `(foo$bar = foo.bar) === null || foo$bar === void 0`
    ///
    /// NOTE: After transformation, the original expression will be replaced with the temp binding
    fn transform_optional_expression(
        &mut self,
        is_call: bool,
        left: Option<Expression<'a>>,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        if let Some(left) = left {
            return self.transform_and_join_expression(is_call, left, expr, ctx);
        }

        // Skip parenthesized expression or other TS-syntax expressions
        let expr = expr.get_inner_expression_mut();

        // If the expression is an identifier and it's not a global reference, we just wrap it with checks
        // `foo` -> `foo === null || foo === void 0`
        if let Expression::Identifier(ident) = expr
            && let Some(binding) = self.get_existing_binding_for_identifier(ident, ctx)
        {
            if ident.name == "eval" {
                // `eval?.()` is an indirect eval call transformed to `(0,eval)()`
                let zero = Expression::new_number_0(SPAN, ctx);
                expr.replace_with(|original_callee| {
                    Expression::new_sequence_expression(SPAN, [zero, original_callee], ctx)
                });
            }

            let left1 = binding.create_read_expression(ctx);
            let replacement = if ctx.state.assumptions.no_document_all {
                // `foo === null`
                self.wrap_null_check(left1, ctx)
            } else {
                // `foo === null || foo === void 0`
                let left2 = binding.create_read_expression(ctx);
                self.wrap_optional_check(left1, left2, ctx)
            };
            self.set_binding_context(binding);
            return replacement;
        }

        // We should generate a temp binding for the expression first to avoid the next step changing the expression.
        let temp_binding = VarDeclarationsStore::create_uid_var_based_on_node(expr, ctx);
        if is_call && !ctx.state.assumptions.pure_getters {
            self.set_chain_call_context(expr, ctx);
        }

        // Replace the expression with the temp binding and assign the original expression to the temp binding
        let expr = mem::replace(expr, temp_binding.create_read_expression(ctx));
        // `(binding = expr)`
        let assignment_expression =
            Self::create_assignment_expression(temp_binding.create_write_target(ctx), expr, ctx);
        let expr = if ctx.state.assumptions.no_document_all {
            // `(binding = expr) === null`
            self.wrap_null_check(assignment_expression, ctx)
        } else {
            // `(binding = expr) === null || binding === void 0`
            self.wrap_optional_check(
                assignment_expression,
                temp_binding.create_read_expression(ctx),
                ctx,
            )
        };

        self.set_temp_binding(temp_binding);
        expr
    }

    /// Transform the expression and join it with the `left` expression
    ///
    /// - `left || (binding = expr) === null || binding === void 0`
    ///
    /// NOTE: After transformation, the original expression will be replaced with the temp binding
    fn transform_and_join_expression(
        &mut self,
        is_call: bool,
        left: Expression<'a>,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Expression<'a> {
        if is_call {
            self.set_chain_call_context(expr, ctx);
        }

        let temp_binding = {
            if self.temp_binding.is_none() {
                let binding = VarDeclarationsStore::create_uid_var_based_on_node(expr, ctx);
                self.set_temp_binding(binding);
            }
            self.temp_binding.as_ref().unwrap()
        };

        // Replace the expression with the temp binding and assign the original expression to the temp binding
        let expr = mem::replace(expr, temp_binding.create_read_expression(ctx));
        // `(binding = expr)`
        let assignment_expression =
            Self::create_assignment_expression(temp_binding.create_write_target(ctx), expr, ctx);

        // `left || (binding = expr) === null`
        let left = Self::create_logical_expression(
            left,
            self.wrap_null_check(assignment_expression, ctx),
            ctx,
        );

        if ctx.state.assumptions.no_document_all {
            left
        } else {
            let reference = temp_binding.create_read_expression(ctx);
            // `left || (binding = expr) === null || binding === void 0`
            Self::create_logical_expression(left, Self::wrap_void0_check(reference, ctx), ctx)
        }
    }

    fn set_chain_call_context(&mut self, expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let chain_temp = self.temp_binding.take();
        let Some(member) = expr.as_member_expression_mut() else {
            if let Some(temp) = chain_temp {
                self.set_binding_context(temp.to_maybe_bound_identifier());
            }
            return;
        };

        let object = member.object_mut();
        if matches!(object, Expression::Super(_) | Expression::ThisExpression(_)) {
            self.set_this_context();
        } else if let Some(ident) = object.get_identifier_reference()
            && let Some(binding) = self.get_existing_binding_for_identifier(ident, ctx)
            && binding.symbol_id.is_none_or(|symbol_id| {
                chain_temp.is_some_and(|temp| temp.symbol_id == symbol_id)
                    || !ctx.scoping().symbol_is_mutated(symbol_id)
            })
        {
            self.set_binding_context(binding);
        } else {
            let binding = VarDeclarationsStore::create_uid_var_based_on_node(object, ctx);
            let write_target = binding.create_write_target(ctx);
            object.replace_with(|object| {
                Self::create_assignment_expression(write_target, object, ctx)
            });
            self.set_binding_context(binding.to_maybe_bound_identifier());
        }
    }
}

struct DirectEvalFinder {
    found: bool,
}

impl<'a> Visit<'a> for DirectEvalFinder {
    fn visit_expression(&mut self, expr: &Expression<'a>) {
        if !self.found {
            walk::walk_expression(self, expr);
        }
    }

    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        if !call.optional && call.callee.is_specific_id("eval") {
            self.found = true;
        } else {
            walk::walk_call_expression(self, call);
        }
    }

    fn visit_function(&mut self, _: &Function<'a>, _: ScopeFlags) {}

    fn visit_arrow_function_expression(&mut self, _: &ArrowFunctionExpression<'a>) {}
}
