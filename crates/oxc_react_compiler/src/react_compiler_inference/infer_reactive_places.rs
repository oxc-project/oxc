// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

//! Infers which `Place`s are reactive.
//!
//! Ported from TypeScript `src/Inference/InferReactivePlaces.ts`.
//!
//! A place is reactive if it derives from any source of reactivity:
//! 1. Props (component parameters may change between renders)
//! 2. Hooks (can access state or context)
//! 3. `use` operator (can access context)
//! 4. Tagged templates (calls may produce a new result with stable operands)
//! 5. Mutation with reactive operands
//! 6. Conditional assignment based on reactive control flow

use oxc_diagnostics::OxcDiagnostic;
use oxc_index::IndexVec;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::diagnostics;
use crate::react_compiler_hir::dominator::{
    PostDominatorFrontiers, compute_normal_flow_post_dominator_frontiers,
    compute_post_dominator_frontiers,
};
use crate::react_compiler_hir::environment::Environment;
use crate::react_compiler_hir::object_shape::HookKind;
use crate::react_compiler_hir::visitors;
use crate::react_compiler_hir::{
    BlockId, Effect, FunctionId, HirFunction, IdentifierId, Instruction, InstructionId,
    InstructionValue, ParamPattern, Terminal, Type,
};

use crate::react_compiler_utils::DisjointSet;

use crate::react_compiler_inference::infer_reactive_scope_variables::find_disjoint_mutable_values;

// =============================================================================
// Public API
// =============================================================================

