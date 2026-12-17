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
    InstructionKind, InstructionValue, NonLocalBinding, ObjectPropertyKey, ObjectPropertyOrSpread,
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

    let facts = collect_function_facts(func, env)?;
    let candidates = collect_closure_candidates(func, env, fbt_operands, opts, &facts);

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
/// of immutable single-write root bindings (so they always invalidate together).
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
            if !is_single_write_immutable(decl_id, facts) {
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
// Pass 1: Function-wide declaration, write, and nested-closure analysis
// =============================================================================

struct FunctionFacts {
    /// Every `DeclarationId` declared in the compiled function (outside inner closures).
    outer_declared: FxHashSet<DeclarationId>,
    /// The innermost `ReactiveStatement::Scope` that owns each binding's lexical
    /// declaration. Note: `scope.declarations` are emitted *before* the scope's
    /// `if` block, so their owning scope is the parent of that reactive scope.
    decl_owner_scope: FxHashMap<DeclarationId, Option<ScopeId>>,
    /// For bindings in `S.declarations`, records `S`.
    scope_decl_of: FxHashMap<DeclarationId, ScopeId>,
    /// Total number of write sites in `func` for each `DeclarationId`.
    write_counts: FxHashMap<DeclarationId, usize>,
    /// Bindings mutated by `++`/`--` or listed in `scope.reassignments`.
    updated_decls: FxHashSet<DeclarationId>,
    /// Bindings in `S.declarations` that are also written outside `S`.
    written_outside_declaring_scope: FxHashSet<DeclarationId>,
    /// Outer bindings written inside any nested function expression / object method.
    mutated_in_closure: FxHashSet<DeclarationId>,
    /// Value `DeclarationId`s consumed by `StoreLocal`/`StoreContext` with
    /// `InstructionKind::Function` (emitted as hoisted `FunctionDeclaration`s).
    function_decl_value_decls: FxHashSet<DeclarationId>,
    /// `ObjectMethod` lvalue `DeclarationId`s attached to computed or `"__proto__"` keys.
    unoutlineable_object_method_decls: FxHashSet<DeclarationId>,
    /// Per direct closure analysis results.
    closure_infos: FxHashMap<FunctionId, InnerClosureInfo>,
}

struct InnerClosureInfo {
    free_captures: Vec<(DeclarationId, IdentifierId)>,
    has_forbidden_syntax: bool,
    has_hook_or_use: bool,
}

struct ScopeDeclState {
    active_scopes: Vec<ScopeId>,
    facts: FunctionFacts,
}

struct ScopeDeclVisitor<'a, 'e> {
    env: &'e Environment<'a>,
}

impl<'a> ReactiveFunctionVisitor<'a> for ScopeDeclVisitor<'a, '_> {
    type State = ScopeDeclState;

    fn env(&self) -> &Environment<'a> {
        self.env
    }

    fn visit_instruction(&self, _instruction: &ReactiveInstruction<'a>, _state: &mut Self::State) {}

    fn visit_value(
        &self,
        _id: EvaluationOrder,
        _value: &ReactiveValue<'a>,
        _state: &mut Self::State,
    ) {
    }

    fn visit_scope(&self, scope: &ReactiveScopeBlock<'a>, state: &mut Self::State) {
        let parent_scope = state.active_scopes.last().copied();
        let scope_data = &self.env.scopes[scope.scope];
        for (_, decl) in &scope_data.declarations {
            let decl_id = self.env.identifiers[decl.identifier].declaration_id;
            state.facts.outer_declared.insert(decl_id);
            state.facts.decl_owner_scope.entry(decl_id).or_insert(parent_scope);
            state.facts.scope_decl_of.entry(decl_id).or_insert(scope.scope);
        }
        for &reassigned_id in &scope_data.reassignments {
            let decl_id = self.env.identifiers[reassigned_id].declaration_id;
            state.facts.updated_decls.insert(decl_id);
        }
        state.active_scopes.push(scope.scope);
        self.traverse_scope(scope, state);
        state.active_scopes.pop();
    }
}

struct FunctionFactsState {
    active_scopes: Vec<ScopeId>,
    facts: FunctionFacts,
    direct_closures: Vec<(FunctionId, bool)>,
}

struct FunctionFactsVisitor<'a, 'e> {
    env: &'e Environment<'a>,
}

impl<'a> ReactiveFunctionVisitor<'a> for FunctionFactsVisitor<'a, '_> {
    type State = FunctionFactsState;

    fn env(&self) -> &Environment<'a> {
        self.env
    }

    fn visit_scope(&self, scope: &ReactiveScopeBlock<'a>, state: &mut Self::State) {
        state.active_scopes.push(scope.scope);
        self.traverse_scope(scope, state);
        state.active_scopes.pop();
    }

    fn visit_terminal(&self, stmt: &ReactiveTerminalStatement<'a>, state: &mut Self::State) {
        if let ReactiveTerminal::Try { handler_binding: Some(binding), .. } = &stmt.terminal {
            let decl_id = self.env.identifiers[binding.identifier].declaration_id;
            record_write(decl_id, &state.active_scopes, &mut state.facts);
        }
        self.traverse_terminal(stmt, state);
    }

    fn visit_instruction(&self, instruction: &ReactiveInstruction<'a>, state: &mut Self::State) {
        self.visit_value(instruction.id, &instruction.value, state);
        if let Some(lvalue) = &instruction.lvalue {
            let ident = &self.env.identifiers[lvalue.identifier];
            let decl_id = ident.declaration_id;
            state.facts.outer_declared.insert(decl_id);
            state
                .facts
                .decl_owner_scope
                .entry(decl_id)
                .or_insert_with(|| state.active_scopes.last().copied());
            if ident.name.is_some() {
                record_write(decl_id, &state.active_scopes, &mut state.facts);
            }
        }
    }

    fn visit_value(&self, id: EvaluationOrder, value: &ReactiveValue<'a>, state: &mut Self::State) {
        match value {
            ReactiveValue::Instruction(iv) => match iv {
                InstructionValue::DeclareLocal { lvalue, .. }
                | InstructionValue::DeclareContext { lvalue, .. } => {
                    let decl_id = self.env.identifiers[lvalue.place.identifier].declaration_id;
                    state.facts.outer_declared.insert(decl_id);
                    state
                        .facts
                        .decl_owner_scope
                        .entry(decl_id)
                        .or_insert_with(|| state.active_scopes.last().copied());
                }
                InstructionValue::StoreLocal { lvalue, value: val, .. }
                | InstructionValue::StoreContext { lvalue, value: val, .. } => {
                    let decl_id = self.env.identifiers[lvalue.place.identifier].declaration_id;
                    record_write(decl_id, &state.active_scopes, &mut state.facts);
                    if lvalue.kind == InstructionKind::Function {
                        let val_decl = self.env.identifiers[val.identifier].declaration_id;
                        state.facts.function_decl_value_decls.insert(val_decl);
                    }
                }
                InstructionValue::Destructure { lvalue, .. } => {
                    for place in each_pattern_operand(&lvalue.pattern) {
                        let decl_id = self.env.identifiers[place.identifier].declaration_id;
                        record_write(decl_id, &state.active_scopes, &mut state.facts);
                    }
                }
                InstructionValue::PostfixUpdateLocal { lvalue, .. }
                | InstructionValue::PostfixUpdateContext { lvalue, .. }
                | InstructionValue::PrefixUpdateLocal { lvalue, .. }
                | InstructionValue::PrefixUpdateContext { lvalue, .. } => {
                    let decl_id = self.env.identifiers[lvalue.identifier].declaration_id;
                    state.facts.updated_decls.insert(decl_id);
                    record_write(decl_id, &state.active_scopes, &mut state.facts);
                }
                InstructionValue::FunctionExpression { lowered_func, expr_type, .. } => {
                    let is_arrow =
                        matches!(expr_type, FunctionExpressionType::ArrowFunctionExpression);
                    state.direct_closures.push((lowered_func.func, is_arrow));
                }
                InstructionValue::ObjectMethod { lowered_func, .. } => {
                    state.direct_closures.push((lowered_func.func, false));
                }
                InstructionValue::ObjectExpression { properties, .. } => {
                    for prop in properties {
                        if let ObjectPropertyOrSpread::Property(obj_prop) = prop
                            && obj_prop.property_type == ObjectPropertyType::Method
                            && !is_static_outlineable_method_key(&obj_prop.key)
                        {
                            let decl_id =
                                self.env.identifiers[obj_prop.place.identifier].declaration_id;
                            state.facts.unoutlineable_object_method_decls.insert(decl_id);
                        }
                    }
                }
                _ => {}
            },
            _ => self.traverse_value(id, value, state),
        }
    }
}

