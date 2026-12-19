// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

//! PromoteUsedTemporaries — promotes temporary variables to named variables
//! if they're used by scopes.
//!
//! Corresponds to `src/ReactiveScopes/PromoteUsedTemporaries.ts`.

use oxc_index::IndexVec;
use oxc_str::format_ident;
use smallvec::SmallVec;

use crate::react_compiler_hir::DeclarationId;
use crate::react_compiler_hir::FunctionId;
use crate::react_compiler_hir::IdentifierId;
use crate::react_compiler_hir::IdentifierName;
use crate::react_compiler_hir::InstructionKind;
use crate::react_compiler_hir::InstructionValue;
use crate::react_compiler_hir::JsxTag;
use crate::react_compiler_hir::ParamPattern;
use crate::react_compiler_hir::Place;
use crate::react_compiler_hir::ReactiveBlock;
use crate::react_compiler_hir::ReactiveFunction;
use crate::react_compiler_hir::ReactiveInstruction;
use crate::react_compiler_hir::ReactiveStatement;
use crate::react_compiler_hir::ReactiveTerminal;
use crate::react_compiler_hir::ReactiveTerminalStatement;
use crate::react_compiler_hir::ReactiveValue;
use crate::react_compiler_hir::ScopeId;
use crate::react_compiler_hir::environment::Environment;
use crate::react_compiler_hir::visitors::{each_instruction_value_operand, each_pattern_operand};
use crate::react_compiler_utils::DenseBitSet;

// =============================================================================
// State
// =============================================================================

struct State {
    tags: DenseBitSet,
    promoted: DenseBitSet,
    /// Pruned-scope info per declaration, indexed densely by declaration id
    /// (declaration ids share the identifier id space).
    pruned: IndexVec<DeclarationId, Option<PrunedInfo>>,
    /// Results of hook calls. Hooks are never memoized, so a hook call is
    /// always outside of a scope.
    hook_results: DenseBitSet,
    /// Hook results that are read inside a scope. If left as temporaries,
    /// codegen would inline the hook call into the scope, where it would only
    /// be called when the scope recomputes.
    hook_results_used_in_scope: Vec<IdentifierId>,
}

struct PrunedInfo {
    active_scopes: SmallVec<[ScopeId; 2]>,
    used_outside_scope: bool,
}

/// Epoch-based interposed-temporary tracking state.
///
/// `tracked_epoch[id] == 0` means untracked; otherwise it stores `current_epoch`
/// at the time `id` was tracked. Marking all tracked temporaries as needing
/// promotion is an `O(1)` increment of `current_epoch`.
struct InterState {
    tracked_epoch: IndexVec<IdentifierId, u32>,
    current_epoch: u32,
}

impl InterState {
    fn new(len: usize) -> Self {
        Self { tracked_epoch: IndexVec::from_vec(vec![0; len]), current_epoch: 1 }
    }

    #[inline]
    fn track(&mut self, id: IdentifierId) {
        self.tracked_epoch[id] = self.current_epoch;
    }

    #[inline]
    fn mark_all_needing_promotion(&mut self) {
        self.current_epoch += 1;
    }

    #[inline]
    fn needs_promotion(&self, id: IdentifierId) -> bool {
        let epoch = self.tracked_epoch[id];
        epoch != 0 && epoch < self.current_epoch
    }
}

// =============================================================================
// Public entry point
// =============================================================================

