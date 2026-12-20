// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

//! Merges sequences of blocks that will always execute consecutively —
//! i.e., where the predecessor always transfers control to the successor
//! (ends in a goto) and where the predecessor is the only predecessor
//! for that successor (no other way to reach the successor).
//!
//! Value/loop blocks are left alone because they cannot be merged without
//! breaking the structure of the high-level terminals that reference them.
//!
//! Analogous to TS `HIR/MergeConsecutiveBlocks.ts`.

use std::mem::replace;

use oxc_allocator::{Allocator, ArenaVec, CloneIn};
use oxc_diagnostics::OxcDiagnostic;
use oxc_index::IndexSlice;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::diagnostics;
use crate::react_compiler_hir::visitors;
use crate::react_compiler_hir::{
    AliasingEffect, BlockId, BlockKind, Effect, FunctionId, GENERATED_SOURCE, HirFunction,
    Instruction, InstructionId, InstructionValue, Place, Terminal,
};
use crate::react_compiler_lowering::mark_predecessors;
use crate::react_compiler_ssa::enter_ssa::placeholder_function;

/// Merge consecutive blocks in the function's CFG, including inner functions.
pub fn merge_consecutive_blocks<'a>(
    func: &mut HirFunction<'a>,
    functions: &mut IndexSlice<FunctionId, [HirFunction<'a>]>,
    alloc: &'a Allocator,
) -> Result<(), OxcDiagnostic> {
    // Collect inner function IDs for recursive processing when nested functions exist.
    if func.features.contains(crate::react_compiler_hir::HirFeatures::HAS_NESTED_FN) {
        let inner_func_ids: Vec<FunctionId> = func
            .body
            .blocks
            .values()
            .flat_map(|block| block.instructions.iter())
            .filter_map(|instr_id| {
                let instr = &func.instructions[instr_id.index()];
                match &instr.value {
                    InstructionValue::FunctionExpression { lowered_func, .. }
                    | InstructionValue::ObjectMethod { lowered_func, .. } => {
                        Some(lowered_func.func)
                    }
                    _ => None,
                }
            })
            .collect();

        // Recursively merge consecutive blocks in inner functions
        for func_id in inner_func_ids {
            // Use std::mem::replace to temporarily take the inner function out,
            // process it, then put it back (standard borrow checker workaround)
            let mut inner_func = replace(&mut functions[func_id], placeholder_function(alloc));
            let result = merge_consecutive_blocks(&mut inner_func, functions, alloc);
            functions[func_id] = inner_func;
            result?;
        }
    }

    if func.body.blocks.len() <= 1 {
        return Ok(());
    }

    // Build fallthrough set
    let mut fallthrough_blocks: FxHashSet<BlockId> = FxHashSet::default();
    for block in func.body.blocks.values() {
        if let Some(ft) = visitors::terminal_fallthrough(&block.terminal) {
            fallthrough_blocks.insert(ft);
        }
    }

    let mut merged = MergedBlocks::new();

    // Collect block IDs for iteration (since we modify during iteration)
    let block_ids: Vec<BlockId> = func.body.blocks.keys().copied().collect();

    for block_id in &block_ids {
        let block = match func.body.blocks.get(block_id) {
            Some(b) => b,
            None => continue, // already removed
        };

        if block.preds.len() != 1
            || block.kind != BlockKind::Block
            || fallthrough_blocks.contains(block_id)
        {
            continue;
        }

        let original_pred_id = *block.preds.iter().next().unwrap();
        let pred_id = merged.get(original_pred_id);

        // Check predecessor exists and ends in goto with block kind
        let pred_is_mergeable = func
            .body
            .blocks
            .get(&pred_id)
            .map(|p| matches!(p.terminal, Terminal::Goto { .. }) && p.kind == BlockKind::Block)
            .unwrap_or(false);

        if !pred_is_mergeable {
            continue;
        }

        // Get evaluation order from predecessor's terminal (for phi instructions)
        let eval_order = func.body.blocks[&pred_id].terminal.evaluation_order();

        // Collect phi data from the block being merged
        let phis = block
            .phis
            .iter()
            .map(|phi| {
                if phi.operands.len() != 1 {
                    return Err(
                        diagnostics::invariant_single_predecessor_phi_has_multiple_operands(
                            phi.operands.len(),
                        ),
                    );
                }
                let operand = *phi.operands.values().next().unwrap();
                Ok((phi.place.identifier, operand))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let block_instr_ids = block.instructions.clone_in(alloc);
        let block_terminal = block.terminal.clone_in(alloc);

        // Create phi instructions and add to instruction table
        let mut new_instr_ids = Vec::new();
        for (identifier, operand) in phis {
            let lvalue = Place {
                identifier,
                effect: Effect::ConditionallyMutate,
                reactive: false,
                span: GENERATED_SOURCE,
            };
            let instr = Instruction {
                id: eval_order,
                lvalue,
                value: InstructionValue::LoadLocal { place: operand, span: GENERATED_SOURCE },
                span: GENERATED_SOURCE,
                effects: Some(ArenaVec::from_array_in(
                    [AliasingEffect::Alias { from: operand, into: lvalue }],
                    &alloc,
                )),
            };
            let instr_id = InstructionId::from_usize(func.instructions.len());
            func.instructions.push(instr);
            new_instr_ids.push(instr_id);
        }

        // Apply merge to predecessor
        let pred = func.body.blocks.get_mut(&pred_id).unwrap();
        pred.instructions.extend(new_instr_ids);
        pred.instructions.extend(block_instr_ids);
        pred.terminal = block_terminal;

        // Record merge and remove block
        merged.merge(*block_id, pred_id);
        func.body.blocks.shift_remove(block_id);
    }

    if merged.map.is_empty() {
        return Ok(());
    }

    // Update phi operands for merged blocks
    for block in func.body.blocks.values_mut() {
        for phi in &mut block.phis {
            let updates: Vec<_> = phi
                .operands
                .iter()
                .filter_map(|(pred_id, operand)| {
                    let mapped = merged.get(*pred_id);
                    if mapped != *pred_id { Some((*pred_id, mapped, *operand)) } else { None }
                })
                .collect();
            for (old_id, new_id, operand) in updates {
                phi.operands.shift_remove(&old_id);
                phi.operands.insert(new_id, operand);
            }
        }
    }

    mark_predecessors(&mut func.body);

    // Update terminal successors (including fallthroughs) for merged blocks
    for block in func.body.blocks.values_mut() {
        visitors::map_terminal_successors(&mut block.terminal, &mut |block_id| {
            merged.get(block_id)
        });
    }

    Ok(())
}

/// Tracks which blocks have been merged and into which target.
struct MergedBlocks {
    map: FxHashMap<BlockId, BlockId>,
}

impl MergedBlocks {
    fn new() -> Self {
        Self { map: FxHashMap::default() }
    }

    /// Record that `block` was merged into `into`.
    fn merge(&mut self, block: BlockId, into: BlockId) {
        let target = self.get(into);
        self.map.insert(block, target);
    }

    /// Get the id of the block that `block` has been merged into.
    /// Transitive: if A merged into B which merged into C, get(A) returns C.
    fn get(&self, block: BlockId) -> BlockId {
        let mut current = block;
        while let Some(&target) = self.map.get(&current) {
            current = target;
        }
        current
    }
}
