// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

//! Outlines captured closures into sibling/top-level factory functions when a
//! compiled function has memoized closures that would otherwise share a V8
//! function `Context` with unrelated bindings from other render lifetimes.
//!
//! Unlike the TS implementation, Oxc isolates closures in functions with
//! multi-lifetime captures into factory helpers (`function _temp(a) { return () => a; }`)
//! emitted alongside the compiled function. In V8, every closure lexically
//! nested inside a function shares a single per-invocation `Context` containing
//! all bindings captured by any closure in that scope (and block contexts chain
//! via `previous` to that enclosing `Context`). When independently memoized
//! closures capture different props or downstream closures capture earlier
//! memoized closures, alternating prop updates chain every prior render's
//! `Context` together indefinitely for as long as the component stays mounted.

use rustc_hash::{FxHashMap, FxHashSet};

use oxc_diagnostics::OxcDiagnostic;

use crate::options::PluginOptions;
use crate::react_compiler::entrypoint::program::find_directive_disabling_memoization;
use crate::react_compiler_hir::environment::Environment;
use crate::react_compiler_hir::visitors::{
    each_instruction_value_lvalue, each_instruction_value_operand_with_functions,
    each_pattern_operand, each_terminal_operand,
};
use crate::react_compiler_hir::{
    DeclarationId, EvaluationOrder, FunctionExpressionType, FunctionId, HirFunction, IdentifierId,
    InstructionKind, InstructionValue, ObjectPropertyKey, ObjectPropertyOrSpread,
    ObjectPropertyType, ParamPattern, Pattern, Place, PrunedReactiveScopeBlock, ReactiveBlock,
    ReactiveFunction, ReactiveInstruction, ReactiveScopeBlock, ReactiveStatement, ReactiveTerminal,
    ReactiveTerminalStatement, ReactiveValue, ScopeId, Terminal, contains_hook_or_use,
};
use crate::react_compiler_reactive_scopes::visitors::{
    ReactiveFunctionVisitor, visit_reactive_function,
};

/// Planned factory parameters for each closure (`FunctionExpression` or
/// `ObjectMethod`) in a compiled `ReactiveFunction` that should be outlined.
pub type ClosureOutlinePlan = FxHashMap<FunctionId, Vec<IdentifierId>>;

/// Analyze `func` and return the map of direct closures to outline into factory
/// helpers, along with the ordered captured identifiers to pass as arguments.
///
/// Returns an empty map immediately when `func` has no memoized closures or no
/// shared-context retention hazard (e.g. a single closure or multiple closures
/// confined to the same reactive scope).
pub fn plan_captured_closure_outlining<'a>(
    func: &ReactiveFunction<'a>,
    env: &Environment<'a>,
    fbt_operands: &FxHashSet<IdentifierId>,
    opts: &PluginOptions,
) -> Result<ClosureOutlinePlan, OxcDiagnostic> {
    // Cheap early exit: a retention hazard requires at least one closure inside
    // a surviving reactive scope.
    if !has_memoized_closure(func, env) {
        return Ok(ClosureOutlinePlan::default());
    }

    let (facts, candidates) = analyze_function(func, env, fbt_operands, opts)?;

    // Compute the union of enclosing captures across all direct closures in `func`
    // and the enclosing captures covered by each reactive scope that holds a closure.
    let mut all_enclosing_captures: FxHashSet<DeclarationId> = FxHashSet::default();
    let mut scope_captures: FxHashMap<ScopeId, FxHashSet<DeclarationId>> = FxHashMap::default();

    for candidate in &candidates {
        all_enclosing_captures.extend(candidate.enclosing_captures.iter().copied());
        if let Some(scope_id) = candidate.owner_scope {
            scope_captures
                .entry(scope_id)
                .or_default()
                .extend(candidate.enclosing_captures.iter().copied());
        }
    }

    if all_enclosing_captures.is_empty() {
        return Ok(ClosureOutlinePlan::default());
    }

    // A hazard exists iff some memoized reactive scope containing a closure would
    // retain an enclosing binding that the scope itself does not capture.
    let has_hazard = scope_captures.values().any(|caps| caps.len() < all_enclosing_captures.len());
    if !has_hazard {
        return Ok(ClosureOutlinePlan::default());
    }

    // If every closure in `func` lives in a mount-once reactive scope (zero
    // dependencies), no closure is ever recreated after initial render and no
    // reactive prop can be retained across renders.
    let has_invalidating_closure = candidates.iter().any(|c| {
        c.owner_scope.is_none_or(|scope_id| !env.scopes[scope_id].dependencies.is_empty())
    });
    if !has_invalidating_closure {
        return Ok(ClosureOutlinePlan::default());
    }

    // If every closure lives in an unconditional top-level reactive scope, there
    // is no intervening early exit or conditional control flow between them, and
    // all of those scopes share the exact same immutable root dependency set,
    // they always invalidate together on the same render and cannot retain stale
    // contexts.
    if all_closures_invalidate_together(func, env, &facts, &candidates) {
        return Ok(ClosureOutlinePlan::default());
    }

    let mut selected = vec![false; candidates.len()];

    // Phase A: outline every eligible closure that captures a binding outside its
    // own reactive scope. Removing these from the component's lexical scope
    // eliminates their slots from the component's V8 function `Context`.
    for (idx, candidate) in candidates.iter().enumerate() {
        if candidate.eligible && !candidate.enclosing_captures.is_empty() {
            selected[idx] = true;
        }
    }

    // Phase B: if any ineligible closure still forces an enclosing `Context` to be
    // allocated, also outline eligible memoized closures that only capture
    // block-locals (or nothing) so their V8 `Context.previous` pointer does not
    // chain into that enclosing `Context`.
    let mut remaining_enclosing_captures: FxHashSet<DeclarationId> = FxHashSet::default();
    let mut remaining_scope_captures: FxHashMap<ScopeId, FxHashSet<DeclarationId>> =
        FxHashMap::default();
    for (idx, candidate) in candidates.iter().enumerate() {
        if selected[idx] {
            continue;
        }
        remaining_enclosing_captures.extend(candidate.enclosing_captures.iter().copied());
        if let Some(scope_id) = candidate.owner_scope {
            remaining_scope_captures
                .entry(scope_id)
                .or_default()
                .extend(candidate.enclosing_captures.iter().copied());
        }
    }

    if !remaining_enclosing_captures.is_empty() {
        for (idx, candidate) in candidates.iter().enumerate() {
            if selected[idx] || !candidate.eligible {
                continue;
            }
            if let Some(scope_id) = candidate.owner_scope {
                let covered = remaining_scope_captures.get(&scope_id).map_or(0, FxHashSet::len);
                if covered < remaining_enclosing_captures.len() {
                    selected[idx] = true;
                }
            }
        }
    }

    let mut plan = ClosureOutlinePlan::default();
    for (idx, candidate) in candidates.into_iter().enumerate() {
        if selected[idx] {
            let capture_ids = candidate.free_captures.into_iter().map(|(_, id)| id).collect();
            plan.insert(candidate.func_id, capture_ids);
        }
    }
    Ok(plan)
}

