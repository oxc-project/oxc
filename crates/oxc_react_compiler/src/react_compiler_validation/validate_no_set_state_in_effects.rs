// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

//! Validates against calling setState in the body of an effect (useEffect and friends),
//! while allowing calling setState in callbacks scheduled by the effect.
//!
//! Calling setState during execution of a useEffect triggers a re-render, which is
//! often bad for performance and frequently has more efficient and straightforward
//! alternatives. See https://react.dev/learn/you-might-not-need-an-effect for examples.
//!
//! Port of ValidateNoSetStateInEffects.ts.

use rustc_hash::{FxHashMap, FxHashSet};

use oxc_diagnostics::{Diagnostics, OxcDiagnostic};
use oxc_index::IndexSlice;

use crate::diagnostics;
use crate::react_compiler_hir::ArrayPatternElement;
use crate::react_compiler_hir::ObjectPropertyOrSpread;
use crate::react_compiler_hir::Pattern;
use crate::react_compiler_hir::dominator::compute_post_dominator_frontiers;
use crate::react_compiler_hir::environment::Environment;
use crate::react_compiler_hir::{
    BlockId, FunctionId, HirFunction, Identifier, IdentifierId, InstructionValue, PlaceOrSpread,
    Terminal, Type, TypeId, is_ref_value_type, is_set_state_type, is_use_effect_event_type,
    is_use_effect_hook_type, is_use_insertion_effect_hook_type, is_use_layout_effect_hook_type,
    is_use_ref_type, visitors,
};
use oxc_span::Span;

pub fn validate_no_set_state_in_effects(
    func: &HirFunction,
    env: &Environment,
) -> Result<Diagnostics, OxcDiagnostic> {
    let identifiers = &env.identifiers;
    let types = &env.types;
    let functions = &env.functions;

    // Map from IdentifierId to the Place where the setState originated
    let mut set_state_functions: FxHashMap<IdentifierId, SetStateInfo> = FxHashMap::default();
    let mut errors = Diagnostics::new();

    for (_block_id, block) in &func.body.blocks {
        for &instr_id in &block.instructions {
            let instr = &func.instructions[instr_id.index()];
            match &instr.value {
                InstructionValue::LoadLocal { place, .. } => {
                    if set_state_functions.contains_key(&place.identifier) {
                        let info = set_state_functions[&place.identifier].clone();
                        set_state_functions.insert(instr.lvalue.identifier, info);
                    }
                }
                InstructionValue::StoreLocal { lvalue, value, .. } => {
                    if set_state_functions.contains_key(&value.identifier) {
                        let info = set_state_functions[&value.identifier].clone();
                        set_state_functions.insert(lvalue.place.identifier, info.clone());
                        set_state_functions.insert(instr.lvalue.identifier, info);
                    }
                }
                InstructionValue::FunctionExpression { lowered_func, .. } => {
                    // Check if any context capture references a setState
                    let inner_func = &functions[lowered_func.func];
                    let has_set_state_operand = inner_func.context.iter().any(|ctx_place| {
                        is_set_state_type_by_id(ctx_place.identifier, identifiers, types)
                            || set_state_functions.contains_key(&ctx_place.identifier)
                    });

                    if has_set_state_operand {
                        let callee = get_set_state_call(
                            inner_func,
                            &mut set_state_functions,
                            identifiers,
                            types,
                            functions,
                            env.config.enable_allow_set_state_from_refs_in_effects,
                            env.next_block_id_counter,
                        )?;
                        if let Some(info) = callee {
                            set_state_functions.insert(instr.lvalue.identifier, info);
                        }
                    }
                }
                InstructionValue::MethodCall { property, args, .. } => {
                    let prop_type = &types[identifiers[property.identifier].type_];
                    if is_use_effect_event_type(prop_type) {
                        if let Some(PlaceOrSpread::Place(arg_place)) = args.first()
                            && let Some(info) = set_state_functions.get(&arg_place.identifier)
                        {
                            set_state_functions.insert(instr.lvalue.identifier, info.clone());
                        }
                    } else if (is_use_effect_hook_type(prop_type)
                        || is_use_layout_effect_hook_type(prop_type)
                        || is_use_insertion_effect_hook_type(prop_type))
                        && let Some(PlaceOrSpread::Place(arg_place)) = args.first()
                        && let Some(info) = set_state_functions.get(&arg_place.identifier)
                    {
                        push_error(
                            &mut errors,
                            info,
                            property.span,
                            env.config.enable_verbose_no_set_state_in_effect,
                        );
                    }
                }
                InstructionValue::CallExpression { callee, args, .. } => {
                    let callee_type = &types[identifiers[callee.identifier].type_];
                    if is_use_effect_event_type(callee_type) {
                        if let Some(PlaceOrSpread::Place(arg_place)) = args.first()
                            && let Some(info) = set_state_functions.get(&arg_place.identifier)
                        {
                            set_state_functions.insert(instr.lvalue.identifier, info.clone());
                        }
                    } else if (is_use_effect_hook_type(callee_type)
                        || is_use_layout_effect_hook_type(callee_type)
                        || is_use_insertion_effect_hook_type(callee_type))
                        && let Some(PlaceOrSpread::Place(arg_place)) = args.first()
                        && let Some(info) = set_state_functions.get(&arg_place.identifier)
                    {
                        push_error(
                            &mut errors,
                            info,
                            callee.span,
                            env.config.enable_verbose_no_set_state_in_effect,
                        );
                    }
                }
                _ => {}
            }
        }
    }

    Ok(errors)
}