/// Infer which places in a function are reactive.
///
/// Corresponds to TS `inferReactivePlaces(fn: HIRFunction): void`.
pub fn infer_reactive_places(
    func: &mut HirFunction,
    env: &mut Environment,
) -> Result<(), OxcDiagnostic> {
    let mut aliased_identifiers = find_disjoint_mutable_values(func, env);
    let identifier_count = env.identifiers.len();
    let mut reactive_map = ReactivityMap::new(&mut aliased_identifiers, identifier_count);
    let mut stable_sidemap = StableSidemap::new(identifier_count);

    // Mark all function parameters as reactive
    for param in &func.params {
        let place = match param {
            ParamPattern::Place(p) => p,
            ParamPattern::Spread(s) => &s.place,
        };
        reactive_map.mark_reactive(place.identifier);
    }

    // Collect block IDs for iteration
    let block_ids: Vec<BlockId> = func.body.blocks.keys().copied().collect();

    let next_block_id = env.next_block_id().index() as u32;
    let mut frontiers = compute_post_dominator_frontiers(func, next_block_id, false)?;
    // Inside `try`, a store ends its block with a `MaybeThrow` whose handler edge skips
    // the rest of the `try`, so the frontiers above stop at that `MaybeThrow` and miss
    // the `If`/`Branch`/`Switch` that chose which store ran: a phi over the stores of
    // a ternary or of `if`/`switch` branches would never become reactive. Also add the
    // frontiers of normal control flow, keeping those through handler edges.
    if func
        .body
        .blocks
        .values()
        .any(|block| matches!(block.terminal, Terminal::MaybeThrow { handler: Some(_), .. }))
    {
        frontiers.extend(compute_normal_flow_post_dominator_frontiers(func, next_block_id, false)?);
    }
    let mut throwing_blocks = ThrowingBlocks::new(func, env, &frontiers);

    // Track phi operand reactive flags during fixpoint.
    // In TS, isReactive() sets place.reactive as a side effect. But when a phi
    // is already reactive, the TS `continue`s and skips operand processing.
    // We track which phi operand Places should be marked reactive.
    // Key: (block_id, phi_idx, operand_idx), Value: should be reactive
    let mut phi_operand_reactive: FxHashMap<(BlockId, usize, usize), bool> = FxHashMap::default();

    // Fixpoint iteration — compute reactive set
    loop {
        throwing_blocks.update(func, &frontiers, &mut reactive_map);
        for block_id in &block_ids {
            let block = func.body.blocks.get(block_id).unwrap();
            let has_reactive_control = is_reactive_controlled_block(
                block.id,
                func,
                &frontiers,
                &throwing_blocks,
                &mut reactive_map,
            );

            // Process phi nodes
            let block = func.body.blocks.get(block_id).unwrap();
            for (phi_idx, phi) in block.phis.iter().enumerate() {
                if reactive_map.is_reactive(phi.place.identifier) {
                    // TS does `continue` here — skips operand isReactive calls.
                    // phi operand reactive flags stay as they were from last visit.
                    continue;
                }
                let mut is_phi_reactive = false;
                for (op_idx, (_pred, operand)) in phi.operands.iter().enumerate() {
                    let op_reactive = reactive_map.is_reactive(operand.identifier);
                    // Record the reactive state for this operand at this point
                    phi_operand_reactive.insert((*block_id, phi_idx, op_idx), op_reactive);
                    if op_reactive {
                        is_phi_reactive = true;
                        break; // TS breaks here — remaining operands NOT visited
                    }
                }
                if is_phi_reactive {
                    reactive_map.mark_reactive(phi.place.identifier);
                } else {
                    for (pred, _operand) in &phi.operands {
                        if is_reactive_controlled_block(
                            *pred,
                            func,
                            &frontiers,
                            &throwing_blocks,
                            &mut reactive_map,
                        ) {
                            reactive_map.mark_reactive(phi.place.identifier);
                            break;
                        }
                    }
                }
            }

            // Process instructions
            let block = func.body.blocks.get(block_id).unwrap();
            for instr_id in &block.instructions {
                let instr = &func.instructions[instr_id.index()];

                // Handle stable identifier sources
                stable_sidemap.handle_instruction(instr, env);

                let value = &instr.value;

                // Check if any operand is reactive
                let mut has_reactive_input = false;
                let operands = visitors::each_instruction_value_operand(value, env);
                for op in &operands {
                    let reactive = reactive_map.is_reactive(op.identifier);
                    has_reactive_input = has_reactive_input || reactive;
                }

                // Hooks and `use` operator are sources of reactivity
                match value {
                    InstructionValue::CallExpression { callee, .. } => {
                        let callee_ty = &env.types[env.identifiers[callee.identifier].type_];
                        if get_hook_kind_for_type(env, callee_ty)?.is_some()
                            || is_use_operator_type(callee_ty)
                        {
                            has_reactive_input = true;
                        }
                    }
                    InstructionValue::TaggedTemplateExpression { .. } => {
                        // A tag may produce a new result even when its explicit operands are
                        // stable. Proven-pure tags retain the resulting scope; other tags have it
                        // flattened later so the call remains unconditional.
                        has_reactive_input = true;
                    }
                    InstructionValue::MethodCall { property, .. } => {
                        let property_ty = &env.types[env.identifiers[property.identifier].type_];
                        if get_hook_kind_for_type(env, property_ty)?.is_some()
                            || is_use_operator_type(property_ty)
                        {
                            has_reactive_input = true;
                        }
                    }
                    _ => {}
                }

                if has_reactive_input {
                    // Mark lvalues reactive (unless stable)
                    for lvalue in visitors::each_instruction_lvalue(instr) {
                        let lvalue_id = lvalue.identifier;
                        if stable_sidemap.is_stable(lvalue_id) {
                            continue;
                        }
                        reactive_map.mark_reactive(lvalue_id);
                    }
                }

                if has_reactive_input || has_reactive_control {
                    // Unlike the TS implementation, a `useMemo` callback that declares a
                    // context variable keeps its own scope (see DropManualMemoization) and
                    // is not inlined here, so it stays as a `FunctionExpression` whose
                    // operands are its captured values. The callback runs during render,
                    // so its captures behave like the reads of the corresponding inlined
                    // code: a captured value cannot change between capture and use, and
                    // its reactivity is already determined by its own stores and
                    // mutations. Marking the captures from a sibling reactive operand
                    // would instead report stable values such as `useRef` refs as
                    // missing memoization dependencies.
                    let is_preserved_memo_callback = match &instr.value {
                        InstructionValue::FunctionExpression { lowered_func, .. }
                        | InstructionValue::ObjectMethod { lowered_func, .. } => {
                            env.functions[lowered_func.func].preserve_memo_callback_scope
                        }
                        _ => false,
                    };

                    // Mark mutable operands reactive
                    if !is_preserved_memo_callback {
                        for op_place in &operands {
                            match op_place.effect {
                                Effect::Capture
                                | Effect::Store
                                | Effect::ConditionallyMutate
                                | Effect::ConditionallyMutateIterator
                                | Effect::Mutate => {
                                    let op_range =
                                        &env.identifiers[op_place.identifier].mutable_range;
                                    if op_range.contains(instr.id) {
                                        reactive_map.mark_reactive(op_place.identifier);
                                    }
                                }
                                Effect::Freeze | Effect::Read => {
                                    // no-op
                                }
                                Effect::Unknown => {
                                    return Err(diagnostics::unexpected_unknown_effect(
                                        op_place.span,
                                    ));
                                }
                            }
                        }
                    }
                }
            }

            // Process terminal operands (just to mark them reactive for output)
            for op in visitors::each_terminal_operand(&block.terminal) {
                reactive_map.is_reactive(op.identifier);
            }
        }

        if !reactive_map.snapshot() {
            break;
        }
    }

    // Propagate reactivity to inner functions (read-only phase, just queries reactive_map)
    propagate_reactivity_to_inner_functions_outer(func, env, &mut reactive_map);

    // Now apply reactive flags by replaying the traversal pattern.
    apply_reactive_flags_replay(
        func,
        env,
        &mut reactive_map,
        &mut stable_sidemap,
        &phi_operand_reactive,
    );

    Ok(())
}

