//! Replaces the parameters in a function's expression with the arguments of a call to it.
//!
//! A call evaluates its arguments from left to right and then the body. Once an argument is
//! moved to where its parameter is read, it runs in the middle of the body instead.
//! [`CallArgumentCheck`] walks the body in evaluation order to prove that nothing can tell the
//! difference, and [`PeepholeOptimizations::inline_call_arguments`] then moves the arguments.
//!
//! Used to unwrap an IIFE (`iife.rs`) and to inline functions with several callers
//! (`inline_multi_use.rs`).

use oxc_allocator::{ArenaVec, CloneIn, GetAllocator, TakeIn};
use oxc_ast::ast::*;
use oxc_ast_visit::{VisitJs, VisitJsMut, walk_js, walk_js_mut};
use oxc_ecmascript::side_effects::{MayHaveSideEffects, MayHaveSideEffectsContext};
use oxc_span::GetSpan;
use oxc_syntax::{
    scope::{ScopeFlags, ScopeId},
    symbol::SymbolId,
};

use crate::TraverseCtx;

use super::PeepholeOptimizations;

/// What has to hold for an argument to be evaluated later than its call.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CallArgumentKind {
    /// A primitive literal. Can be copied to every read, in any order.
    Constant,
    /// A binding that is never written, or an initialized `this`. Can be copied to every read, in any
    /// order.
    ///
    /// `is_late` means that code outside the function initializes it, maybe while the function
    /// waits in an `await` or `yield`. It then can't be reordered with one of those.
    Stable { is_late: bool },
    /// A new function. Can be created at any point, but only once.
    Function,
    /// Anything else. Must be evaluated once, and not reordered with a conflicting operation.
    Ordered { has_side_effects: bool },
}

/// The facts about one argument that decide where it can move.
///
/// Kept apart from the AST so that calls can be judged after the walk that found them.
#[derive(Clone, Copy)]
pub struct CallArgument {
    pub kind: CallArgumentKind,
    /// Whether `argument()` calls the same function with the same `this` as `parameter()`.
    is_plain_callee: bool,
    /// Contains `await` or `yield`, during which late bindings can be initialized.
    may_suspend: bool,
    /// Moving the value could give an anonymous function a name that `keep_names` protects.
    needs_name_kept: bool,
}

impl CallArgument {
    const MISSING: Self = Self {
        kind: CallArgumentKind::Constant,
        is_plain_callee: false,
        may_suspend: false,
        needs_name_kept: false,
    };

    /// `scope_id` contains the call. `in_field_initializer` is whether that runs when a class is
    /// constructed instead of when the function around it runs.
    pub fn new<'a>(
        argument: &Expression<'a>,
        scope_id: ScopeId,
        in_field_initializer: bool,
        ctx: &TraverseCtx<'a>,
    ) -> Self {
        let mut is_plain_callee = false;
        let kind = match argument {
            Expression::Identifier(ident) => {
                is_plain_callee = ident.name != "eval";
                PeepholeOptimizations::stable_read(ident, in_field_initializer, ctx).unwrap_or_else(
                    || CallArgumentKind::Ordered {
                        has_side_effects: argument.may_have_side_effects(ctx),
                    },
                )
            }
            Expression::ThisExpression(_) if !may_initialize_this(scope_id, ctx) => {
                CallArgumentKind::Stable { is_late: false }
            }
            Expression::FunctionExpression(_) | Expression::ArrowFunctionExpression(_) => {
                is_plain_callee = true;
                CallArgumentKind::Function
            }
            _ if PeepholeOptimizations::is_pure_primitive_literal(argument)
                || argument.is_no_substitution_template() =>
            {
                CallArgumentKind::Constant
            }
            _ => {
                CallArgumentKind::Ordered { has_side_effects: argument.may_have_side_effects(ctx) }
            }
        };
        let needs_name_kept = ctx.is_expression_whose_name_needs_to_be_kept(argument);
        let mut suspension = SuspensionFinder { found: false };
        if kind == (CallArgumentKind::Ordered { has_side_effects: true }) {
            suspension.visit_expression(argument);
        }
        Self { kind, is_plain_callee, may_suspend: suspension.found, needs_name_kept }
    }

    fn is_ordered(self) -> bool {
        matches!(self.kind, CallArgumentKind::Ordered { .. })
    }

    /// Whether the body can read the argument several times.
    pub fn can_be_copied(self) -> bool {
        matches!(self.kind, CallArgumentKind::Constant | CallArgumentKind::Stable { .. })
    }

    pub fn has_side_effects(self) -> bool {
        self.kind == CallArgumentKind::Ordered { has_side_effects: true }
    }
}

