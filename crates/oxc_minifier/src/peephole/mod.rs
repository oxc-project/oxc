mod convert_to_dotted_properties;
mod fold_constants;
mod iife;
mod inline;
mod inline_call;
mod inline_function;
mod inline_object;
mod minimize_binary_expression;
mod minimize_conditional_expression;
mod minimize_conditions;
mod minimize_expression_in_boolean_context;
mod minimize_for_statement;
mod minimize_if_statement;
mod minimize_imports_exports;
mod minimize_logical_expression;
mod minimize_not_expression;
mod minimize_sequences;
mod minimize_statements;
mod minimize_switch_statements;
mod normalize;
mod remove_dead_code;
mod remove_unused_declaration;
mod remove_unused_expression;
mod remove_unused_private_members;
mod replace_known_methods;
mod substitute_alternate_syntax;

use std::marker::PhantomData;

use oxc_syntax::{scope::ScopeId, symbol::SymbolId};

use oxc_allocator::{ArenaVec, ReplaceWith};
use oxc_ast::ast::*;
use oxc_ast_visit::{VisitJs, walk_js};
use oxc_ecmascript::constant_evaluation::{ConstantEvaluation, IsLiteralValue};
use oxc_ecmascript::side_effects::MayHaveSideEffectsContext;
use oxc_span::GetSpan;

use crate::{
    Traverse, TraverseCtx,
    generated::ancestor::Ancestor,
    state::{BodyFrame, DcePassChangesLike, FullMode, MinifierState, Mode},
    symbol_value::ValueOrigin,
};

pub use self::inline_call::InlineFunction;
pub use self::inline_function::PlacementBindings;
pub use self::inline_object::ObjectReads;
use self::minimize_statements::{FindNestedJump, Jump};
pub use self::normalize::{Normalize, NormalizeOptions};

/// Stateless peephole optimizer. Configuration and the per-pass
/// `PassChanges` accumulator live on `MinifierState`.
pub struct PeepholeOptimizations<M = FullMode>(PhantomData<M>);