// =============================================================================
// ReactivityMap
// =============================================================================

struct ReactivityMap<'a> {
    has_changes: bool,
    reactive: IndexVec<IdentifierId, bool>,
    aliased_identifiers: &'a mut DisjointSet<IdentifierId>,
}

impl<'a> ReactivityMap<'a> {
    fn new(
        aliased_identifiers: &'a mut DisjointSet<IdentifierId>,
        identifier_count: usize,
    ) -> Self {
        ReactivityMap {
            has_changes: false,
            reactive: IndexVec::from_vec(vec![false; identifier_count]),
            aliased_identifiers,
        }
    }

    fn is_reactive(&mut self, id: IdentifierId) -> bool {
        let canonical = self.aliased_identifiers.find_opt(id).unwrap_or(id);
        self.reactive[canonical]
    }

    fn mark_reactive(&mut self, id: IdentifierId) {
        let canonical = self.aliased_identifiers.find_opt(id).unwrap_or(id);
        if !self.reactive[canonical] {
            self.reactive[canonical] = true;
            self.has_changes = true;
        }
    }

    /// Reset change tracking, returns true if there were changes.
    fn snapshot(&mut self) -> bool {
        let had_changes = self.has_changes;
        self.has_changes = false;
        had_changes
    }
}

// =============================================================================
// StableSidemap
// =============================================================================

struct StableSidemap {
    map: IndexVec<IdentifierId, Option<bool>>,
}

impl StableSidemap {
    fn new(identifier_count: usize) -> Self {
        StableSidemap { map: IndexVec::from_vec(vec![None; identifier_count]) }
    }