/// Promotes temporary (unnamed) identifiers used in scopes to named identifiers.
/// TS: `promoteUsedTemporaries`
pub fn promote_used_temporaries(func: &mut ReactiveFunction, env: &mut Environment) {
    let num_idents = env.identifiers.len();
    let mut state = State {
        tags: DenseBitSet::with_capacity(num_idents),
        promoted: DenseBitSet::with_capacity(num_idents),
        pruned: IndexVec::from_vec((0..num_idents).map(|_| None).collect()),
        hook_results: DenseBitSet::with_capacity(num_idents),
        hook_results_used_in_scope: Vec::new(),
    };

    // Phase 1: collect promotable temporaries (jsx tags, pruned scope usage)
    let mut active_scopes: SmallVec<[ScopeId; 2]> = SmallVec::new();
    collect_promotable_block(&func.body, &mut state, &mut active_scopes, env);
    for id in std::mem::take(&mut state.hook_results_used_in_scope) {
        if env.identifiers[id].name.is_none() {
            promote_identifier(id, &mut state, env);
        }
    }

    // Promote params
    for param in &func.params {
        let place = match param {
            ParamPattern::Place(p) => p,
            ParamPattern::Spread(s) => &s.place,
        };
        let identifier = &env.identifiers[place.identifier];
        if identifier.name.is_none() {
            promote_identifier(place.identifier, &mut state, env);
        }
    }

    // Phase 2: promote identifiers used in scopes
    promote_temporaries_block(&func.body, &mut state, env);

    // Phase 3: promote interposed temporaries
    let mut consts = DenseBitSet::with_capacity(num_idents);
    let mut globals = DenseBitSet::with_capacity(num_idents);
    for param in &func.params {
        match param {
            ParamPattern::Place(p) => {
                consts.insert(p.identifier.index());
            }
            ParamPattern::Spread(s) => {
                consts.insert(s.place.identifier.index());
            }
        }
    }
    let mut inter_state = InterState::new(num_idents);
    promote_interposed_block(
        &func.body,
        &mut state,
        &mut inter_state,
        &mut consts,
        &mut globals,
        env,
    );

    // Phase 4: flat scan over `env.identifiers` to promote all SSA instances of
    // promoted declaration IDs without a fourth ReactiveFunction tree walk.
    if !state.promoted.is_empty() {
        for idx in 0..env.identifiers.len() {
            let id = IdentifierId::from_usize(idx);
            let ident = &env.identifiers[id];
            if ident.name.is_none() && state.promoted.contains(ident.declaration_id.index()) {
                promote_identifier(id, &mut state, env);
            }
        }
    }
}

// =============================================================================
// Phase 1: CollectPromotableTemporaries
// =============================================================================

fn collect_promotable_block(
    block: &ReactiveBlock,
    state: &mut State,
    active_scopes: &mut SmallVec<[ScopeId; 2]>,
    env: &Environment,
) {
    for stmt in block {
        match stmt {
            ReactiveStatement::Instruction(instr) => {
                collect_promotable_instruction(instr, state, active_scopes, env);
            }
            ReactiveStatement::Scope(scope) => {
                let scope_id = scope.scope;
                active_scopes.push(scope_id);
                collect_promotable_block(&scope.instructions, state, active_scopes, env);
                active_scopes.pop();
            }
            ReactiveStatement::PrunedScope(scope) => {
                let scope_data = &env.scopes[scope.scope];
                for (_id, decl) in &scope_data.declarations {
                    let identifier = &env.identifiers[decl.identifier];
                    state.pruned[identifier.declaration_id] = Some(PrunedInfo {
                        active_scopes: active_scopes.clone(),
                        used_outside_scope: false,
                    });
                }
                collect_promotable_block(&scope.instructions, state, active_scopes, env);
            }
            ReactiveStatement::Terminal(terminal) => {
                collect_promotable_terminal(terminal, state, active_scopes, env);
            }
        }
    }
}

fn collect_promotable_place(
    place: &Place,
    state: &mut State,
    active_scopes: &[ScopeId],
    env: &Environment,
) {
    if !active_scopes.is_empty() {
        let identifier = &env.identifiers[place.identifier];
        if state.hook_results.contains(identifier.declaration_id.index()) {
            state.hook_results_used_in_scope.push(place.identifier);
        }
        if let Some(pruned) = state.pruned[identifier.declaration_id].as_mut()
            && let Some(last) = active_scopes.last()
            && !pruned.active_scopes.contains(last)
        {
            pruned.used_outside_scope = true;
        }
    }
}

fn collect_promotable_instruction(
    instr: &ReactiveInstruction,
    state: &mut State,
    active_scopes: &mut SmallVec<[ScopeId; 2]>,
    env: &Environment,
) {
    collect_promotable_value(&instr.value, state, active_scopes, env);
    if let Some(lvalue) = &instr.lvalue
        && let ReactiveValue::Instruction(
            InstructionValue::CallExpression { callee: hook, .. }
            | InstructionValue::MethodCall { property: hook, .. },
        ) = &instr.value
        && env.get_hook_kind_for_id(hook.identifier).ok().flatten().is_some()
    {
        state.hook_results.insert(env.identifiers[lvalue.identifier].declaration_id.index());
    }
}