#[derive(Debug, Clone)]
struct SetStateInfo {
    span: Option<Span>,
}

fn is_set_state_type_by_id(
    identifier_id: IdentifierId,
    identifiers: &IndexSlice<IdentifierId, [Identifier]>,
    types: &IndexSlice<TypeId, [Type]>,
) -> bool {
    let ident = &identifiers[identifier_id];
    let ty = &types[ident.type_];
    is_set_state_type(ty)
}

fn push_error(
    errors: &mut Diagnostics,
    info: &SetStateInfo,
    effect_span: Option<Span>,
    enable_verbose: bool,
) {
    if enable_verbose {
        errors.push(diagnostics::set_state_in_effect(info.span, effect_span, true));
    } else {
        errors.push(diagnostics::set_state_in_effect(info.span, effect_span, false));
    }
}

/// Recursively collect all Place identifiers from a destructure pattern.
fn collect_destructure_places(pattern: &Pattern, ref_derived_values: &mut FxHashSet<IdentifierId>) {
    match pattern {
        Pattern::Array(arr) => {
            for item in &arr.items {
                match item {
                    ArrayPatternElement::Place(p) => {
                        ref_derived_values.insert(p.identifier);
                    }
                    ArrayPatternElement::Spread(s) => {
                        ref_derived_values.insert(s.place.identifier);
                    }
                    ArrayPatternElement::Hole => {}
                }
            }
        }
        Pattern::Object(obj) => {
            for prop in &obj.properties {
                match prop {
                    ObjectPropertyOrSpread::Property(p) => {
                        ref_derived_values.insert(p.place.identifier);
                    }
                    ObjectPropertyOrSpread::Spread(s) => {
                        ref_derived_values.insert(s.place.identifier);
                    }
                }
            }
        }
    }
}

fn is_derived_from_ref(
    id: IdentifierId,
    ref_derived_values: &FxHashSet<IdentifierId>,
    identifiers: &IndexSlice<IdentifierId, [Identifier]>,
    types: &IndexSlice<TypeId, [Type]>,
) -> bool {
    if ref_derived_values.contains(&id) {
        return true;
    }
    let ident = &identifiers[id];
    let ty = &types[ident.type_];
    is_use_ref_type(ty) || is_ref_value_type(ty)
}