/// Returns `true` when every closure in `func` belongs to an unconditional
/// top-level reactive scope with no intervening control-flow exits or early
/// returns between them, and all of those scopes depend on the exact same set
/// of immutable root bindings (so they always invalidate together).
fn all_closures_invalidate_together(
    func: &ReactiveFunction<'_>,
    env: &Environment<'_>,
    facts: &FunctionFacts,
    candidates: &[ClosureCandidate],
) -> bool {
    let mut target_scopes: FxHashSet<ScopeId> = FxHashSet::default();
    for candidate in candidates {
        let Some(scope_id) = candidate.owner_scope else {
            return false;
        };
        target_scopes.insert(scope_id);
    }
    if target_scopes.len() <= 1 {
        return true;
    }

    // Verify all closure-bearing scopes share the exact same set of immutable
    // root identifier dependencies (no property paths that could be mutated
    // between scopes).
    let mut canonical_deps: Option<Vec<DeclarationId>> = None;
    for &scope_id in &target_scopes {
        let scope = &env.scopes[scope_id];
        let mut deps: Vec<DeclarationId> = Vec::with_capacity(scope.dependencies.len());
        for dep in &scope.dependencies {
            if !dep.path.is_empty() {
                return false;
            }
            let decl_id = env.identifiers[dep.identifier].declaration_id;
            if facts.reassigned_decls.contains(&decl_id) {
                return false;
            }
            deps.push(decl_id);
        }
        deps.sort_unstable();
        deps.dedup();
        match &canonical_deps {
            None => canonical_deps = Some(deps),
            Some(expected) if *expected != deps => return false,
            Some(_) => {}
        }
    }

    // Verify every target scope sits unconditionally at the top level of
    // `func.body` (flattening `PrunedScope` inline) with no intervening terminal
    // or scope early return between the first and last target scope.
    let mut seen_count = 0usize;
    let mut stack: Vec<&ReactiveStatement<'_>> = func.body.iter().rev().collect();
    while let Some(stmt) = stack.pop() {
        match stmt {
            ReactiveStatement::Instruction(_) => {}
            ReactiveStatement::PrunedScope(pruned) => {
                stack.extend(pruned.instructions.iter().rev());
            }
            ReactiveStatement::Scope(scope_block) => {
                if target_scopes.contains(&scope_block.scope) {
                    seen_count += 1;
                }
                if seen_count > 0
                    && seen_count < target_scopes.len()
                    && env.scopes[scope_block.scope].early_return_value.is_some()
                {
                    return false;
                }
            }
            ReactiveStatement::Terminal(_) => {
                if seen_count > 0 && seen_count < target_scopes.len() {
                    return false;
                }
            }
        }
    }

    seen_count == target_scopes.len()
}