fn collect_promotable_value(
    value: &ReactiveValue,
    state: &mut State,
    active_scopes: &mut SmallVec<[ScopeId; 2]>,
    env: &Environment,
) {
    match value {
        ReactiveValue::Instruction(instr_value) => {
            // Visit operands
            for place in each_instruction_value_operand(instr_value, env) {
                collect_promotable_place(&place, state, active_scopes, env);
            }
            // Check for JSX tag
            if let InstructionValue::JsxExpression { tag: JsxTag::Place(place), .. } = instr_value {
                let identifier = &env.identifiers[place.identifier];
                state.tags.insert(identifier.declaration_id.index());
            }
        }
        ReactiveValue::SequenceExpression { instructions, value: inner, .. } => {
            for instr in instructions {
                collect_promotable_instruction(instr, state, active_scopes, env);
            }
            collect_promotable_value(inner, state, active_scopes, env);
        }
        ReactiveValue::ConditionalExpression { test, consequent, alternate, .. } => {
            collect_promotable_value(test, state, active_scopes, env);
            collect_promotable_value(consequent, state, active_scopes, env);
            collect_promotable_value(alternate, state, active_scopes, env);
        }
        ReactiveValue::LogicalExpression { left, right, .. } => {
            collect_promotable_value(left, state, active_scopes, env);
            collect_promotable_value(right, state, active_scopes, env);
        }
        ReactiveValue::OptionalExpression { value: inner, .. } => {
            collect_promotable_value(inner, state, active_scopes, env);
        }
    }
}

fn collect_promotable_terminal(
    stmt: &ReactiveTerminalStatement,
    state: &mut State,
    active_scopes: &mut SmallVec<[ScopeId; 2]>,
    env: &Environment,
) {
    match &stmt.terminal {
        ReactiveTerminal::Break { .. } | ReactiveTerminal::Continue { .. } => {}
        ReactiveTerminal::Return { value, .. } | ReactiveTerminal::Throw { value, .. } => {
            collect_promotable_place(value, state, active_scopes, env);
        }
        ReactiveTerminal::For { init, test, update, loop_block, .. } => {
            collect_promotable_value(init, state, active_scopes, env);
            collect_promotable_value(test, state, active_scopes, env);
            collect_promotable_block(loop_block, state, active_scopes, env);
            if let Some(update) = update {
                collect_promotable_value(update, state, active_scopes, env);
            }
        }
        ReactiveTerminal::ForOf { init, test, loop_block, .. } => {
            collect_promotable_value(init, state, active_scopes, env);
            collect_promotable_value(test, state, active_scopes, env);
            collect_promotable_block(loop_block, state, active_scopes, env);
        }
        ReactiveTerminal::ForIn { init, loop_block, .. } => {
            collect_promotable_value(init, state, active_scopes, env);
            collect_promotable_block(loop_block, state, active_scopes, env);
        }
        ReactiveTerminal::DoWhile { loop_block, test, .. } => {
            collect_promotable_block(loop_block, state, active_scopes, env);
            collect_promotable_value(test, state, active_scopes, env);
        }
        ReactiveTerminal::While { test, loop_block, .. } => {
            collect_promotable_value(test, state, active_scopes, env);
            collect_promotable_block(loop_block, state, active_scopes, env);
        }
        ReactiveTerminal::If { test, consequent, alternate, .. } => {
            collect_promotable_place(test, state, active_scopes, env);
            collect_promotable_block(consequent, state, active_scopes, env);
            if let Some(alt) = alternate {
                collect_promotable_block(alt, state, active_scopes, env);
            }
        }
        ReactiveTerminal::Switch { test, cases, .. } => {
            collect_promotable_place(test, state, active_scopes, env);
            for case in cases {
                if let Some(t) = &case.test {
                    collect_promotable_place(t, state, active_scopes, env);
                }
                if let Some(block) = &case.block {
                    collect_promotable_block(block, state, active_scopes, env);
                }
            }
        }
        ReactiveTerminal::Label { block, .. } => {
            collect_promotable_block(block, state, active_scopes, env);
        }
        ReactiveTerminal::Try { block, handler_binding, handler, .. } => {
            collect_promotable_block(block, state, active_scopes, env);
            if let Some(binding) = handler_binding {
                collect_promotable_place(binding, state, active_scopes, env);
            }
            collect_promotable_block(handler, state, active_scopes, env);
        }
    }
}