impl<'a> PeepholeOptimizations {
    /// Return [`CallArgumentKind::Stable`] if `ident` reads the same value no matter when the
    /// function that contains it evaluates it.
    fn stable_read(
        ident: &IdentifierReference<'a>,
        in_field_initializer: bool,
        ctx: &TraverseCtx<'a>,
    ) -> Option<CallArgumentKind> {
        let scoping = ctx.scoping();
        let reference = scoping.get_reference(ident.reference_id());
        let symbol_id = reference.symbol_id()?;
        let flags = scoping.symbol_flags(symbol_id);
        let binding_scope = scoping.symbol_scope_id(symbol_id);
        let is_root = binding_scope == scoping.root_scope_id();
        if ctx.state.symbols.references(symbol_id).has_writes()
            || flags.is_import()
            || (is_root && ctx.source_type().is_script())
            || ctx.state.symbols.is_implicitly_observable(symbol_id)
            || !scoping.symbol_redeclarations(symbol_id).is_empty()
        {
            return None;
        }
        let is_late = if flags.is_function() {
            // Outside its block, a sloppy function is `undefined` until the block runs.
            if !scoping.scope_flags(binding_scope).is_strict_mode() {
                return None;
            }
            false
        } else {
            in_field_initializer
                || Self::read_crosses_function_boundary(reference.scope_id(), binding_scope, ctx)
        };
        // Any call could resume a generator that initializes the binding. Module code can only
        // continue while this function is suspended.
        (!is_late || is_root).then_some(CallArgumentKind::Stable { is_late })
    }

    /// Replace every read of `params` in `body` with its argument. Reports nothing about the
    /// arguments left behind: the caller must keep their effects or drop them.
    ///
    /// Only call this when [`CallArgumentCheck::reads`] accepted the call, with
    /// `ctx.current_scope_id()` set to the scope of the call.
    pub(super) fn inline_call_arguments(
        params: &[SymbolId],
        reads: &[u32],
        arguments: &mut [Argument<'a>],
        body: &mut Expression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if reads.iter().any(|&reads| reads > 0) {
            CallArgumentInliner { params, reads, arguments, ctx }.visit_expression(body);
        }
        // The body has copies of these. Don't also keep the original for its effects.
        for (argument, &reads) in arguments.iter_mut().zip(reads) {
            let argument = argument.to_expression_mut();
            if reads > 0
                && matches!(argument, Expression::Identifier(_) | Expression::ThisExpression(_))
            {
                let void_0 = Expression::new_void_0(argument.span(), ctx);
                ctx.replace_expression(argument, void_0);
            }
        }
    }
}

/// Whether `this` could be uninitialized in `scope_id` until some call runs `super()`, maybe in a
/// closure.
fn may_initialize_this(scope_id: ScopeId, ctx: &TraverseCtx<'_>) -> bool {
    let scoping = ctx.scoping();
    let mut flags = scoping.scope_ancestors(scope_id).map(|scope_id| scoping.scope_flags(scope_id));
    flags
        .find(|flags| flags.is_function() && !flags.is_arrow())
        .is_some_and(ScopeFlags::is_constructor)
}