// =============================================================================
// Fast pre-check
// =============================================================================

struct HasMemoizedClosureState {
    in_scope: bool,
    found: bool,
}

struct HasMemoizedClosureVisitor<'a, 'e> {
    env: &'e Environment<'a>,
}

impl<'a> ReactiveFunctionVisitor<'a> for HasMemoizedClosureVisitor<'a, '_> {
    type State = HasMemoizedClosureState;

    fn env(&self) -> &Environment<'a> {
        self.env
    }

    fn visit_block(&self, block: &ReactiveBlock<'a>, state: &mut Self::State) {
        if !state.found {
            self.traverse_block(block, state);
        }
    }

    fn visit_scope(&self, scope: &ReactiveScopeBlock<'a>, state: &mut Self::State) {
        if state.found {
            return;
        }
        let prev = state.in_scope;
        state.in_scope = true;
        self.traverse_scope(scope, state);
        state.in_scope = prev;
    }

    fn visit_instruction(&self, instruction: &ReactiveInstruction<'a>, state: &mut Self::State) {
        if !state.found && state.in_scope {
            self.visit_value(instruction.id, &instruction.value, state);
        }
    }

    fn visit_terminal(&self, stmt: &ReactiveTerminalStatement<'a>, state: &mut Self::State) {
        if !state.found {
            self.traverse_terminal(stmt, state);
        }
    }

    fn visit_value(&self, id: EvaluationOrder, value: &ReactiveValue<'a>, state: &mut Self::State) {
        if state.found || !state.in_scope {
            return;
        }
        match value {
            ReactiveValue::Instruction(
                InstructionValue::FunctionExpression { .. } | InstructionValue::ObjectMethod { .. },
            ) => {
                state.found = true;
            }
            ReactiveValue::Instruction(_) => {}
            _ => self.traverse_value(id, value, state),
        }
    }
}

fn has_memoized_closure(func: &ReactiveFunction<'_>, env: &Environment<'_>) -> bool {
    let mut state = HasMemoizedClosureState { in_scope: false, found: false };
    visit_reactive_function(func, &HasMemoizedClosureVisitor { env }, &mut state);
    state.found
}

// =============================================================================
// Single-walk context/immutability analysis and closure candidate collection
// =============================================================================

/// Facts collected in a single forward walk of `ReactiveFunction`, leveraging
/// the lowering + SSA invariant that any captured binding that is reassigned or
/// forward-referenced is lowered as a `Context` variable (`*Context`
/// instructions), while non-context locals are already initialized before
/// closure creation in normal control flow.
#[derive(Default)]
struct FunctionFacts {
    /// Every `DeclarationId` declared in `func` (outside inner closures), mapped
    /// to the innermost `ReactiveStatement::Scope` that owns its lexical
    /// declaration. `scope.declarations` are emitted *before* the scope's `if`
    /// block, so their owning scope is the parent of that reactive scope.
    decl_owner_scope: FxHashMap<DeclarationId, Option<ScopeId>>,
    /// For bindings in `S.declarations`, records `S`.
    scope_decl_of: FxHashMap<DeclarationId, ScopeId>,
    /// Bindings lowered as HIR context variables (reassigned-and-captured locals
    /// or hoisted `const`/`let`/`function` declarations).
    context_decls: FxHashSet<DeclarationId>,
    /// Context variables, `FunctionDeclaration` locals, and scope-declared
    /// `Reassign` targets that have already seen one write; a second write marks
    /// the binding reassigned.
    written_once: FxHashSet<DeclarationId>,
    /// Bindings that are reassigned, updated, uninitialized, redeclared, or
    /// mutated inside a nested closure.
    reassigned_decls: FxHashSet<DeclarationId>,
    /// Bindings written outside their declaring reactive scope (or inside any
    /// nested closure), preventing them from being treated as frozen after that
    /// scope completes.
    written_outside_declaring_scope: FxHashSet<DeclarationId>,
    /// Closure value `DeclarationId`s that codegen cannot replace with a factory
    /// call (hoisted `FunctionDeclaration`s and computed/`"__proto__"` object methods).
    pinned_closure_decls: FxHashSet<DeclarationId>,
}

