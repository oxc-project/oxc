use std::mem::replace;

use rustc_hash::FxHashSet;

use oxc_index::IndexVec;

use crate::{
    react_compiler_hir::{environment::Environment, visitors, *},
    react_compiler_ssa::enter_ssa::placeholder_function,
};

// =============================================================================
// Rewrite map
// =============================================================================

/// Rewrites from eliminated phi ids to their canonical ids, indexed densely by
/// identifier id. `len` counts mapped entries (used for fixpoint detection).
struct Rewrites {
    map: IndexVec<IdentifierId, Option<IdentifierId>>,
    len: usize,
}

impl Rewrites {
    fn new(num_identifiers: usize) -> Self {
        Self { map: IndexVec::from_vec(vec![None; num_identifiers]), len: 0 }
    }

    fn insert(&mut self, key: IdentifierId, value: IdentifierId) {
        if self.map[key].replace(value).is_none() {
            self.len += 1;
        }
    }
}

fn rewrite_place(place: &mut Place, rewrites: &Rewrites) {
    if let Some(rewrite) = rewrites.map[place.identifier] {
        place.identifier = rewrite;
    }
}

/// A chain of phi eliminations needs an initial redundant phi before any
/// operands are rewritten. Without one, the rewrite map would stay empty.
fn redundant_phi_operand(phi: &Phi<'_>) -> Option<IdentifierId> {
    let mut ids =
        phi.operands.iter().map(|(_, p)| p.identifier).filter(|&id| id != phi.place.identifier);
    let first = ids.next().unwrap_or(phi.place.identifier);
    ids.all(|id| id == first).then_some(first)
}

// =============================================================================
// Public entry point
// =============================================================================

pub fn eliminate_redundant_phi(func: &mut HirFunction, env: &mut Environment) {
    if !std::iter::once(&*func).chain(env.functions.iter()).any(|f| {
        f.body
            .blocks
            .values()
            .any(|block| block.phis.iter().any(|phi| redundant_phi_operand(phi).is_some()))
    }) {
        return;
    }
    let mut rewrites = Rewrites::new(env.identifiers.len());
    eliminate_redundant_phi_impl(func, env, &mut rewrites);
}

// =============================================================================
// Inner implementation
// =============================================================================

fn eliminate_redundant_phi_impl(
    func: &mut HirFunction,
    env: &mut Environment,
    rewrites: &mut Rewrites,
) {
    let ir = &mut func.body;

    let mut has_back_edge = false;
    let mut visited: FxHashSet<BlockId> = FxHashSet::default();

    let mut size;
    loop {
        size = rewrites.len;

        let block_ids: Vec<BlockId> = ir.blocks.keys().copied().collect();
        for block_id in &block_ids {
            let block_id = *block_id;

            if !has_back_edge {
                let block = ir.blocks.get(&block_id).unwrap();
                for pred_id in &block.preds {
                    if !visited.contains(pred_id) {
                        has_back_edge = true;
                    }
                }
            }
            visited.insert(block_id);

            // Find any redundant phis: rewrite operands, identify redundant phis, remove them.
            // Matches TS behavior: each phi's operands are rewritten before checking redundancy,
            // so that rewrites from earlier phis in the same block are visible to later phis.
            let block = ir.blocks.get_mut(&block_id).unwrap();
            block.phis.retain_mut(|phi| {
                // Remap phis in case operands are from eliminated phis
                for (_, operand) in phi.operands.iter_mut() {
                    rewrite_place(operand, rewrites);
                }

                if let Some(same) = redundant_phi_operand(phi) {
                    assert_ne!(same, phi.place.identifier, "Expected a non-self phi operand");
                    rewrites.insert(phi.place.identifier, same);
                    false // remove this phi
                } else {
                    true // keep this phi
                }
            });

            // Rewrite instructions
            let instruction_ids: Vec<InstructionId> =
                ir.blocks.get(&block_id).unwrap().instructions.iter().copied().collect();

            for instr_id in &instruction_ids {
                let instr_idx = instr_id.index();
                let instr = &mut func.instructions[instr_idx];

                // Rewrite all lvalues (matches TS eachInstructionLValue)
                rewrite_place(&mut instr.lvalue, rewrites);
                visitors::for_each_instruction_value_lvalue_mut(&mut instr.value, &mut |place| {
                    rewrite_place(place, rewrites);
                });

                // Rewrite operands using canonical visitor
                visitors::for_each_instruction_value_operand_mut(
                    &mut func.instructions[instr_idx].value,
                    &mut |place| {
                        rewrite_place(place, rewrites);
                    },
                );

                // Handle FunctionExpression/ObjectMethod context and recursion
                let instr = &func.instructions[instr_idx];
                let func_expr_id = match &instr.value {
                    InstructionValue::FunctionExpression { lowered_func, .. }
                    | InstructionValue::ObjectMethod { lowered_func, .. } => {
                        Some(lowered_func.func)
                    }
                    _ => None,
                };

                if let Some(fid) = func_expr_id {
                    // Rewrite context places
                    let context = &mut env.functions[fid].context;
                    for place in context.iter_mut() {
                        rewrite_place(place, rewrites);
                    }

                    // Take inner function out, process it, put it back
                    let mut inner_func =
                        replace(&mut env.functions[fid], placeholder_function(env.allocator));

                    eliminate_redundant_phi_impl(&mut inner_func, env, rewrites);

                    env.functions[fid] = inner_func;
                }
            }

            // Rewrite terminal operands using canonical visitor
            let terminal = &mut ir.blocks.get_mut(&block_id).unwrap().terminal;
            visitors::for_each_terminal_operand_mut(terminal, &mut |place| {
                rewrite_place(place, rewrites);
            });
        }

        if !(rewrites.len > size && has_back_edge) {
            break;
        }
    }
}