/// How the operations evaluated so far restrict the arguments that can still be moved past them.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Barrier {
    None,
    /// Read something that an argument with side effects could change.
    Read,
    /// May have changed something that any argument could read.
    Effect,
}

/// Checks in evaluation order that each argument can replace the reads of its parameter.
pub struct CallArgumentCheck<'a, 's> {
    params: &'s [SymbolId],
    arguments: &'s [CallArgument],
    in_field_initializer: bool,
    ctx: &'s TraverseCtx<'a>,
    reads: ArenaVec<'a, u32>,
    /// An argument may suspend the function, so late bindings are not stable.
    may_suspend: bool,
    barrier: Barrier,
    /// The current expression may be skipped.
    is_conditional: bool,
    /// Inside the callee of a pure call, which is dropped without its effects when unused.
    in_pure_callee: bool,
    /// Inside a class, where only constants are safe from name capture and `this` changes.
    in_class: bool,
    in_function: bool,
    rejected: bool,
}

impl<'a, 's> CallArgumentCheck<'a, 's> {
    /// Return how often `body` reads each parameter, or `None` if the call must stay.
    pub fn reads(
        params: &'s [SymbolId],
        arguments: &'s [CallArgument],
        body: &Expression<'a>,
        in_field_initializer: bool,
        ctx: &'s TraverseCtx<'a>,
    ) -> Option<ArenaVec<'a, u32>> {
        let mut check = Self {
            params,
            arguments,
            in_field_initializer,
            ctx,
            reads: ArenaVec::from_iter_in(params.iter().map(|_| 0), ctx),
            may_suspend: arguments.iter().any(|argument| argument.may_suspend),
            barrier: Barrier::None,
            is_conditional: false,
            in_pure_callee: false,
            in_class: false,
            in_function: false,
            rejected: false,
        };
        check.visit_expression(body);
        // The effects of an argument that is never read stay in front of the body. An earlier
        // argument that moved into the body would then run after them.
        let mut moved = false;
        for index in 0..arguments.len() {
            let argument = check.argument(index);
            if check.reads.get(index).is_some_and(|&reads| reads > 0) {
                moved |= argument.is_ordered();
            } else if moved && argument.has_side_effects() {
                return None;
            }
        }
        (!check.rejected).then_some(check.reads)
    }

    fn argument(&self, index: usize) -> CallArgument {
        let mut argument = self.arguments.get(index).copied().unwrap_or(CallArgument::MISSING);
        if self.may_suspend && argument.kind == (CallArgumentKind::Stable { is_late: true }) {
            argument.kind = CallArgumentKind::Ordered { has_side_effects: false };
        }
        argument
    }

    fn param_index(&self, ident: &IdentifierReference<'a>) -> Option<usize> {
        let symbol_id = self.ctx.scoping().get_reference(ident.reference_id()).symbol_id()?;
        self.params.iter().position(|&param| param == symbol_id)
    }

    fn read_param(&mut self, index: usize) {
        self.reads[index] += 1;
        let argument = self.argument(index);
        let allowed = !self.in_function
            && !argument.needs_name_kept
            && match argument.kind {
                CallArgumentKind::Constant => true,
                CallArgumentKind::Stable { .. } => !self.in_class,
                CallArgumentKind::Function => self.reads[index] == 1 && !self.in_class,
                CallArgumentKind::Ordered { has_side_effects } => {
                    self.reads[index] == 1
                        && if has_side_effects {
                            self.barrier == Barrier::None
                                && !self.is_conditional
                                && !self.in_pure_callee
                        } else {
                            self.barrier <= Barrier::Read
                        }
                        && !self.swaps_with_later_argument(index, has_side_effects)
                }
            };
        self.rejected |= !allowed;
    }

    /// Whether an argument after `index` was already evaluated and must not be.
    fn swaps_with_later_argument(&self, index: usize, has_side_effects: bool) -> bool {
        (index + 1..self.reads.len()).any(|later| {
            let argument = self.argument(later);
            self.reads[later] > 0
                && argument.is_ordered()
                && (has_side_effects || argument.has_side_effects())
        })
    }

    fn read_identifier(&mut self, ident: &IdentifierReference<'a>) {
        if let Some(index) = self.param_index(ident) {
            self.read_param(index);
            return;
        }
        match PeepholeOptimizations::stable_read(ident, self.in_field_initializer, self.ctx) {
            Some(CallArgumentKind::Stable { is_late }) => self.read_stable(is_late),
            _ if ident.may_have_side_effects(self.ctx) => self.raise(Barrier::Effect),
            _ => self.raise(Barrier::Read),
        }
    }

    fn read_stable(&mut self, is_late: bool) {
        if is_late && self.may_suspend {
            self.raise(Barrier::Read);
        }
    }

    fn raise(&mut self, barrier: Barrier) {
        self.barrier = self.barrier.max(barrier);
    }

    fn visit_conditionally(&mut self, visit: impl FnOnce(&mut Self)) {
        let was_conditional = std::mem::replace(&mut self.is_conditional, true);
        visit(self);
        self.is_conditional = was_conditional;
    }

    fn visit_member_object(&mut self, object: &Expression<'a>, optional: bool) {
        self.visit_expression(object);
        // The rest of the chain is skipped with this link. `ChainExpression` resets it.
        self.is_conditional |= optional;
    }

    fn visit_callee(&mut self, callee: &Expression<'a>, is_pure: bool) {
        let before = self.reads.iter().sum::<u32>();
        if let Expression::Identifier(ident) = callee
            && let Some(index) = self.param_index(ident)
        {
            self.rejected |= !self.argument(index).is_plain_callee;
        }
        let was_in_pure_callee = self.in_pure_callee;
        self.in_pure_callee |= is_pure && self.ctx.annotations();
        self.visit_expression(callee);
        self.in_pure_callee = was_in_pure_callee;
        // `manual_pure_functions` matches the callee by name, so its name must not change.
        self.rejected |= !self.ctx.options().treeshake.manual_pure_functions.is_empty()
            && before != self.reads.iter().sum::<u32>();
    }
}