/// Collects all operand IdentifierIds from an instruction value.
/// Uses the canonical `each_instruction_value_operand_with_functions` from visitors.
fn collect_operands(
    value: &InstructionValue,
    functions: &IndexSlice<FunctionId, [HirFunction]>,
) -> Vec<IdentifierId> {
    visitors::each_instruction_value_operand_with_functions(value, functions)
        .into_iter()
        .map(|p| p.identifier)
        .collect()
}

/// Creates a function that checks whether a block is "control-dominated" by
/// a ref-derived condition. A block is ref-controlled if its post-dominator
/// frontier contains a block whose terminal tests a ref-derived value.
fn create_ref_controlled_block_checker(
    func: &HirFunction,
    next_block_id_counter: u32,
    ref_derived_values: &FxHashSet<IdentifierId>,
    identifiers: &IndexSlice<IdentifierId, [Identifier]>,
    types: &IndexSlice<TypeId, [Type]>,
) -> Result<FxHashMap<BlockId, bool>, OxcDiagnostic> {
    let frontiers = compute_post_dominator_frontiers(func, next_block_id_counter, false)?;
    let mut cache: FxHashMap<BlockId, bool> = FxHashMap::default();

    for (block_id, _block) in &func.body.blocks {
        let mut is_controlled = false;

        for frontier_block_id in frontiers.iter(*block_id) {
            let control_block = &func.body.blocks[&frontier_block_id];
            match &control_block.terminal {
                Terminal::If { test, .. } | Terminal::Branch { test, .. } => {
                    if is_derived_from_ref(test.identifier, ref_derived_values, identifiers, types)
                    {
                        is_controlled = true;
                        break;
                    }
                }
                Terminal::Switch { test, cases, .. } => {
                    if is_derived_from_ref(test.identifier, ref_derived_values, identifiers, types)
                    {
                        is_controlled = true;
                        break;
                    }
                    for case in cases {
                        if let Some(case_test) = &case.test
                            && is_derived_from_ref(
                                case_test.identifier,
                                ref_derived_values,
                                identifiers,
                                types,
                            )
                        {
                            is_controlled = true;
                            break;
                        }
                    }
                    if is_controlled {
                        break;
                    }
                }
                _ => {}
            }
        }

        cache.insert(*block_id, is_controlled);
    }

    Ok(cache)
}

