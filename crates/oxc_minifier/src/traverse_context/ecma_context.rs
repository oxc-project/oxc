#[cfg(debug_assertions)]
use std::panic::Location;

use oxc_allocator::{BitSet, GetAllocator, ReplaceWith};
use oxc_ast::ast::*;
use oxc_compat::{ESFeature, EngineTargets};
use oxc_ecmascript::{
    GlobalContext,
    constant_evaluation::{
        ConstantEvaluationCtx, ConstantValue, ValueType, binary_operation_evaluate_value,
    },
    side_effects::{
        MayHaveSideEffects, MayHaveSideEffectsContext, PropertyReadSideEffects, is_pure_function,
    },
};
use oxc_semantic::{IsGlobalReference, SymbolId};
use oxc_span::Span;
use oxc_str::{Ident, format_str};
use oxc_syntax::{
    node::NodeId,
    reference::{Reference, ReferenceFlags, ReferenceId},
    scope::{ScopeFlags, ScopeId},
    symbol::SymbolFlags,
};

use crate::{
    generated::ancestor::Ancestor,
    options::CompressOptions,
    state::{MinifierState, Mode},
    symbol_metadata::MemberWriteEffect,
    symbol_value::{FreshValueKind, InitializedValue, SymbolValue, ValueOrigin},
};

use oxc_ast_visit::Visit;

use super::{TraverseCtx, dropped_subtree_collector::DroppedSubtreeCollector};
#[cfg(debug_assertions)]
use crate::{oracle_journal::ReferenceEventKind, symbol_value::ReferenceCounts};

impl<'a, M: Mode> GlobalContext<'a> for TraverseCtx<'a, MinifierState<'a, M>> {
    fn is_global_reference(&self, ident: &IdentifierReference<'_>) -> bool {
        ident.is_global_reference(self.scoping())
    }

    fn get_constant_value_for_reference_id(
        &self,
        reference_id: ReferenceId,
    ) -> Option<ConstantValue<'a>> {
        self.tracked_value_for_reference_id(reference_id)?.initialized_constant().cloned()
    }

    fn value_type_for_reference_id(&self, reference_id: ReferenceId) -> Option<ValueType> {
        let value = self.tracked_value_for_reference_id(reference_id)?;
        value
            .stable_primitive_type()
            .or_else(|| value.initialized_constant().map(ConstantValue::value_type))
    }
}

impl<'a, M: Mode> MayHaveSideEffectsContext<'a> for TraverseCtx<'a, MinifierState<'a, M>> {
    fn engine_targets(&self) -> Option<&EngineTargets> {
        Some(&self.options().target)
    }

    fn annotations(&self) -> bool {
        self.options().treeshake.annotations
    }

    fn manual_pure_functions(&self, callee: &Expression) -> bool {
        let pure_functions = &self.options().treeshake.manual_pure_functions;
        if pure_functions.is_empty() {
            return false;
        }
        is_pure_function(callee, pure_functions)
    }

    fn property_read_side_effects(&self) -> PropertyReadSideEffects {
        self.options().treeshake.property_read_side_effects
    }

    fn property_write_side_effects(&self) -> bool {
        self.options().treeshake.property_write_side_effects
    }

    fn unknown_global_side_effects(&self) -> bool {
        self.options().treeshake.unknown_global_side_effects
    }
}

impl<'a, M: Mode> ConstantEvaluationCtx<'a> for TraverseCtx<'a, MinifierState<'a, M>> {}