impl<M> Default for PeepholeOptimizations<M> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<'a, M: Mode> PeepholeOptimizations<M> {
    pub fn commutative_pair<'x, A, CheckF, G, RetF: 'x, RetG: 'x>(
        pair: (&'x A, &'x A),
        check_a: CheckF,
        check_b: G,
    ) -> Option<(RetF, RetG)>
    where
        CheckF: Fn(&'x A) -> Option<RetF>,
        G: Fn(&'x A) -> Option<RetG>,
    {
        match check_a(pair.0) {
            Some(a) => {
                if let Some(b) = check_b(pair.1) {
                    return Some((a, b));
                }
            }
            _ => {
                if let Some(a) = check_a(pair.1)
                    && let Some(b) = check_b(pair.0)
                {
                    return Some((a, b));
                }
            }
        }
        None
    }

    /// For `x == null` / `null == x` (or `!=`), returns the non-null operand.
    pub fn extract_null_comparison_operand<'b>(
        binary_expr: &'b mut BinaryExpression<'a>,
    ) -> Option<&'b mut Expression<'a>> {
        if binary_expr.right.is_null() {
            Some(&mut binary_expr.left)
        } else if binary_expr.left.is_null() {
            Some(&mut binary_expr.right)
        } else {
            None
        }
    }

    /// Consume a comparison already matched by `extract_null_comparison_operand`.
    fn into_null_comparison_operand(test: Expression<'a>) -> Expression<'a> {
        let Expression::BinaryExpression(binary) = test else { unreachable!() };
        let binary = binary.unbox();
        if binary.right.is_null() {
            binary.left
        } else {
            debug_assert!(binary.left.is_null());
            binary.right
        }
    }

    fn take_logical_left(
        e: Expression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> Expression<'a> {
        let Expression::LogicalExpression(e) = e else { unreachable!() };
        ctx.drop_expression(&e.right);
        e.unbox().left
    }

    fn take_logical_right(
        e: Expression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> Expression<'a> {
        let Expression::LogicalExpression(e) = e else { unreachable!() };
        ctx.drop_expression(&e.left);
        e.unbox().right
    }

    /// A body-level statement is "declarative" if executing it cannot run user
    /// code that observes a subsequent hoisted `var x = <literal>;` as
    /// `undefined`. Module loaders (`import`, `export * from`, `export … from`)
    /// can evaluate foreign modules but only observe our bindings on an actual
    /// cycle — handled at program scope by starting the root prelude unsafe when
    /// the module has loaders (see `enter_program`).
    /// Type-only declarations (`type`, `interface`) are erased and never run.
    fn is_declarative_body_statement(
        stmt: &Statement<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        match stmt {
            Statement::EmptyStatement(_)
            | Statement::ImportDeclaration(_)
            | Statement::ExportAllDeclaration(_)
            | Statement::ExportNamedDeclaration(_)
            | Statement::ExportFromDeclaration(_) => true,
            // `export { foo }`, `export { foo } from './x'`, `export type T = …` —
            // no executable code at the statement itself. The cyclic-eval hazard
            // from a `from` source is gated separately at program scope (see
            // `enter_program`).
            Statement::ExportDeclaration(e) => {
                Self::is_declarative_declaration(&e.declaration, ctx)
            }
            // `export default function() {}` is hoisted; `export default <expr>`
            // or `export default class C extends … {}` runs user code.
            Statement::ExportDefaultDeclaration(e) => {
                matches!(&e.declaration, ExportDefaultDeclarationKind::FunctionDeclaration(_))
            }
            // With setter effects disabled, allow `Badge.displayName = "Badge"` (#31308).
            // Even a pure call or key coercion can read a later hoisted `var` and
            // affect the write, so require a local identifier, static key and literal.
            Statement::ExpressionStatement(e) if !ctx.property_write_side_effects() => {
                let Expression::AssignmentExpression(assign) = &e.expression else { return false };
                let AssignmentTarget::StaticMemberExpression(member) = &assign.left else {
                    return false;
                };
                assign.operator.is_assign()
                    && assign.right.is_literal()
                    && matches!(&member.object, Expression::Identifier(id) if !ctx.is_global_reference(id))
            }
            // Bare declarations route through the shared classifier; anything else
            // (blocks, expressions, control flow) can run user code.
            _ => stmt
                .as_declaration()
                .is_some_and(|decl| Self::is_declarative_declaration(decl, ctx)),
        }
    }

    /// A `Declaration` runs no user code at evaluation: function/type/interface
    /// declarations are inert, and a `var`/`let`/`const` is declarative only when
    /// every declarator is a simple binding with an inert initializer.
    /// Classes, enums, and TS modules run user code, so they are not declarative.
    fn is_declarative_declaration(
        decl: &Declaration<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        match decl {
            Declaration::FunctionDeclaration(_)
            | Declaration::TSTypeAliasDeclaration(_)
            | Declaration::TSInterfaceDeclaration(_) => true,
            Declaration::VariableDeclaration(decl) => {
                !decl.kind.is_using()
                    && decl
                        .declarations
                        .iter()
                        .all(|decl| Self::is_declarative_variable_declarator(decl, ctx))
            }
            _ => false,
        }
    }

    fn is_declarative_variable_declarator(
        decl: &VariableDeclarator<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        if !matches!(decl.id, BindingPattern::BindingIdentifier(_)) {
            return false;
        }
        decl.init.as_ref().is_none_or(|init| {
            init.is_literal_value(false, ctx) || Self::is_stable_primitive(init, ctx)
        })
    }

    fn in_declarative_prelude(ctx: &TraverseCtx<'a, MinifierState<'a, M>>) -> bool {
        let frame = ctx.state.body_frames.last();
        !frame.hoisted_var_inlining_unsafe && frame.scope_id == ctx.current_scope_id()
    }

    /// End offset of the first unconditional `super()` call in an expression.
    /// A sequence remains unconditional, but nested conditionals and functions do not.
    fn unconditional_super_call_end(expr: &Expression<'a>) -> Option<u32> {
        match expr {
            Expression::CallExpression(call) if call.callee.is_super() => Some(call.span.end),
            Expression::SequenceExpression(seq) => {
                seq.expressions.iter().find_map(Self::unconditional_super_call_end)
            }
            _ => None,
        }
    }

    fn expression_contains_super_call(expr: &Expression<'a>) -> bool {
        Self::unconditional_super_call_end(expr).is_some()
    }

    /// Checks if a member expression's base object may be mutated.
    ///
    /// This is used to prevent incorrect transformations like:
    /// `x.y || (x = {}, x.y = 3)` → `x.y ||= (x = {}, 3)`
    ///
    /// The `||=` operator evaluates `x.y` (capturing `x`) before the RHS reassigns `x`,
    /// which would change the semantics.
    pub fn member_object_may_be_mutated(
        assignment_target: &AssignmentTarget<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        let object = match assignment_target {
            AssignmentTarget::ComputedMemberExpression(member_expr) => &member_expr.object,
            AssignmentTarget::PrivateFieldExpression(member_expr) => &member_expr.object,
            AssignmentTarget::StaticMemberExpression(member_expr) => &member_expr.object,
            _ => return false,
        };

        Self::is_expression_that_reference_may_change(object, ctx)
    }

    /// Checks if an expression's reference may change due to mutation.
    ///
    /// Returns `true` if the expression references a symbol that may be mutated,
    /// is externally mutable through an ESM import or Script global, or is not a
    /// simple identifier/this reference.
    pub fn is_expression_that_reference_may_change(
        expr: &Expression<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        match expr {
            Expression::Identifier(id) => {
                let symbol_id = ctx.scoping().get_reference(id.reference_id()).symbol_id();
                symbol_id.is_none_or(|symbol_id| Self::symbol_value_may_change(symbol_id, ctx))
            }
            Expression::ThisExpression(_) => false,
            _ => true,
        }
    }

    /// Whether reading a resolved symbol again could produce a different value.
    /// Imported bindings and Script-root globals can change externally.
    fn symbol_value_may_change(
        symbol_id: SymbolId,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        let scoping = ctx.scoping();
        if scoping.symbol_flags(symbol_id).is_import()
            || (ctx.source_type().is_script()
                && scoping.symbol_scope_id(symbol_id) == scoping.root_scope_id())
        {
            return true;
        }

        if ctx.state.symbols.value(symbol_id).is_some() {
            ctx.state.symbols.references(symbol_id).has_writes()
        } else {
            ctx.symbol_is_mutated(symbol_id)
        }
    }

    /// A closure can resume after the outer code initializes a captured binding.
    /// Reading it before `await` or `yield` can then see `undefined` or hit the TDZ.
    fn captured_read_may_change(
        symbol: SymbolId,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        let scoping = ctx.scoping();
        let scope = scoping.symbol_scope_id(symbol);
        if !Self::read_crosses_function_boundary(ctx.current_scope_id(), scope, ctx) {
            return false;
        }
        let flags = scoping.symbol_flags(symbol);
        if !flags.is_function_scoped_declaration() {
            return flags.is_block_scoped();
        }

        let mut functions = ctx.ancestors().filter_map(|ancestor| match ancestor {
            Ancestor::FunctionBody(f) => Some((*f.r#async() || *f.generator(), f.params())),
            Ancestor::ArrowFunctionExpressionBody(f) => Some((*f.r#async(), f.params())),
            _ => None,
        });
        // Only the innermost function can suspend this read.
        if !functions.next().is_some_and(|(can_suspend, _)| can_suspend) {
            return false;
        }
        if !scoping.symbol_redeclarations(symbol).is_empty() {
            return true;
        }

        // Parameters share the `var` flag but are initialized on entry.
        if scoping.scope_flags(scope).is_function()
            && functions
                .flat_map(|(_, params)| params.iter_bindings())
                .any(|p| p.any_binding_identifiers(&mut |id| id.symbol_id() == symbol))
        {
            return false;
        }

        // A hoisted function can run before a textually earlier `var` initializer.
        let origin = ctx.state.symbols.value(symbol).map(|v| v.origin);
        let owner = ctx.state.body_frames.iter().find(|frame| frame.scope_id == scope);
        !matches!(origin, Some(ValueOrigin::InitializedLocal))
            || owner.is_none_or(|frame| frame.hoisted_var_inlining_unsafe)
    }

    /// Whether moving this identifier read earlier could observe a different
    /// value or enter a closed-over lexical's TDZ.
    fn identifier_read_blocks_reorder(
        id: &IdentifierReference<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        let symbol_id = ctx.scoping().get_reference(id.reference_id()).symbol_id();
        symbol_id.is_none_or(|symbol_id| {
            Self::symbol_value_may_change(symbol_id, ctx)
                || Self::captured_read_may_change(symbol_id, ctx)
        })
    }

    /// Whether evaluating a member assignment-target part earlier could observe
    /// a different binding value. This includes ordinary mutation and closed-over
    /// lexicals that could still be in their TDZ (e.g. `v.x = await f()` or
    /// `obj[v] = await f()`).
    fn member_part_blocks_reorder(
        expr: &Expression<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        match expr {
            Expression::Identifier(id) => Self::identifier_read_blocks_reorder(id, ctx),
            Expression::ThisExpression(this_expr) => {
                let Some(this_scope) = Self::derived_constructor_this_scope(ctx) else {
                    return false;
                };
                // Parameter defaults are visited before their function body, so a missing
                // owner frame means this derived constructor's `this` is uninitialized.
                let Some(owner_index) =
                    ctx.state.body_frames.iter().rposition(|frame| frame.scope_id == this_scope)
                else {
                    return true;
                };
                // Source offsets stand in for execution order here. This assumes upstream
                // transforms do not reorder `super()` and `this` without updating their spans;
                // the current Rolldown and oxc-minify pipelines satisfy this assumption.
                // Arrow body frames above the owner share its lexical `this`, so `super()`
                // in any of those frames initializes the same binding.
                !ctx.state.body_frames[owner_index..].iter().any(|frame| {
                    frame
                        .this_initialized_at
                        .is_some_and(|initialized_at| this_expr.span.start >= initialized_at)
                })
            }
            _ => true,
        }
    }

    /// Whether evaluating a computed member key before a side-effecting
    /// replacement could observe a different value.
    ///
    /// The key expression and `GetValue` move before the assignment RHS, but
    /// `ToPropertyKey` still happens afterward. A scope-independent literal or
    /// a stable simple reference is therefore safe regardless of its value type.
    /// <https://tc39.es/ecma262/#sec-evaluate-property-access-with-expression-key>
    fn computed_key_blocks_reorder(
        key: &Expression<'a>,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        !key.is_literal_value(false, ctx) && Self::member_part_blocks_reorder(key, ctx)
    }

    /// True if the scope chain from `read_scope` up to (excluding) `stop_scope`
    /// crosses a function boundary — i.e. the read is in a closure relative to
    /// `stop_scope`. Async/generator/arrow scopes are all `Function`.
    fn read_crosses_function_boundary(
        read_scope: ScopeId,
        stop_scope: ScopeId,
        ctx: &TraverseCtx<'a, MinifierState<'a, M>>,
    ) -> bool {
        let scoping = ctx.scoping();
        scoping
            .scope_ancestors(read_scope)
            .take_while(|&scope_id| scope_id != stop_scope)
            .any(|scope_id| scoping.scope_flags(scope_id).is_function())
    }
}

impl<'a, M: Mode> PeepholeOptimizations<M> {
    #[inline]
    fn exit_expression_impl(
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        // Tree-shaking mode: fewer passes than full minify below. Only the ones
        // that remove code, plus the constant folds those removals need. The
        // folds stay on because the removal passes don't evaluate compound
        // conditions themselves: `if ('production' === 'production')` must fold
        // to `true` before the dead branch can be dropped. Passes that only
        // shrink code (`substitute_*`, `minimize_*`) are left out.
        if ctx.is_tree_shake_only() {
            match expr {
                Expression::TemplateLiteral(t) => {
                    Self::inline_template_literal(t, ctx);
                }
                Expression::ObjectExpression(e) => Self::fold_object_exp(e, ctx),
                Expression::BinaryExpression(_) => {
                    Self::fold_binary_expr(expr, ctx);
                    Self::fold_binary_typeof_comparison(expr, ctx);
                }
                Expression::UnaryExpression(_) => Self::fold_unary_expr(expr, ctx),
                Expression::StaticMemberExpression(_) => {
                    Self::fold_static_member_expr(expr, ctx);
                }
                Expression::ComputedMemberExpression(_) => {
                    Self::fold_computed_member_expr(expr, ctx);
                }
                Expression::LogicalExpression(_) => Self::fold_logical_expr(expr, ctx),
                Expression::ChainExpression(_) => Self::fold_chain_expr(expr, ctx),
                Expression::CallExpression(_) => {
                    Self::fold_call_expression(expr, ctx);
                    Self::substitute_iife_call(expr, ctx);
                    Self::remove_dead_code_call_expression(expr, ctx);
                }
                Expression::ConditionalExpression(_) => {
                    Self::try_fold_conditional_expression(expr, ctx);
                }
                Expression::SequenceExpression(_) => {
                    Self::remove_sequence_expression(expr, ctx);
                    return;
                }
                Expression::AssignmentExpression(_) => {
                    Self::remove_unused_assignment_expr(expr, ctx);
                }
                _ => return,
            }
            // A fold that keeps side effects builds a sequence, which has no exit of its own.
            if matches!(expr, Expression::SequenceExpression(_)) {
                Self::remove_sequence_expression(expr, ctx);
            }
        } else {
            match expr {
                Expression::TemplateLiteral(t) => {
                    Self::inline_template_literal(t, ctx);
                    Self::inline_nested_template_literals(t, ctx);
                    Self::substitute_template_literal(expr, ctx);
                }
                Expression::ObjectExpression(e) => Self::fold_object_exp(e, ctx),
                Expression::BinaryExpression(e) => {
                    Self::substitute_swap_binary_expressions(e, ctx);
                    Self::fold_binary_expr(expr, ctx);
                    Self::fold_binary_typeof_comparison(expr, ctx);
                    Self::fold_sequence_expression(expr, ctx);
                    Self::minimize_loose_boolean(expr, ctx);
                    Self::minimize_binary(expr, ctx);
                    Self::minimize_bitwise_binary_expr(expr, ctx);
                    Self::substitute_loose_equals_undefined(expr, ctx);
                    Self::substitute_typeof_undefined(expr, ctx);
                    Self::substitute_rotate_binary_expression(expr, ctx);
                }
                Expression::UnaryExpression(e) => {
                    if e.operator.is_not() {
                        Self::minimize_expression_in_boolean_context(&mut e.argument, ctx);
                    }
                    Self::fold_unary_expr(expr, ctx);
                    Self::minimize_unary(expr, ctx);
                    Self::substitute_unary_plus(expr, ctx);
                    Self::fold_sequence_expression(expr, ctx);
                }
                Expression::YieldExpression(e) => {
                    Self::substitute_yield_expression(e, ctx);
                    Self::fold_sequence_expression(expr, ctx);
                }
                Expression::AwaitExpression(_) => {
                    Self::fold_sequence_expression(expr, ctx);
                }
                Expression::StaticMemberExpression(_) => {
                    Self::visit_object_member(expr, ctx);
                    Self::fold_static_member_expr(expr, ctx);
                    Self::replace_known_property_access(expr, ctx);
                }
                Expression::ComputedMemberExpression(_) => {
                    Self::visit_object_member(expr, ctx);
                    Self::fold_computed_member_expr(expr, ctx);
                    Self::replace_known_property_access(expr, ctx);
                }
                Expression::LogicalExpression(_) => {
                    Self::fold_logical_expr(expr, ctx);
                    Self::fold_sequence_expression(expr, ctx);
                    Self::minimize_logical_expression(expr, ctx);
                    Self::substitute_is_object_and_not_null(expr, ctx);
                    Self::substitute_rotate_logical_expression(expr, ctx);
                }
                Expression::ChainExpression(_) => {
                    Self::visit_object_member(expr, ctx);
                    Self::fold_chain_expr(expr, ctx);
                    Self::substitute_chain_expression(expr, ctx);
                }
                Expression::CallExpression(_) => {
                    Self::fold_call_expression(expr, ctx);
                    Self::substitute_iife_call(expr, ctx);
                    Self::remove_dead_code_call_expression(expr, ctx);
                    InlineFunction::inline(expr, ctx);
                    Self::replace_concat_chain(expr, ctx);
                    Self::replace_known_global_methods(expr, ctx);
                    Self::substitute_simple_function_call(expr, ctx);
                    Self::substitute_object_or_array_constructor(expr, ctx);
                }
                Expression::ConditionalExpression(logical_expr) => {
                    Self::minimize_expression_in_boolean_context(&mut logical_expr.test, ctx);
                    Self::minimize_conditional_expression(expr, ctx);
                    Self::try_fold_conditional_expression(expr, ctx);
                }
                Expression::AssignmentExpression(e) => {
                    Self::minimize_normal_assignment_to_combined_logical_assignment(e, ctx);
                    Self::minimize_normal_assignment_to_combined_assignment(e, ctx);
                    if !Self::minimize_returned_assignment(expr, ctx) {
                        Self::minimize_assignment_to_update_expression(expr, ctx);
                        Self::remove_unused_assignment_expr(expr, ctx);
                    }
                }
                Expression::SequenceExpression(_) => {
                    Self::remove_sequence_expression(expr, ctx);
                    Self::minimize_sequence_expression(expr, ctx);
                }
                Expression::ArrowFunctionExpression(e) => Self::substitute_arrow_expression(e, ctx),
                Expression::FunctionExpression(e) => Self::try_remove_name_from_functions(e, ctx),
                Expression::ClassExpression(e) => Self::try_remove_name_from_classes(e, ctx),
                Expression::NewExpression(e) => {
                    Self::substitute_typed_array_constructor(e, ctx);
                    Self::substitute_global_new_expression(expr, ctx);
                    Self::substitute_object_or_array_constructor(expr, ctx);
                }
                Expression::BooleanLiteral(_) => Self::substitute_boolean(expr, ctx),
                Expression::ArrayExpression(_) => {
                    Self::try_flatten_array_expression_elements(expr, ctx);
                    Self::substitute_array_expression(expr, ctx);
                    Self::lift_array_sequences(expr, ctx);
                }
                Expression::Identifier(_) => Self::inline_identifier_reference(expr, ctx),
                _ => {}
            }
        }
    }

    /// Tree-shake-only statement exit passes.
    #[inline]
    fn exit_statement_tree_shake_only(
        stmt: &mut Statement<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        match stmt {
            Statement::BlockStatement(_) => {
                Self::try_optimize_block(stmt, ctx);
                return;
            }
            Statement::IfStatement(_) => Self::try_fold_if(stmt, ctx),
            Statement::ForStatement(_) => Self::try_fold_for(stmt, ctx),
            Statement::TryStatement(_) => Self::try_fold_try(stmt, ctx),
            Statement::LabeledStatement(_) => Self::try_fold_labeled(stmt, ctx),
            Statement::SwitchStatement(_) => {
                Self::drop_unreachable_switch_cases(stmt, ctx);
                Self::try_fold_switch(stmt, ctx);
            }
            Statement::FunctionDeclaration(_) => {
                if ctx.state.pass_changes.dce.exit_declaration() {
                    Self::keep_track_of_pure_functions(stmt, ctx);
                }
                Self::remove_unused_function_declaration(stmt, ctx);
            }
            Statement::VariableDeclaration(_) => {
                if ctx.state.pass_changes.dce.exit_declaration() {
                    Self::keep_track_of_pure_functions(stmt, ctx);
                }
            }
            Statement::ClassDeclaration(_) => {
                Self::remove_unused_class_declaration(stmt, ctx);
            }
            Statement::ExpressionStatement(_) => {
                Self::try_fold_expression_stmt(stmt, ctx);
            }
            Statement::ImportDeclaration(_) => {
                Self::remove_unused_import_specifiers(stmt, ctx);
            }
            _ => return,
        }
        // A fold that leaves a block (`try {} finally { a }` → `{ a }`) has already
        // exited it as something else.
        if matches!(stmt, Statement::BlockStatement(_)) {
            Self::try_optimize_block(stmt, ctx);
        }
    }
}

impl<'a, M: Mode> Traverse<'a, MinifierState<'a, M>> for PeepholeOptimizations<M> {
    fn enter_program(
        &mut self,
        program: &mut Program<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        // Any module loader (`import`, `export * from`, `export … from`) can, on a
        // cycle, evaluate a foreign module that observes a not-yet-assigned binding
        // our exports close over. So the program root starts its prelude "unsafe"
        // when the body has any loader, preventing propagation into closures.
        // Loaders are hoisted, so scan the whole current body each pass (an
        // import may follow a leading var, or an earlier pass may remove one).
        let module_has_loaders = program
            .body
            .iter()
            .any(|s| s.as_module_declaration().is_some_and(|m| m.source().is_some()));
        // `enter`/`exit_function_body` are balanced, so the stack is back to its
        // single program-root entry by the next pass; reset it in place rather
        // than reallocating (matching the `reset`/`clear` above).
        *ctx.state.body_frames.last_mut() = BodyFrame {
            hoisted_var_inlining_unsafe: module_has_loaders,
            ..BodyFrame::new(ctx.scoping().root_scope_id())
        };
        if ctx.source_type().is_commonjs() && !ctx.current_scope_flags().is_strict_mode() {
            ctx.state.body_frames.last_mut().annex_b_functions =
                inline_function::collect_nested_annex_b_functions(&program.body);
        }
        // `PassChanges` is managed by pass completion, not reset per
        // traversal.
    }

    fn enter_function_body(
        &mut self,
        body: &mut FunctionBody<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let mut frame = BodyFrame::new(ctx.current_scope_id());
        // A single-use initializer can disappear before declarations are joined.
        if let Some(Statement::VariableDeclaration(decl)) = body.statements.first()
            && decl.kind.is_var()
        {
            frame.can_share_var = decl.declarations.iter().any(|d| {
                d.id.get_binding_identifier().is_some_and(|id| {
                    ctx.state.symbols.usage(id.symbol_id()).has_multiple_reads()
                        && d.init.as_ref().is_some_and(|init| !init.is_literal())
                })
            });
        }
        if !ctx.current_scope_flags().is_strict_mode() {
            frame.annex_b_functions =
                inline_function::collect_nested_annex_b_functions(&body.statements);
        }
        if Self::derived_constructor_this_scope(ctx).is_some() {
            frame.this_initialized_at = body.statements.iter().find_map(|stmt| match stmt {
                Statement::ExpressionStatement(stmt) => {
                    Self::unconditional_super_call_end(&stmt.expression)
                }
                _ => None,
            });
        }
        ctx.state.body_frames.push(frame);
    }

    fn exit_function_body(
        &mut self,
        _body: &mut FunctionBody<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        ctx.state.body_frames.pop();
    }

    fn enter_static_block(
        &mut self,
        block: &mut StaticBlock<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        ctx.state.body_frames.push(BodyFrame::new(block.scope_id()));
    }

    fn exit_static_block(
        &mut self,
        _block: &mut StaticBlock<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        ctx.state.body_frames.pop();
    }

    fn enter_arrow_function_body(
        &mut self,
        body: &mut ArrowFunctionBody<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        let Some(expr) = body.as_expression() else { return };
        let mut frame = BodyFrame::new(ctx.current_scope_id());
        if Self::derived_constructor_this_scope(ctx).is_some() {
            frame.this_initialized_at = Self::unconditional_super_call_end(expr);
        }
        ctx.state.body_frames.push(frame);
    }

    fn exit_arrow_function_body(
        &mut self,
        body: &mut ArrowFunctionBody<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if body.is_function_body() {
            return;
        }
        if let Some(vars) = ctx.state.body_frames.last_mut().iife_vars.take() {
            body.replace_with(|body| {
                let declaration = Statement::VariableDeclaration(vars);
                let result = body.into_expression();
                let span = result.span();
                let ret = Statement::new_return_statement(span, Some(result), ctx);
                let mut statements = ArenaVec::from_array_in([declaration, ret], ctx);
                Self::minimize_statements(&mut statements, ctx);
                ArrowFunctionBody::new_function_body(span, [], statements, ctx)
            });
        }
        ctx.state.body_frames.pop();
    }

    fn exit_program(
        &mut self,
        program: &mut Program<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        ObjectReads::finish_pass(ctx);
        if !M::TREE_SHAKE_ONLY {
            InlineFunction::finish_pass(ctx);
        }
        // skip merging import / export for cjs and scripts as they can't contain import stmt
        if !ctx.source_type().is_script() && !ctx.source_type().is_commonjs() {
            Self::merge_imports(&mut program.body, ctx);
            Self::merge_import_export(&mut program.body, ctx);
        }
        // Private member usage is collected only in full optimization mode.
        debug_assert!(ctx.is_tree_shake_only() || ctx.state.private_member_usage.is_at_root());
    }

    fn enter_statements(
        &mut self,
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        // A constant check, so tree-shake-only mode doesn't compile the inliner.
        if M::TREE_SHAKE_ONLY {
            return;
        }
        let helpers = InlineFunction::collect(stmts, ctx);
        if !helpers.is_empty() {
            InlineFunction::inline_statement_helpers(stmts, helpers, ctx);
        }
    }

    fn exit_statements(
        &mut self,
        stmts: &mut ArenaVec<'a, Statement<'a>>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if !M::TREE_SHAKE_ONLY
            && ctx.parent().is_function_body()
            && ctx.state.body_frames.last().needs_inline_temps
        {
            InlineFunction::inline_with_temporaries(stmts, ctx);
        }
        if ctx.parent().is_function_body()
            && let Some(vars) = ctx.state.body_frames.last_mut().iife_vars.take()
        {
            stmts.insert(0, Statement::VariableDeclaration(vars));
        }
        // Statement-list rewrites can revisit a statement after later declarators were
        // traversed, so the in-order initialization proof must stay conservative here.
        let was_reprocessing = std::mem::replace(&mut ctx.state.reprocessing_statements, true);
        Self::inline_single_use_declarations(stmts, ctx);
        Self::minimize_statements(stmts, ctx);
        ctx.state.preserved_comments.update_list(ctx.ancestry.parent(), stmts);
        ctx.state.reprocessing_statements = was_reprocessing;
    }

    fn enter_statement(
        &mut self,
        stmt: &mut Statement<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only()
            && matches!(stmt, Statement::FunctionDeclaration(_) | Statement::VariableDeclaration(_))
        {
            ctx.state.pass_changes.dce.enter_declaration();
        }
        Self::keep_track_of_pure_functions(stmt, ctx);
    }

    fn exit_statement(
        &mut self,
        stmt: &mut Statement<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only() {
            Self::exit_statement_tree_shake_only(stmt, ctx);
        } else {
            match stmt {
                Statement::BlockStatement(_) => Self::try_optimize_block(stmt, ctx),
                Statement::IfStatement(s) => {
                    Self::minimize_expression_in_boolean_context(&mut s.test, ctx);
                    Self::try_fold_if(stmt, ctx);
                    Self::try_minimize_if(stmt, ctx);
                }
                Statement::WhileStatement(s) => {
                    Self::drop_trailing_jump_in_body(&mut s.body, Jump::Continue, ctx);
                    Self::minimize_expression_in_boolean_context(&mut s.test, ctx);
                }
                Statement::ForStatement(s) => {
                    Self::drop_trailing_jump_in_body(&mut s.body, Jump::Continue, ctx);
                    if let Some(test) = &mut s.test {
                        Self::minimize_expression_in_boolean_context(test, ctx);
                    }
                    Self::try_fold_for(stmt, ctx);
                }
                Statement::ForInStatement(for_in) => {
                    Self::drop_trailing_jump_in_body(&mut for_in.body, Jump::Continue, ctx);
                }
                Statement::ForOfStatement(for_of) => {
                    Self::drop_trailing_jump_in_body(&mut for_of.body, Jump::Continue, ctx);
                }
                Statement::DoWhileStatement(s) => {
                    Self::drop_trailing_jump_in_body(&mut s.body, Jump::Continue, ctx);
                    Self::minimize_expression_in_boolean_context(&mut s.test, ctx);
                    if s.test.get_side_free_boolean_value(ctx) == Some(false) {
                        Self::drop_trailing_jump_in_body(&mut s.body, Jump::Break, ctx);
                        // A labeled loop can be the target of `continue label` inside a nested loop.
                        if !ctx.parent().is_labeled_statement()
                            && !FindNestedJump::has_loop_jump(&s.body)
                        {
                            ctx.replace_statement_with(stmt, |stmt, ctx| {
                                let Statement::DoWhileStatement(s) = stmt else { unreachable!() };
                                ctx.drop_expression(&s.test);
                                s.unbox().body
                            });
                        }
                    }
                }
                Statement::TryStatement(_) => Self::try_fold_try(stmt, ctx),
                Statement::LabeledStatement(_) => {
                    Self::try_fold_labeled(stmt, ctx);
                    Self::remove_unused_label(stmt, ctx);
                }
                Statement::SwitchStatement(_) => {
                    Self::drop_unreachable_switch_cases(stmt, ctx);
                    Self::merge_identical_switch_cases(stmt, ctx);
                    Self::try_fold_switch(stmt, ctx);
                    Self::fold_switch_with_default_to_if(stmt, ctx);
                }
                Statement::FunctionDeclaration(f) => {
                    Self::init_function_declaration_symbol_value(f.id.as_ref(), ctx);
                    Self::remove_unused_function_declaration(stmt, ctx);
                }
                Statement::ClassDeclaration(c) => {
                    Self::init_class_declaration_symbol_value(c, ctx);
                    Self::remove_unused_class_declaration(stmt, ctx);
                }
                Statement::ImportDeclaration(_) => Self::remove_unused_import_specifiers(stmt, ctx),
                _ => {}
            }
            Self::try_fold_expression_stmt(stmt, ctx);
            if let Some(block) = Self::take_iife_block(stmt, ctx.current_scope_id(), ctx) {
                ctx.replace_statement(stmt, block);
            }
        }

        // Maintain the per-body declarative-prelude flag used by
        // `hoisted_var_value`.
        if Self::in_declarative_prelude(ctx) && !Self::is_declarative_body_statement(stmt, ctx) {
            ctx.state.body_frames.last_mut().hoisted_var_inlining_unsafe = true;
        }
    }

    fn exit_for_statement(
        &mut self,
        stmt: &mut ForStatement<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only() {
            return;
        }
        Self::substitute_for_statement(stmt, ctx);
        Self::minimize_for_statement(stmt, ctx);
    }

    fn exit_return_statement(
        &mut self,
        stmt: &mut ReturnStatement<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only() {
            return;
        }
        Self::substitute_return_statement(stmt, ctx);
    }

    fn exit_variable_declaration(
        &mut self,
        decl: &mut VariableDeclaration<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only() {
            return;
        }
        Self::substitute_variable_declaration(decl, ctx);
        if Self::is_statement_body(ctx.parent()) {
            for declarator in decl.declarations.iter_mut().skip(1) {
                if let Some(init) = &mut declarator.init
                    && Self::starts_with_plain_assignment(init)
                {
                    Self::compact_sequence(init, ctx);
                }
            }
        }
    }

    fn exit_variable_declarator(
        &mut self,
        decl: &mut VariableDeclarator<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        Self::init_symbol_value(decl, ctx);
        // Per-declarator update of the body-unsafe flag. Catches multi-declarator
        // statements (`var [x=call()] = '', flag = true;`, possibly produced by
        // join-vars) where an earlier declarator runs user code via a
        // destructuring default or non-literal init — the per-statement check
        // would fire too late for subsequent declarators' `init_symbol_value`.
        if Self::in_declarative_prelude(ctx) && !Self::is_declarative_variable_declarator(decl, ctx)
        {
            ctx.state.body_frames.last_mut().hoisted_var_inlining_unsafe = true;
        }
    }

    fn enter_identifier_reference(
        &mut self,
        ident: &mut IdentifierReference<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if let Some(symbol_id) = ctx.scoping().get_reference(ident.reference_id()).symbol_id() {
            ctx.state.symbols.seen_references.set_bit(symbol_id.index());
        }
    }

    fn enter_expression(
        &mut self,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        // Keep the non-inlined IIFE helper off the hot path for non-call expressions.
        if expr.is_call_expression() {
            Self::unwrap_iife_with_local(expr, ctx);
        }
    }

    fn exit_expression(
        &mut self,
        expr: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        Self::exit_expression_impl(expr, ctx);
    }

    fn enter_call_expression(
        &mut self,
        e: &mut CallExpression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if !ctx.is_tree_shake_only() {
            Self::init_iife_parameter_values(e, ctx);
        }
    }

    fn exit_call_expression(
        &mut self,
        e: &mut CallExpression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if !ctx.is_tree_shake_only() {
            Self::substitute_call_expression(e, ctx);
        }
        // Re-evaluate each iteration: peephole folding/inlining may expose a
        // pure-eligible arg shape that `Normalize`'s one-shot pass missed.
        Normalize::set_no_side_effects_to_call_expr(e, ctx);
    }

    fn exit_new_expression(
        &mut self,
        e: &mut NewExpression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if !ctx.is_tree_shake_only() {
            Self::substitute_new_expression(e, ctx);
        }
        Normalize::set_pure_or_no_side_effects_to_new_expr(e, ctx);
    }

    fn exit_object_property(
        &mut self,
        prop: &mut ObjectProperty<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only() {
            return;
        }
        Self::substitute_object_property(prop, ctx);
    }

    fn exit_object_method_property(
        &mut self,
        prop: &mut ObjectMethodProperty<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only() {
            return;
        }
        Self::substitute_object_method_property(prop, ctx);
    }

    fn exit_assignment_target_property(
        &mut self,
        node: &mut AssignmentTargetProperty<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only() {
            return;
        }
        Self::substitute_assignment_target_property(node, ctx);
    }

    fn exit_assignment_target_property_property(
        &mut self,
        prop: &mut AssignmentTargetPropertyProperty<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only() {
            return;
        }
        Self::substitute_assignment_target_property_property(prop, ctx);
    }

    fn exit_binding_property(
        &mut self,
        prop: &mut BindingProperty<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only() {
            return;
        }
        Self::substitute_binding_property(prop, ctx);
    }

    fn exit_method_definition(
        &mut self,
        prop: &mut MethodDefinition<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only() {
            return;
        }
        Self::substitute_method_definition(prop, ctx);
    }

    fn exit_property_definition(
        &mut self,
        prop: &mut PropertyDefinition<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only() {
            return;
        }
        Self::substitute_property_definition(prop, ctx);
    }

    fn exit_accessor_property(
        &mut self,
        prop: &mut AccessorProperty<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only() {
            return;
        }
        Self::substitute_accessor_property(prop, ctx);
    }

    fn exit_member_expression(
        &mut self,
        expr: &mut MemberExpression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only() {
            return;
        }
        Self::convert_to_dotted_properties(expr, ctx);
    }

    fn enter_class_body(
        &mut self,
        _body: &mut ClassBody<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only() {
            return;
        }
        ctx.state.private_member_usage.enter_class();
    }

    fn exit_class_body(
        &mut self,
        body: &mut ClassBody<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only() {
            return;
        }
        Self::remove_dead_code_exit_class_body(body, ctx);
        Self::remove_unused_private_members(body, ctx);
        ctx.state.private_member_usage.exit_class(Self::declared_private_member_names(body));
    }

    fn exit_catch_clause(
        &mut self,
        catch: &mut CatchClause<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only() {
            return;
        }
        Self::substitute_catch_clause(catch, ctx);
    }

    fn exit_private_field_expression(
        &mut self,
        node: &mut PrivateFieldExpression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only() {
            return;
        }
        ctx.state.private_member_usage.record_use(node.field.name);
    }

    fn exit_private_in_expression(
        &mut self,
        node: &mut PrivateInExpression<'a>,
        ctx: &mut TraverseCtx<'a, MinifierState<'a, M>>,
    ) {
        if ctx.is_tree_shake_only() {
            return;
        }
        ctx.state.private_member_usage.record_use(node.left.name);
    }
}

/// Tagged templates own a distinct template object per call site. Dropping a
/// `var` declarator would leave it among the symbol's redeclarations.
#[derive(Default)]
struct FindVarOrTaggedTemplate {
    found: bool,
}

impl FindVarOrTaggedTemplate {
    fn in_expression(expr: &Expression) -> bool {
        let mut visitor = Self::default();
        visitor.visit_expression(expr);
        visitor.found
    }

    fn in_statements(stmts: &[Statement]) -> bool {
        let mut visitor = Self::default();
        for stmt in stmts {
            visitor.visit_statement(stmt);
        }
        visitor.found
    }
}

impl<'a> VisitJs<'a> for FindVarOrTaggedTemplate {
    fn visit_variable_declaration(&mut self, it: &VariableDeclaration<'a>) {
        if it.kind.is_var() {
            self.found = true;
        } else {
            walk_js::walk_variable_declaration(self, it);
        }
    }

    fn visit_tagged_template_expression(&mut self, _it: &TaggedTemplateExpression<'a>) {
        self.found = true;
    }
}