struct DirectClosure {
    func_id: FunctionId,
    is_arrow: bool,
    owner_scope: Option<ScopeId>,
    instr_lvalue: Option<Place>,
    /// Hoisted context variables whose `StoreContext` already executed in a
    /// dominating position before this closure. Empty for most closures.
    ready_context_decls: Vec<DeclarationId>,
    /// Non-loop reactive scopes that already completed in a dominating position
    /// before this closure.
    completed_scopes: Vec<ScopeId>,
}

struct ClosureCandidate {
    func_id: FunctionId,
    owner_scope: Option<ScopeId>,
    free_captures: Vec<(DeclarationId, IdentifierId)>,
    enclosing_captures: FxHashSet<DeclarationId>,
    eligible: bool,
}

struct InnerClosureInfo {
    free_captures: Vec<(DeclarationId, IdentifierId)>,
    has_forbidden_syntax: bool,
    has_hook_or_use: bool,
}

#[derive(Default)]
struct AnalysisState {
    active_scopes: Vec<ScopeId>,
    loop_depth: usize,
    current_instr_lvalue: Option<Place>,
    ready_context_decls: Vec<DeclarationId>,
    completed_scopes: Vec<ScopeId>,
    facts: FunctionFacts,
    direct_closures: Vec<DirectClosure>,
}

impl AnalysisState {
    fn record_decl(&mut self, decl_id: DeclarationId) {
        self.facts
            .decl_owner_scope
            .entry(decl_id)
            .or_insert_with(|| self.active_scopes.last().copied());
    }

    fn record_write(&mut self, decl_id: DeclarationId) {
        self.record_decl(decl_id);
        if let Some(&declaring_scope) = self.facts.scope_decl_of.get(&decl_id)
            && !self.active_scopes.contains(&declaring_scope)
        {
            self.facts.written_outside_declaring_scope.insert(decl_id);
        }
    }

    fn is_single_scope_init(&mut self, decl_id: DeclarationId) -> bool {
        // `extract_scope_declarations_from_destructuring` and `prune_hoisted_contexts`
        // turn a `const` destructure or hoisted `const` of a `scope.declarations`
        // binding into a single `Reassign` store inside that scope. Any other
        // `Reassign` (params, `for (x of ...)`, loops, writes outside the declaring
        // scope, or repeat writes) is a real reassignment.
        self.loop_depth == 0
            && self
                .facts
                .scope_decl_of
                .get(&decl_id)
                .is_some_and(|s| self.active_scopes.contains(s))
            && self.facts.written_once.insert(decl_id)
    }

    fn push_ready_context(&mut self, decl_id: DeclarationId) {
        if !self.ready_context_decls.contains(&decl_id) {
            self.ready_context_decls.push(decl_id);
        }
    }

    fn record_local_store(&mut self, decl_id: DeclarationId, kind: InstructionKind) {
        self.record_write(decl_id);
        match kind {
            InstructionKind::Reassign if !self.is_single_scope_init(decl_id) => {
                self.facts.reassigned_decls.insert(decl_id);
            }
            InstructionKind::Let | InstructionKind::Function
                if !self.facts.written_once.insert(decl_id) =>
            {
                self.facts.reassigned_decls.insert(decl_id);
            }
            _ => {}
        }
    }

    fn record_closure(&mut self, func_id: FunctionId, is_arrow: bool) {
        self.direct_closures.push(DirectClosure {
            func_id,
            is_arrow,
            owner_scope: self.active_scopes.last().copied(),
            instr_lvalue: self.current_instr_lvalue,
            ready_context_decls: self.ready_context_decls.clone(),
            completed_scopes: self.completed_scopes.clone(),
        });
    }

    fn save_progress(&self) -> (usize, usize) {
        (self.ready_context_decls.len(), self.completed_scopes.len())
    }

    fn restore_progress(&mut self, (ready_len, scopes_len): (usize, usize)) {
        self.ready_context_decls.truncate(ready_len);
        self.completed_scopes.truncate(scopes_len);
    }
}

struct AnalysisVisitor<'a, 'e> {
    env: &'e Environment<'a>,
}

impl<'a> ReactiveFunctionVisitor<'a> for AnalysisVisitor<'a, '_> {
    type State = AnalysisState;