// =============================================================================
// Phase 2: PromoteTemporaries
// =============================================================================

fn promote_temporaries_block(block: &ReactiveBlock, state: &mut State, env: &mut Environment) {
    for stmt in block {
        match stmt {
            ReactiveStatement::Instruction(instr) => {
                promote_temporaries_value(&instr.value, state, env);
            }
            ReactiveStatement::Scope(scope) => {
                let scope_id = scope.scope;
                let scope_data = &env.scopes[scope_id];
                // Collect all IDs to promote first
                let mut ids_to_check: Vec<IdentifierId> = Vec::new();
                ids_to_check.extend(scope_data.dependencies.iter().map(|d| d.identifier));
                ids_to_check.extend(scope_data.declarations.iter().map(|(_, d)| d.identifier));
                for id in ids_to_check {
                    let identifier = &env.identifiers[id];
                    if identifier.name.is_none() {
                        promote_identifier(id, state, env);
                    }
                }
                promote_temporaries_block(&scope.instructions, state, env);
            }
            ReactiveStatement::PrunedScope(scope) => {
                let scope_id = scope.scope;
                let scope_data = &env.scopes[scope_id];
                let decls: Vec<(IdentifierId, DeclarationId)> = scope_data
                    .declarations
                    .iter()
                    .map(|(_, d)| {
                        let identifier = &env.identifiers[d.identifier];
                        (d.identifier, identifier.declaration_id)
                    })
                    .collect();
                for (id, decl_id) in decls {
                    let identifier = &env.identifiers[id];
                    if identifier.name.is_none()
                        && let Some(pruned) = &state.pruned[decl_id]
                        && pruned.used_outside_scope
                    {
                        promote_identifier(id, state, env);
                    }
                }
                promote_temporaries_block(&scope.instructions, state, env);
            }
            ReactiveStatement::Terminal(terminal) => {
                promote_temporaries_terminal(terminal, state, env);
            }
        }
    }
}

fn promote_temporaries_value(value: &ReactiveValue, state: &mut State, env: &mut Environment) {
    match value {
        ReactiveValue::Instruction(instr_value) => {
            // Visit inner functions: promote params and recurse into nested functions
            // TS: visitHirFunction(value.loweredFunc.func, state)
            match instr_value {
                InstructionValue::FunctionExpression { lowered_func, .. }
                | InstructionValue::ObjectMethod { lowered_func, .. } => {
                    visit_hir_function_for_promotion(lowered_func.func, state, env);
                }
                _ => {}
            }
        }
        ReactiveValue::SequenceExpression { instructions, value: inner, .. } => {
            for instr in instructions {
                promote_temporaries_value(&instr.value, state, env);
            }
            promote_temporaries_value(inner, state, env);
        }
        ReactiveValue::ConditionalExpression { test, consequent, alternate, .. } => {
            promote_temporaries_value(test, state, env);
            promote_temporaries_value(consequent, state, env);
            promote_temporaries_value(alternate, state, env);
        }
        ReactiveValue::LogicalExpression { left, right, .. } => {
            promote_temporaries_value(left, state, env);
            promote_temporaries_value(right, state, env);
        }
        ReactiveValue::OptionalExpression { value: inner, .. } => {
            promote_temporaries_value(inner, state, env);
        }
    }
}