/// Checks inner function body for direct setState calls. Returns the callee Place info
/// if a setState call is found in the function body.
/// Tracks ref-derived values to allow setState when the value being set comes from a ref.
#[allow(clippy::too_many_arguments)]
fn get_set_state_call(
    func: &HirFunction,
    set_state_functions: &mut FxHashMap<IdentifierId, SetStateInfo>,
    identifiers: &IndexSlice<IdentifierId, [Identifier]>,
    types: &IndexSlice<TypeId, [Type]>,
    functions: &IndexSlice<FunctionId, [HirFunction]>,
    enable_allow_set_state_from_refs: bool,
    next_block_id_counter: u32,
) -> Result<Option<SetStateInfo>, OxcDiagnostic> {
    let mut ref_derived_values: FxHashSet<IdentifierId> = FxHashSet::default();
    let blocks_after_await: Option<FxHashSet<BlockId>> =
        if func.is_async { Some(compute_blocks_starting_after_await(func)) } else { None };

    // First pass: collect ref-derived values (needed before building control dominator checker)
    // We do a pre-pass to seed ref_derived_values so the control dominator checker has them.
    if enable_allow_set_state_from_refs {
        for (_block_id, block) in &func.body.blocks {
            for phi in &block.phis {
                let is_phi_derived = phi.operands.values().any(|operand| {
                    is_derived_from_ref(operand.identifier, &ref_derived_values, identifiers, types)
                });
                if is_phi_derived {
                    ref_derived_values.insert(phi.place.identifier);
                }
            }

            for &instr_id in &block.instructions {
                let instr = &func.instructions[instr_id.index()];

                let operands = collect_operands(&instr.value, functions);
                let has_ref_operand = operands.iter().any(|op_id| {
                    is_derived_from_ref(*op_id, &ref_derived_values, identifiers, types)
                });

                if has_ref_operand {
                    ref_derived_values.insert(instr.lvalue.identifier);
                    if let InstructionValue::Destructure { lvalue, .. } = &instr.value {
                        collect_destructure_places(&lvalue.pattern, &mut ref_derived_values);
                    }
                    if let InstructionValue::StoreLocal { lvalue, .. } = &instr.value {
                        ref_derived_values.insert(lvalue.place.identifier);
                    }
                }

                if let InstructionValue::PropertyLoad { object, property, .. } = &instr.value
                    && property.is_string("current")
                {
                    let obj_ident = &identifiers[object.identifier];
                    let obj_ty = &types[obj_ident.type_];
                    if is_use_ref_type(obj_ty) || is_ref_value_type(obj_ty) {
                        ref_derived_values.insert(instr.lvalue.identifier);
                    }
                }
            }
        }
    }

    // Build control dominator checker after collecting ref-derived values
    let ref_controlled_blocks = if enable_allow_set_state_from_refs {
        create_ref_controlled_block_checker(
            func,
            next_block_id_counter,
            &ref_derived_values,
            identifiers,
            types,
        )?
    } else {
        FxHashMap::default()
    };

    let is_ref_controlled_block = |block_id: BlockId| -> bool {
        ref_controlled_blocks.get(&block_id).copied().unwrap_or(false)
    };

    // Reset and redo: second pass with control dominator info available
    ref_derived_values.clear();

    for (_block_id, block) in &func.body.blocks {
        // Track ref-derived values through phis
        if enable_allow_set_state_from_refs {
            for phi in &block.phis {
                if is_derived_from_ref(
                    phi.place.identifier,
                    &ref_derived_values,
                    identifiers,
                    types,
                ) {
                    continue;
                }
                let is_phi_derived = phi.operands.values().any(|operand| {
                    is_derived_from_ref(operand.identifier, &ref_derived_values, identifiers, types)
                });
                if is_phi_derived {
                    ref_derived_values.insert(phi.place.identifier);
                } else {
                    // Fallback: check if any predecessor block is ref-controlled
                    let mut found = false;
                    for pred in phi.operands.keys() {
                        if is_ref_controlled_block(*pred) {
                            ref_derived_values.insert(phi.place.identifier);
                            found = true;
                            break;
                        }
                    }
                    if found {
                        continue;
                    }
                }
            }
        }

        let mut is_after_await =
            blocks_after_await.as_ref().is_some_and(|blocks| blocks.contains(&block.id));
        for &instr_id in &block.instructions {
            let instr = &func.instructions[instr_id.index()];

            // Track ref-derived values through instructions
            if enable_allow_set_state_from_refs {
                let operands = collect_operands(&instr.value, functions);
                let has_ref_operand = operands.iter().any(|op_id| {
                    is_derived_from_ref(*op_id, &ref_derived_values, identifiers, types)
                });

                if has_ref_operand {
                    ref_derived_values.insert(instr.lvalue.identifier);
                    // For Destructure, also mark all pattern places as ref-derived
                    if let InstructionValue::Destructure { lvalue, .. } = &instr.value {
                        collect_destructure_places(&lvalue.pattern, &mut ref_derived_values);
                    }
                    // For StoreLocal, propagate to the local variable
                    if let InstructionValue::StoreLocal { lvalue, .. } = &instr.value {
                        ref_derived_values.insert(lvalue.place.identifier);
                    }
                }

                // Special case: PropertyLoad of .current on ref/refValue
                if let InstructionValue::PropertyLoad { object, property, .. } = &instr.value
                    && property.is_string("current")
                {
                    let obj_ident = &identifiers[object.identifier];
                    let obj_ty = &types[obj_ident.type_];
                    if is_use_ref_type(obj_ty) || is_ref_value_type(obj_ty) {
                        ref_derived_values.insert(instr.lvalue.identifier);
                    }
                }
            }

            match &instr.value {
                InstructionValue::Await { .. } => {
                    is_after_await = true;
                }
                InstructionValue::LoadLocal { place, .. } => {
                    if set_state_functions.contains_key(&place.identifier) {
                        let info = set_state_functions[&place.identifier].clone();
                        set_state_functions.insert(instr.lvalue.identifier, info);
                    }
                }
                InstructionValue::StoreLocal { lvalue, value, .. } => {
                    if set_state_functions.contains_key(&value.identifier) {
                        let info = set_state_functions[&value.identifier].clone();
                        set_state_functions.insert(lvalue.place.identifier, info.clone());
                        set_state_functions.insert(instr.lvalue.identifier, info);
                    }
                }
                InstructionValue::CallExpression { callee, args, .. }
                    if (is_set_state_type_by_id(callee.identifier, identifiers, types)
                        || set_state_functions.contains_key(&callee.identifier)) =>
                {
                    if is_after_await {
                        // Code that is only reachable after an await resumes in a
                        // microtask after the effect body has returned, so calling
                        // setState there cannot synchronously cascade a re-render.
                        continue;
                    }
                    if enable_allow_set_state_from_refs {
                        // Check if the first argument is ref-derived
                        if let Some(PlaceOrSpread::Place(arg_place)) = args.first()
                            && is_derived_from_ref(
                                arg_place.identifier,
                                &ref_derived_values,
                                identifiers,
                                types,
                            )
                        {
                            // Allow setState when value is derived from ref
                            return Ok(None);
                        }
                        // Check if the current block is controlled by a ref-derived condition
                        if is_ref_controlled_block(block.id) {
                            continue;
                        }
                    }
                    return Ok(Some(SetStateInfo { span: callee.span }));
                }
                _ => {}
            }
        }
    }
    Ok(None)
}