impl<'a, M: Mode> TraverseCtx<'a, MinifierState<'a, M>> {
    pub fn options(&self) -> &CompressOptions {
        self.state.options()
    }

    /// Loosely check whether target engines support a feature for syntax generation.
    ///
    /// This follows [`oxc_compat::EngineTargets::has_feature`] semantics. Side-effect analysis uses
    /// the stricter [`oxc_compat::EngineTargets::supports_es_feature`] capability query instead.
    #[inline]
    pub fn supports_feature(&self, feature: ESFeature) -> bool {
        !self.options().target.has_feature(feature)
    }

    pub fn source_type(&self) -> SourceType {
        self.state.source_type()
    }

    /// Whether this run removes dead code without applying size-only rewrites.
    #[expect(clippy::unused_self)]
    pub fn is_tree_shake_only(&self) -> bool {
        M::TREE_SHAKE_ONLY
    }

    /// Whether `Normalize` should seed persistent member-write metadata for a
    /// consumer enabled by this configuration.
    pub fn should_track_member_write_effects(&self) -> bool {
        self.state.should_track_member_write_effects()
    }

    pub fn is_global_reference(&self, ident: &IdentifierReference<'a>) -> bool {
        ident.is_global_reference(self.scoping())
    }

    #[inline]
    fn tracked_value_for_reference_id(
        &self,
        reference_id: ReferenceId,
    ) -> Option<&SymbolValue<'a>> {
        let symbol_id = self.scoping().get_reference(reference_id).symbol_id()?;
        if self.state.symbols.references(symbol_id).has_writes() {
            return None;
        }
        // `references` recorded the read.
        self.state.symbols.value_after_references(symbol_id)
    }

    pub fn eval_binary(&self, e: &BinaryExpression<'a>) -> Option<Expression<'a>> {
        if e.may_have_side_effects(self) {
            None
        } else {
            let v = self.eval_binary_operation(e.operator, &e.left, &e.right)?;
            // Bail instead of materializing the shadow-safe division form:
            // replacing `0 / 0` with `0 / 0` would set the changed flag on
            // every pass and the fixed-point loop would never converge. The
            // other `eval_binary_operation` callers fold bitwise operators
            // only, whose results are always finite, so the guard lives here.
            if let ConstantValue::Number(n) = &v
                && self.non_finite_global_shadowed(*n)
            {
                return None;
            }
            Some(self.value_to_expr(e.span, v))
        }
    }

    pub fn eval_binary_operation(
        &self,
        operator: BinaryOperator,
        left: &Expression<'a>,
        right: &Expression<'a>,
    ) -> Option<ConstantValue<'a>> {
        binary_operation_evaluate_value(operator, left, right, self)
    }

    /// Whether materializing `n` prints a global name (`NaN`, `Infinity`)
    /// that a binding in the current scope chain captures: in
    /// `function f() { let NaN = 1; return 0 / 0; }`, folding the division
    /// to a NaN literal makes `f` return `1`.
    fn non_finite_global_shadowed(&self, n: f64) -> bool {
        let name = if n.is_nan() {
            "NaN"
        } else if n.is_infinite() {
            "Infinity"
        } else {
            return false;
        };
        self.scoping().find_binding(self.scoping.current_scope_id(), name.into()).is_some()
    }

    /// `NaN` → `0 / 0`, `Infinity` → `1 / 0`, `-Infinity` → `-1 / 0`: the
    /// same value with no capturable name attached. Used when a non-finite
    /// constant must be materialized where its global name is shadowed.
    fn non_finite_to_division_expr(&self, span: Span, n: f64) -> Expression<'a> {
        let numerator = if n.is_nan() { 0.0 } else { 1.0 };
        let mut left = Expression::new_numeric_literal(span, numerator, None, self);
        if n == f64::NEG_INFINITY {
            left = Expression::new_unary_expression(span, UnaryOperator::UnaryNegation, left, self);
        }
        let right = Expression::new_numeric_literal(span, 0.0, None, self);
        Expression::new_binary_expression(span, left, BinaryOperator::Division, right, self)
    }

    pub fn value_to_expr(&self, span: Span, value: ConstantValue<'a>) -> Expression<'a> {
        match value {
            ConstantValue::Number(n) => {
                if !n.is_finite() && self.non_finite_global_shadowed(n) {
                    return self.non_finite_to_division_expr(span, n);
                }
                Expression::new_numeric_literal(span, n, None, self)
            }
            ConstantValue::BigInt(bigint) => {
                let value = format_str!(self.allocator(), "{bigint}");
                Expression::new_big_int_literal(span, value, None, self)
            }
            ConstantValue::String(s) => Expression::new_string_literal(span, s, None, self),
            ConstantValue::Boolean(b) => Expression::new_boolean_literal(span, b, self),
            ConstantValue::Undefined => Expression::new_void_0(span, self),
            ConstantValue::Null => Expression::new_null_literal(span, self),
        }
    }

    pub fn is_expression_undefined(&self, expr: &Expression) -> bool {
        match expr {
            Expression::Identifier(ident) if self.is_identifier_undefined(ident) => true,
            Expression::UnaryExpression(e) if e.operator.is_void() && e.argument.is_number() => {
                true
            }
            _ => false,
        }
    }

    #[inline]
    pub fn is_identifier_undefined(&self, ident: &IdentifierReference) -> bool {
        ident.name == "undefined" && ident.is_global_reference(self.scoping())
    }

    pub fn init_value(
        &mut self,
        symbol_id: SymbolId,
        value: Option<InitializedValue<'a>>,
        kind: FreshValueKind,
        falsy_init: bool,
        implicit_undefined_source: bool,
        origin: ValueOrigin,
    ) {
        let references = self.state.symbols.usage(symbol_id);

        let scope_id = self.scoping().symbol_scope_id(symbol_id);
        let scope_flags = self.scoping().scope_flags(scope_id);
        // Declaration traversal is source-ordered, but a nested function can
        // consume the first declaration's facts before a later declaration of
        // the same symbol is visited. Disable every declaration-derived fact
        // from the outset instead of trying to repair an already-consumed value.
        let has_multiple_value_declarations = self
            .scoping()
            .symbol_redeclarations(symbol_id)
            .iter()
            .filter(|declaration| declaration.flags.is_value())
            .nth(1)
            .is_some();

        // `value` is the value-context value, `None` when withheld (e.g. a hoisted
        // `var` past a dirty prelude). Capture before it's moved just below.
        let value_withheld = value.is_none();
        let initialized_value =
            if has_multiple_value_declarations || scope_flags.contains(ScopeFlags::DirectEval) {
                None
            } else {
                value
            };

        // `boolean_falsy` (see `SymbolValue::boolean_falsy`) gated to a sound subset:
        // one value declaration, no resolved writes, outside a direct-`eval` scope,
        // and not a script's top-level global (another script could reassign it, so
        // a 0 in-module write count doesn't prove write-once).
        let boolean_falsy = if has_multiple_value_declarations {
            false
        } else {
            falsy_init
                && value_withheld
                && !references.has_writes()
                && !scope_flags.contains(ScopeFlags::DirectEval)
                && !(self.source_type().is_script() && scope_id == self.scoping().root_scope_id())
        };

        // See `SymbolValue::implicit_undefined` — only meaningful when the
        // recorded constant is the implicit `undefined` of an uninitialized
        // binding or a direct alias of one.
        let implicit_undefined = implicit_undefined_source
            && matches!(
                initialized_value,
                Some(InitializedValue::Constant(ConstantValue::Undefined))
            );

        let origin = match origin {
            ValueOrigin::InertClass { .. }
                if references.has_writes() || scope_flags.contains_direct_eval() =>
            {
                ValueOrigin::Other
            }
            _ => origin,
        };
        let symbol_value = SymbolValue {
            origin,
            initialized_value,
            implicit_undefined,
            written: references.has_writes(),
            kind: if has_multiple_value_declarations { FreshValueKind::None } else { kind },
            boolean_falsy,
        };
        self.state.symbols.init_value(symbol_id, symbol_value);
    }

    /// Like `Scoping::symbol_is_mutated`, including writes dropped during this pass.
    #[inline]
    pub fn symbol_is_mutated(&self, symbol_id: SymbolId) -> bool {
        let scoping = self.scoping();
        if scoping.symbol_flags(symbol_id).is_const_variable() {
            return false;
        }
        self.state.symbols.mark_pass_start_counts_queried(symbol_id);
        // Scoping retains dropped references until the pass flush. A live write
        // is conclusive, and matching counts rule out any dropped writes.
        let usage = self.state.symbols.usage(symbol_id);
        let mutated = usage.has_writes()
            || (usage.live_count() != scoping.get_resolved_reference_ids(symbol_id).len()
                && scoping.symbol_is_mutated(symbol_id));
        debug_assert_eq!(mutated, scoping.symbol_is_mutated(symbol_id));
        mutated
    }

    /// Count the resolved references to `symbol_id` that are still live, by
    /// walking `Scoping`. Only the debug check below uses this; everything else
    /// reads the usage table.
    ///
    /// Scoping keeps references dropped earlier in this pass until the pass
    /// finishes, so skip them here.
    #[cfg(debug_assertions)]
    fn current_reference_counts(&self, symbol_id: SymbolId) -> ReferenceCounts {
        let mut references = ReferenceCounts::default();
        let removed_references = &self.state.pass_changes.removed_references;
        for &reference_id in self.scoping().get_resolved_reference_ids(symbol_id) {
            if !removed_references.contains(reference_id.index()) {
                references.record(self.scoping().get_reference(reference_id).flags());
            }
        }
        references
    }

    /// Debug-only check that `symbol_id`'s reference counts are current. Call
    /// it before a decision that relies on how many reads a binding has.
    ///
    /// A read missing from the counts lets an unused or single-use check fire
    /// on a binding that is still read. A read that stays counted after it was
    /// dropped delays the optimization to a later pass.
    #[inline]
    pub fn debug_assert_reference_counts_current(&self, symbol_id: SymbolId) {
        #[cfg(not(debug_assertions))]
        let _ = (self, symbol_id);

        #[cfg(debug_assertions)]
        {
            let current = self.current_reference_counts(symbol_id);
            let counted = self.state.symbols.usage_untracked(symbol_id);
            assert!(
                counted == current,
                "reference counts for `{}` are stale in {}: counted {counted:?}, current \
                 {current:?}. A site minted a bound reference or added `Read` to one without \
                 `create_read_reference` or `set_assignment_operator`. Its references:{}",
                self.scoping().symbol_name(symbol_id),
                self.state.oracle_journal.pass(),
                self.state.oracle_journal.describe_symbol_references(self.scoping(), symbol_id),
            );
        }
    }

    /// If two expressions are equal.
    /// Special case `undefined` == `void 0`
    pub fn expr_eq(&self, a: &Expression<'a>, b: &Expression<'a>) -> bool {
        use oxc_span::ContentEq;
        a.content_eq(b) || (self.is_expression_undefined(a) && self.is_expression_undefined(b))
    }

    // https://github.com/evanw/esbuild/blob/v0.24.2/internal/js_ast/js_ast_helpers.go#L2641
    pub fn string_to_equivalent_number_value(s: &str) -> Option<f64> {
        if s.is_empty() {
            return None;
        }
        let mut is_negative = false;
        let mut int_value = 0i32;
        let mut start = 0;
        let bytes = s.as_bytes();
        if bytes[0] == b'-' && s.len() > 1 {
            is_negative = true;
            start += 1;
        }
        if bytes[start] == b'0' && s.len() > 1 {
            return None;
        }
        for b in &bytes[start..] {
            if !b.is_ascii_digit() {
                return None;
            }
            int_value = int_value.checked_mul(10).and_then(|v| {
                let n = i32::from(b & 15);
                if is_negative { v.checked_sub(n) } else { v.checked_add(n) }
            })?;
        }
        Some(f64::from(int_value))
    }

    /// Whether the closest function scope is created by an async generator
    pub fn is_closest_function_scope_an_async_generator(&self) -> bool {
        self.ancestors()
            .find_map(|ancestor| match ancestor {
                Ancestor::FunctionBody(body) => Some(*body.r#async() && *body.generator()),
                Ancestor::ArrowFunctionExpressionBody(_) => Some(false),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// Whether the assignment expression needs to be kept to preserve the name
    pub fn is_expression_whose_name_needs_to_be_kept(&self, expr: &Expression) -> bool {
        let options = &self.options().keep_names;
        if !options.class && !options.function {
            return false;
        }
        if !expr.is_anonymous_function_definition() {
            return false;
        }
        let is_class = matches!(expr, Expression::ClassExpression(_));
        (options.class && is_class) || (options.function && !is_class)
    }

    pub(crate) fn dissolve_iife_scope(&mut self, scope_id: ScopeId) {
        self.scoping
            .scoping_mut()
            .scope_flags_mut(scope_id)
            .remove(ScopeFlags::Function | ScopeFlags::Arrow);
    }

    /// Construct a [`DroppedSubtreeCollector`] borrowing the per-pass change accumulator.
    /// Used by the `replace_*` / `drop_*` helpers.
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    fn dropped_subtree_collector(&mut self) -> DroppedSubtreeCollector<'a, '_, M> {
        DroppedSubtreeCollector::new(
            &mut self.state.pass_changes,
            &mut self.state.symbols,
            self.scoping.scoping(),
            #[cfg(debug_assertions)]
            &mut self.state.oracle_journal,
            #[cfg(debug_assertions)]
            Location::caller(),
        )
    }

    /// Record a regenerated `var` at `span` as another declaration of
    /// `symbol_id`.
    pub fn add_var_redeclaration(&mut self, symbol_id: SymbolId, span: Span) {
        self.scoping.scoping_mut().add_symbol_redeclaration(
            symbol_id,
            SymbolFlags::FunctionScopedVariable,
            NodeId::DUMMY,
            span,
        );
    }

    /// Add `Read` to a write reference that now also reads its binding.
    ///
    /// Counts the new read in the usage table, which
    /// [`DroppedSubtreeCollector`] lowers when the replaced read is dropped.
    /// Private: callers change an assignment's operator through
    /// [`Self::set_assignment_operator`] or build one with
    /// [`Self::new_assignment_expression`], which call this for them.
    #[cfg_attr(debug_assertions, track_caller)]
    fn mark_reference_as_read(&mut self, reference_id: ReferenceId) {
        let reference = self.scoping.scoping_mut().get_reference_mut(reference_id);
        if reference.flags().is_read() {
            return;
        }
        #[cfg(debug_assertions)]
        self.state.oracle_journal.record_reference(
            reference_id,
            ReferenceEventKind::MarkedRead,
            Location::caller(),
        );
        reference.flags_mut().insert(ReferenceFlags::Read);
        if let Some(symbol_id) = reference.symbol_id() {
            self.state.symbols.record_read(symbol_id);
        }
    }

    #[cfg_attr(debug_assertions, track_caller)]
    pub(crate) fn replace_static_write_object(
        &mut self,
        member: &mut StaticMemberExpression<'a>,
        object: Expression<'a>,
    ) {
        if let Expression::Identifier(ident) = &object {
            let reference_id = ident.reference_id();
            let reference = self.scoping.scoping_mut().get_reference_mut(reference_id);
            if let Some(symbol_id) = reference.symbol_id() {
                if !reference.flags().is_member_write_target() {
                    #[cfg(debug_assertions)]
                    self.state.oracle_journal.record_reference(
                        reference_id,
                        ReferenceEventKind::MarkedMemberWriteTarget,
                        Location::caller(),
                    );
                    let old_flags = reference.flags();
                    reference.flags_mut().insert(ReferenceFlags::MemberWriteTarget);
                    self.state.symbols.reflag_reference(symbol_id, old_flags, reference.flags());
                }
                if member.property.name == "__proto__" {
                    self.state.symbols.record_member_write_effect(
                        symbol_id,
                        MemberWriteEffect::MayMutatePrototype,
                    );
                }
            }
        }
        self.replace_expression(&mut member.object, object);
    }

    /// Record that an assignment with `operator` now reads `target`, when the
    /// operator reads it.
    ///
    /// A compound or logical operator (`+=`, `||=`, `??=`) reads the target
    /// before writing it. An identifier target gets `Read`, so later passes
    /// don't see it as write-only and delete the assignment (#21546). A member
    /// target's base symbol is added to the member-write hazard set: Normalize
    /// only saw the plain-`=` source shape, and the default-mode drop of
    /// write-only property assignments must not remove a sibling plain write
    /// whose value the formed read observes.
    #[cfg_attr(debug_assertions, track_caller)]
    fn mark_assignment_target_read_by(
        &mut self,
        target: &AssignmentTarget<'a>,
        operator: AssignmentOperator,
    ) {
        if operator == AssignmentOperator::Assign {
            return;
        }
        let object = match target {
            AssignmentTarget::AssignmentTargetIdentifier(id) => {
                self.mark_reference_as_read(id.reference_id());
                return;
            }
            AssignmentTarget::StaticMemberExpression(e) => &e.object,
            AssignmentTarget::ComputedMemberExpression(e) => &e.object,
            AssignmentTarget::PrivateFieldExpression(e) => &e.object,
            _ => return,
        };
        if let Expression::Identifier(ident) = object
            && let Some(symbol_id) = self.scoping().get_reference(ident.reference_id()).symbol_id()
        {
            self.state.symbols.record_member_write_effect(symbol_id, MemberWriteEffect::Hazard);
        }
    }

    /// Set the operator of an existing assignment, keeping its target's flags
    /// in sync.
    ///
    /// Use this instead of writing `expr.operator` directly. When the new
    /// operator reads the target (`a = a || b` → `a ||= b`), the target gets
    /// `Read` and, for member targets, the member-write hazard. Doesn't signal
    /// a change: the caller's `replace_*` or `notice_change` does.
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn set_assignment_operator(
        &mut self,
        expr: &mut AssignmentExpression<'a>,
        operator: AssignmentOperator,
    ) {
        self.mark_assignment_target_read_by(&expr.left, operator);
        expr.operator = operator;
    }

    /// Build an assignment expression, keeping its target's flags in sync.
    ///
    /// Use this instead of `Expression::new_assignment_expression`. When
    /// `operator` reads the target, `left` gets `Read` and, for member targets,
    /// the member-write hazard, as in [`Self::set_assignment_operator`].
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn new_assignment_expression(
        &mut self,
        span: Span,
        operator: AssignmentOperator,
        left: AssignmentTarget<'a>,
        right: Expression<'a>,
    ) -> Expression<'a> {
        self.mark_assignment_target_read_by(&left, operator);
        Expression::new_assignment_expression(span, operator, left, right, self)
    }

    /// Whether no resolved reference to `symbol_id` is left in the AST,
    /// counting references dropped earlier in this pass as gone.
    ///
    /// Scoping keeps dropped references until the pass finishes, so
    /// `Scoping::symbol_is_unused` only sees them leave on the next pass. The
    /// usage table drops them at once. Bindings without a value this pass
    /// still ask scoping, as before the table existed.
    #[inline]
    pub fn symbol_has_no_live_references(&self, symbol_id: SymbolId) -> bool {
        self.debug_assert_reference_counts_current(symbol_id);
        if self.state.symbols.value(symbol_id).is_some() {
            self.state.symbols.usage(symbol_id).is_unused()
        } else {
            self.scoping_symbol_is_unused(symbol_id)
        }
    }

    // `Scoping`'s per-symbol reference queries. Peephole code must use these
    // instead of calling `Scoping` directly: `Scoping` keeps the references
    // dropped this pass until the flush, so the next pass may answer
    // differently, and these record the read for the fixed-point loop (see
    // `docs/CORRECTNESS.md#demand-driven-passes`).

    /// `Scoping::symbol_is_unused`.
    #[inline]
    pub fn scoping_symbol_is_unused(&self, symbol_id: SymbolId) -> bool {
        self.state.symbols.mark_pass_start_counts_queried(symbol_id);
        self.scoping().symbol_is_unused(symbol_id)
    }

    /// `Scoping::get_resolved_reference_ids`, for a caller that only compares
    /// their number with zero, one or two, or matches a single reference.
    #[inline]
    pub fn scoping_reference_ids_for_count(&self, symbol_id: SymbolId) -> &[ReferenceId] {
        self.state.symbols.mark_pass_start_counts_queried(symbol_id);
        self.scoping().get_resolved_reference_ids(symbol_id)
    }

    /// `Scoping::get_resolved_reference_ids`.
    #[inline]
    pub fn scoping_reference_ids(&self, symbol_id: SymbolId) -> &[ReferenceId] {
        self.state.symbols.mark_pass_start_references_queried(symbol_id);
        self.scoping().get_resolved_reference_ids(symbol_id)
    }

    /// `Scoping::get_resolved_references`.
    #[inline]
    pub fn scoping_references(
        &self,
        symbol_id: SymbolId,
    ) -> impl DoubleEndedIterator<Item = &Reference> + '_ {
        self.state.symbols.mark_pass_start_references_queried(symbol_id);
        self.scoping().get_resolved_references(symbol_id)
    }

    /// `Scoping::get_resolved_references`, for a caller that only checks
    /// whether any reference writes the symbol.
    #[inline]
    pub fn scoping_references_for_writes(
        &self,
        symbol_id: SymbolId,
    ) -> impl DoubleEndedIterator<Item = &Reference> + '_ {
        self.state.symbols.mark_pass_start_counts_queried(symbol_id);
        self.scoping().get_resolved_references(symbol_id)
    }

    /// Create a read reference to `name`, bound to `symbol_id` when given, and
    /// count it in the binding's reference counts.
    ///
    /// Use it to give a copied identifier its own reference (`clone_in` leaves
    /// `reference_id` unset).
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn create_read_reference(
        &mut self,
        name: Ident<'_>,
        symbol_id: Option<SymbolId>,
    ) -> ReferenceId {
        self.create_reference(name, symbol_id, ReferenceFlags::Read)
    }

    #[cfg_attr(debug_assertions, track_caller)]
    pub(crate) fn create_reference(
        &mut self,
        name: Ident<'_>,
        symbol_id: Option<SymbolId>,
        flags: ReferenceFlags,
    ) -> ReferenceId {
        let reference_id = self.scoping.create_reference(name, symbol_id, flags);
        let removed = &mut self.state.pass_changes.removed_references;
        if reference_id.index() >= removed.capacity() {
            let capacity = (reference_id.index() + 1).next_power_of_two();
            let mut grown = BitSet::new_in(capacity, self.ast.allocator());
            grown.union(removed);
            *removed = grown;
            #[cfg(debug_assertions)]
            {
                self.state.oracle_live_references = BitSet::new_in(capacity, self.ast.allocator());
            }
        }
        #[cfg(debug_assertions)]
        self.state.oracle_journal.record_reference(
            reference_id,
            ReferenceEventKind::Minted,
            Location::caller(),
        );
        if let Some(symbol_id) = symbol_id {
            self.state.symbols.record_reference(symbol_id, flags);
        }
        reference_id
    }

    pub(crate) fn make_iife_parameter_lexical(&mut self, symbol_id: SymbolId, scope_id: ScopeId) {
        let scoping = self.scoping.scoping_mut();
        let from = scoping.symbol_scope_id(symbol_id);
        if from != scope_id {
            scoping.move_binding_by_symbol_id(from, scope_id, symbol_id);
        }
        *scoping.symbol_flags_mut(symbol_id) = SymbolFlags::BlockScopedVariable;
    }

    pub(crate) fn rename_local_binding(&mut self, symbol_id: SymbolId, base: &str) -> Ident<'a> {
        let name = self.scoping.generate_uid_name(base, self.ast.allocator());
        let scoping = self.scoping.scoping_mut();
        scoping.rename_symbol(symbol_id, scoping.symbol_scope_id(symbol_id), name);
        name
    }

    pub(crate) fn promote_iife_binding(
        &mut self,
        id: &BindingIdentifier<'a>,
        base: &str,
    ) -> Ident<'a> {
        let symbol_id = id.symbol_id();
        let name = self.rename_local_binding(symbol_id, base);
        let frame = self.state.body_frames.last_mut();
        let scoping = self.scoping.scoping_mut();
        let from = scoping.symbol_scope_id(symbol_id);
        scoping.move_binding_by_symbol_id(from, frame.scope_id, symbol_id);
        *scoping.symbol_flags_mut(symbol_id) = SymbolFlags::FunctionScopedVariable;

        let span = id.span;
        let vars = frame.iife_vars.get_or_insert_with(|| {
            VariableDeclaration::boxed(span, VariableDeclarationKind::Var, [], false, &self.ast)
        });
        let binding =
            BindingPattern::new_binding_identifier_with_symbol_id(span, name, symbol_id, &self.ast);
        vars.declarations
            .push(VariableDeclarator::new(span, binding, None, None, false, &self.ast));
        name
    }

    pub(crate) fn new_local_assignment(
        &mut self,
        span: Span,
        name: Ident<'a>,
        symbol_id: SymbolId,
        value: Expression<'a>,
    ) -> Expression<'a> {
        let reference_id = self.create_reference(name, Some(symbol_id), ReferenceFlags::Write);
        let target = AssignmentTarget::new_assignment_target_identifier_with_reference_id(
            span,
            name,
            reference_id,
            self,
        );
        self.new_assignment_expression(span, AssignmentOperator::Assign, target, value)
    }

    #[cfg_attr(debug_assertions, track_caller)]
    pub(crate) fn replace_identifier_read(
        &mut self,
        ident: &mut IdentifierReference<'a>,
        name: Ident<'a>,
        symbol_id: SymbolId,
    ) {
        let flags = self.scoping().get_reference(ident.reference_id()).flags();
        debug_assert!(flags.is_read() && !flags.is_write());
        self.dropped_subtree_collector().visit_identifier_reference(ident);
        ident.name = name;
        ident.reference_id.set(Some(self.create_reference(name, Some(symbol_id), flags)));
        self.notice_change();
    }

    /// Build `name` as an identifier expression with a fresh read reference,
    /// bound to `symbol_id` when given (see [`Self::create_read_reference`]).
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn new_read_identifier(
        &mut self,
        span: Span,
        name: Ident<'a>,
        symbol_id: Option<SymbolId>,
    ) -> Expression<'a> {
        let reference_id = self.create_read_reference(name, symbol_id);
        Expression::new_identifier_with_reference_id(span, name, reference_id, self)
    }

    /// Replace an expression slot. Marks the pass as having mutated the AST.
    ///
    /// Prefer this over a direct `*slot = new;` and [`Self::notice_change`] pair —
    /// the typed helper keeps dropped-subtree bookkeeping, the slot update,
    /// and the pass revisit request together.
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn replace_expression(&mut self, slot: &mut Expression<'a>, new: Expression<'a>) {
        self.dropped_subtree_collector().visit_expression(slot);
        *slot = new;
        self.state.record_ast_change();
    }

    /// Replace an expression slot with a value built from the owned old expression.
    ///
    /// Prefer this over `take_in` followed by [`Self::replace_expression`]. It avoids
    /// leaving a dummy node in the arena. The closure must report any discarded
    /// subtrees through the `drop_*` helpers; values moved into its result are not dropped.
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn replace_expression_with(
        &mut self,
        slot: &mut Expression<'a>,
        replacer: impl FnOnce(Expression<'a>, &mut Self) -> Expression<'a>,
    ) {
        let ctx = &mut *self;
        slot.replace_with(|old| replacer(old, ctx));
        self.state.record_ast_change();
    }

    /// Rewrite a known conditional, moving its branches without building dummy expressions.
    /// As with [`Self::replace_expression_with`], report only the discarded subtrees.
    #[inline]
    pub fn replace_conditional_with(
        &mut self,
        slot: &mut Expression<'a>,
        replacer: impl FnOnce(ConditionalExpression<'a>, &mut Self) -> Expression<'a>,
    ) {
        self.replace_expression_with(slot, |old, ctx| {
            let Expression::ConditionalExpression(cond) = old else { unreachable!() };
            replacer(cond.unbox(), ctx)
        });
    }

    /// Replace a statement slot. Marks the pass as having mutated the AST.
    ///
    /// Prefer this over a direct `*slot = new;` and [`Self::notice_change`] pair —
    /// the typed helper keeps dropped-subtree bookkeeping, the slot update,
    /// and the pass revisit request together.
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn replace_statement(&mut self, slot: &mut Statement<'a>, new: Statement<'a>) {
        self.dropped_subtree_collector().visit_statement(slot);
        *slot = new;
        self.state.record_ast_change();
    }

    /// Replace a statement slot without requesting another pass.
    ///
    /// Only for rewrites the rest of the current pass fully consumes: every
    /// node that could react to the new shape has not exited yet, and the
    /// rewrite changes no fact that already-visited nodes read (resolved
    /// references, symbol values, side effects). Dropped-subtree bookkeeping
    /// still runs, so the caller must not drop any references.
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn replace_statement_settled(&mut self, slot: &mut Statement<'a>, new: Statement<'a>) {
        self.dropped_subtree_collector().visit_statement(slot);
        *slot = new;
    }

    /// Replace a statement slot with a value built from the owned old statement.
    ///
    /// Prefer this over `take_in` followed by [`Self::replace_statement`]. It avoids
    /// leaving a dummy node in the arena. The closure must report any discarded
    /// subtrees through the `drop_*` helpers; values moved into its result are not dropped.
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn replace_statement_with(
        &mut self,
        slot: &mut Statement<'a>,
        replacer: impl FnOnce(Statement<'a>, &mut Self) -> Statement<'a>,
    ) {
        let ctx = &mut *self;
        slot.replace_with(|old| replacer(old, ctx));
        self.state.record_ast_change();
    }

    /// Replace an assignment-target-property slot. Marks the pass as having mutated the AST.
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn replace_assignment_target_property(
        &mut self,
        slot: &mut AssignmentTargetProperty<'a>,
        new: AssignmentTargetProperty<'a>,
    ) {
        self.dropped_subtree_collector().visit_assignment_target_property(slot);
        *slot = new;
        self.state.record_ast_change();
    }

    /// Replace a property-key slot. Marks the pass as having mutated the AST.
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn replace_property_key(&mut self, slot: &mut PropertyKey<'a>, new: PropertyKey<'a>) {
        self.dropped_subtree_collector().visit_property_key(slot);
        *slot = new;
        self.state.record_ast_change();
    }

    /// Replace a `for-in` / `for-of` statement's `left` slot. Same contract
    /// as `replace_expression`.
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn replace_for_statement_left(
        &mut self,
        slot: &mut ForStatementLeft<'a>,
        new: ForStatementLeft<'a>,
    ) {
        self.dropped_subtree_collector().visit_for_statement_left(slot);
        *slot = new;
        self.state.record_ast_change();
    }

    /// Mark the pass as having mutated the AST in place (operand swap, in-place
    /// field flip, collection element removal, etc.) where no slot replacement
    /// happened. Prefer the `replace_*` helpers when the mutation IS a slot
    /// replacement.
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn notice_change(&mut self) {
        self.state.record_ast_change();
    }

    /// Discard the write side of an assignment whose value is retained.
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn drop_assignment_target(&mut self, target: &AssignmentTarget<'a>) {
        self.dropped_subtree_collector().visit_assignment_target(target);
        self.state.record_ast_change();
    }

    /// Mark an expression subtree as about to be dropped (popped from a collection,
    /// taken out of an Option, etc.). Walks the subtree to record dead references
    /// and dropped direct-eval calls into the per-pass `PassChanges` accumulator.
    ///
    /// Use this helper at every site where a subtree is being removed from the AST
    /// without an immediate slot-replacement helper (e.g. inside a `retain_mut`
    /// predicate, before `field = None`, after `vec.pop()`).
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn drop_expression(&mut self, expr: &Expression<'a>) {
        self.dropped_subtree_collector().visit_expression(expr);
        self.state.record_ast_change();
    }

    /// Mark a statement subtree as about to be dropped. Same contract as
    /// `drop_expression`.
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn drop_statement(&mut self, stmt: &Statement<'a>) {
        self.dropped_subtree_collector().visit_statement(stmt);
        self.state.record_ast_change();
    }

    /// Mark an object property subtree as about to be dropped. Same contract as
    /// `drop_expression`.
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn drop_object_property(&mut self, property: &ObjectPropertyKind<'a>) {
        self.dropped_subtree_collector().visit_object_property_kind(property);
        self.state.record_ast_change();
    }

    /// Mark a class element subtree as about to be dropped. Same contract as
    /// `drop_expression`.
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn drop_class_element(&mut self, element: &ClassElement<'a>) {
        self.dropped_subtree_collector().visit_class_element(element);
        self.state.record_ast_change();
    }

    /// Mark a variable declarator as about to be dropped. Walks the whole
    /// declarator — binding pattern, TS type annotation (which can contain
    /// references, e.g. computed keys in a type literal), and init if still
    /// attached. Same contract as `drop_expression`. If the init is kept
    /// alive elsewhere, `take()` it out of the declarator before calling this.
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn drop_variable_declarator(&mut self, decl: &VariableDeclarator<'a>) {
        self.dropped_subtree_collector().visit_variable_declarator(decl);
        if let BindingPattern::BindingIdentifier(id) = &decl.id {
            let symbol_id = id.symbol_id();
            if self.scoping().symbol_flags(symbol_id).contains(SymbolFlags::BlockScopedVariable)
                && self.scoping().symbol_redeclarations(symbol_id).is_empty()
            {
                let scope_id = self.scoping().symbol_scope_id(symbol_id);
                self.scoping.scoping_mut().remove_binding(scope_id, id.name);
            }
        }
        self.state.record_ast_change();
    }

    /// Mark a switch case subtree as about to be dropped. Walks the entire case —
    /// test expression (if present) and all statements in the consequent. Same contract
    /// as `drop_expression`. Use this helper when removing a case from a switch statement's
    /// case vector to properly notify the scope tracking system about dropped references.
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn drop_switch_case(&mut self, switch_case: &SwitchCase<'a>) {
        self.dropped_subtree_collector().visit_switch_case(switch_case);
        self.state.record_ast_change();
        if self.is_tree_shake_only() {
            // Removing a case can change the enclosing switch or function's
            // shape without changing a tracked symbol fact.
            self.state.request_late_rewrite();
        }
    }
}