    fn handle_instruction(&mut self, instr: &Instruction, env: &Environment) {
        let lvalue_id = instr.lvalue.identifier;
        let value = &instr.value;

        match value {
            InstructionValue::CallExpression { callee, .. }
            | InstructionValue::TaggedTemplateExpression { tag: callee, .. } => {
                let callee_ty = &env.types[env.identifiers[callee.identifier].type_];
                if evaluates_to_stable_type_or_container(env, callee_ty) {
                    let lvalue_ty = &env.types[env.identifiers[lvalue_id].type_];
                    if is_stable_type(lvalue_ty) {
                        self.map[lvalue_id] = Some(true);
                    } else {
                        self.map[lvalue_id] = Some(false);
                    }
                }
            }
            InstructionValue::MethodCall { property, .. } => {
                let property_ty = &env.types[env.identifiers[property.identifier].type_];
                if evaluates_to_stable_type_or_container(env, property_ty) {
                    let lvalue_ty = &env.types[env.identifiers[lvalue_id].type_];
                    if is_stable_type(lvalue_ty) {
                        self.map[lvalue_id] = Some(true);
                    } else {
                        self.map[lvalue_id] = Some(false);
                    }
                }
            }
            InstructionValue::PropertyLoad { object, .. } => {
                let source_id = object.identifier;
                if self.map[source_id].is_some() {
                    let lvalue_ty = &env.types[env.identifiers[lvalue_id].type_];
                    if is_stable_type_container(lvalue_ty) {
                        self.map[lvalue_id] = Some(false);
                    } else if is_stable_type(lvalue_ty) {
                        self.map[lvalue_id] = Some(true);
                    }
                }
            }
            InstructionValue::Destructure { value: val, .. } => {
                let source_id = val.identifier;
                if self.map[source_id].is_some() {
                    for lvalue in visitors::each_instruction_lvalue(instr) {
                        let lid = lvalue.identifier;
                        let lid_ty = &env.types[env.identifiers[lid].type_];
                        if is_stable_type_container(lid_ty) {
                            self.map[lid] = Some(false);
                        } else if is_stable_type(lid_ty) {
                            self.map[lid] = Some(true);
                        }
                    }
                }
            }
            InstructionValue::StoreLocal { lvalue, value: val, .. } => {
                if let Some(entry) = self.map[val.identifier] {
                    self.map[lvalue_id] = Some(entry);
                    self.map[lvalue.place.identifier] = Some(entry);
                }
            }
            InstructionValue::LoadLocal { place, .. } => {
                if let Some(entry) = self.map[place.identifier] {
                    self.map[lvalue_id] = Some(entry);
                }
            }
            _ => {}
        }
    }

    fn is_stable(&self, id: IdentifierId) -> bool {
        self.map[id].unwrap_or(false)
    }
}

// =============================================================================
// Control dominators (ported from ControlDominators.ts)
// =============================================================================

/// Returns whether a reactive value decides if `block_id` runs: a block in its
/// post-dominator frontier ends in an `If`/`Branch`/`Switch` with a reactive test, or may
/// throw to a `catch` and is decided by a reactive value (see [`ThrowingBlocks`]).
///
/// Unlike the TS implementation, this follows the frontiers of the controlling blocks
/// too: in `if (prop) { x = 1; if (FLAG) return; }`, the store's block is decided by
/// `FLAG` only directly, but `if (FLAG)` itself runs only when `prop` is truthy.
fn is_reactive_controlled_block(
    block_id: BlockId,
    func: &HirFunction,
    frontiers: &PostDominatorFrontiers,
    throwing_blocks: &ThrowingBlocks,
    reactive_map: &mut ReactivityMap,
) -> bool {
    let mut visited = FxHashSet::default();
    let mut worklist = vec![block_id];
    while let Some(block_id) = worklist.pop() {
        for control_block_id in frontiers.iter(block_id) {
            if !visited.insert(control_block_id) {
                continue;
            }
            if has_reactive_test(control_block_id, func, reactive_map)
                || throwing_blocks.reactive.contains(&control_block_id)
            {
                return true;
            }
            worklist.push(control_block_id);
        }
    }
    false
}