fn promote_temporaries_terminal(
    stmt: &ReactiveTerminalStatement,
    state: &mut State,
    env: &mut Environment,
) {
    match &stmt.terminal {
        ReactiveTerminal::Break { .. } | ReactiveTerminal::Continue { .. } => {}
        ReactiveTerminal::Return { .. } | ReactiveTerminal::Throw { .. } => {}
        ReactiveTerminal::For { init, test, update, loop_block, .. } => {
            promote_temporaries_value(init, state, env);
            promote_temporaries_value(test, state, env);
            promote_temporaries_block(loop_block, state, env);
            if let Some(update) = update {
                promote_temporaries_value(update, state, env);
            }
        }
        ReactiveTerminal::ForOf { init, test, loop_block, .. } => {
            promote_temporaries_value(init, state, env);
            promote_temporaries_value(test, state, env);
            promote_temporaries_block(loop_block, state, env);
        }
        ReactiveTerminal::ForIn { init, loop_block, .. } => {
            promote_temporaries_value(init, state, env);
            promote_temporaries_block(loop_block, state, env);
        }
        ReactiveTerminal::DoWhile { loop_block, test, .. } => {
            promote_temporaries_block(loop_block, state, env);
            promote_temporaries_value(test, state, env);
        }
        ReactiveTerminal::While { test, loop_block, .. } => {
            promote_temporaries_value(test, state, env);
            promote_temporaries_block(loop_block, state, env);
        }
        ReactiveTerminal::If { consequent, alternate, .. } => {
            promote_temporaries_block(consequent, state, env);
            if let Some(alt) = alternate {
                promote_temporaries_block(alt, state, env);
            }
        }
        ReactiveTerminal::Switch { cases, .. } => {
            for case in cases {
                if let Some(block) = &case.block {
                    promote_temporaries_block(block, state, env);
                }
            }
        }
        ReactiveTerminal::Label { block, .. } => {
            promote_temporaries_block(block, state, env);
        }
        ReactiveTerminal::Try { block, handler, .. } => {
            promote_temporaries_block(block, state, env);
            promote_temporaries_block(handler, state, env);
        }
    }
}

// =============================================================================
// Helper: visit inner HIR function for promotion (mirrors TS visitHirFunction)
// =============================================================================

/// Promotes params and recursively visits nested functions for param promotion.
/// Specialized version of the TS `visitHirFunction` pattern for the PromoteTemporaries
/// phase — only promotes unnamed params and recurses into nested functions.
/// Other `visitHirFunction` behaviors (visitPlace on terminal operands, visitInstruction
/// on all instructions) are no-ops for this phase and are intentionally omitted.
fn visit_hir_function_for_promotion(func_id: FunctionId, state: &mut State, env: &mut Environment) {
    // Promote params of this function
    let param_ids: Vec<IdentifierId> = {
        let func = &env.functions[func_id];
        func.params
            .iter()
            .map(|param| match param {
                ParamPattern::Place(p) => p.identifier,
                ParamPattern::Spread(s) => s.place.identifier,
            })
            .collect()
    };
    for id in param_ids {
        let identifier = &env.identifiers[id];
        if identifier.name.is_none() {
            promote_identifier(id, state, env);
        }
    }

    // Find nested FunctionExpression/ObjectMethod in body instructions
    let nested_func_ids: Vec<FunctionId> = {
        let func = &env.functions[func_id];
        let mut nested = Vec::new();
        for (_, block) in &func.body.blocks {
            for &instr_id in &block.instructions {
                let instr = &func.instructions[instr_id.index()];
                match &instr.value {
                    InstructionValue::FunctionExpression { lowered_func, .. }
                    | InstructionValue::ObjectMethod { lowered_func, .. } => {
                        nested.push(lowered_func.func);
                    }
                    _ => {}
                }
            }
        }
        nested
    };
    for nested_id in nested_func_ids {
        visit_hir_function_for_promotion(nested_id, state, env);
    }
}

// =============================================================================
// Phase 3: PromoteInterposedTemporaries
// =============================================================================

fn promote_interposed_block(
    block: &ReactiveBlock,
    state: &mut State,
    inter_state: &mut InterState,
    consts: &mut DenseBitSet,
    globals: &mut DenseBitSet,
    env: &mut Environment,
) {
    for stmt in block {
        match stmt {
            ReactiveStatement::Instruction(instr) => {
                promote_interposed_instruction(instr, state, inter_state, consts, globals, env);
            }
            ReactiveStatement::Scope(scope) => {
                promote_interposed_block(
                    &scope.instructions,
                    state,
                    inter_state,
                    consts,
                    globals,
                    env,
                );
            }
            ReactiveStatement::PrunedScope(scope) => {
                promote_interposed_block(
                    &scope.instructions,
                    state,
                    inter_state,
                    consts,
                    globals,
                    env,
                );
            }
            ReactiveStatement::Terminal(terminal) => {
                promote_interposed_terminal(terminal, state, inter_state, consts, globals, env);
            }
        }
    }
}