impl<'a> VisitJs<'a> for CallArgumentCheck<'a, '_> {
    fn visit_expression(&mut self, expr: &Expression<'a>) {
        if self.rejected {
            return;
        }
        match expr {
            Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
            | Expression::NumericLiteral(_)
            | Expression::BigIntLiteral(_)
            | Expression::RegExpLiteral(_)
            | Expression::StringLiteral(_)
            | Expression::ImportMeta(_)
            | Expression::NewTarget(_) => {}
            Expression::Identifier(ident) => self.read_identifier(ident),
            Expression::ThisExpression(_) => {
                if may_initialize_this(self.ctx.current_scope_id(), self.ctx) {
                    self.raise(Barrier::Read);
                }
            }
            Expression::FunctionExpression(_) | Expression::ArrowFunctionExpression(_) => {
                let was_in_function = std::mem::replace(&mut self.in_function, true);
                let barrier = self.barrier;
                walk_js::walk_expression(self, expr);
                self.barrier = barrier;
                self.in_function = was_in_function;
            }
            Expression::StaticMemberExpression(_)
            | Expression::ComputedMemberExpression(_)
            | Expression::PrivateFieldExpression(_)
            | Expression::CallExpression(_)
            | Expression::NewExpression(_) => walk_js::walk_expression(self, expr),
            Expression::ChainExpression(_) => {
                let was_conditional = self.is_conditional;
                walk_js::walk_expression(self, expr);
                self.is_conditional = was_conditional;
            }
            Expression::BinaryExpression(binary) => {
                self.visit_expression(&binary.left);
                self.visit_expression(&binary.right);
                // Other operators can call `valueOf`, or throw.
                let is_pure = matches!(
                    binary.operator,
                    BinaryOperator::StrictEquality | BinaryOperator::StrictInequality
                ) || (binary.operator.is_equality()
                    && (binary.left.is_null_or_undefined() || binary.right.is_null_or_undefined()));
                if !is_pure {
                    self.raise(Barrier::Effect);
                }
            }
            Expression::LogicalExpression(logical) => {
                self.visit_expression(&logical.left);
                self.visit_conditionally(|check| check.visit_expression(&logical.right));
            }
            Expression::ConditionalExpression(conditional) => {
                self.visit_expression(&conditional.test);
                self.visit_conditionally(|check| {
                    check.visit_expression(&conditional.consequent);
                    check.visit_expression(&conditional.alternate);
                });
            }
            Expression::UnaryExpression(unary) => {
                if let Expression::Identifier(ident) = &unary.argument
                    && let Some(index) = self.param_index(ident)
                {
                    // `typeof missing` doesn't throw and `delete param` isn't a read.
                    self.rejected |= unary.operator.is_delete()
                        || (unary.operator.is_typeof() && self.argument(index).is_ordered());
                }
                self.visit_expression(&unary.argument);
                if !matches!(
                    unary.operator,
                    UnaryOperator::LogicalNot | UnaryOperator::Void | UnaryOperator::Typeof
                ) {
                    self.raise(Barrier::Effect);
                }
            }
            Expression::SequenceExpression(sequence) => {
                self.visit_expressions(&sequence.expressions);
            }
            Expression::ArrayExpression(array) => {
                self.visit_array_expression_elements(&array.elements);
            }
            Expression::ObjectExpression(object) => {
                self.visit_object_property_kinds(&object.properties);
            }
            Expression::TemplateLiteral(template) => {
                for expr in &template.expressions {
                    self.visit_expression(expr);
                    self.raise(Barrier::Effect);
                }
            }
            Expression::AssignmentExpression(assignment)
                if !assignment.left.is_assignment_target_pattern() =>
            {
                match &assignment.left {
                    AssignmentTarget::AssignmentTargetIdentifier(ident) => {
                        self.visit_identifier_reference(ident);
                        self.raise(Barrier::Read);
                    }
                    target => {
                        if let Some(member) = target.as_member_expression() {
                            self.visit_expression(member.object());
                        }
                        if let AssignmentTarget::ComputedMemberExpression(member) = target {
                            self.visit_expression(&member.expression);
                        }
                        if !assignment.operator.is_assign() {
                            self.raise(Barrier::Effect);
                        }
                    }
                }
                if assignment.operator.is_logical() {
                    self.visit_conditionally(|check| check.visit_expression(&assignment.right));
                } else {
                    self.visit_expression(&assignment.right);
                }
                self.raise(Barrier::Effect);
            }
            // Don't model the evaluation order of anything else.
            _ => {
                self.raise(Barrier::Effect);
                let was_in_class = self.in_class;
                self.in_class |= matches!(expr, Expression::ClassExpression(_));
                walk_js::walk_expression(self, expr);
                self.in_class = was_in_class;
            }
        }
    }