fn collect_function_facts(
    func: &ReactiveFunction<'_>,
    env: &Environment<'_>,
) -> Result<FunctionFacts, OxcDiagnostic> {
    let mut facts = FunctionFacts {
        outer_declared: FxHashSet::default(),
        decl_owner_scope: FxHashMap::default(),
        scope_decl_of: FxHashMap::default(),
        write_counts: FxHashMap::default(),
        updated_decls: FxHashSet::default(),
        written_outside_declaring_scope: FxHashSet::default(),
        mutated_in_closure: FxHashSet::default(),
        function_decl_value_decls: FxHashSet::default(),
        unoutlineable_object_method_decls: FxHashSet::default(),
        closure_infos: FxHashMap::default(),
    };

    if let Some(place) = &func.self_binding {
        let decl_id = env.identifiers[place.identifier].declaration_id;
        facts.outer_declared.insert(decl_id);
        facts.decl_owner_scope.entry(decl_id).or_insert(None);
        *facts.write_counts.entry(decl_id).or_insert(0) += 1;
    }

    for param in &func.params {
        let place = match param {
            ParamPattern::Place(p) => p,
            ParamPattern::Spread(s) => &s.place,
        };
        let decl_id = env.identifiers[place.identifier].declaration_id;
        facts.outer_declared.insert(decl_id);
        facts.decl_owner_scope.entry(decl_id).or_insert(None);
        *facts.write_counts.entry(decl_id).or_insert(0) += 1;
    }

    // First collect all scope declarations so `scope_decl_of` is complete before
    // checking whether any write happens outside the declaring scope.
    let mut scope_decl_state = ScopeDeclState { active_scopes: Vec::new(), facts };
    visit_reactive_function(func, &ScopeDeclVisitor { env }, &mut scope_decl_state);

    // Collect all declarations, writes, and direct closure sites across `func.body`.
    let mut facts_state = FunctionFactsState {
        active_scopes: Vec::new(),
        facts: scope_decl_state.facts,
        direct_closures: Vec::new(),
    };
    visit_reactive_function(func, &FunctionFactsVisitor { env }, &mut facts_state);
    let mut facts = facts_state.facts;
    let direct_closures = facts_state.direct_closures;

    // Analyze each direct closure (and all nested functions inside it) using an
    // explicit worklist so analysis depth never depends on AST nesting depth.
    for (func_id, is_arrow) in direct_closures {
        let info = analyze_inner_closure(
            func_id,
            is_arrow,
            env,
            &facts.outer_declared,
            &mut facts.mutated_in_closure,
        )?;
        facts.closure_infos.insert(func_id, info);
    }

    Ok(facts)
}

