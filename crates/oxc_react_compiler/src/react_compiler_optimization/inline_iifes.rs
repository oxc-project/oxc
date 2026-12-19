// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

//! Inlines immediately invoked function expressions (IIFEs) to allow more
//! fine-grained memoization of the values they produce.
//!
//! Example:
//! ```text
//! const x = (() => {
//!    const x = [];
//!    x.push(foo());
//!    return x;
//! })();
//!
//! =>
//!
//! bb0:
//!     // placeholder for the result, all return statements will assign here
//!    let t0;
//!    // Label allows using a goto (break) to exit out of the body
//!    Label block=bb1 fallthrough=bb2
//! bb1:
//!    // code within the function expression
//!    const x0 = [];
//!    x0.push(foo());
//!    // return is replaced by assignment to the result variable...
//!    t0 = x0;
//!    // ...and a goto to the code after the function expression invocation
//!    Goto bb2
//! bb2:
//!    // code after the IIFE call
//!    const x = t0;
//! ```
//!
//! If the inlined function has only one return, we avoid the labeled block
//! and fully inline the code. The original return is replaced with an assignment
//! to the IIFE's call expression lvalue.
//!
//! Analogous to TS `Inference/InlineImmediatelyInvokedFunctionExpressions.ts`.

use crate::react_compiler_utils::ordered_map::ArenaOrderedSet;
use oxc_allocator::ArenaVec;
use oxc_diagnostics::OxcDiagnostic;
use oxc_str::format_ident;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::react_compiler_hir::environment::Environment;
use crate::react_compiler_hir::visitors;
use crate::react_compiler_hir::{
    BasicBlock, BlockId, BlockKind, EvaluationOrder, FunctionId, GENERATED_SOURCE, GotoVariant,
    HirFunction, IdentifierId, IdentifierName, Instruction, InstructionId, InstructionKind,
    InstructionValue, LValue, Place, Terminal,
};
use crate::react_compiler_lowering::{
    create_temporary_place, mark_instruction_ids, mark_predecessors,
    reverse_postorder_blocks_in_place,
};

use crate::react_compiler_optimization::merge_consecutive_blocks::merge_consecutive_blocks;