/// Computes the set of blocks which begin after an `await` has executed on
/// *every* control flow path from the function entry. Instructions in such
/// blocks (and instructions following an Await within any block) are
/// guaranteed to run asynchronously, in a microtask after the synchronous
/// portion of the function has returned.
///
/// This is a forward must-dataflow: a block starts after an await iff all of
/// its predecessors end after an await. Suppression based on this analysis is
/// sound in the presence of try/catch because HirBuilder::push terminates the
/// current block after every instruction within a try region: a MaybeThrow
/// block can therefore only throw from its single instruction, and when that
/// instruction is an Await the rejection also resumes in a microtask.
///
/// Port of computeBlocksStartingAfterAwait in ValidateNoSetStateInEffects.ts.
fn compute_blocks_starting_after_await(func: &HirFunction) -> FxHashSet<BlockId> {
    let mut blocks_with_await: FxHashSet<BlockId> = FxHashSet::default();
    for (block_id, block) in &func.body.blocks {
        let has_await = block.instructions.iter().any(|&instr_id| {
            matches!(func.instructions[instr_id.index()].value, InstructionValue::Await { .. })
        });
        if has_await {
            blocks_with_await.insert(*block_id);
        }
    }
    // Initialize non-entry blocks optimistically so that loop back-edges do
    // not pessimize the meet; the fixpoint then lowers any block reachable
    // without passing an await.
    let mut starts_after_await: FxHashMap<BlockId, bool> = FxHashMap::default();
    for (block_id, _block) in &func.body.blocks {
        starts_after_await.insert(*block_id, *block_id != func.body.entry);
    }
    let mut changed = true;
    while changed {
        changed = false;
        for (block_id, block) in &func.body.blocks {
            if *block_id == func.body.entry {
                continue;
            }
            let start_after_await = !block.preds.is_empty()
                && block.preds.iter().all(|pred| {
                    starts_after_await.get(pred).copied().unwrap_or(false)
                        || blocks_with_await.contains(pred)
                });
            if starts_after_await.get(block_id) != Some(&start_after_await) {
                starts_after_await.insert(*block_id, start_after_await);
                changed = true;
            }
        }
    }
    starts_after_await
        .into_iter()
        .filter(|&(_, after_await)| after_await)
        .map(|(block_id, _)| block_id)
        .collect()
}