fn promote_interposed_place(
    place: &Place,
    state: &mut State,
    inter_state: &mut InterState,
    consts: &DenseBitSet,
    env: &mut Environment,
) {
    let id = place.identifier;
    if inter_state.needs_promotion(id)
        && env.identifiers[id].name.is_none()
        && !consts.contains(id.index())
    {
        promote_identifier(id, state, env);
    }
}

fn promote_interposed_instruction(
    instr: &ReactiveInstruction,
    state: &mut State,
    inter_state: &mut InterState,
    consts: &mut DenseBitSet,
    globals: &mut DenseBitSet,
    env: &mut Environment,
) {
    // Check instruction value lvalues (assignment targets)
    match &instr.value {
        ReactiveValue::Instruction(iv) => {
            // Check eachInstructionValueLValue: these should all be named
            // (the TS pass asserts this but we just skip in Rust)

            match iv {
                InstructionValue::CallExpression { .. }
                | InstructionValue::MethodCall { .. }
                | InstructionValue::Await { .. }
                | InstructionValue::PropertyStore { .. }
                | InstructionValue::PropertyDelete { .. }
                | InstructionValue::ComputedStore { .. }
                | InstructionValue::ComputedDelete { .. }
                | InstructionValue::PostfixUpdateLocal { .. }
                | InstructionValue::PostfixUpdateContext { .. }
                | InstructionValue::PrefixUpdateLocal { .. }
                | InstructionValue::PrefixUpdateContext { .. }
                | InstructionValue::StoreLocal { .. }
                | InstructionValue::StoreContext { .. }
                | InstructionValue::StoreGlobal { .. }
                | InstructionValue::Destructure { .. } => {
                    let mut const_store = false;

                    match iv {
                        InstructionValue::StoreContext { lvalue, .. }
                        | InstructionValue::StoreLocal { lvalue, .. }
                            if (lvalue.kind == InstructionKind::Const
                                || lvalue.kind == InstructionKind::HoistedConst) =>
                        {
                            consts.insert(lvalue.place.identifier.index());
                            const_store = true;
                        }
                        _ => {}
                    }
                    if let InstructionValue::Destructure { lvalue, .. } = iv
                        && (lvalue.kind == InstructionKind::Const
                            || lvalue.kind == InstructionKind::HoistedConst)
                    {
                        for operand in each_pattern_operand(&lvalue.pattern) {
                            consts.insert(operand.identifier.index());
                        }
                        const_store = true;
                    }
                    if let InstructionValue::MethodCall { property, .. } = iv {
                        consts.insert(property.identifier.index());
                    }

                    // Visit operands
                    for place in each_instruction_value_operand(iv, env) {
                        promote_interposed_place(&place, state, inter_state, consts, env);
                    }

                    if !const_store
                        && (instr.lvalue.is_none()
                            || env.identifiers[instr.lvalue.as_ref().unwrap().identifier]
                                .name
                                .is_some())
                    {
                        // Mark all tracked temporaries as needing promotion in O(1).
                        inter_state.mark_all_needing_promotion();
                    }
                    if let Some(lvalue) = &instr.lvalue {
                        let identifier = &env.identifiers[lvalue.identifier];
                        if identifier.name.is_none() {
                            inter_state.track(lvalue.identifier);
                        }
                    }
                }
                InstructionValue::DeclareContext { lvalue, .. }
                | InstructionValue::DeclareLocal { lvalue, .. } => {
                    if lvalue.kind == InstructionKind::Const
                        || lvalue.kind == InstructionKind::HoistedConst
                    {
                        consts.insert(lvalue.place.identifier.index());
                    }
                    // Visit operands
                    for place in each_instruction_value_operand(iv, env) {
                        promote_interposed_place(&place, state, inter_state, consts, env);
                    }
                }
                InstructionValue::LoadContext { place: load_place, .. }
                | InstructionValue::LoadLocal { place: load_place, .. } => {
                    if let Some(lvalue) = &instr.lvalue {
                        let identifier = &env.identifiers[lvalue.identifier];
                        if identifier.name.is_none() {
                            if consts.contains(load_place.identifier.index()) {
                                consts.insert(lvalue.identifier.index());
                            }
                            inter_state.track(lvalue.identifier);
                        }
                    }
                    // Visit operands
                    for place in each_instruction_value_operand(iv, env) {
                        promote_interposed_place(&place, state, inter_state, consts, env);
                    }
                }
                InstructionValue::PropertyLoad { object, .. }
                | InstructionValue::ComputedLoad { object, .. } => {
                    if let Some(lvalue) = &instr.lvalue {
                        if globals.contains(object.identifier.index()) {
                            globals.insert(lvalue.identifier.index());
                            consts.insert(lvalue.identifier.index());
                        }
                        let identifier = &env.identifiers[lvalue.identifier];
                        if identifier.name.is_none() {
                            inter_state.track(lvalue.identifier);
                        }
                    }
                    // Visit operands
                    for place in each_instruction_value_operand(iv, env) {
                        promote_interposed_place(&place, state, inter_state, consts, env);
                    }
                }
                InstructionValue::LoadGlobal { .. } => {
                    if let Some(lvalue) = &instr.lvalue {
                        globals.insert(lvalue.identifier.index());
                    }
                    // Visit operands
                    for place in each_instruction_value_operand(iv, env) {
                        promote_interposed_place(&place, state, inter_state, consts, env);
                    }
                }
                _ => {
                    // Default: visit operands
                    for place in each_instruction_value_operand(iv, env) {
                        promote_interposed_place(&place, state, inter_state, consts, env);
                    }
                }
            }
        }
        ReactiveValue::SequenceExpression { instructions, value: inner, .. } => {
            for sub_instr in instructions {
                promote_interposed_instruction(sub_instr, state, inter_state, consts, globals, env);
            }
            promote_interposed_value(inner, state, inter_state, consts, globals, env);
        }
        ReactiveValue::ConditionalExpression { test, consequent, alternate, .. } => {
            promote_interposed_value(test, state, inter_state, consts, globals, env);
            promote_interposed_value(consequent, state, inter_state, consts, globals, env);
            promote_interposed_value(alternate, state, inter_state, consts, globals, env);
        }
        ReactiveValue::LogicalExpression { left, right, .. } => {
            promote_interposed_value(left, state, inter_state, consts, globals, env);
            promote_interposed_value(right, state, inter_state, consts, globals, env);
        }
        ReactiveValue::OptionalExpression { value: inner, .. } => {
            promote_interposed_value(inner, state, inter_state, consts, globals, env);
        }
    }
}