/// Returns whether the block ends in an `If`/`Branch`/`Switch` with a reactive test.
fn has_reactive_test(
    block_id: BlockId,
    func: &HirFunction,
    reactive_map: &mut ReactivityMap,
) -> bool {
    let control_block = func.body.blocks.get(&block_id).unwrap();
    match &control_block.terminal {
        Terminal::If { test, .. } | Terminal::Branch { test, .. } => {
            reactive_map.is_reactive(test.identifier)
        }
        Terminal::Switch { test, cases, .. } => {
            reactive_map.is_reactive(test.identifier)
                || cases.iter().any(|case| {
                    case.test.as_ref().is_some_and(|test| reactive_map.is_reactive(test.identifier))
                })
        }
        _ => false,
    }
}

/// The blocks that may throw to a `catch` (end in a `MaybeThrow` with a handler), and
/// which of them a reactive value decides.
///
/// Such a block decides whether the rest of the `try` runs or the `catch` does, so it
/// controls the blocks whose frontier contains it, like a branch. Whether it throws
/// depends on the values it reads, and on whether it runs at all, which the blocks in
/// its own frontier decide.
struct ThrowingBlocks {
    /// The values each block reads.
    operands: FxHashMap<BlockId, Vec<IdentifierId>>,
    /// For each block, the blocks whose frontier contains it.
    dependents: FxHashMap<BlockId, Vec<BlockId>>,
    /// The blocks a reactive value decides, as of the last [`Self::update`].
    reactive: FxHashSet<BlockId>,
}

impl ThrowingBlocks {
    fn new(func: &HirFunction, env: &Environment, frontiers: &PostDominatorFrontiers) -> Self {
        let operands: FxHashMap<BlockId, Vec<IdentifierId>> = func
            .body
            .blocks
            .values()
            .filter(|block| matches!(block.terminal, Terminal::MaybeThrow { handler: Some(_), .. }))
            .map(|block| {
                let operands = block
                    .instructions
                    .iter()
                    .flat_map(|instr_id| {
                        visitors::each_instruction_value_operand(
                            &func.instructions[instr_id.index()].value,
                            env,
                        )
                    })
                    .map(|place| place.identifier)
                    .collect();
                (block.id, operands)
            })
            .collect();
        let mut dependents: FxHashMap<BlockId, Vec<BlockId>> = FxHashMap::default();
        for &block_id in operands.keys() {
            for control_block_id in frontiers.iter(block_id) {
                if operands.contains_key(&control_block_id) {
                    dependents.entry(control_block_id).or_default().push(block_id);
                }
            }
        }
        Self { operands, dependents, reactive: FxHashSet::default() }
    }

    /// Adds the blocks that read a reactive value or run under a reactive branch, and
    /// the blocks they control in turn.
    ///
    /// Reactivity only grows, so the set only grows. It can lag behind values marked
    /// reactive later in the same fixpoint iteration; those marks force another
    /// iteration, which calls this again.
    fn update(
        &mut self,
        func: &HirFunction,
        frontiers: &PostDominatorFrontiers,
        reactive_map: &mut ReactivityMap,
    ) {
        let mut worklist = Vec::new();
        for (&block_id, operands) in &self.operands {
            if !self.reactive.contains(&block_id)
                && (operands.iter().any(|&id| reactive_map.is_reactive(id))
                    || frontiers.iter(block_id).any(|control_block_id| {
                        has_reactive_test(control_block_id, func, reactive_map)
                    }))
            {
                self.reactive.insert(block_id);
                worklist.push(block_id);
            }
        }
        while let Some(block_id) = worklist.pop() {
            for &dependent in self.dependents.get(&block_id).into_iter().flatten() {
                if self.reactive.insert(dependent) {
                    worklist.push(dependent);
                }
            }
        }
    }
}

// =============================================================================
// Type helpers (ported from HIR.ts)
// =============================================================================

use crate::react_compiler_hir::is_use_operator_type;

fn get_hook_kind_for_type<'a>(
    env: &'a Environment,
    ty: &Type,
) -> Result<Option<&'a HookKind>, OxcDiagnostic> {
    env.get_hook_kind_for_type(ty)
}