    fn env(&self) -> &Environment<'a> {
        self.env
    }

    fn visit_block(&self, block: &ReactiveBlock<'a>, state: &mut Self::State) {
        let saved = state.save_progress();
        self.traverse_block(block, state);
        state.restore_progress(saved);
    }

    fn visit_pruned_scope(&self, scope: &PrunedReactiveScopeBlock<'a>, state: &mut Self::State) {
        // Pruned scopes emit inline without a block boundary.
        self.traverse_block(&scope.instructions, state);
    }

    fn visit_scope(&self, scope: &ReactiveScopeBlock<'a>, state: &mut Self::State) {
        let parent_scope = state.active_scopes.last().copied();
        let scope_data = &self.env.scopes[scope.scope];
        for (_, decl) in &scope_data.declarations {
            let decl_id = self.env.identifiers[decl.identifier].declaration_id;
            state.facts.decl_owner_scope.entry(decl_id).or_insert(parent_scope);
            state.facts.scope_decl_of.entry(decl_id).or_insert(scope.scope);
        }
        for &reassigned_id in &scope_data.reassignments {
            let decl_id = self.env.identifiers[reassigned_id].declaration_id;
            state.facts.reassigned_decls.insert(decl_id);
            state.facts.written_outside_declaring_scope.insert(decl_id);
        }

        state.active_scopes.push(scope.scope);
        self.traverse_scope(scope, state);
        state.active_scopes.pop();

        // After a reactive scope completes outside a loop, its `declarations`
        // (unless mutated in a closure or written outside the scope) are
        // initialized and immutable for all subsequent statements.
        if state.loop_depth == 0 {
            state.completed_scopes.push(scope.scope);
        }
    }

    fn visit_terminal(&self, stmt: &ReactiveTerminalStatement<'a>, state: &mut Self::State) {
        match &stmt.terminal {
            ReactiveTerminal::While { .. }
            | ReactiveTerminal::DoWhile { .. }
            | ReactiveTerminal::For { .. }
            | ReactiveTerminal::ForIn { .. }
            | ReactiveTerminal::ForOf { .. } => {
                let saved = state.save_progress();
                state.loop_depth += 1;
                self.traverse_terminal(stmt, state);
                state.loop_depth -= 1;
                state.restore_progress(saved);
            }
            ReactiveTerminal::Try { handler_binding, .. } => {
                if let Some(binding) = handler_binding {
                    let decl_id = self.env.identifiers[binding.identifier].declaration_id;
                    state.record_write(decl_id);
                }
                self.traverse_terminal(stmt, state);
            }
            _ => self.traverse_terminal(stmt, state),
        }
    }

    fn visit_instruction(&self, instruction: &ReactiveInstruction<'a>, state: &mut Self::State) {
        let prev_lvalue = state.current_instr_lvalue;
        state.current_instr_lvalue = instruction.lvalue;
        self.visit_value(instruction.id, &instruction.value, state);
        state.current_instr_lvalue = prev_lvalue;

        if let Some(lvalue) = &instruction.lvalue {
            let ident = &self.env.identifiers[lvalue.identifier];
            if ident.name.is_some() {
                state.record_write(ident.declaration_id);
            } else {
                state.record_decl(ident.declaration_id);
            }
        }
    }

    fn visit_value(&self, id: EvaluationOrder, value: &ReactiveValue<'a>, state: &mut Self::State) {
        match value {
            ReactiveValue::Instruction(iv) => match iv {
                InstructionValue::DeclareLocal { lvalue, .. } => {
                    let decl_id = self.env.identifiers[lvalue.place.identifier].declaration_id;
                    state.record_decl(decl_id);
                    if lvalue.kind != InstructionKind::Catch {
                        state.facts.reassigned_decls.insert(decl_id);
                    }
                }
                InstructionValue::DeclareContext { lvalue, .. } => {
                    let decl_id = self.env.identifiers[lvalue.place.identifier].declaration_id;
                    state.record_decl(decl_id);
                    state.facts.context_decls.insert(decl_id);
                    // `prune_hoisted_contexts` already removed `Hoisted*` declarations,
                    // so any remaining `DeclareContext` is an uninitialized `let`.
                    state.facts.reassigned_decls.insert(decl_id);
                }
                InstructionValue::LoadContext { place, .. } => {
                    let decl_id = self.env.identifiers[place.identifier].declaration_id;
                    state.facts.context_decls.insert(decl_id);
                }
                InstructionValue::StoreLocal { lvalue, value: val, .. } => {
                    let decl_id = self.env.identifiers[lvalue.place.identifier].declaration_id;
                    if lvalue.kind == InstructionKind::Function {
                        let val_decl = self.env.identifiers[val.identifier].declaration_id;
                        state.facts.pinned_closure_decls.insert(val_decl);
                    }
                    state.record_local_store(decl_id, lvalue.kind);
                }
                InstructionValue::StoreContext { lvalue, value: val, .. } => {
                    let decl_id = self.env.identifiers[lvalue.place.identifier].declaration_id;
                    state.record_write(decl_id);
                    state.facts.context_decls.insert(decl_id);
                    if lvalue.kind == InstructionKind::Function {
                        let val_decl = self.env.identifiers[val.identifier].declaration_id;
                        state.facts.pinned_closure_decls.insert(val_decl);
                    }
                    match lvalue.kind {
                        InstructionKind::Reassign => {
                            if state.is_single_scope_init(decl_id) {
                                state.push_ready_context(decl_id);
                            } else {
                                state.facts.reassigned_decls.insert(decl_id);
                            }
                        }
                        InstructionKind::Const | InstructionKind::Let => {
                            if state.facts.written_once.insert(decl_id) {
                                state.push_ready_context(decl_id);
                            } else {
                                state.facts.reassigned_decls.insert(decl_id);
                            }
                        }
                        _ => {
                            if !state.facts.written_once.insert(decl_id) {
                                state.facts.reassigned_decls.insert(decl_id);
                            } else if state.loop_depth == 0 {
                                state.push_ready_context(decl_id);
                            }
                        }
                    }
                }
                InstructionValue::Destructure { lvalue, .. } => {
                    for place in each_pattern_operand(&lvalue.pattern) {
                        let decl_id = self.env.identifiers[place.identifier].declaration_id;
                        state.record_local_store(decl_id, lvalue.kind);
                    }
                }
                InstructionValue::PostfixUpdateLocal { lvalue, .. }
                | InstructionValue::PrefixUpdateLocal { lvalue, .. } => {
                    let decl_id = self.env.identifiers[lvalue.identifier].declaration_id;
                    state.record_write(decl_id);
                    state.facts.reassigned_decls.insert(decl_id);
                }
                InstructionValue::PostfixUpdateContext { lvalue, .. }
                | InstructionValue::PrefixUpdateContext { lvalue, .. } => {
                    let decl_id = self.env.identifiers[lvalue.identifier].declaration_id;
                    state.record_write(decl_id);
                    state.facts.context_decls.insert(decl_id);
                    state.facts.reassigned_decls.insert(decl_id);
                }
                InstructionValue::FunctionExpression { lowered_func, expr_type, .. } => {
                    let is_arrow =
                        matches!(expr_type, FunctionExpressionType::ArrowFunctionExpression);
                    state.record_closure(lowered_func.func, is_arrow);
                }
                InstructionValue::ObjectMethod { lowered_func, .. } => {
                    state.record_closure(lowered_func.func, false);
                }
                InstructionValue::ObjectExpression { properties, .. } => {
                    for prop in properties {
                        if let ObjectPropertyOrSpread::Property(obj_prop) = prop
                            && obj_prop.property_type == ObjectPropertyType::Method
                            && !is_static_outlineable_method_key(&obj_prop.key)
                        {
                            let decl_id =
                                self.env.identifiers[obj_prop.place.identifier].declaration_id;
                            state.facts.pinned_closure_decls.insert(decl_id);
                        }
                    }
                }
                _ => {}
            },
            ReactiveValue::LogicalExpression { left, right, .. } => {
                let prev_lvalue = state.current_instr_lvalue.take();
                self.visit_value(id, left, state);
                let saved = state.save_progress();
                self.visit_value(id, right, state);
                state.restore_progress(saved);
                state.current_instr_lvalue = prev_lvalue;
            }
            ReactiveValue::ConditionalExpression { test, consequent, alternate } => {
                let prev_lvalue = state.current_instr_lvalue.take();
                self.visit_value(id, test, state);
                let saved = state.save_progress();
                self.visit_value(id, consequent, state);
                state.restore_progress(saved);
                self.visit_value(id, alternate, state);
                state.restore_progress(saved);
                state.current_instr_lvalue = prev_lvalue;
            }
            ReactiveValue::SequenceExpression { .. } | ReactiveValue::OptionalExpression { .. } => {
                let prev_lvalue = state.current_instr_lvalue.take();
                self.traverse_value(id, value, state);
                state.current_instr_lvalue = prev_lvalue;
            }
        }
    }
}