fn record_write(decl_id: DeclarationId, active_scopes: &[ScopeId], facts: &mut FunctionFacts) {
    facts.outer_declared.insert(decl_id);
    facts.decl_owner_scope.entry(decl_id).or_insert_with(|| active_scopes.last().copied());
    *facts.write_counts.entry(decl_id).or_insert(0) += 1;
    if let Some(&declaring_scope) = facts.scope_decl_of.get(&decl_id)
        && !active_scopes.contains(&declaring_scope)
    {
        facts.written_outside_declaring_scope.insert(decl_id);
    }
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
    outer_declared: &FxHashSet<DeclarationId>,
    mutated_in_closure: &mut FxHashSet<DeclarationId>,
) -> Result<InnerClosureInfo, OxcDiagnostic> {
    let mut free_captures: Vec<(DeclarationId, IdentifierId)> = Vec::new();
    let mut seen_free: FxHashSet<DeclarationId> = FxHashSet::default();
    let mut has_forbidden_syntax = false;
    let mut has_type_cast = false;

    let mut record_free = |place: &Place| {
        let decl_id = env.identifiers[place.identifier].declaration_id;
        if outer_declared.contains(&decl_id) && seen_free.insert(decl_id) {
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

                // `<this.Foo />` lowers `this` as a `LoadGlobal("this")`. Inside an
                // arrow function chain, moving it into a sibling factory would bind
                // `this` to the factory instead of the enclosing component.
                if inherits_enclosing_this
                    && let InstructionValue::LoadGlobal { binding, .. } = &instr.value
                {
                    let name = match binding {
                        NonLocalBinding::Global { name }
                        | NonLocalBinding::ModuleLocal { name } => name.as_str(),
                        NonLocalBinding::ImportDefault { name, .. }
                        | NonLocalBinding::ImportNamespace { name, .. }
                        | NonLocalBinding::ImportSpecifier { name, .. } => name.as_str(),
                    };
                    if matches!(name, "this" | "arguments" | "super") {
                        has_forbidden_syntax = true;
                    }
                }

                // Record any writes to outer bindings as closure mutations.
                if !matches!(
                    instr.value,
                    InstructionValue::DeclareLocal { .. } | InstructionValue::DeclareContext { .. }
                ) {
                    for lv in each_instruction_value_lvalue(&instr.value) {
                        let decl_id = env.identifiers[lv.identifier].declaration_id;
                        if outer_declared.contains(&decl_id) {
                            mutated_in_closure.insert(decl_id);
                        }
                    }
                    let lv_decl = env.identifiers[instr.lvalue.identifier].declaration_id;
                    if outer_declared.contains(&lv_decl) {
                        mutated_in_closure.insert(lv_decl);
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
                if outer_declared.contains(&decl_id) {
                    mutated_in_closure.insert(decl_id);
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

// =============================================================================
// Pass 2: Forward execution-order definite-init & immutability walk
// =============================================================================

struct ClosureCandidate {
    func_id: FunctionId,
    owner_scope: Option<ScopeId>,
    free_captures: Vec<(DeclarationId, IdentifierId)>,
    enclosing_captures: FxHashSet<DeclarationId>,
    eligible: bool,
}

fn is_single_write_immutable(decl_id: DeclarationId, facts: &FunctionFacts) -> bool {
    facts.write_counts.get(&decl_id).copied().unwrap_or(0) == 1
        && !facts.mutated_in_closure.contains(&decl_id)
        && !facts.updated_decls.contains(&decl_id)
}

struct ClosureCandidateState {
    active_scopes: Vec<ScopeId>,
    loop_depth: usize,
    ready_decls: FxHashSet<DeclarationId>,
    current_instr_lvalue: Option<Place>,
    candidates: Vec<ClosureCandidate>,
}

struct ClosureCandidateVisitor<'a, 'e> {
    env: &'e Environment<'a>,
    fbt_operands: &'e FxHashSet<IdentifierId>,
    opts: &'e PluginOptions,
    facts: &'e FunctionFacts,
}

impl<'a> ReactiveFunctionVisitor<'a> for ClosureCandidateVisitor<'a, '_> {
    type State = ClosureCandidateState;

    fn env(&self) -> &Environment<'a> {
        self.env
    }

    fn visit_block(&self, block: &ReactiveBlock<'a>, state: &mut Self::State) {
        let ready_before = state.ready_decls.clone();
        self.traverse_block(block, state);
        state.ready_decls = ready_before;
    }

    fn visit_pruned_scope(&self, scope: &PrunedReactiveScopeBlock<'a>, state: &mut Self::State) {
        // Pruned scopes emit inline without a block boundary.
        self.traverse_block(&scope.instructions, state);
    }

    fn visit_scope(&self, scope: &ReactiveScopeBlock<'a>, state: &mut Self::State) {
        state.active_scopes.push(scope.scope);
        self.traverse_scope(scope, state);
        state.active_scopes.pop();

        // After a reactive scope completes (and outside any loop), every
        // binding declared by that scope that is never written outside the
        // scope or mutated is initialized and immutable for all subsequent
        // statements.
        if state.loop_depth == 0 {
            for (_, decl) in &self.env.scopes[scope.scope].declarations {
                let decl_id = self.env.identifiers[decl.identifier].declaration_id;
                if !self.facts.mutated_in_closure.contains(&decl_id)
                    && !self.facts.updated_decls.contains(&decl_id)
                    && !self.facts.written_outside_declaring_scope.contains(&decl_id)
                {
                    state.ready_decls.insert(decl_id);
                }
            }
        }
    }

    fn visit_terminal(&self, stmt: &ReactiveTerminalStatement<'a>, state: &mut Self::State) {
        match &stmt.terminal {
            ReactiveTerminal::While { .. }
            | ReactiveTerminal::DoWhile { .. }
            | ReactiveTerminal::For { .. }
            | ReactiveTerminal::ForIn { .. } => {
                let ready_before = state.ready_decls.clone();
                state.loop_depth += 1;
                self.traverse_terminal(stmt, state);
                state.loop_depth -= 1;
                state.ready_decls = ready_before;
            }
            ReactiveTerminal::ForOf { init, test, loop_block, id, .. } => {
                // Evaluate the iterable (`test`) before the loop binding (`init`)
                // so a closure inside `test` cannot treat the loop variable as ready.
                let ready_before = state.ready_decls.clone();
                state.loop_depth += 1;
                self.visit_value(*id, test, state);
                self.visit_value(*id, init, state);
                self.visit_block(loop_block, state);
                state.loop_depth -= 1;
                state.ready_decls = ready_before;
            }
            ReactiveTerminal::Try { block, handler_binding, handler, .. } => {
                self.visit_block(block, state);
                let ready_before = state.ready_decls.clone();
                if let Some(binding) = handler_binding {
                    let decl_id = self.env.identifiers[binding.identifier].declaration_id;
                    if is_single_write_immutable(decl_id, self.facts) {
                        state.ready_decls.insert(decl_id);
                    }
                }
                self.visit_block(handler, state);
                state.ready_decls = ready_before;
            }
            _ => self.traverse_terminal(stmt, state),
        }
    }

    fn visit_instruction(&self, instruction: &ReactiveInstruction<'a>, state: &mut Self::State) {
        // Evaluate the RHS value *before* marking any LHS target ready (prevents TDZ
        // on self-referencing `const f = () => f()`).
        let prev_lvalue = state.current_instr_lvalue;
        state.current_instr_lvalue = instruction.lvalue;
        self.visit_value(instruction.id, &instruction.value, state);
        state.current_instr_lvalue = prev_lvalue;

        // Mark bindings initialized by this instruction as ready if they have a single
        // write and are never mutated. Inside loops, only fresh `Const`/`Let`
        // declarations (which have a fresh per-iteration binding) may become ready;
        // `Reassign` to an outer binding can be overwritten on later iterations.
        let loop_depth = state.loop_depth;
        let facts = self.facts;
        let mark_if_ready =
            |decl_id: DeclarationId,
             is_fresh_decl: bool,
             ready_decls: &mut FxHashSet<DeclarationId>| {
                if (loop_depth == 0 || is_fresh_decl) && is_single_write_immutable(decl_id, facts) {
                    ready_decls.insert(decl_id);
                }
            };

        if let ReactiveValue::Instruction(iv) = &instruction.value {
            match iv {
                InstructionValue::StoreLocal { lvalue, .. }
                | InstructionValue::StoreContext { lvalue, .. } => {
                    let decl_id = self.env.identifiers[lvalue.place.identifier].declaration_id;
                    let is_fresh =
                        matches!(lvalue.kind, InstructionKind::Const | InstructionKind::Let);
                    mark_if_ready(decl_id, is_fresh, &mut state.ready_decls);
                }
                InstructionValue::Destructure { lvalue, .. } => {
                    let is_fresh =
                        matches!(lvalue.kind, InstructionKind::Const | InstructionKind::Let);
                    for place in each_pattern_operand(&lvalue.pattern) {
                        let decl_id = self.env.identifiers[place.identifier].declaration_id;
                        mark_if_ready(decl_id, is_fresh, &mut state.ready_decls);
                    }
                }
                _ => {}
            }
        }

        if let Some(lvalue) = &instruction.lvalue {
            let ident = &self.env.identifiers[lvalue.identifier];
            if ident.name.is_some() {
                // A named instruction lvalue is a fresh `const` unless already declared
                // by an enclosing reactive scope (in which case it's handled when that
                // scope finishes, or is a non-loop single write).
                let decl_id = ident.declaration_id;
                let is_fresh = !self.facts.scope_decl_of.contains_key(&decl_id);
                mark_if_ready(decl_id, is_fresh, &mut state.ready_decls);
            }
        }
    }

    fn visit_value(&self, id: EvaluationOrder, value: &ReactiveValue<'a>, state: &mut Self::State) {
        match value {
            ReactiveValue::Instruction(
                InstructionValue::FunctionExpression { lowered_func, .. }
                | InstructionValue::ObjectMethod { lowered_func, .. },
            ) => {
                let func_id = lowered_func.func;
                let owner_scope = state.active_scopes.last().copied();
                let info = &self.facts.closure_infos[&func_id];
                let inner_func = &self.env.functions[func_id];

                let enclosing_captures: FxHashSet<DeclarationId> = info
                    .free_captures
                    .iter()
                    .filter_map(|&(decl_id, _)| {
                        let decl_scope =
                            self.facts.decl_owner_scope.get(&decl_id).copied().flatten();
                        (decl_scope != owner_scope).then_some(decl_id)
                    })
                    .collect();

                let instr_lvalue = state.current_instr_lvalue;
                let lvalue_decl =
                    instr_lvalue.map(|p| self.env.identifiers[p.identifier].declaration_id);
                let has_opt_out = !self.opts.ignore_use_no_forget
                    && find_directive_disabling_memoization(
                        inner_func.directives.iter().filter_map(|d| d.value.as_str()),
                        self.opts.custom_opt_out_directives.as_deref(),
                    )
                    .is_some();

                let is_fbt =
                    instr_lvalue.is_some_and(|p| self.fbt_operands.contains(&p.identifier));
                let is_fn_decl_value =
                    lvalue_decl.is_some_and(|d| self.facts.function_decl_value_decls.contains(&d));
                let is_unoutlineable_method = lvalue_decl
                    .is_some_and(|d| self.facts.unoutlineable_object_method_decls.contains(&d));

                let captures_ready = info.free_captures.iter().all(|&(decl_id, ident_id)| {
                    state.ready_decls.contains(&decl_id)
                        && self.env.identifiers[ident_id].name.is_some()
                });

                let eligible = (!inner_func.has_outer_lexical_reference
                    || self.env.allow_outer_lexical_outlining)
                    && !has_opt_out
                    && !is_fbt
                    && !is_fn_decl_value
                    && !is_unoutlineable_method
                    && !info.has_forbidden_syntax
                    && !info.has_hook_or_use
                    && captures_ready;

                state.candidates.push(ClosureCandidate {
                    func_id,
                    owner_scope,
                    free_captures: info.free_captures.clone(),
                    enclosing_captures,
                    eligible,
                });
            }
            ReactiveValue::Instruction(_) => {}
            ReactiveValue::LogicalExpression { left, right, .. } => {
                let prev_lvalue = state.current_instr_lvalue.take();
                self.visit_value(id, left, state);
                let ready_before = state.ready_decls.clone();
                self.visit_value(id, right, state);
                state.ready_decls = ready_before;
                state.current_instr_lvalue = prev_lvalue;
            }
            ReactiveValue::ConditionalExpression { test, consequent, alternate } => {
                let prev_lvalue = state.current_instr_lvalue.take();
                self.visit_value(id, test, state);
                let ready_before = state.ready_decls.clone();
                self.visit_value(id, consequent, state);
                state.ready_decls = ready_before.clone();
                self.visit_value(id, alternate, state);
                state.ready_decls = ready_before;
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

fn collect_closure_candidates<'a>(
    func: &ReactiveFunction<'a>,
    env: &Environment<'a>,
    fbt_operands: &FxHashSet<IdentifierId>,
    opts: &PluginOptions,
    facts: &FunctionFacts,
) -> Vec<ClosureCandidate> {
    let mut ready_decls: FxHashSet<DeclarationId> = FxHashSet::default();

    if let Some(place) = &func.self_binding {
        let decl_id = env.identifiers[place.identifier].declaration_id;
        if is_single_write_immutable(decl_id, facts) {
            ready_decls.insert(decl_id);
        }
    }

    for param in &func.params {
        let place = match param {
            ParamPattern::Place(p) => p,
            ParamPattern::Spread(s) => &s.place,
        };
        let decl_id = env.identifiers[place.identifier].declaration_id;
        if is_single_write_immutable(decl_id, facts) {
            ready_decls.insert(decl_id);
        }
    }

    let mut state = ClosureCandidateState {
        active_scopes: Vec::new(),
        loop_depth: 0,
        ready_decls,
        current_instr_lvalue: None,
        candidates: Vec::new(),
    };
    let visitor = ClosureCandidateVisitor { env, fbt_operands, opts, facts };
    visit_reactive_function(func, &visitor, &mut state);
    state.candidates
}