fn is_stable_type(ty: &Type) -> bool {
    match ty {
        Type::Function { shape_id: Some(id), .. } => {
            matches!(
                id.as_str(),
                "BuiltInSetState"
                    | "BuiltInSetActionState"
                    | "BuiltInDispatch"
                    | "BuiltInStartTransition"
                    | "BuiltInSetOptimistic"
            )
        }
        Type::Object { shape_id: Some(id) } => {
            matches!(id.as_str(), "BuiltInUseRefId")
        }
        _ => false,
    }
}

fn is_stable_type_container(ty: &Type) -> bool {
    match ty {
        Type::Object { shape_id: Some(id) } => {
            matches!(
                id.as_str(),
                "BuiltInUseState"
                    | "BuiltInUseActionState"
                    | "BuiltInUseReducer"
                    | "BuiltInUseOptimistic"
                    | "BuiltInUseTransition"
            )
        }
        _ => false,
    }
}

fn evaluates_to_stable_type_or_container(env: &Environment, callee_ty: &Type) -> bool {
    if let Some(hook_kind) = get_hook_kind_for_type(env, callee_ty).ok().flatten() {
        matches!(
            hook_kind,
            HookKind::UseState
                | HookKind::UseReducer
                | HookKind::UseActionState
                | HookKind::UseRef
                | HookKind::UseTransition
                | HookKind::UseOptimistic
        )
    } else {
        false
    }
}

// =============================================================================
// Propagate reactivity to inner functions
// =============================================================================

fn propagate_reactivity_to_inner_functions_outer(
    func: &HirFunction,
    env: &Environment,
    reactive_map: &mut ReactivityMap,
) {
    for (_block_id, block) in &func.body.blocks {
        for instr_id in &block.instructions {
            let instr = &func.instructions[instr_id.index()];
            match &instr.value {
                InstructionValue::FunctionExpression { lowered_func, .. }
                | InstructionValue::ObjectMethod { lowered_func, .. } => {
                    propagate_reactivity_to_inner_functions_inner(
                        lowered_func.func,
                        env,
                        reactive_map,
                    );
                }
                _ => {}
            }
        }
    }
}

fn propagate_reactivity_to_inner_functions_inner(
    func_id: FunctionId,
    env: &Environment,
    reactive_map: &mut ReactivityMap,
) {
    let inner_func = &env.functions[func_id];

    for (_block_id, block) in &inner_func.body.blocks {
        for instr_id in &block.instructions {
            let instr = &inner_func.instructions[instr_id.index()];

            for op in visitors::each_instruction_value_operand(&instr.value, env) {
                reactive_map.is_reactive(op.identifier);
            }

            match &instr.value {
                InstructionValue::FunctionExpression { lowered_func, .. }
                | InstructionValue::ObjectMethod { lowered_func, .. } => {
                    propagate_reactivity_to_inner_functions_inner(
                        lowered_func.func,
                        env,
                        reactive_map,
                    );
                }
                _ => {}
            }
        }

        for op in visitors::each_terminal_operand(&block.terminal) {
            reactive_map.is_reactive(op.identifier);
        }
    }
}

// =============================================================================
// Apply reactive flags to the HIR (replay pass)
// =============================================================================