    // `ChainExpression` reaches members and calls without going through `visit_expression`.
    fn visit_static_member_expression(&mut self, member: &StaticMemberExpression<'a>) {
        self.visit_member_object(&member.object, member.optional);
        self.raise(Barrier::Effect);
    }

    fn visit_computed_member_expression(&mut self, member: &ComputedMemberExpression<'a>) {
        self.visit_member_object(&member.object, member.optional);
        self.visit_expression(&member.expression);
        self.raise(Barrier::Effect);
    }

    fn visit_private_field_expression(&mut self, member: &PrivateFieldExpression<'a>) {
        self.visit_member_object(&member.object, member.optional);
        self.raise(Barrier::Effect);
    }

    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        self.visit_callee(&call.callee, call.pure);
        self.is_conditional |= call.optional;
        self.visit_arguments(&call.arguments);
        self.raise(Barrier::Effect);
    }

    fn visit_new_expression(&mut self, new: &NewExpression<'a>) {
        self.visit_callee(&new.callee, new.pure);
        self.visit_arguments(&new.arguments);
        self.raise(Barrier::Effect);
    }

    fn visit_spread_element(&mut self, spread: &SpreadElement<'a>) {
        self.visit_expression(&spread.argument);
        self.raise(Barrier::Effect);
    }

    fn visit_property_key(&mut self, key: &PropertyKey<'a>) {
        if let Some(expr) = key.as_expression() {
            self.visit_expression(expr);
            self.raise(Barrier::Effect);
        }
    }

    fn visit_function(&mut self, function: &Function<'a>, flags: ScopeFlags) {
        let was_in_function = std::mem::replace(&mut self.in_function, true);
        walk_js::walk_function(self, function, flags);
        self.in_function = was_in_function;
    }

    /// Reads go through `visit_expression`, so this is a write or an unknown use.
    fn visit_identifier_reference(&mut self, ident: &IdentifierReference<'a>) {
        self.rejected |= self.param_index(ident).is_some();
    }
}