fn promote_interposed_value(
    value: &ReactiveValue,
    state: &mut State,
    inter_state: &mut InterState,
    consts: &mut DenseBitSet,
    globals: &mut DenseBitSet,
    env: &mut Environment,
) {
    match value {
        ReactiveValue::Instruction(iv) => {
            for place in each_instruction_value_operand(iv, env) {
                promote_interposed_place(&place, state, inter_state, consts, env);
            }
        }
        ReactiveValue::SequenceExpression { instructions, value: inner, .. } => {
            for instr in instructions {
                promote_interposed_instruction(instr, state, inter_state, consts, globals, env);
            }
            promote_interposed_value(inner, state, inter_state, consts, globals, env);
        }
        ReactiveValue::ConditionalExpression { test, consequent, alternate, .. } => {
            promote_interposed_value(test, state, inter_state, consts, globals, env);
            promote_interposed_value(consequent, state, inter_state, consts, globals, env);
            promote_interposed_value(alternate, state, inter_state, consts, globals, env);
        }
        ReactiveValue::LogicalExpression { left, right, .. } => {
            promote_interposed_value(left, state, inter_state, consts, globals, env);
            promote_interposed_value(right, state, inter_state, consts, globals, env);
        }
        ReactiveValue::OptionalExpression { value: inner, .. } => {
            promote_interposed_value(inner, state, inter_state, consts, globals, env);
        }
    }
}

