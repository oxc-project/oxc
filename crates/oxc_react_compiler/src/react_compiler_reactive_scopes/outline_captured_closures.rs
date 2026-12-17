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
    DeclarationId, FunctionExpressionType, FunctionId, HirFunction, IdentifierId, InstructionKind,
    InstructionValue, NonLocalBinding, ObjectPropertyKey, ObjectPropertyOrSpread,
    ObjectPropertyType, ParamPattern, Pattern, Place, ReactiveBlock, ReactiveFunction,
    ReactiveInstruction, ReactiveStatement, ReactiveTerminal, ReactiveValue, ScopeId, Terminal,
    contains_hook_or_use,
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
    if !has_memoized_closure(&func.body) {
        return Ok(ClosureOutlinePlan::default());
    }

    let facts = collect_function_facts(func, env);
    let mut candidates = Vec::new();
    collect_closure_candidates(func, env, fbt_operands, opts, &facts, &mut candidates)?;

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

fn has_memoized_closure(block: &ReactiveBlock<'_>) -> bool {
    let mut stack: Vec<(&ReactiveBlock<'_>, bool)> = vec![(block, false)];
    while let Some((cur_block, in_scope)) = stack.pop() {
        for stmt in cur_block {
            match stmt {
                ReactiveStatement::Instruction(instr) => {
                    if in_scope && value_contains_closure(&instr.value) {
                        return true;
                    }
                }
                ReactiveStatement::Scope(scope) => {
                    stack.push((&scope.instructions, true));
                }
                ReactiveStatement::PrunedScope(scope) => {
                    stack.push((&scope.instructions, in_scope));
                }
                ReactiveStatement::Terminal(term) => match &term.terminal {
                    ReactiveTerminal::If { consequent, alternate, .. } => {
                        stack.push((consequent, in_scope));
                        if let Some(alt) = alternate {
                            stack.push((alt, in_scope));
                        }
                    }
                    ReactiveTerminal::Switch { cases, .. } => {
                        for case in cases {
                            if let Some(case_block) = &case.block {
                                stack.push((case_block, in_scope));
                            }
                        }
                    }
                    ReactiveTerminal::DoWhile { loop_block, test, .. }
                    | ReactiveTerminal::While { test, loop_block, .. } => {
                        if in_scope && value_contains_closure(test) {
                            return true;
                        }
                        stack.push((loop_block, in_scope));
                    }
                    ReactiveTerminal::For { init, test, update, loop_block, .. } => {
                        if in_scope
                            && (value_contains_closure(init)
                                || value_contains_closure(test)
                                || update.as_ref().is_some_and(value_contains_closure))
                        {
                            return true;
                        }
                        stack.push((loop_block, in_scope));
                    }
                    ReactiveTerminal::ForOf { init, test, loop_block, .. } => {
                        if in_scope
                            && (value_contains_closure(init) || value_contains_closure(test))
                        {
                            return true;
                        }
                        stack.push((loop_block, in_scope));
                    }
                    ReactiveTerminal::ForIn { init, loop_block, .. } => {
                        if in_scope && value_contains_closure(init) {
                            return true;
                        }
                        stack.push((loop_block, in_scope));
                    }
                    ReactiveTerminal::Label { block: inner, .. } => {
                        stack.push((inner, in_scope));
                    }
                    ReactiveTerminal::Try { block: try_block, handler, .. } => {
                        stack.push((try_block, in_scope));
                        stack.push((handler, in_scope));
                    }
                    ReactiveTerminal::Break { .. }
                    | ReactiveTerminal::Continue { .. }
                    | ReactiveTerminal::Return { .. }
                    | ReactiveTerminal::Throw { .. } => {}
                },
            }
        }
    }
    false
}

fn value_contains_closure(value: &ReactiveValue<'_>) -> bool {
    let mut stack = vec![value];
    while let Some(cur) = stack.pop() {
        match cur {
            ReactiveValue::Instruction(
                InstructionValue::FunctionExpression { .. } | InstructionValue::ObjectMethod { .. },
            ) => return true,
            ReactiveValue::Instruction(_) => {}
            ReactiveValue::LogicalExpression { left, right, .. } => {
                stack.push(left);
                stack.push(right);
            }
            ReactiveValue::ConditionalExpression { test, consequent, alternate } => {
                stack.push(test);
                stack.push(consequent);
                stack.push(alternate);
            }
            ReactiveValue::SequenceExpression { instructions, value: inner, .. } => {
                for instr in instructions {
                    stack.push(&instr.value);
                }
                stack.push(inner);
            }
            ReactiveValue::OptionalExpression { value: inner, .. } => {
                stack.push(inner);
            }
        }
    }
    false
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
}

fn collect_function_facts(func: &ReactiveFunction<'_>, env: &Environment<'_>) -> FunctionFacts {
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
    let mut active_scopes = Vec::new();
    collect_scope_declarations(&func.body, env, &mut active_scopes, &mut facts);

    // Collect all declarations, writes, and direct closure sites across `func.body`.
    let mut direct_closures: Vec<(FunctionId, bool)> = Vec::new();
    active_scopes.clear();
    collect_block_facts(&func.body, env, &mut active_scopes, &mut facts, &mut direct_closures);

    // Analyze each direct closure (and all nested functions inside it) using an
    // explicit worklist so analysis depth never depends on AST nesting depth.
    for (func_id, is_arrow) in direct_closures {
        let info = analyze_inner_closure(
            func_id,
            is_arrow,
            env,
            &facts.outer_declared,
            &mut facts.mutated_in_closure,
        );
        facts.closure_infos.insert(func_id, info);
    }

    facts
}

fn collect_scope_declarations(
    block: &ReactiveBlock<'_>,
    env: &Environment<'_>,
    active_scopes: &mut Vec<ScopeId>,
    facts: &mut FunctionFacts,
) {
    for stmt in block {
        match stmt {
            ReactiveStatement::Instruction(_) => {}
            ReactiveStatement::Scope(scope_block) => {
                let parent_scope = active_scopes.last().copied();
                let scope_data = &env.scopes[scope_block.scope];
                for (_, decl) in &scope_data.declarations {
                    let decl_id = env.identifiers[decl.identifier].declaration_id;
                    facts.outer_declared.insert(decl_id);
                    facts.decl_owner_scope.entry(decl_id).or_insert(parent_scope);
                    facts.scope_decl_of.entry(decl_id).or_insert(scope_block.scope);
                }
                for &reassigned_id in &scope_data.reassignments {
                    let decl_id = env.identifiers[reassigned_id].declaration_id;
                    facts.updated_decls.insert(decl_id);
                }
                active_scopes.push(scope_block.scope);
                collect_scope_declarations(&scope_block.instructions, env, active_scopes, facts);
                active_scopes.pop();
            }
            ReactiveStatement::PrunedScope(scope_block) => {
                collect_scope_declarations(&scope_block.instructions, env, active_scopes, facts);
            }
            ReactiveStatement::Terminal(term) => match &term.terminal {
                ReactiveTerminal::If { consequent, alternate, .. } => {
                    collect_scope_declarations(consequent, env, active_scopes, facts);
                    if let Some(alt) = alternate {
                        collect_scope_declarations(alt, env, active_scopes, facts);
                    }
                }
                ReactiveTerminal::Switch { cases, .. } => {
                    for case in cases {
                        if let Some(case_block) = &case.block {
                            collect_scope_declarations(case_block, env, active_scopes, facts);
                        }
                    }
                }
                ReactiveTerminal::DoWhile { loop_block, .. }
                | ReactiveTerminal::While { loop_block, .. }
                | ReactiveTerminal::For { loop_block, .. }
                | ReactiveTerminal::ForOf { loop_block, .. }
                | ReactiveTerminal::ForIn { loop_block, .. } => {
                    collect_scope_declarations(loop_block, env, active_scopes, facts);
                }
                ReactiveTerminal::Label { block: inner, .. } => {
                    collect_scope_declarations(inner, env, active_scopes, facts);
                }
                ReactiveTerminal::Try { block: try_block, handler, .. } => {
                    collect_scope_declarations(try_block, env, active_scopes, facts);
                    collect_scope_declarations(handler, env, active_scopes, facts);
                }
                ReactiveTerminal::Break { .. }
                | ReactiveTerminal::Continue { .. }
                | ReactiveTerminal::Return { .. }
                | ReactiveTerminal::Throw { .. } => {}
            },
        }
    }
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

fn collect_block_facts(
    block: &ReactiveBlock<'_>,
    env: &Environment<'_>,
    active_scopes: &mut Vec<ScopeId>,
    facts: &mut FunctionFacts,
    direct_closures: &mut Vec<(FunctionId, bool)>,
) {
    for stmt in block {
        match stmt {
            ReactiveStatement::Instruction(instr) => {
                collect_instruction_facts(instr, env, active_scopes, facts, direct_closures);
            }
            ReactiveStatement::Scope(scope_block) => {
                active_scopes.push(scope_block.scope);
                collect_block_facts(
                    &scope_block.instructions,
                    env,
                    active_scopes,
                    facts,
                    direct_closures,
                );
                active_scopes.pop();
            }
            ReactiveStatement::PrunedScope(scope_block) => {
                collect_block_facts(
                    &scope_block.instructions,
                    env,
                    active_scopes,
                    facts,
                    direct_closures,
                );
            }
            ReactiveStatement::Terminal(term) => match &term.terminal {
                ReactiveTerminal::If { consequent, alternate, .. } => {
                    collect_block_facts(consequent, env, active_scopes, facts, direct_closures);
                    if let Some(alt) = alternate {
                        collect_block_facts(alt, env, active_scopes, facts, direct_closures);
                    }
                }
                ReactiveTerminal::Switch { cases, .. } => {
                    for case in cases {
                        if let Some(case_block) = &case.block {
                            collect_block_facts(
                                case_block,
                                env,
                                active_scopes,
                                facts,
                                direct_closures,
                            );
                        }
                    }
                }
                ReactiveTerminal::DoWhile { loop_block, test, .. }
                | ReactiveTerminal::While { test, loop_block, .. } => {
                    collect_value_facts(test, env, active_scopes, facts, direct_closures);
                    collect_block_facts(loop_block, env, active_scopes, facts, direct_closures);
                }
                ReactiveTerminal::For { init, test, update, loop_block, .. } => {
                    collect_value_facts(init, env, active_scopes, facts, direct_closures);
                    collect_value_facts(test, env, active_scopes, facts, direct_closures);
                    if let Some(upd) = update {
                        collect_value_facts(upd, env, active_scopes, facts, direct_closures);
                    }
                    collect_block_facts(loop_block, env, active_scopes, facts, direct_closures);
                }
                ReactiveTerminal::ForOf { init, test, loop_block, .. } => {
                    collect_value_facts(init, env, active_scopes, facts, direct_closures);
                    collect_value_facts(test, env, active_scopes, facts, direct_closures);
                    collect_block_facts(loop_block, env, active_scopes, facts, direct_closures);
                }
                ReactiveTerminal::ForIn { init, loop_block, .. } => {
                    collect_value_facts(init, env, active_scopes, facts, direct_closures);
                    collect_block_facts(loop_block, env, active_scopes, facts, direct_closures);
                }
                ReactiveTerminal::Label { block: inner, .. } => {
                    collect_block_facts(inner, env, active_scopes, facts, direct_closures);
                }
                ReactiveTerminal::Try { block: try_block, handler_binding, handler, .. } => {
                    collect_block_facts(try_block, env, active_scopes, facts, direct_closures);
                    if let Some(binding) = handler_binding {
                        let decl_id = env.identifiers[binding.identifier].declaration_id;
                        record_write(decl_id, active_scopes, facts);
                    }
                    collect_block_facts(handler, env, active_scopes, facts, direct_closures);
                }
                ReactiveTerminal::Break { .. }
                | ReactiveTerminal::Continue { .. }
                | ReactiveTerminal::Return { .. }
                | ReactiveTerminal::Throw { .. } => {}
            },
        }
    }
}

fn collect_instruction_facts(
    instr: &ReactiveInstruction<'_>,
    env: &Environment<'_>,
    active_scopes: &[ScopeId],
    facts: &mut FunctionFacts,
    direct_closures: &mut Vec<(FunctionId, bool)>,
) {
    collect_value_facts(&instr.value, env, active_scopes, facts, direct_closures);

    if let Some(lvalue) = &instr.lvalue {
        let ident = &env.identifiers[lvalue.identifier];
        let decl_id = ident.declaration_id;
        facts.outer_declared.insert(decl_id);
        facts.decl_owner_scope.entry(decl_id).or_insert_with(|| active_scopes.last().copied());
        if ident.name.is_some() {
            record_write(decl_id, active_scopes, facts);
        }
    }
}

fn collect_value_facts(
    value: &ReactiveValue<'_>,
    env: &Environment<'_>,
    active_scopes: &[ScopeId],
    facts: &mut FunctionFacts,
    direct_closures: &mut Vec<(FunctionId, bool)>,
) {
    match value {
        ReactiveValue::Instruction(iv) => match iv {
            InstructionValue::DeclareLocal { lvalue, .. }
            | InstructionValue::DeclareContext { lvalue, .. } => {
                let decl_id = env.identifiers[lvalue.place.identifier].declaration_id;
                facts.outer_declared.insert(decl_id);
                facts
                    .decl_owner_scope
                    .entry(decl_id)
                    .or_insert_with(|| active_scopes.last().copied());
            }
            InstructionValue::StoreLocal { lvalue, value: val, .. }
            | InstructionValue::StoreContext { lvalue, value: val, .. } => {
                let decl_id = env.identifiers[lvalue.place.identifier].declaration_id;
                record_write(decl_id, active_scopes, facts);
                if lvalue.kind == InstructionKind::Function {
                    let val_decl = env.identifiers[val.identifier].declaration_id;
                    facts.function_decl_value_decls.insert(val_decl);
                }
            }
            InstructionValue::Destructure { lvalue, .. } => {
                for place in each_pattern_operand(&lvalue.pattern) {
                    let decl_id = env.identifiers[place.identifier].declaration_id;
                    record_write(decl_id, active_scopes, facts);
                }
            }
            InstructionValue::PostfixUpdateLocal { lvalue, .. }
            | InstructionValue::PostfixUpdateContext { lvalue, .. }
            | InstructionValue::PrefixUpdateLocal { lvalue, .. }
            | InstructionValue::PrefixUpdateContext { lvalue, .. } => {
                let decl_id = env.identifiers[lvalue.identifier].declaration_id;
                facts.updated_decls.insert(decl_id);
                record_write(decl_id, active_scopes, facts);
            }
            InstructionValue::FunctionExpression { lowered_func, expr_type, .. } => {
                let is_arrow = matches!(expr_type, FunctionExpressionType::ArrowFunctionExpression);
                direct_closures.push((lowered_func.func, is_arrow));
            }
            InstructionValue::ObjectMethod { lowered_func, .. } => {
                direct_closures.push((lowered_func.func, false));
            }
            InstructionValue::ObjectExpression { properties, .. } => {
                for prop in properties {
                    if let ObjectPropertyOrSpread::Property(obj_prop) = prop
                        && obj_prop.property_type == ObjectPropertyType::Method
                        && !is_static_outlineable_method_key(&obj_prop.key)
                    {
                        let decl_id = env.identifiers[obj_prop.place.identifier].declaration_id;
                        facts.unoutlineable_object_method_decls.insert(decl_id);
                    }
                }
            }
            _ => {}
        },
        ReactiveValue::LogicalExpression { left, right, .. } => {
            collect_value_facts(left, env, active_scopes, facts, direct_closures);
            collect_value_facts(right, env, active_scopes, facts, direct_closures);
        }
        ReactiveValue::ConditionalExpression { test, consequent, alternate } => {
            collect_value_facts(test, env, active_scopes, facts, direct_closures);
            collect_value_facts(consequent, env, active_scopes, facts, direct_closures);
            collect_value_facts(alternate, env, active_scopes, facts, direct_closures);
        }
        ReactiveValue::SequenceExpression { instructions, value: inner, .. } => {
            for instr in instructions {
                collect_instruction_facts(instr, env, active_scopes, facts, direct_closures);
            }
            collect_value_facts(inner, env, active_scopes, facts, direct_closures);
        }
        ReactiveValue::OptionalExpression { value: inner, .. } => {
            collect_value_facts(inner, env, active_scopes, facts, direct_closures);
        }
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
) -> InnerClosureInfo {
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

    InnerClosureInfo { free_captures, has_forbidden_syntax }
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

fn collect_closure_candidates<'a>(
    func: &ReactiveFunction<'a>,
    env: &Environment<'a>,
    fbt_operands: &FxHashSet<IdentifierId>,
    opts: &PluginOptions,
    facts: &FunctionFacts,
    candidates: &mut Vec<ClosureCandidate>,
) -> Result<(), OxcDiagnostic> {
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

    let mut active_scopes = Vec::new();
    walk_block_candidates(
        &func.body,
        env,
        fbt_operands,
        opts,
        facts,
        &mut active_scopes,
        0,
        &mut ready_decls,
        candidates,
    )
}

#[allow(clippy::too_many_arguments)]
fn walk_block_candidates<'a>(
    block: &ReactiveBlock<'a>,
    env: &Environment<'a>,
    fbt_operands: &FxHashSet<IdentifierId>,
    opts: &PluginOptions,
    facts: &FunctionFacts,
    active_scopes: &mut Vec<ScopeId>,
    loop_depth: usize,
    ready_decls: &mut FxHashSet<DeclarationId>,
    candidates: &mut Vec<ClosureCandidate>,
) -> Result<(), OxcDiagnostic> {
    for stmt in block {
        match stmt {
            ReactiveStatement::Instruction(instr) => {
                walk_instruction_candidates(
                    instr,
                    env,
                    fbt_operands,
                    opts,
                    facts,
                    active_scopes,
                    loop_depth,
                    ready_decls,
                    candidates,
                )?;
            }
            ReactiveStatement::Scope(scope_block) => {
                let ready_before = ready_decls.clone();
                active_scopes.push(scope_block.scope);
                walk_block_candidates(
                    &scope_block.instructions,
                    env,
                    fbt_operands,
                    opts,
                    facts,
                    active_scopes,
                    loop_depth,
                    ready_decls,
                    candidates,
                )?;
                active_scopes.pop();
                *ready_decls = ready_before;

                // After a reactive scope completes (and outside any loop), every
                // binding declared by that scope that is never written outside the
                // scope or mutated is initialized and immutable for all subsequent
                // statements.
                if loop_depth == 0 {
                    for (_, decl) in &env.scopes[scope_block.scope].declarations {
                        let decl_id = env.identifiers[decl.identifier].declaration_id;
                        if !facts.mutated_in_closure.contains(&decl_id)
                            && !facts.updated_decls.contains(&decl_id)
                            && !facts.written_outside_declaring_scope.contains(&decl_id)
                        {
                            ready_decls.insert(decl_id);
                        }
                    }
                }
            }
            ReactiveStatement::PrunedScope(scope_block) => {
                // Pruned scopes emit inline without a block boundary.
                walk_block_candidates(
                    &scope_block.instructions,
                    env,
                    fbt_operands,
                    opts,
                    facts,
                    active_scopes,
                    loop_depth,
                    ready_decls,
                    candidates,
                )?;
            }
            ReactiveStatement::Terminal(term) => match &term.terminal {
                ReactiveTerminal::If { consequent, alternate, .. } => {
                    let mut cons_ready = ready_decls.clone();
                    walk_block_candidates(
                        consequent,
                        env,
                        fbt_operands,
                        opts,
                        facts,
                        active_scopes,
                        loop_depth,
                        &mut cons_ready,
                        candidates,
                    )?;
                    if let Some(alt) = alternate {
                        let mut alt_ready = ready_decls.clone();
                        walk_block_candidates(
                            alt,
                            env,
                            fbt_operands,
                            opts,
                            facts,
                            active_scopes,
                            loop_depth,
                            &mut alt_ready,
                            candidates,
                        )?;
                    }
                }
                ReactiveTerminal::Switch { cases, .. } => {
                    for case in cases {
                        if let Some(case_block) = &case.block {
                            let mut case_ready = ready_decls.clone();
                            walk_block_candidates(
                                case_block,
                                env,
                                fbt_operands,
                                opts,
                                facts,
                                active_scopes,
                                loop_depth,
                                &mut case_ready,
                                candidates,
                            )?;
                        }
                    }
                }
                ReactiveTerminal::While { test, loop_block, .. } => {
                    let mut loop_ready = ready_decls.clone();
                    walk_value_candidates(
                        test,
                        None,
                        env,
                        fbt_operands,
                        opts,
                        facts,
                        active_scopes,
                        loop_depth + 1,
                        &mut loop_ready,
                        candidates,
                    )?;
                    walk_block_candidates(
                        loop_block,
                        env,
                        fbt_operands,
                        opts,
                        facts,
                        active_scopes,
                        loop_depth + 1,
                        &mut loop_ready,
                        candidates,
                    )?;
                }
                ReactiveTerminal::DoWhile { loop_block, test, .. } => {
                    let mut body_ready = ready_decls.clone();
                    walk_block_candidates(
                        loop_block,
                        env,
                        fbt_operands,
                        opts,
                        facts,
                        active_scopes,
                        loop_depth + 1,
                        &mut body_ready,
                        candidates,
                    )?;
                    let mut test_ready = ready_decls.clone();
                    walk_value_candidates(
                        test,
                        None,
                        env,
                        fbt_operands,
                        opts,
                        facts,
                        active_scopes,
                        loop_depth + 1,
                        &mut test_ready,
                        candidates,
                    )?;
                }
                ReactiveTerminal::For { init, test, update, loop_block, .. } => {
                    let mut loop_ready = ready_decls.clone();
                    walk_value_candidates(
                        init,
                        None,
                        env,
                        fbt_operands,
                        opts,
                        facts,
                        active_scopes,
                        loop_depth + 1,
                        &mut loop_ready,
                        candidates,
                    )?;
                    walk_value_candidates(
                        test,
                        None,
                        env,
                        fbt_operands,
                        opts,
                        facts,
                        active_scopes,
                        loop_depth + 1,
                        &mut loop_ready,
                        candidates,
                    )?;
                    let mut body_ready = loop_ready.clone();
                    walk_block_candidates(
                        loop_block,
                        env,
                        fbt_operands,
                        opts,
                        facts,
                        active_scopes,
                        loop_depth + 1,
                        &mut body_ready,
                        candidates,
                    )?;
                    if let Some(upd) = update {
                        walk_value_candidates(
                            upd,
                            None,
                            env,
                            fbt_operands,
                            opts,
                            facts,
                            active_scopes,
                            loop_depth + 1,
                            &mut loop_ready,
                            candidates,
                        )?;
                    }
                }
                ReactiveTerminal::ForOf { init, test, loop_block, .. } => {
                    let mut loop_ready = ready_decls.clone();
                    walk_value_candidates(
                        test,
                        None,
                        env,
                        fbt_operands,
                        opts,
                        facts,
                        active_scopes,
                        loop_depth + 1,
                        &mut loop_ready,
                        candidates,
                    )?;
                    walk_value_candidates(
                        init,
                        None,
                        env,
                        fbt_operands,
                        opts,
                        facts,
                        active_scopes,
                        loop_depth + 1,
                        &mut loop_ready,
                        candidates,
                    )?;
                    walk_block_candidates(
                        loop_block,
                        env,
                        fbt_operands,
                        opts,
                        facts,
                        active_scopes,
                        loop_depth + 1,
                        &mut loop_ready,
                        candidates,
                    )?;
                }
                ReactiveTerminal::ForIn { init, loop_block, .. } => {
                    let mut loop_ready = ready_decls.clone();
                    walk_value_candidates(
                        init,
                        None,
                        env,
                        fbt_operands,
                        opts,
                        facts,
                        active_scopes,
                        loop_depth + 1,
                        &mut loop_ready,
                        candidates,
                    )?;
                    walk_block_candidates(
                        loop_block,
                        env,
                        fbt_operands,
                        opts,
                        facts,
                        active_scopes,
                        loop_depth + 1,
                        &mut loop_ready,
                        candidates,
                    )?;
                }
                ReactiveTerminal::Label { block: inner, .. } => {
                    let mut label_ready = ready_decls.clone();
                    walk_block_candidates(
                        inner,
                        env,
                        fbt_operands,
                        opts,
                        facts,
                        active_scopes,
                        loop_depth,
                        &mut label_ready,
                        candidates,
                    )?;
                }
                ReactiveTerminal::Try { block: try_block, handler_binding, handler, .. } => {
                    let mut try_ready = ready_decls.clone();
                    walk_block_candidates(
                        try_block,
                        env,
                        fbt_operands,
                        opts,
                        facts,
                        active_scopes,
                        loop_depth,
                        &mut try_ready,
                        candidates,
                    )?;
                    let mut catch_ready = ready_decls.clone();
                    if let Some(binding) = handler_binding {
                        let decl_id = env.identifiers[binding.identifier].declaration_id;
                        if is_single_write_immutable(decl_id, facts) {
                            catch_ready.insert(decl_id);
                        }
                    }
                    walk_block_candidates(
                        handler,
                        env,
                        fbt_operands,
                        opts,
                        facts,
                        active_scopes,
                        loop_depth,
                        &mut catch_ready,
                        candidates,
                    )?;
                }
                ReactiveTerminal::Break { .. }
                | ReactiveTerminal::Continue { .. }
                | ReactiveTerminal::Return { .. }
                | ReactiveTerminal::Throw { .. } => {}
            },
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn walk_instruction_candidates<'a>(
    instr: &ReactiveInstruction<'a>,
    env: &Environment<'a>,
    fbt_operands: &FxHashSet<IdentifierId>,
    opts: &PluginOptions,
    facts: &FunctionFacts,
    active_scopes: &[ScopeId],
    loop_depth: usize,
    ready_decls: &mut FxHashSet<DeclarationId>,
    candidates: &mut Vec<ClosureCandidate>,
) -> Result<(), OxcDiagnostic> {
    // Evaluate the RHS value *before* marking any LHS target ready (prevents TDZ
    // on self-referencing `const f = () => f()`).
    walk_value_candidates(
        &instr.value,
        instr.lvalue.as_ref(),
        env,
        fbt_operands,
        opts,
        facts,
        active_scopes,
        loop_depth,
        ready_decls,
        candidates,
    )?;

    // Mark bindings initialized by this instruction as ready if they have a single
    // write and are never mutated. Inside loops, only fresh `Const`/`Let`
    // declarations (which have a fresh per-iteration binding) may become ready;
    // `Reassign` to an outer binding can be overwritten on later iterations.
    let mark_if_ready = |decl_id: DeclarationId,
                         is_fresh_decl: bool,
                         ready_decls: &mut FxHashSet<DeclarationId>| {
        if (loop_depth == 0 || is_fresh_decl) && is_single_write_immutable(decl_id, facts) {
            ready_decls.insert(decl_id);
        }
    };

    if let ReactiveValue::Instruction(iv) = &instr.value {
        match iv {
            InstructionValue::StoreLocal { lvalue, .. }
            | InstructionValue::StoreContext { lvalue, .. } => {
                let decl_id = env.identifiers[lvalue.place.identifier].declaration_id;
                let is_fresh = matches!(lvalue.kind, InstructionKind::Const | InstructionKind::Let);
                mark_if_ready(decl_id, is_fresh, ready_decls);
            }
            InstructionValue::Destructure { lvalue, .. } => {
                let is_fresh = matches!(lvalue.kind, InstructionKind::Const | InstructionKind::Let);
                for place in each_pattern_operand(&lvalue.pattern) {
                    let decl_id = env.identifiers[place.identifier].declaration_id;
                    mark_if_ready(decl_id, is_fresh, ready_decls);
                }
            }
            _ => {}
        }
    }

    if let Some(lvalue) = &instr.lvalue {
        let ident = &env.identifiers[lvalue.identifier];
        if ident.name.is_some() {
            // A named instruction lvalue is a fresh `const` unless already declared
            // by an enclosing reactive scope (in which case it's handled when that
            // scope finishes, or is a non-loop single write).
            let decl_id = ident.declaration_id;
            let is_fresh = !facts.scope_decl_of.contains_key(&decl_id);
            mark_if_ready(decl_id, is_fresh, ready_decls);
        }
    }

    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn walk_value_candidates<'a>(
    value: &ReactiveValue<'a>,
    instr_lvalue: Option<&Place>,
    env: &Environment<'a>,
    fbt_operands: &FxHashSet<IdentifierId>,
    opts: &PluginOptions,
    facts: &FunctionFacts,
    active_scopes: &[ScopeId],
    loop_depth: usize,
    ready_decls: &mut FxHashSet<DeclarationId>,
    candidates: &mut Vec<ClosureCandidate>,
) -> Result<(), OxcDiagnostic> {
    match value {
        ReactiveValue::Instruction(iv) => match iv {
            InstructionValue::FunctionExpression { lowered_func, .. }
            | InstructionValue::ObjectMethod { lowered_func, .. } => {
                let func_id = lowered_func.func;
                let owner_scope = active_scopes.last().copied();
                let info = &facts.closure_infos[&func_id];
                let inner_func = &env.functions[func_id];

                let enclosing_captures: FxHashSet<DeclarationId> = info
                    .free_captures
                    .iter()
                    .filter_map(|&(decl_id, _)| {
                        let decl_scope = facts.decl_owner_scope.get(&decl_id).copied().flatten();
                        (decl_scope != owner_scope).then_some(decl_id)
                    })
                    .collect();

                let lvalue_decl =
                    instr_lvalue.map(|p| env.identifiers[p.identifier].declaration_id);
                let has_opt_out = !opts.ignore_use_no_forget
                    && find_directive_disabling_memoization(
                        inner_func.directives.iter().filter_map(|d| d.value.as_str()),
                        opts.custom_opt_out_directives.as_deref(),
                    )
                    .is_some();

                let is_fbt = instr_lvalue.is_some_and(|p| fbt_operands.contains(&p.identifier));
                let is_fn_decl_value =
                    lvalue_decl.is_some_and(|d| facts.function_decl_value_decls.contains(&d));
                let is_unoutlineable_method = lvalue_decl
                    .is_some_and(|d| facts.unoutlineable_object_method_decls.contains(&d));

                let captures_ready = info.free_captures.iter().all(|&(decl_id, ident_id)| {
                    ready_decls.contains(&decl_id) && env.identifiers[ident_id].name.is_some()
                });

                let eligible = (!inner_func.has_outer_lexical_reference
                    || env.allow_outer_lexical_outlining)
                    && !has_opt_out
                    && !is_fbt
                    && !is_fn_decl_value
                    && !is_unoutlineable_method
                    && !info.has_forbidden_syntax
                    && captures_ready
                    && !contains_hook_or_use(inner_func, env)?;

                candidates.push(ClosureCandidate {
                    func_id,
                    owner_scope,
                    free_captures: info.free_captures.clone(),
                    enclosing_captures,
                    eligible,
                });
            }
            _ => {}
        },
        ReactiveValue::LogicalExpression { left, right, .. } => {
            walk_value_candidates(
                left,
                None,
                env,
                fbt_operands,
                opts,
                facts,
                active_scopes,
                loop_depth,
                ready_decls,
                candidates,
            )?;
            let mut right_ready = ready_decls.clone();
            walk_value_candidates(
                right,
                None,
                env,
                fbt_operands,
                opts,
                facts,
                active_scopes,
                loop_depth,
                &mut right_ready,
                candidates,
            )?;
        }
        ReactiveValue::ConditionalExpression { test, consequent, alternate } => {
            walk_value_candidates(
                test,
                None,
                env,
                fbt_operands,
                opts,
                facts,
                active_scopes,
                loop_depth,
                ready_decls,
                candidates,
            )?;
            let mut cons_ready = ready_decls.clone();
            walk_value_candidates(
                consequent,
                None,
                env,
                fbt_operands,
                opts,
                facts,
                active_scopes,
                loop_depth,
                &mut cons_ready,
                candidates,
            )?;
            let mut alt_ready = ready_decls.clone();
            walk_value_candidates(
                alternate,
                None,
                env,
                fbt_operands,
                opts,
                facts,
                active_scopes,
                loop_depth,
                &mut alt_ready,
                candidates,
            )?;
        }
        ReactiveValue::SequenceExpression { instructions, value: inner, .. } => {
            for seq_instr in instructions {
                walk_instruction_candidates(
                    seq_instr,
                    env,
                    fbt_operands,
                    opts,
                    facts,
                    active_scopes,
                    loop_depth,
                    ready_decls,
                    candidates,
                )?;
            }
            walk_value_candidates(
                inner,
                None,
                env,
                fbt_operands,
                opts,
                facts,
                active_scopes,
                loop_depth,
                ready_decls,
                candidates,
            )?;
        }
        ReactiveValue::OptionalExpression { value: inner, .. } => {
            walk_value_candidates(
                inner,
                None,
                env,
                fbt_operands,
                opts,
                facts,
                active_scopes,
                loop_depth,
                ready_decls,
                candidates,
            )?;
        }
    }
    Ok(())
}