struct CallArgumentInliner<'a, 'b> {
    params: &'b [SymbolId],
    reads: &'b [u32],
    arguments: &'b mut [Argument<'a>],
    ctx: &'b mut TraverseCtx<'a>,
}

impl<'a> VisitJsMut<'a> for CallArgumentInliner<'a, '_> {
    fn visit_expression(&mut self, expr: &mut Expression<'a>) {
        let Expression::Identifier(ident) = expr else {
            walk_js_mut::walk_expression(self, expr);
            return;
        };
        let reference = self.ctx.scoping().get_reference(ident.reference_id());
        let flags = reference.flags();
        let Some(param) = reference.symbol_id() else { return };
        let Some(index) = self.params.iter().position(|&symbol_id| symbol_id == param) else {
            return;
        };
        let span = ident.span;
        let argument = match self.arguments.get_mut(index).map(Argument::to_expression_mut) {
            None => Expression::new_void_0(span, self.ctx),
            // Even one read needs a copy, because the parameter's reference decides the flags.
            Some(Expression::Identifier(argument)) => {
                if let Some(symbol_id) =
                    self.ctx.scoping().get_reference(argument.reference_id()).symbol_id()
                {
                    self.ctx.state.symbols.copy_member_write_effect(param, symbol_id);
                }
                self.ctx.copy_identifier(argument, flags)
            }
            Some(Expression::ThisExpression(this)) => {
                Expression::new_this_expression(this.span, self.ctx)
            }
            // Only a constant can be read more than once, and it has no references to copy.
            Some(argument) if self.reads[index] > 1 => argument.clone_in(self.ctx.allocator()),
            Some(argument) => argument.take_in(self.ctx),
        };
        self.ctx.replace_expression(expr, argument);
    }

    fn visit_object_property(&mut self, property: &mut ObjectProperty<'a>) {
        walk_js_mut::walk_object_property(self, property);
        PeepholeOptimizations::expand_renamed_shorthand(property, self.ctx);
    }

    // `CallArgumentCheck` rejected every read in a nested function.
    fn visit_function(&mut self, _: &mut Function<'a>, _: ScopeFlags) {}

    fn visit_arrow_function_expression(&mut self, _: &mut ArrowFunctionExpression<'a>) {}
}

struct SuspensionFinder {
    found: bool,
}

impl<'a> VisitJs<'a> for SuspensionFinder {
    fn visit_expression(&mut self, expr: &Expression<'a>) {
        self.found |=
            matches!(expr, Expression::AwaitExpression(_) | Expression::YieldExpression(_));
        if !self.found {
            walk_js::walk_expression(self, expr);
        }
    }

    fn visit_function(&mut self, _: &Function<'a>, _: ScopeFlags) {}

    fn visit_arrow_function_expression(&mut self, _: &ArrowFunctionExpression<'a>) {}
}