fn promote_interposed_terminal(
    stmt: &ReactiveTerminalStatement,
    state: &mut State,
    inter_state: &mut InterState,
    consts: &mut DenseBitSet,
    globals: &mut DenseBitSet,
    env: &mut Environment,
) {
    match &stmt.terminal {
        ReactiveTerminal::Break { .. } | ReactiveTerminal::Continue { .. } => {}
        ReactiveTerminal::Return { value, .. } | ReactiveTerminal::Throw { value, .. } => {
            promote_interposed_place(value, state, inter_state, consts, env);
        }
        ReactiveTerminal::For { init, test, update, loop_block, .. } => {
            promote_interposed_value(init, state, inter_state, consts, globals, env);
            promote_interposed_value(test, state, inter_state, consts, globals, env);
            promote_interposed_block(loop_block, state, inter_state, consts, globals, env);
            if let Some(update) = update {
                promote_interposed_value(update, state, inter_state, consts, globals, env);
            }
        }
        ReactiveTerminal::ForOf { init, test, loop_block, .. } => {
            promote_interposed_value(init, state, inter_state, consts, globals, env);
            promote_interposed_value(test, state, inter_state, consts, globals, env);
            promote_interposed_block(loop_block, state, inter_state, consts, globals, env);
        }
        ReactiveTerminal::ForIn { init, loop_block, .. } => {
            promote_interposed_value(init, state, inter_state, consts, globals, env);
            promote_interposed_block(loop_block, state, inter_state, consts, globals, env);
        }
        ReactiveTerminal::DoWhile { loop_block, test, .. } => {
            promote_interposed_block(loop_block, state, inter_state, consts, globals, env);
            promote_interposed_value(test, state, inter_state, consts, globals, env);
        }
        ReactiveTerminal::While { test, loop_block, .. } => {
            promote_interposed_value(test, state, inter_state, consts, globals, env);
            promote_interposed_block(loop_block, state, inter_state, consts, globals, env);
        }
        ReactiveTerminal::If { test, consequent, alternate, .. } => {
            promote_interposed_place(test, state, inter_state, consts, env);
            promote_interposed_block(consequent, state, inter_state, consts, globals, env);
            if let Some(alt) = alternate {
                promote_interposed_block(alt, state, inter_state, consts, globals, env);
            }
        }
        ReactiveTerminal::Switch { test, cases, .. } => {
            promote_interposed_place(test, state, inter_state, consts, env);
            for case in cases {
                if let Some(t) = &case.test {
                    promote_interposed_place(t, state, inter_state, consts, env);
                }
                if let Some(block) = &case.block {
                    promote_interposed_block(block, state, inter_state, consts, globals, env);
                }
            }
        }
        ReactiveTerminal::Label { block, .. } => {
            promote_interposed_block(block, state, inter_state, consts, globals, env);
        }
        ReactiveTerminal::Try { block, handler_binding, handler, .. } => {
            promote_interposed_block(block, state, inter_state, consts, globals, env);
            if let Some(binding) = handler_binding {
                promote_interposed_place(binding, state, inter_state, consts, env);
            }
            promote_interposed_block(handler, state, inter_state, consts, globals, env);
        }
    }
}

// =============================================================================
// Helpers
// =============================================================================

fn promote_identifier(identifier_id: IdentifierId, state: &mut State, env: &mut Environment) {
    let identifier = &env.identifiers[identifier_id];
    assert!(
        identifier.name.is_none(),
        "promoteTemporary: Expected to be called only for temporary variables"
    );
    let decl_id = identifier.declaration_id;
    if state.tags.contains(decl_id.index()) {
        // JSX tag temporary: use capitalized name
        env.identifiers[identifier_id].name =
            Some(IdentifierName::Promoted(format_ident!(env.allocator, "#T{}", decl_id.index())));
    } else {
        env.identifiers[identifier_id].name =
            Some(IdentifierName::Promoted(format_ident!(env.allocator, "#t{}", decl_id.index())));
    }
    state.promoted.insert(decl_id.index());
}