fn apply_reactive_flags_replay(
    func: &mut HirFunction,
    env: &mut Environment,
    reactive_map: &mut ReactivityMap,
    stable_sidemap: &mut StableSidemap,
    phi_operand_reactive: &FxHashMap<(BlockId, usize, usize), bool>,
) {
    let reactive_ids = build_reactive_id_set(reactive_map);

    // 1. Mark params
    for param in &mut func.params {
        let place = match param {
            ParamPattern::Place(p) => p,
            ParamPattern::Spread(s) => &mut s.place,
        };
        place.reactive = true;
    }

    // 2. Walk blocks
    let block_ids: Vec<BlockId> = func.body.blocks.keys().copied().collect();

    for block_id in &block_ids {
        let block = func.body.blocks.get(block_id).unwrap();

        // 2a. Phi nodes
        let phi_count = block.phis.len();
        for phi_idx in 0..phi_count {
            let block = func.body.blocks.get_mut(block_id).unwrap();
            let phi = &mut block.phis[phi_idx];

            if reactive_ids[phi.place.identifier] {
                phi.place.reactive = true;
            }

            for (op_idx, (_pred, operand)) in phi.operands.iter_mut().enumerate() {
                if let Some(&is_reactive) = phi_operand_reactive.get(&(*block_id, phi_idx, op_idx))
                    && is_reactive
                {
                    operand.reactive = true;
                }
            }
        }

        // 2b. Instructions
        let block = func.body.blocks.get(block_id).unwrap();
        let instr_ids: Vec<InstructionId> = block.instructions.iter().copied().collect();

        for instr_id in &instr_ids {
            let instr = &func.instructions[instr_id.index()];

            // Compute hasReactiveInput by checking value operands
            let mut has_reactive_input = false;
            for operand in visitors::each_instruction_value_operand(&instr.value, env) {
                if reactive_ids[operand.identifier] {
                    has_reactive_input = true;
                    break;
                }
            }

            // Check hooks/use
            match &instr.value {
                InstructionValue::CallExpression { callee, .. } => {
                    let callee_ty = &env.types[env.identifiers[callee.identifier].type_];
                    if get_hook_kind_for_type(env, callee_ty).ok().flatten().is_some()
                        || is_use_operator_type(callee_ty)
                    {
                        has_reactive_input = true;
                    }
                }
                InstructionValue::TaggedTemplateExpression { .. } => {
                    // Mirror the fixpoint rule above when writing the final reactive flags.
                    has_reactive_input = true;
                }
                InstructionValue::MethodCall { property, .. } => {
                    let property_ty = &env.types[env.identifiers[property.identifier].type_];
                    if get_hook_kind_for_type(env, property_ty).ok().flatten().is_some()
                        || is_use_operator_type(property_ty)
                    {
                        has_reactive_input = true;
                    }
                }
                _ => {}
            }

            // Value operands: set reactive flag using canonical visitor
            let instr = &mut func.instructions[instr_id.index()];
            visitors::for_each_instruction_value_operand_mut(&mut instr.value, &mut |place| {
                if reactive_ids[place.identifier] {
                    place.reactive = true;
                }
            });
            // FunctionExpression/ObjectMethod context variables require env access
            if let InstructionValue::FunctionExpression { lowered_func, .. }
            | InstructionValue::ObjectMethod { lowered_func, .. } = &mut instr.value
            {
                let inner_func = &mut env.functions[lowered_func.func];
                for ctx in &mut inner_func.context {
                    if reactive_ids[ctx.identifier] {
                        ctx.reactive = true;
                    }
                }
            }

            // Lvalues: markReactive is called only when hasReactiveInput
            if has_reactive_input {
                let lvalue_id = instr.lvalue.identifier;
                if !stable_sidemap.is_stable(lvalue_id) && reactive_ids[lvalue_id] {
                    instr.lvalue.reactive = true;
                }
                // Handle value lvalues — includes DeclareContext/StoreContext which
                // for_each_instruction_lvalue_mut skips, so we use a direct match.
                match &mut instr.value {
                    InstructionValue::DeclareLocal { lvalue, .. }
                    | InstructionValue::DeclareContext { lvalue, .. }
                    | InstructionValue::StoreLocal { lvalue, .. }
                    | InstructionValue::StoreContext { lvalue, .. } => {
                        let id = lvalue.place.identifier;
                        if !stable_sidemap.is_stable(id) && reactive_ids[id] {
                            lvalue.place.reactive = true;
                        }
                    }
                    InstructionValue::Destructure { lvalue, .. } => {
                        visitors::for_each_pattern_operand_mut(&mut lvalue.pattern, &mut |place| {
                            if !stable_sidemap.is_stable(place.identifier)
                                && reactive_ids[place.identifier]
                            {
                                place.reactive = true;
                            }
                        });
                    }
                    InstructionValue::PrefixUpdateLocal { lvalue, .. }
                    | InstructionValue::PrefixUpdateContext { lvalue, .. }
                    | InstructionValue::PostfixUpdateLocal { lvalue, .. }
                    | InstructionValue::PostfixUpdateContext { lvalue, .. } => {
                        let id = lvalue.identifier;
                        if !stable_sidemap.is_stable(id) && reactive_ids[id] {
                            lvalue.reactive = true;
                        }
                    }
                    _ => {}
                }
            }
        }

        // 2c. Terminal operands
        let block = func.body.blocks.get_mut(block_id).unwrap();
        visitors::for_each_terminal_operand_mut(&mut block.terminal, &mut |place| {
            if reactive_ids[place.identifier] {
                place.reactive = true;
            }
        });
    }

    // 3. Apply to inner functions
    apply_reactive_flags_to_inner_functions(func, env, &reactive_ids);
}