/// Inline immediately invoked function expressions into the enclosing function's
/// control flow graph.
pub fn inline_immediately_invoked_function_expressions<'a>(
    func: &mut HirFunction<'a>,
    env: &mut Environment<'a>,
) -> Result<(), OxcDiagnostic> {
    // Track all function expressions that are assigned to a temporary
    let mut functions: FxHashMap<IdentifierId, FunctionId> = FxHashMap::default();
    // Functions that are inlined (by identifier id of the callee)
    let mut inlined_functions: FxHashSet<IdentifierId> = FxHashSet::default();

    // Iterate the *existing* blocks from the outer component to find IIFEs
    // and inline them. During iteration we will modify `func` (by inlining the CFG
    // of IIFEs) so we explicitly copy references to just the original
    // function's block IDs first. As blocks are split to make room for IIFE calls,
    // the split portions of the blocks will be added to this queue.
    #[derive(Clone, Copy)]
    enum QueueItem {
        /// Original block whose instructions still live in `func.body.blocks[&block_id]`.
        Block(BlockId),
        /// Continuation block whose remaining instructions are `tail_buffers[buf_idx][start..]`,
        /// avoiding `O(N^2)` tail copying on sequential IIFEs within the same block.
        DetachedTail { block_id: BlockId, buf_idx: usize, start: usize },
    }

    let mut tail_buffers: Vec<Vec<InstructionId>> = Vec::new();
    let mut queue: Vec<QueueItem> =
        func.body.blocks.keys().copied().map(QueueItem::Block).collect();
    let mut queue_idx = 0;

    'queue: while queue_idx < queue.len() {
        let item = queue[queue_idx];
        queue_idx += 1;

        let (block_id, detached) = match item {
            QueueItem::Block(block_id) => (block_id, None),
            QueueItem::DetachedTail { block_id, buf_idx, start } => {
                (block_id, Some((buf_idx, start)))
            }
        };

        let block = match func.body.blocks.get(&block_id) {
            Some(b) => b,
            None => continue,
        };

        // We can't handle labels inside expressions yet, so we don't inline IIFEs
        // if they are in an expression block.
        if !is_statement_block_kind(block.kind) {
            continue;
        }

        let num_instructions = match detached {
            Some((buf_idx, start)) => tail_buffers[buf_idx].len() - start,
            None => block.instructions.len(),
        };
        for ii in 0..num_instructions {
            let instr_id = match detached {
                Some((buf_idx, start)) => tail_buffers[buf_idx][start + ii],
                None => func.body.blocks[&block_id].instructions[ii],
            };
            let instr = &func.instructions[instr_id.index()];

            match &instr.value {
                InstructionValue::FunctionExpression { lowered_func, .. } => {
                    let identifier_id = instr.lvalue.identifier;
                    if env.identifiers[identifier_id].name.is_none() {
                        functions.insert(identifier_id, lowered_func.func);
                    }
                    continue;
                }
                InstructionValue::CallExpression { callee, args, .. } => {
                    if !args.is_empty() {
                        // We don't support inlining when there are arguments
                        continue;
                    }

                    let callee_id = callee.identifier;
                    let inner_func_id = match functions.get(&callee_id) {
                        Some(id) => *id,
                        None => continue, // Not invoking a local function expression
                    };

                    let inner_func = &env.functions[inner_func_id];
                    if inner_func.preserve_memo_callback_scope {
                        continue;
                    }
                    if !inner_func.params.is_empty() || inner_func.is_async || inner_func.generator
                    {
                        // Can't inline functions with params, or async/generator functions
                        continue;
                    }

                    // We know this function is used for an IIFE and can prune it later
                    inlined_functions.insert(callee_id);

                    // Capture the lvalue from the call instruction
                    let call_lvalue = func.instructions[instr_id.index()].lvalue;
                    let has_single_return =
                        has_single_exit_return_terminal(&env.functions[inner_func_id]);
                    let inner_entry = env.functions[inner_func_id].body.entry;

                    let continuation_block_id = env.next_block_id();
                    let block_mut = func.body.blocks.get_mut(&block_id).unwrap();
                    let block_terminal_id = block_mut.terminal.evaluation_order();
                    let block_terminal_span = block_mut.terminal.span().cloned();
                    let block_kind = block_mut.kind;

                    // Detach or slice remaining tail instructions in O(1) amortized time
                    let (next_buf_idx, next_start) = match detached {
                        Some((buf_idx, start)) => {
                            // Materialize only the prefix `0..ii` into `block_id`.
                            let prefix = &tail_buffers[buf_idx][start..start + ii];
                            block_mut.instructions.extend(prefix.iter().copied());
                            (buf_idx, start + ii + 1)
                        }
                        None => {
                            let tail: Vec<InstructionId> =
                                block_mut.instructions.drain(ii + 1..).collect();
                            block_mut.instructions.truncate(ii);
                            let buf_idx = tail_buffers.len();
                            tail_buffers.push(tail);
                            (buf_idx, 0)
                        }
                    };

                    // Replace original block's terminal while moving the old terminal directly
                    // into the continuation block (avoiding a terminal clone).
                    let replacement_terminal = if has_single_return {
                        Terminal::Goto {
                            block: inner_entry,
                            id: block_terminal_id,
                            span: block_terminal_span,
                            variant: GotoVariant::Break,
                        }
                    } else {
                        Terminal::Label {
                            block: inner_entry,
                            block_span: None,
                            id: EvaluationOrder::UNSET,
                            fallthrough: continuation_block_id,
                            span: block_terminal_span,
                        }
                    };
                    let continuation_terminal =
                        std::mem::replace(&mut block_mut.terminal, replacement_terminal);

                    let continuation_block = BasicBlock {
                        id: continuation_block_id,
                        instructions: ArenaVec::new_in(&env.allocator),
                        kind: block_kind,
                        phis: ArenaVec::new_in(&env.allocator),
                        preds: ArenaOrderedSet::new_in(env.allocator),
                        terminal: continuation_terminal,
                    };
                    func.body.blocks.insert(continuation_block_id, continuation_block);

                    if has_single_return {
                        // Take blocks and instructions from inner function
                        let inner_func = &mut env.functions[inner_func_id];
                        let inner_blocks: Vec<(BlockId, BasicBlock<'a>)> =
                            inner_func.body.blocks.drain(..).collect();
                        let inner_instructions: Vec<Instruction<'a>> =
                            inner_func.instructions.drain(..).collect();

                        // Append inner instructions first, then remap block instruction IDs
                        let instr_offset = func.instructions.len() as u32;
                        func.instructions.extend(inner_instructions);

                        for (_, mut inner_block) in inner_blocks {
                            // Remap instruction IDs in the block
                            for iid in &mut inner_block.instructions {
                                *iid += instr_offset as usize;
                            }
                            inner_block.preds.clear();

                            if let Terminal::Return { value, id: ret_id, span: ret_span, .. } =
                                &inner_block.terminal
                            {
                                // Replace return with LoadLocal + goto
                                let load_instr = Instruction {
                                    id: EvaluationOrder::UNSET,
                                    span: *ret_span,
                                    lvalue: call_lvalue,
                                    value: InstructionValue::LoadLocal {
                                        place: *value,
                                        span: *ret_span,
                                    },
                                    effects: None,
                                };
                                let load_instr_id =
                                    InstructionId::from_usize(func.instructions.len());
                                func.instructions.push(load_instr);
                                inner_block.instructions.push(load_instr_id);

                                let ret_id = *ret_id;
                                let ret_span = *ret_span;
                                inner_block.terminal = Terminal::Goto {
                                    block: continuation_block_id,
                                    id: ret_id,
                                    span: ret_span,
                                    variant: GotoVariant::Break,
                                };
                            }

                            func.body.blocks.insert(inner_block.id, inner_block);
                        }
                    } else {
                        // Multi-return path: uses LabelTerminal
                        let result = call_lvalue;

                        // Declare the IIFE temporary
                        declare_temporary(env, func, block_id, &result);

                        // Promote the temporary with a name as we require this to persist
                        let identifier_id = result.identifier;
                        if env.identifiers[identifier_id].name.is_none() {
                            promote_temporary(env, identifier_id);
                        }

                        // Take blocks and instructions from inner function
                        let inner_func = &mut env.functions[inner_func_id];
                        let inner_blocks: Vec<(BlockId, BasicBlock<'a>)> =
                            inner_func.body.blocks.drain(..).collect();
                        let inner_instructions: Vec<Instruction<'a>> =
                            inner_func.instructions.drain(..).collect();

                        // Append inner instructions first, then remap block instruction IDs
                        let instr_offset = func.instructions.len() as u32;
                        func.instructions.extend(inner_instructions);

                        for (_, mut inner_block) in inner_blocks {
                            for iid in &mut inner_block.instructions {
                                *iid += instr_offset as usize;
                            }
                            inner_block.preds.clear();

                            // Rewrite return terminals to StoreLocal + goto
                            if matches!(inner_block.terminal, Terminal::Return { .. }) {
                                rewrite_block(
                                    env,
                                    &mut func.instructions,
                                    &mut inner_block,
                                    continuation_block_id,
                                    &result,
                                );
                            }

                            func.body.blocks.insert(inner_block.id, inner_block);
                        }
                    }

                    // Ensure we visit the continuation block, since there may have been
                    // sequential IIFEs that need to be visited.
                    queue.push(QueueItem::DetachedTail {
                        block_id: continuation_block_id,
                        buf_idx: next_buf_idx,
                        start: next_start,
                    });
                    continue 'queue;
                }
                _ => {
                    // Any other use of a function expression means it isn't an IIFE
                    if !functions.is_empty() {
                        for id in visitors::each_instruction_value_operand_ids(&instr.value, env) {
                            functions.remove(&id);
                        }
                    }
                }
            }
        }

        // No further IIFEs in this detached tail: materialize its remaining instructions once.
        if let Some((buf_idx, start)) = detached {
            let remaining = &tail_buffers[buf_idx][start..];
            if !remaining.is_empty() {
                func.body
                    .blocks
                    .get_mut(&block_id)
                    .unwrap()
                    .instructions
                    .extend(remaining.iter().copied());
            }
        }
    }

    if !inlined_functions.is_empty() {
        // Remove instructions that define lambdas which we inlined
        for block in func.body.blocks.values_mut() {
            block.instructions.retain(|instr_id| {
                let instr = &func.instructions[instr_id.index()];
                !inlined_functions.contains(&instr.lvalue.identifier)
            });
        }

        // If terminals have changed then blocks may have become newly unreachable.
        // Re-run minification of the graph (incl reordering instruction ids).
        reverse_postorder_blocks_in_place(&mut func.body, env.allocator);
        mark_instruction_ids(&mut func.body, &mut func.instructions);
        mark_predecessors(&mut func.body);
        merge_consecutive_blocks(func, &mut env.functions, env.allocator)?;
        func.features = crate::react_compiler_hir::HirFeatures::scan(
            &func.body,
            &func.instructions,
            &func.params,
            &func.context,
            &env.identifiers,
        );
        env.all_fn_features.insert(func.features);
    }
    Ok(())
}

/// Returns true for "block" and "catch" block kinds which correspond to statements
/// in the source.
fn is_statement_block_kind(kind: BlockKind) -> bool {
    matches!(kind, BlockKind::Block | BlockKind::Catch)
}

/// Returns true if the function has a single exit terminal (throw/return) which is a return.
fn has_single_exit_return_terminal(func: &HirFunction<'_>) -> bool {
    let mut has_return = false;
    let mut exit_count = 0;
    for block in func.body.blocks.values() {
        match &block.terminal {
            Terminal::Return { .. } => {
                has_return = true;
                exit_count += 1;
            }
            Terminal::Throw { .. } => {
                exit_count += 1;
            }
            _ => {}
        }
    }
    exit_count == 1 && has_return
}

/// Rewrites the block so that all `return` terminals are replaced:
/// * Add a StoreLocal <return_value> = <terminal.value>
/// * Replace the terminal with a Goto to <return_target>
fn rewrite_block<'a>(
    env: &mut Environment<'a>,
    instructions: &mut ArenaVec<'a, Instruction<'a>>,
    block: &mut BasicBlock<'a>,
    return_target: BlockId,
    return_value: &Place,
) {
    if let Terminal::Return { value, span: ret_span, .. } = &block.terminal {
        let store_lvalue = create_temporary_place(env, *ret_span);
        let store_instr = Instruction {
            id: EvaluationOrder::UNSET,
            span: *ret_span,
            lvalue: store_lvalue,
            value: InstructionValue::StoreLocal {
                lvalue: LValue { kind: InstructionKind::Reassign, place: *return_value },
                value: *value,
                span: *ret_span,
            },
            effects: None,
        };
        let store_instr_id = InstructionId::from_usize(instructions.len());
        instructions.push(store_instr);
        block.instructions.push(store_instr_id);

        let ret_span = *ret_span;
        block.terminal = Terminal::Goto {
            block: return_target,
            id: EvaluationOrder::UNSET,
            variant: GotoVariant::Break,
            span: ret_span,
        };
    }
}

/// Emits a DeclareLocal instruction for the result temporary.
fn declare_temporary<'a>(
    env: &mut Environment<'a>,
    func: &mut HirFunction<'a>,
    block_id: BlockId,
    result: &Place,
) {
    let declare_lvalue = create_temporary_place(env, result.span);
    let declare_instr = Instruction {
        id: EvaluationOrder::UNSET,
        span: GENERATED_SOURCE,
        lvalue: declare_lvalue,
        value: InstructionValue::DeclareLocal {
            lvalue: LValue { place: *result, kind: InstructionKind::Let },
            span: result.span,
        },
        effects: None,
    };
    let instr_id = InstructionId::from_usize(func.instructions.len());
    func.instructions.push(declare_instr);
    func.body.blocks.get_mut(&block_id).unwrap().instructions.push(instr_id);
}

/// Promote a temporary identifier to a named identifier.
fn promote_temporary(env: &mut Environment<'_>, identifier_id: IdentifierId) {
    let decl_id = env.identifiers[identifier_id].declaration_id;
    env.identifiers[identifier_id].name =
        Some(IdentifierName::Promoted(format_ident!(env.allocator, "#t{}", decl_id.index())));
}