fn analyze_function<'a>(
    func: &ReactiveFunction<'a>,
    env: &Environment<'a>,
    fbt_operands: &FxHashSet<IdentifierId>,
    opts: &PluginOptions,
) -> Result<(FunctionFacts, Vec<ClosureCandidate>), OxcDiagnostic> {
    let mut state = AnalysisState::default();

    let mut record_entry_binding = |place: &Place| {
        let decl_id = env.identifiers[place.identifier].declaration_id;
        state.facts.decl_owner_scope.entry(decl_id).or_insert(None);
        state.facts.written_once.insert(decl_id);
    };
    if let Some(place) = &func.self_binding {
        record_entry_binding(place);
    }
    for param in &func.params {
        let place = match param {
            ParamPattern::Place(p) => p,
            ParamPattern::Spread(s) => &s.place,
        };
        record_entry_binding(place);
    }

    visit_reactive_function(func, &AnalysisVisitor { env }, &mut state);
    let mut facts = state.facts;
    let direct_closures = state.direct_closures;

    // Analyze each direct closure (and all nested functions inside it) using an
    // explicit worklist so analysis depth never depends on AST nesting depth.
    let mut closure_infos = Vec::with_capacity(direct_closures.len());
    for closure in &direct_closures {
        let info = analyze_inner_closure(
            closure.func_id,
            closure.is_arrow,
            env,
            &facts.decl_owner_scope,
            &mut facts.context_decls,
            &mut facts.reassigned_decls,
            &mut facts.written_outside_declaring_scope,
        )?;
        closure_infos.push(info);
    }

    let mut candidates = Vec::with_capacity(direct_closures.len());
    for (closure, info) in direct_closures.into_iter().zip(closure_infos) {
        let inner_func = &env.functions[closure.func_id];

        let enclosing_captures: FxHashSet<DeclarationId> = info
            .free_captures
            .iter()
            .filter_map(|&(decl_id, _)| {
                let decl_scope = facts.decl_owner_scope.get(&decl_id).copied().flatten();
                (decl_scope != closure.owner_scope).then_some(decl_id)
            })
            .collect();

        let lvalue_decl =
            closure.instr_lvalue.map(|p| env.identifiers[p.identifier].declaration_id);
        let has_opt_out = !opts.ignore_use_no_forget
            && find_directive_disabling_memoization(
                inner_func.directives.iter().filter_map(|d| d.value.as_str()),
                opts.custom_opt_out_directives.as_deref(),
            )
            .is_some();

        let is_fbt = closure.instr_lvalue.is_some_and(|p| fbt_operands.contains(&p.identifier));
        let is_pinned = lvalue_decl.is_some_and(|d| facts.pinned_closure_decls.contains(&d));

        let captures_safe = info.free_captures.iter().all(|&(decl_id, ident_id)| {
            if env.identifiers[ident_id].name.is_none() {
                return false;
            }
            let is_completed_scope_output = facts.scope_decl_of.get(&decl_id).is_some_and(|s| {
                closure.completed_scopes.contains(s)
                    && !facts.written_outside_declaring_scope.contains(&decl_id)
            });
            is_completed_scope_output
                || (!facts.reassigned_decls.contains(&decl_id)
                    && (!facts.context_decls.contains(&decl_id)
                        || closure.ready_context_decls.contains(&decl_id)))
        });

        let eligible = (!inner_func.has_outer_lexical_reference
            || env.allow_outer_lexical_outlining)
            && !has_opt_out
            && !is_fbt
            && !is_pinned
            && !info.has_forbidden_syntax
            && !info.has_hook_or_use
            && captures_safe;

        candidates.push(ClosureCandidate {
            func_id: closure.func_id,
            owner_scope: closure.owner_scope,
            free_captures: info.free_captures,
            enclosing_captures,
            eligible,
        });
    }

    Ok((facts, candidates))
}