fn build_reactive_id_set(reactive_map: &mut ReactivityMap) -> IndexVec<IdentifierId, bool> {
    let mut result = reactive_map.reactive.clone();
    let reactive = &reactive_map.reactive;
    reactive_map.aliased_identifiers.for_each(|id, canonical| {
        if reactive[canonical] {
            result[id] = true;
        }
    });
    result
}

fn apply_reactive_flags_to_inner_functions(
    func: &HirFunction,
    env: &mut Environment,
    reactive_ids: &IndexVec<IdentifierId, bool>,
) {
    for (_block_id, block) in &func.body.blocks {
        for instr_id in &block.instructions {
            let instr = &func.instructions[instr_id.index()];
            match &instr.value {
                InstructionValue::FunctionExpression { lowered_func, .. }
                | InstructionValue::ObjectMethod { lowered_func, .. } => {
                    apply_reactive_flags_to_inner_func(lowered_func.func, env, reactive_ids);
                }
                _ => {}
            }
        }
    }
}

fn apply_reactive_flags_to_inner_func(
    func_id: FunctionId,
    env: &mut Environment,
    reactive_ids: &IndexVec<IdentifierId, bool>,
) {
    // Collect nested function IDs first to avoid borrow issues
    let nested_func_ids: Vec<FunctionId> = {
        let func = &env.functions[func_id];
        let mut ids = Vec::new();
        for (_block_id, block) in &func.body.blocks {
            for instr_id in &block.instructions {
                let instr = &func.instructions[instr_id.index()];
                match &instr.value {
                    InstructionValue::FunctionExpression { lowered_func, .. }
                    | InstructionValue::ObjectMethod { lowered_func, .. } => {
                        ids.push(lowered_func.func);
                    }
                    _ => {}
                }
            }
        }
        ids
    };

    // Apply reactive flags using canonical visitors
    let inner_func = &mut env.functions[func_id];
    for (_block_id, block) in &mut inner_func.body.blocks {
        for instr_id in &block.instructions {
            let instr = &mut inner_func.instructions[instr_id.index()];
            visitors::for_each_instruction_value_operand_mut(&mut instr.value, &mut |place| {
                if reactive_ids[place.identifier] {
                    place.reactive = true;
                }
            });
        }
        visitors::for_each_terminal_operand_mut(&mut block.terminal, &mut |place| {
            if reactive_ids[place.identifier] {
                place.reactive = true;
            }
        });
    }

    // Recurse into nested functions, and set reactive on their context variables
    for nested_id in nested_func_ids {
        let nested_func = &mut env.functions[nested_id];
        for ctx in &mut nested_func.context {
            if reactive_ids[ctx.identifier] {
                ctx.reactive = true;
            }
        }
        apply_reactive_flags_to_inner_func(nested_id, env, reactive_ids);
    }
}