pub fn is_static_outlineable_method_key(key: &ObjectPropertyKey<'_>) -> bool {
    match key {
        ObjectPropertyKey::Identifier { name, .. } | ObjectPropertyKey::String { name, .. } => {
            name.as_str() != "__proto__"
        }
        ObjectPropertyKey::Computed { .. } => false,
    }
}

fn analyze_inner_closure(
    root_func_id: FunctionId,
    root_is_arrow: bool,
    env: &Environment<'_>,
    decl_owner_scope: &FxHashMap<DeclarationId, Option<ScopeId>>,
    context_decls: &mut FxHashSet<DeclarationId>,
    reassigned_decls: &mut FxHashSet<DeclarationId>,
    written_outside_declaring_scope: &mut FxHashSet<DeclarationId>,
) -> Result<InnerClosureInfo, OxcDiagnostic> {
    let mut free_captures: Vec<(DeclarationId, IdentifierId)> = Vec::new();
    let mut seen_free: FxHashSet<DeclarationId> = FxHashSet::default();
    let mut has_forbidden_syntax = false;
    let mut has_type_cast = false;

    let mut record_free = |place: &Place| {
        let decl_id = env.identifiers[place.identifier].declaration_id;
        if decl_owner_scope.contains_key(&decl_id) && seen_free.insert(decl_id) {
            free_captures.push((decl_id, place.identifier));
        }
    };

    // Explicit worklist over `root_func_id` and all transitively nested functions.
    let mut worklist: Vec<(FunctionId, bool)> = vec![(root_func_id, root_is_arrow)];
    let mut visited: FxHashSet<FunctionId> = FxHashSet::default();

    while let Some((fn_id, inherits_enclosing_this)) = worklist.pop() {
        if !visited.insert(fn_id) {
            continue;
        }
        let inner: &HirFunction<'_> = &env.functions[fn_id];

        for block in inner.body.blocks.values() {
            for phi in &block.phis {
                for op in phi.operands.values() {
                    record_free(op);
                }
            }

            for &instr_id in &block.instructions {
                let instr = &inner.instructions[instr_id.index()];

                // Memo markers emit no JS code.
                if matches!(
                    instr.value,
                    InstructionValue::StartMemoize { .. } | InstructionValue::FinishMemoize { .. }
                ) {
                    continue;
                }

                // Opaque TS enum declarations may reference outer bindings without
                // exposing them as HIR operands.
                if matches!(instr.value, InstructionValue::TSEnumDeclaration { .. }) {
                    has_forbidden_syntax = true;
                    continue;
                }

                if matches!(instr.value, InstructionValue::TypeCastExpression { .. }) {
                    has_type_cast = true;
                }

                if let InstructionValue::LoadContext { place, .. } = &instr.value {
                    let decl_id = env.identifiers[place.identifier].declaration_id;
                    if decl_owner_scope.contains_key(&decl_id) {
                        context_decls.insert(decl_id);
                    }
                }

                // `<this.Foo />` lowers `this` as a `LoadGlobal("this")`. Inside an
                // arrow function chain, moving it into a sibling factory would bind
                // `this` to the factory instead of the enclosing component.
                if inherits_enclosing_this
                    && let InstructionValue::LoadGlobal { binding, .. } = &instr.value
                    && matches!(binding.name().as_str(), "this" | "arguments" | "super")
                {
                    has_forbidden_syntax = true;
                }

                // Record any writes to outer bindings as closure mutations.
                if !matches!(
                    instr.value,
                    InstructionValue::DeclareLocal { .. } | InstructionValue::DeclareContext { .. }
                ) {
                    for lv in each_instruction_value_lvalue(&instr.value) {
                        let decl_id = env.identifiers[lv.identifier].declaration_id;
                        if decl_owner_scope.contains_key(&decl_id) {
                            reassigned_decls.insert(decl_id);
                            written_outside_declaring_scope.insert(decl_id);
                        }
                    }
                    let lv_decl = env.identifiers[instr.lvalue.identifier].declaration_id;
                    if decl_owner_scope.contains_key(&lv_decl) {
                        reassigned_decls.insert(lv_decl);
                        written_outside_declaring_scope.insert(lv_decl);
                    }
                }

                // Computed keys inside destructuring patterns are runtime reads
                // not yielded by `each_instruction_value_operand_with_functions`.
                if let InstructionValue::Destructure { lvalue, .. } = &instr.value {
                    collect_pattern_computed_keys(&lvalue.pattern, &mut record_free);
                }

                // Recurse into nested closures via worklist instead of trusting
                // `nested.context` alone, so DCE/constant-prop dead captures aren't
                // passed unnecessarily while every live operand is found.
                match &instr.value {
                    InstructionValue::FunctionExpression { lowered_func, expr_type, .. } => {
                        let child_inherits_this = inherits_enclosing_this
                            && matches!(expr_type, FunctionExpressionType::ArrowFunctionExpression);
                        worklist.push((lowered_func.func, child_inherits_this));
                    }
                    InstructionValue::ObjectMethod { lowered_func, .. } => {
                        worklist.push((lowered_func.func, false));
                    }
                    _ => {
                        for op in each_instruction_value_operand_with_functions(
                            &instr.value,
                            &env.functions,
                        ) {
                            record_free(&op);
                        }
                    }
                }
            }

            for op in each_terminal_operand(&block.terminal) {
                record_free(&op);
            }
            if let Terminal::Try { handler_binding: Some(binding), .. } = &block.terminal {
                let decl_id = env.identifiers[binding.identifier].declaration_id;
                if decl_owner_scope.contains_key(&decl_id) {
                    reassigned_decls.insert(decl_id);
                    written_outside_declaring_scope.insert(decl_id);
                }
            }
        }
    }

    // TypeCastExpression preserves an opaque `TSType` AST node (e.g. `typeof x`).
    // Include `context` entries that are still declared in `func` so type queries
    // remain in scope inside the outlined factory.
    if has_type_cast {
        for place in &env.functions[root_func_id].context {
            record_free(place);
        }
    }

    let has_hook_or_use = contains_hook_or_use(&env.functions[root_func_id], env)?;
    Ok(InnerClosureInfo { free_captures, has_forbidden_syntax, has_hook_or_use })
}

fn collect_pattern_computed_keys(pattern: &Pattern<'_>, record: &mut impl FnMut(&Place)) {
    if let Pattern::Object(obj) = pattern {
        for prop in &obj.properties {
            if let ObjectPropertyOrSpread::Property(p) = prop
                && let ObjectPropertyKey::Computed { name, .. } = &p.key
            {
                record(name);
            }
        }
    }
}
