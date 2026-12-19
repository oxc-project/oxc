// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

//! Hoists pure, outer-scope-only object and array literals passed as JSX props
//! out of nested render-helper function expressions into their enclosing function.
//!
//! Unlike the TS implementation, Oxc runs this pass before reactive scope
//! inference so inline JSX prop objects (such as React Context `value={{ ... }}`
//! inside nested single-call render helper functions) are automatically
//! memoized by the enclosing component's reactive scopes instead of allocating
//! a fresh object on every invocation of the nested function.

use std::mem::replace;

use rustc_hash::{FxHashMap, FxHashSet};

use oxc_allocator::ArenaVec;
use oxc_str::format_ident;

use crate::{
    options::ResolvedPluginOptions,
    react_compiler::entrypoint::program::find_directive_disabling_memoization,
    react_compiler_hir::{
        ArrayElement, BlockId, BlockKind, DeclarationId, Effect, EvaluationOrder, FunctionId,
        HirFunction, IdentifierId, IdentifierName, Instruction, InstructionId, InstructionKind,
        InstructionValue, JsxAttribute, JsxTag, ObjectProperty, ObjectPropertyKey,
        ObjectPropertyOrSpread, ObjectPropertyType, ParamPattern, Place, PlaceOrSpread, Terminal,
        environment::Environment, visitors,
    },
    react_compiler_lowering::mark_instruction_ids,
    react_compiler_ssa::enter_ssa::placeholder_function,
};

/// Hoist pure outer-scope object and array literals passed as JSX props out of
/// nested `FunctionExpression`s into their enclosing function.
pub fn hoist_jsx_prop_literals<'a>(
    func: &mut HirFunction<'a>,
    env: &mut Environment<'a>,
    opts: &ResolvedPluginOptions,
) {
    // The first hoist needs a literal and a JSX sink in the same nested
    // function. Forwarded hoists can only arise after that first one.
    if !env.functions.iter().any(|inner| {
        inner.instructions.iter().any(|i| matches!(i.value, InstructionValue::JsxExpression { .. }))
            && inner.instructions.iter().any(|i| {
                matches!(
                    i.value,
                    InstructionValue::ObjectExpression { .. }
                        | InstructionValue::ArrayExpression { .. }
                )
            })
    }) {
        return;
    }

    let mut store_context_counts: FxHashMap<DeclarationId, usize> = FxHashMap::default();
    let mut reassigned_decls: FxHashSet<DeclarationId> = FxHashSet::default();
    collect_reassigned_and_context_writes(
        func,
        env,
        &mut store_context_counts,
        &mut reassigned_decls,
    );
    for (decl_id, count) in store_context_counts {
        if count > 1 {
            reassigned_decls.insert(decl_id);
        }
    }

    // Top-down iterative discovery: identify eligible single-call nested functions
    // and compute definite-initialization / non-mutation proofs (`ancestor_safe_ids`)
    // for ancestor bindings at each nesting level, building a post-order schedule.
    let root_info = analyze_outer_function(func, env, opts, &reassigned_decls);
    if root_info.eligible_children.is_empty() {
        return;
    }

    let empty_ancestor_safe: FxHashSet<IdentifierId> = FxHashSet::default();
    let mut ancestor_safe_ids: FxHashMap<FunctionId, FxHashSet<IdentifierId>> =
        FxHashMap::default();
    let mut child_infos: FxHashMap<FunctionId, FunctionOuterInfo> = FxHashMap::default();
    let mut postorder: Vec<FunctionId> = Vec::new();
    let mut stack: Vec<(FunctionId, bool)> = Vec::new();
    let mut visited_fns: FxHashSet<FunctionId> = FxHashSet::default();

    for &(child_block, child_pos, child_iid, child_fn_id) in
        root_info.eligible_children.iter().rev()
    {
        let child_eval = func.instructions[child_iid.index()].id;
        let safe = compute_child_ancestor_safe_ids(
            &root_info,
            &empty_ancestor_safe,
            child_block,
            child_pos,
            child_eval,
            child_fn_id,
            env,
            &reassigned_decls,
        );
        ancestor_safe_ids.insert(child_fn_id, safe);
        if visited_fns.insert(child_fn_id) {
            stack.push((child_fn_id, false));
        }
    }

    while let Some((fn_id, expanded)) = stack.pop() {
        if expanded {
            postorder.push(fn_id);
            continue;
        }
        let info = analyze_outer_function(&env.functions[fn_id], env, opts, &reassigned_decls);
        if !info.eligible_children.is_empty() {
            stack.push((fn_id, true));
            let cur_ancestor_safe = ancestor_safe_ids.get(&fn_id).cloned().unwrap_or_default();
            for &(child_block, child_pos, child_iid, child_fn_id) in
                info.eligible_children.iter().rev()
            {
                let child_eval = env.functions[fn_id].instructions[child_iid.index()].id;
                let safe = compute_child_ancestor_safe_ids(
                    &info,
                    &cur_ancestor_safe,
                    child_block,
                    child_pos,
                    child_eval,
                    child_fn_id,
                    env,
                    &reassigned_decls,
                );
                ancestor_safe_ids.insert(child_fn_id, safe);
                if visited_fns.insert(child_fn_id) {
                    stack.push((child_fn_id, false));
                }
            }
            child_infos.insert(fn_id, info);
        }
    }

    // Bottom-up iterative hoisting: process deepest eligible parents first, then root.
    let mut hoisted_frozen_ids: FxHashSet<IdentifierId> = FxHashSet::default();
    for fn_id in postorder {
        let info = child_infos.remove(&fn_id).unwrap();
        let cur_ancestor_safe = ancestor_safe_ids.get(&fn_id).unwrap_or(&empty_ancestor_safe);
        let mut cur_func = replace(&mut env.functions[fn_id], placeholder_function(env.allocator));
        hoist_into_parent(
            &mut cur_func,
            env,
            &info,
            &reassigned_decls,
            cur_ancestor_safe,
            &mut hoisted_frozen_ids,
        );
        env.functions[fn_id] = cur_func;
    }

    hoist_into_parent(
        func,
        env,
        &root_info,
        &reassigned_decls,
        &empty_ancestor_safe,
        &mut hoisted_frozen_ids,
    );
}

#[derive(Clone, Copy)]
enum DefSite {
    Entry,
    Phi(BlockId),
    Instr(BlockId, usize),
}

enum OuterUse {
    ConstAlias(IdentifierId),
    LoadLocal(IdentifierId),
    TypeCast(IdentifierId),
    DirectCall { block_id: BlockId, pos: usize },
    Escape,
}

struct FunctionOuterInfo {
    dominators: ForwardDominators,
    outer_local_def_sites: FxHashMap<IdentifierId, DefSite>,
    outer_context_init_sites: FxHashMap<IdentifierId, (BlockId, usize)>,
    outer_context_ids: FxHashSet<IdentifierId>,
    outer_context_effects: FxHashMap<IdentifierId, Effect>,
    eligible_children: Vec<(BlockId, usize, InstructionId, FunctionId)>,
}

enum UseSite {
    /// Non-`ref`, non-`key` attribute of a non-macro `JsxExpression`.
    JsxAttr,
    /// Property value of a pure `ObjectExpression` or element of a pure `ArrayExpression`.
    PureLiteralOperand(IdentifierId),
    /// RHS of a non-reassigned, non-mutated `StoreLocal(Const, target, value)`.
    ConstStoreLocal { target_id: IdentifierId, instr_eval: EvaluationOrder },
    /// Operand of a `LoadLocal` producing `lvalue_id`.
    LoadLocalAlias(IdentifierId),
    /// Operand of a `Phi` producing `phi_id`.
    PhiOperand(IdentifierId),
    /// Captured in a nested function's context after being hoisted from a deeper function.
    HoistedNestedCapture,
    /// Any other use (potentially mutating, escaping non-JSX, ref/key, etc.).
    Other,
}

struct PendingInsertion {
    block_id: BlockId,
    before_instr_id: InstructionId,
    inserted_instr_ids: Vec<InstructionId>,
}

fn analyze_outer_function(
    func: &HirFunction<'_>,
    env: &Environment<'_>,
    opts: &ResolvedPluginOptions,
    reassigned_decls: &FxHashSet<DeclarationId>,
) -> FunctionOuterInfo {
    let dominators = ForwardDominators::compute(func);

    let mut hoisted_fn_lvalues: FxHashSet<IdentifierId> = FxHashSet::default();
    let mut outer_context_init_sites: FxHashMap<IdentifierId, (BlockId, usize)> =
        FxHashMap::default();
    let mut outer_local_def_sites: FxHashMap<IdentifierId, DefSite> = FxHashMap::default();
    let outer_context_ids: FxHashSet<IdentifierId> =
        func.context.iter().map(|ctx| ctx.identifier).collect();
    let outer_context_effects: FxHashMap<IdentifierId, Effect> =
        func.context.iter().map(|ctx| (ctx.identifier, ctx.effect)).collect();
    let mut outer_fn_uses: FxHashMap<IdentifierId, Vec<OuterUse>> = FxHashMap::default();

    for param in &func.params {
        let place = match param {
            ParamPattern::Place(p) => p,
            ParamPattern::Spread(s) => &s.place,
        };
        outer_local_def_sites.insert(place.identifier, DefSite::Entry);
    }

    for (&block_id, block) in &func.body.blocks {
        for phi in &block.phis {
            outer_local_def_sites.insert(phi.place.identifier, DefSite::Phi(block_id));
            for (_, op) in &phi.operands {
                outer_fn_uses.entry(op.identifier).or_default().push(OuterUse::Escape);
            }
        }
        for (pos, &iid) in block.instructions.iter().enumerate() {
            let instr = &func.instructions[iid.index()];
            match &instr.value {
                InstructionValue::DeclareLocal { .. } | InstructionValue::DeclareContext { .. } => {
                    // Declarations without initialization must not count as initialized def sites.
                }
                InstructionValue::StoreLocal { lvalue, value, .. } => {
                    outer_local_def_sites
                        .insert(instr.lvalue.identifier, DefSite::Instr(block_id, pos));
                    outer_local_def_sites
                        .insert(lvalue.place.identifier, DefSite::Instr(block_id, pos));
                    let target_id = lvalue.place.identifier;
                    let decl_id = env.identifiers[target_id].declaration_id;
                    if lvalue.kind != InstructionKind::Reassign
                        && !reassigned_decls.contains(&decl_id)
                    {
                        let uses = outer_fn_uses.entry(value.identifier).or_default();
                        uses.push(OuterUse::ConstAlias(target_id));
                        uses.push(OuterUse::ConstAlias(instr.lvalue.identifier));
                    } else {
                        outer_fn_uses.entry(value.identifier).or_default().push(OuterUse::Escape);
                    }
                }
                InstructionValue::Destructure { lvalue, value, .. } => {
                    outer_local_def_sites
                        .insert(instr.lvalue.identifier, DefSite::Instr(block_id, pos));
                    for place in visitors::each_pattern_operand(&lvalue.pattern) {
                        outer_local_def_sites
                            .insert(place.identifier, DefSite::Instr(block_id, pos));
                    }
                    outer_fn_uses.entry(value.identifier).or_default().push(OuterUse::Escape);
                }
                InstructionValue::StoreContext { lvalue, value, .. } => {
                    outer_local_def_sites
                        .insert(instr.lvalue.identifier, DefSite::Instr(block_id, pos));
                    if lvalue.kind == InstructionKind::Function {
                        hoisted_fn_lvalues.insert(value.identifier);
                    }
                    let decl_id = env.identifiers[lvalue.place.identifier].declaration_id;
                    if lvalue.kind != InstructionKind::Reassign
                        && !reassigned_decls.contains(&decl_id)
                    {
                        outer_context_init_sites.insert(lvalue.place.identifier, (block_id, pos));
                    }
                    outer_fn_uses.entry(value.identifier).or_default().push(OuterUse::Escape);
                }
                InstructionValue::LoadLocal { place, .. } => {
                    outer_local_def_sites
                        .insert(instr.lvalue.identifier, DefSite::Instr(block_id, pos));
                    outer_fn_uses
                        .entry(place.identifier)
                        .or_default()
                        .push(OuterUse::LoadLocal(instr.lvalue.identifier));
                }
                InstructionValue::TypeCastExpression { value, .. } => {
                    outer_local_def_sites
                        .insert(instr.lvalue.identifier, DefSite::Instr(block_id, pos));
                    outer_fn_uses
                        .entry(value.identifier)
                        .or_default()
                        .push(OuterUse::TypeCast(instr.lvalue.identifier));
                }
                InstructionValue::CallExpression { callee, args, .. } => {
                    outer_local_def_sites
                        .insert(instr.lvalue.identifier, DefSite::Instr(block_id, pos));
                    outer_fn_uses
                        .entry(callee.identifier)
                        .or_default()
                        .push(OuterUse::DirectCall { block_id, pos });
                    for arg in args {
                        let arg_id = match arg {
                            PlaceOrSpread::Place(p) => p.identifier,
                            PlaceOrSpread::Spread(s) => s.place.identifier,
                        };
                        outer_fn_uses.entry(arg_id).or_default().push(OuterUse::Escape);
                    }
                }
                InstructionValue::StartMemoize { .. } | InstructionValue::FinishMemoize { .. } => {
                    // Compiler-only manual-memoization markers are not runtime uses.
                }
                InstructionValue::FunctionExpression { lowered_func, .. }
                | InstructionValue::ObjectMethod { lowered_func, .. } => {
                    outer_local_def_sites
                        .insert(instr.lvalue.identifier, DefSite::Instr(block_id, pos));
                    for ctx in &env.functions[lowered_func.func].context {
                        outer_fn_uses.entry(ctx.identifier).or_default().push(OuterUse::Escape);
                    }
                }
                _ => {
                    outer_local_def_sites
                        .insert(instr.lvalue.identifier, DefSite::Instr(block_id, pos));
                    for op_id in visitors::each_instruction_value_operand_ids(&instr.value, env) {
                        outer_fn_uses.entry(op_id).or_default().push(OuterUse::Escape);
                    }
                }
            }
        }
        for op_id in visitors::each_terminal_operand_ids(&block.terminal) {
            outer_fn_uses.entry(op_id).or_default().push(OuterUse::Escape);
        }
    }

    let mut eligible_children: Vec<(BlockId, usize, InstructionId, FunctionId)> = Vec::new();
    for (&block_id, block) in &func.body.blocks {
        if !matches!(block.kind, BlockKind::Block | BlockKind::Catch)
            || !dominators.is_reachable(block_id)
        {
            continue;
        }
        for (pos, &iid) in block.instructions.iter().enumerate() {
            let instr = &func.instructions[iid.index()];
            if let InstructionValue::FunctionExpression { lowered_func, .. } = &instr.value
                && !hoisted_fn_lvalues.contains(&instr.lvalue.identifier)
                && !should_skip_inner_function(&env.functions[lowered_func.func], opts)
                && has_single_guaranteed_direct_call(
                    instr.lvalue.identifier,
                    block_id,
                    pos,
                    lowered_func.func,
                    func,
                    env,
                    &dominators,
                    &outer_fn_uses,
                )
            {
                eligible_children.push((block_id, pos, iid, lowered_func.func));
            }
        }
    }

    FunctionOuterInfo {
        dominators,
        outer_local_def_sites,
        outer_context_init_sites,
        outer_context_ids,
        outer_context_effects,
        eligible_children,
    }
}

#[allow(clippy::too_many_arguments)]
fn compute_child_ancestor_safe_ids(
    parent_info: &FunctionOuterInfo,
    parent_ancestor_safe: &FxHashSet<IdentifierId>,
    child_block: BlockId,
    child_pos: usize,
    child_eval_order: EvaluationOrder,
    child_fn_id: FunctionId,
    env: &Environment<'_>,
    reassigned_decls: &FxHashSet<DeclarationId>,
) -> FxHashSet<IdentifierId> {
    let mut safe = FxHashSet::default();
    let parent_ctx = HoistOuterContext {
        outer_block_id: child_block,
        fn_pos: child_pos,
        fn_eval_order: child_eval_order,
        dominators: &parent_info.dominators,
        reassigned_decls,
        outer_local_def_sites: &parent_info.outer_local_def_sites,
        outer_context_init_sites: &parent_info.outer_context_init_sites,
        outer_context_ids: &parent_info.outer_context_ids,
        outer_context_effects: &parent_info.outer_context_effects,
        ancestor_safe_ids: parent_ancestor_safe,
    };
    for ctx in &env.functions[child_fn_id].context {
        let id = ctx.identifier;
        if parent_ctx.is_safe_outer_load_local(id, env)
            || parent_ctx.is_safe_outer_load_context(id, env)
        {
            safe.insert(id);
        }
    }
    safe
}

#[allow(clippy::too_many_arguments)]
fn has_single_guaranteed_direct_call(
    fn_lval: IdentifierId,
    fn_block: BlockId,
    fn_pos: usize,
    inner_fn_id: FunctionId,
    func: &HirFunction<'_>,
    env: &Environment<'_>,
    dominators: &ForwardDominators,
    outer_fn_uses: &FxHashMap<IdentifierId, Vec<OuterUse>>,
) -> bool {
    if uses_self_binding(inner_fn_id, env) {
        return false;
    }

    let mut queue: Vec<IdentifierId> = vec![fn_lval];
    let mut visited: FxHashSet<IdentifierId> = FxHashSet::default();
    visited.insert(fn_lval);
    let mut single_call: Option<(BlockId, usize)> = None;

    while let Some(id) = queue.pop() {
        let Some(uses) = outer_fn_uses.get(&id) else {
            continue;
        };
        for u in uses {
            match *u {
                OuterUse::ConstAlias(next)
                | OuterUse::LoadLocal(next)
                | OuterUse::TypeCast(next) => {
                    if visited.insert(next) {
                        queue.push(next);
                    }
                }
                OuterUse::DirectCall { block_id, pos } => {
                    if single_call.is_some() {
                        return false;
                    }
                    single_call = Some((block_id, pos));
                }
                OuterUse::Escape => return false,
            }
        }
    }

    let Some((call_block, call_pos)) = single_call else {
        return false;
    };

    if call_block == fn_block {
        fn_pos < call_pos
    } else {
        dominators.dominates(fn_block, call_block)
            && !can_reach_avoiding(func, call_block, call_block, Some(fn_block))
            && post_dominates_normal_returns(func, fn_block, call_block)
    }
}

fn uses_self_binding(inner_fn_id: FunctionId, env: &Environment<'_>) -> bool {
    let Some(self_binding) = env.functions[inner_fn_id].self_binding else {
        return false;
    };
    let target_id = self_binding.identifier;
    let mut worklist: Vec<FunctionId> = vec![inner_fn_id];
    while let Some(fn_id) = worklist.pop() {
        let func = &env.functions[fn_id];
        if fn_id != inner_fn_id && func.context.iter().any(|ctx| ctx.identifier == target_id) {
            return true;
        }
        for block in func.body.blocks.values() {
            for phi in &block.phis {
                if phi.operands.iter().any(|(_, op)| op.identifier == target_id) {
                    return true;
                }
            }
            for &iid in &block.instructions {
                let instr = &func.instructions[iid.index()];
                if visitors::each_instruction_value_operand_ids(&instr.value, env)
                    .into_iter()
                    .any(|id| id == target_id)
                {
                    return true;
                }
                match &instr.value {
                    InstructionValue::FunctionExpression { lowered_func, .. }
                    | InstructionValue::ObjectMethod { lowered_func, .. } => {
                        worklist.push(lowered_func.func);
                    }
                    _ => {}
                }
            }
            if visitors::each_terminal_operand_ids(&block.terminal)
                .into_iter()
                .any(|id| id == target_id)
            {
                return true;
            }
        }
    }
    false
}

/// Returns `true` if `target` is reachable from `start` via one or more CFG edges
/// without traversing through `avoid` (when `Some`).
fn can_reach_avoiding(
    func: &HirFunction<'_>,
    start: BlockId,
    target: BlockId,
    avoid: Option<BlockId>,
) -> bool {
    let mut visited: FxHashSet<BlockId> = FxHashSet::default();
    let mut stack: Vec<BlockId> = Vec::new();
    let push_succs = |bid: BlockId, stack: &mut Vec<BlockId>| {
        if let Some(block) = func.body.blocks.get(&bid) {
            for succ in visitors::each_terminal_successor(&block.terminal) {
                stack.push(succ);
            }
            if let Terminal::Try { handler, .. } = &block.terminal {
                stack.push(*handler);
            }
        }
    };

    push_succs(start, &mut stack);
    while let Some(bid) = stack.pop() {
        if bid == target {
            return true;
        }
        if avoid == Some(bid) || !visited.insert(bid) {
            continue;
        }
        push_succs(bid, &mut stack);
    }
    false
}

/// Returns `true` if every normal `Return` (or `Unsupported`) path starting from
/// `start` must pass through `must_visit`.
fn post_dominates_normal_returns(
    func: &HirFunction<'_>,
    start: BlockId,
    must_visit: BlockId,
) -> bool {
    if start == must_visit {
        return true;
    }
    let mut visited: FxHashSet<BlockId> = FxHashSet::default();
    let mut stack: Vec<BlockId> = vec![start];
    while let Some(bid) = stack.pop() {
        if bid == must_visit || !visited.insert(bid) {
            continue;
        }
        let Some(block) = func.body.blocks.get(&bid) else {
            continue;
        };
        if matches!(block.terminal, Terminal::Return { .. }) {
            return false;
        }
        for succ in visitors::each_terminal_successor(&block.terminal) {
            stack.push(succ);
        }
        if let Terminal::Try { handler, .. } = &block.terminal {
            stack.push(*handler);
        }
    }
    true
}

fn hoist_into_parent<'a>(
    func: &mut HirFunction<'a>,
    env: &mut Environment<'a>,
    info: &FunctionOuterInfo,
    reassigned_decls: &FxHashSet<DeclarationId>,
    ancestor_safe_ids: &FxHashSet<IdentifierId>,
    hoisted_frozen_ids: &mut FxHashSet<IdentifierId>,
) {
    // Collect all existing identifiers owned by `func` (excluding `func.context`,
    // whose mutable ranges belong to an enclosing function's evaluation order space)
    // before inserting new hoisted instructions.
    let existing_outer_ids = collect_owned_function_identifiers(func, env);

    let mut pending_insertions: Vec<PendingInsertion> = Vec::new();
    let mut newly_created_ids: FxHashSet<IdentifierId> = FxHashSet::default();

    for &(outer_block_id, fn_pos, fn_iid, inner_fn_id) in &info.eligible_children {
        let fn_eval_order = func.instructions[fn_iid.index()].id;

        let mut inner_func =
            replace(&mut env.functions[inner_fn_id], placeholder_function(env.allocator));

        let hoisted_instrs = hoist_from_inner_function(
            &mut inner_func,
            env,
            &HoistOuterContext {
                outer_block_id,
                fn_pos,
                fn_eval_order,
                dominators: &info.dominators,
                reassigned_decls,
                outer_local_def_sites: &info.outer_local_def_sites,
                outer_context_init_sites: &info.outer_context_init_sites,
                outer_context_ids: &info.outer_context_ids,
                outer_context_effects: &info.outer_context_effects,
                ancestor_safe_ids,
            },
            hoisted_frozen_ids,
        );

        env.functions[inner_fn_id] = inner_func;

        if !hoisted_instrs.is_empty() {
            let mut inserted_ids = Vec::with_capacity(hoisted_instrs.len());
            for instr in hoisted_instrs {
                newly_created_ids.insert(instr.lvalue.identifier);
                let idx = func.instructions.len();
                func.instructions.push(instr);
                inserted_ids.push(InstructionId::from_usize(idx));
            }
            pending_insertions.push(PendingInsertion {
                block_id: outer_block_id,
                before_instr_id: fn_iid,
                inserted_instr_ids: inserted_ids,
            });
        }
    }

    // Step 4: Splice hoisted instructions into `func`'s blocks, renumber evaluation
    // orders, and remap mutable ranges using the exact old -> new order mapping
    // (existing orders may have gaps left by earlier DCE / prune_maybe_throws passes).
    if pending_insertions.is_empty() {
        return;
    }

    let mut old_instr_orders: FxHashMap<InstructionId, EvaluationOrder> = FxHashMap::default();
    let mut old_term_orders: FxHashMap<BlockId, EvaluationOrder> = FxHashMap::default();
    let mut mutated_phi_blocks: Vec<(IdentifierId, BlockId)> = Vec::new();
    for (&block_id, block) in &func.body.blocks {
        let old_first = block
            .instructions
            .first()
            .map_or(block.terminal.evaluation_order(), |iid| func.instructions[iid.index()].id);
        let phi_pre_start = EvaluationOrder::from_usize(old_first.index().saturating_sub(1));
        for phi in &block.phis {
            let range = env.identifiers[phi.place.identifier].mutable_range;
            if range.start != EvaluationOrder::UNSET
                && range.start == phi_pre_start
                && range.end > old_first
            {
                mutated_phi_blocks.push((phi.place.identifier, block_id));
            }
        }
        for &iid in &block.instructions {
            old_instr_orders.insert(iid, func.instructions[iid.index()].id);
        }
        old_term_orders.insert(block_id, block.terminal.evaluation_order());
    }

    let mut insertions_by_block: FxHashMap<BlockId, Vec<(InstructionId, Vec<InstructionId>)>> =
        FxHashMap::default();
    let mut all_inserted_iids: Vec<InstructionId> = Vec::new();
    for ins in pending_insertions {
        all_inserted_iids.extend(ins.inserted_instr_ids.iter().copied());
        insertions_by_block
            .entry(ins.block_id)
            .or_default()
            .push((ins.before_instr_id, ins.inserted_instr_ids));
    }

    for (block_id, block_insertions) in insertions_by_block {
        let mut insert_map: FxHashMap<InstructionId, Vec<InstructionId>> =
            block_insertions.into_iter().collect();
        let block = func.body.blocks.get_mut(&block_id).unwrap();
        let old_instrs: Vec<InstructionId> = block.instructions.iter().copied().collect();
        let mut new_instrs = ArenaVec::new_in(&env.allocator);
        for iid in old_instrs {
            if let Some(hoisted) = insert_map.remove(&iid) {
                for new_iid in hoisted {
                    new_instrs.push(new_iid);
                }
            }
            new_instrs.push(iid);
        }
        block.instructions = new_instrs;
    }

    // Renumber instructions and terminals in `func`.
    mark_instruction_ids(&mut func.body, &mut func.instructions);

    // Build sorted mapping from pre-splice evaluation orders to post-splice orders.
    let mut old_to_new: Vec<(EvaluationOrder, EvaluationOrder)> =
        Vec::with_capacity(old_instr_orders.len() + old_term_orders.len());
    for (&block_id, block) in &func.body.blocks {
        for &iid in &block.instructions {
            if let Some(&old_order) = old_instr_orders.get(&iid) {
                let new_order = func.instructions[iid.index()].id;
                old_to_new.push((old_order, new_order));
            }
        }
        let old_term = old_term_orders[&block_id];
        let new_term = block.terminal.evaluation_order();
        old_to_new.push((old_term, new_term));
    }
    old_to_new.sort_unstable_by_key(|&(old, _)| old);

    // Remap mutable ranges of existing owned identifiers.
    for id in existing_outer_ids {
        if newly_created_ids.contains(&id) {
            continue;
        }
        let range = env.identifiers[id].mutable_range;
        let (start, end) = remap_mutable_range(range.start, range.end, &old_to_new);
        env.identifiers[id].mutable_range.start = start;
        env.identifiers[id].mutable_range.end = end;
    }

    // Preserve `first_instr_id - 1` starts for mutated phis whose start fell in a gap.
    for (phi_id, block_id) in mutated_phi_blocks {
        let block = &func.body.blocks[&block_id];
        let new_first = block
            .instructions
            .first()
            .map_or(block.terminal.evaluation_order(), |iid| func.instructions[iid.index()].id);
        env.identifiers[phi_id].mutable_range.start =
            EvaluationOrder::from_usize(new_first.index().saturating_sub(1));
    }

    // Assign exact mutable ranges `[order, order + 1)` to newly created hoisted lvalues.
    for iid in all_inserted_iids {
        let instr = &func.instructions[iid.index()];
        let order = instr.id;
        let lval_id = instr.lvalue.identifier;
        let range = env.new_mutable_range(order, order + 1);
        env.identifiers[lval_id].mutable_range = range;
    }
}

fn remap_mutable_range(
    start: EvaluationOrder,
    end: EvaluationOrder,
    old_to_new: &[(EvaluationOrder, EvaluationOrder)],
) -> (EvaluationOrder, EvaluationOrder) {
    if old_to_new.is_empty() {
        return (start, end);
    }
    let past_end = old_to_new.last().unwrap().1 + 1;
    match (start == EvaluationOrder::UNSET, end == EvaluationOrder::UNSET) {
        (true, true) => (EvaluationOrder::UNSET, EvaluationOrder::UNSET),
        (true, false) => {
            let hi = old_to_new.partition_point(|&(old, _)| old < end);
            let new_end =
                if hi > 0 { old_to_new[hi - 1].1 + 1 } else { EvaluationOrder::from_usize(1) };
            (EvaluationOrder::UNSET, new_end)
        }
        (false, true) => {
            let lo = old_to_new.partition_point(|&(old, _)| old < start);
            let new_start = if lo < old_to_new.len() { old_to_new[lo].1 } else { past_end };
            (new_start, EvaluationOrder::UNSET)
        }
        (false, false) => {
            if end <= start {
                let lo = old_to_new.partition_point(|&(old, _)| old < start);
                let p = if lo < old_to_new.len() { old_to_new[lo].1 } else { past_end };
                return (p, p);
            }
            let lo = old_to_new.partition_point(|&(old, _)| old < start);
            let hi = old_to_new.partition_point(|&(old, _)| old < end);
            if lo < hi {
                (old_to_new[lo].1, old_to_new[hi - 1].1 + 1)
            } else {
                let p = if lo < old_to_new.len() { old_to_new[lo].1 } else { past_end };
                (p, p)
            }
        }
    }
}

fn should_skip_inner_function(inner_func: &HirFunction<'_>, opts: &ResolvedPluginOptions) -> bool {
    if inner_func.is_memo_callback || inner_func.is_async || inner_func.generator {
        return true;
    }
    !opts.ignore_use_no_forget
        && find_directive_disabling_memoization(
            inner_func.directives.iter().filter_map(|directive| directive.value.as_str()),
            opts.custom_opt_out_directives.as_deref(),
        )
        .is_some()
}

struct HoistOuterContext<'c> {
    outer_block_id: BlockId,
    fn_pos: usize,
    fn_eval_order: EvaluationOrder,
    dominators: &'c ForwardDominators,
    reassigned_decls: &'c FxHashSet<DeclarationId>,
    outer_local_def_sites: &'c FxHashMap<IdentifierId, DefSite>,
    outer_context_init_sites: &'c FxHashMap<IdentifierId, (BlockId, usize)>,
    outer_context_ids: &'c FxHashSet<IdentifierId>,
    outer_context_effects: &'c FxHashMap<IdentifierId, Effect>,
    ancestor_safe_ids: &'c FxHashSet<IdentifierId>,
}

impl HoistOuterContext<'_> {
    fn dominates_fn(&self, def_site: DefSite) -> bool {
        match def_site {
            DefSite::Entry => true,
            DefSite::Phi(b) => self.dominators.dominates(b, self.outer_block_id),
            DefSite::Instr(b, pos) => {
                (b == self.outer_block_id && pos < self.fn_pos)
                    || (b != self.outer_block_id
                        && self.dominators.dominates(b, self.outer_block_id))
            }
        }
    }

    /// For bindings captured from a strict ancestor (present in the enclosing
    /// function's `context`), require a top-down definite-initialization and
    /// non-mutation proof (`ancestor_safe_ids`) plus a non-mutating context effect
    /// in the enclosing function.
    fn is_safe_ancestor_context(&self, outer_id: IdentifierId) -> Option<bool> {
        if !self.outer_context_ids.contains(&outer_id) {
            return None;
        }
        let effect_ok = self.outer_context_effects.get(&outer_id).is_some_and(|&effect| {
            matches!(effect, Effect::Read | Effect::Freeze | Effect::Capture)
        });
        Some(effect_ok && self.ancestor_safe_ids.contains(&outer_id))
    }

    fn is_safe_outer_load_local(&self, outer_id: IdentifierId, env: &Environment<'_>) -> bool {
        let decl_id = env.identifiers[outer_id].declaration_id;
        if self.reassigned_decls.contains(&decl_id) {
            return false;
        }
        if let Some(safe) = self.is_safe_ancestor_context(outer_id) {
            return safe;
        }
        if env.identifiers[outer_id].mutable_range.end > self.fn_eval_order {
            return false;
        }
        self.outer_local_def_sites.get(&outer_id).is_some_and(|&site| self.dominates_fn(site))
    }

    fn is_safe_outer_load_context(&self, outer_id: IdentifierId, env: &Environment<'_>) -> bool {
        let decl_id = env.identifiers[outer_id].declaration_id;
        if self.reassigned_decls.contains(&decl_id) {
            return false;
        }
        if let Some(safe) = self.is_safe_ancestor_context(outer_id) {
            return safe;
        }
        if env.identifiers[outer_id].mutable_range.end > self.fn_eval_order {
            return false;
        }
        self.outer_context_init_sites
            .get(&outer_id)
            .is_some_and(|&(b, pos)| self.dominates_fn(DefSite::Instr(b, pos)))
    }
}

fn hoist_from_inner_function<'a>(
    inner_func: &mut HirFunction<'a>,
    env: &mut Environment<'a>,
    outer_ctx: &HoistOuterContext<'_>,
    hoisted_frozen_ids: &mut FxHashSet<IdentifierId>,
) -> Vec<Instruction<'a>> {
    // Cheap early exit: skip nested functions without any literal candidates or
    // without any JSX / forwarded-hoist sink (e.g. plain event handlers).
    let mut has_literal = false;
    let mut has_sink = false;
    for block in inner_func.body.blocks.values() {
        for &iid in &block.instructions {
            match &inner_func.instructions[iid.index()].value {
                InstructionValue::ObjectExpression { .. }
                | InstructionValue::ArrayExpression { .. } => {
                    has_literal = true;
                }
                InstructionValue::JsxExpression { .. } => {
                    has_sink = true;
                }
                InstructionValue::FunctionExpression { lowered_func, .. }
                    if !has_sink
                        && !hoisted_frozen_ids.is_empty()
                        && env.functions[lowered_func.func]
                            .context
                            .iter()
                            .any(|ctx| hoisted_frozen_ids.contains(&ctx.identifier)) =>
                {
                    has_sink = true;
                }
                _ => {}
            }
            if has_literal && has_sink {
                break;
            }
        }
        if has_literal && has_sink {
            break;
        }
    }
    if !has_literal || !has_sink {
        return Vec::new();
    }

    // 1. Collect definitions, literal blocks, and macro tags inside `inner_func`.
    let mut def_instr: FxHashMap<IdentifierId, InstructionId> = FxHashMap::default();
    let mut lit_instr_block: FxHashMap<InstructionId, BlockId> = FxHashMap::default();
    let mut const_store_rhs: FxHashMap<IdentifierId, (IdentifierId, EvaluationOrder)> =
        FxHashMap::default();

    let mut macro_tag_ids: FxHashSet<IdentifierId> = FxHashSet::default();
    let mut phi_block_first_eval: FxHashMap<IdentifierId, EvaluationOrder> = FxHashMap::default();

    for (&block_id, block) in &inner_func.body.blocks {
        let first_eval =
            block.instructions.first().map_or(block.terminal.evaluation_order(), |iid| {
                inner_func.instructions[iid.index()].id
            });
        for phi in &block.phis {
            phi_block_first_eval.insert(phi.place.identifier, first_eval);
        }
        for &iid in &block.instructions {
            let instr = &inner_func.instructions[iid.index()];
            def_instr.insert(instr.lvalue.identifier, iid);
            match &instr.value {
                InstructionValue::ObjectExpression { .. }
                | InstructionValue::ArrayExpression { .. } => {
                    lit_instr_block.insert(iid, block_id);
                }
                InstructionValue::LoadGlobal { binding, .. } => {
                    if is_macro_tag_name(binding.name().as_str(), env) {
                        macro_tag_ids.insert(instr.lvalue.identifier);
                    }
                }
                InstructionValue::PropertyLoad { object, .. } => {
                    if macro_tag_ids.contains(&object.identifier) {
                        macro_tag_ids.insert(instr.lvalue.identifier);
                    }
                }
                InstructionValue::StoreLocal { lvalue, value, .. } => {
                    let target_id = lvalue.place.identifier;
                    let decl_id = env.identifiers[target_id].declaration_id;
                    if lvalue.kind == InstructionKind::Const
                        && !outer_ctx.reassigned_decls.contains(&decl_id)
                    {
                        const_store_rhs.insert(target_id, (value.identifier, instr.id));
                    }
                }
                _ => {}
            }
        }
    }

    // 2. Collect all use sites inside `inner_func`.
    let mut use_sites: FxHashMap<IdentifierId, Vec<UseSite>> = FxHashMap::default();

    for block in inner_func.body.blocks.values() {
        for phi in &block.phis {
            let phi_id = phi.place.identifier;
            let phi_mutated = phi_block_first_eval
                .get(&phi_id)
                .is_none_or(|&first_eval| env.identifiers[phi_id].mutable_range.end > first_eval);
            for (_, op) in &phi.operands {
                use_sites.entry(op.identifier).or_default().push(if phi_mutated {
                    UseSite::Other
                } else {
                    UseSite::PhiOperand(phi_id)
                });
            }
        }

        for &iid in &block.instructions {
            let instr = &inner_func.instructions[iid.index()];
            let lval_id = instr.lvalue.identifier;
            match &instr.value {
                InstructionValue::JsxExpression { tag, props, children, .. } => {
                    let is_macro = is_macro_jsx_tag(tag, &macro_tag_ids, env);
                    if let JsxTag::Place(p) = tag {
                        use_sites.entry(p.identifier).or_default().push(UseSite::Other);
                    }
                    for attr in props {
                        match attr {
                            JsxAttribute::Attribute { name, place, .. } => {
                                let site = if !is_macro && *name != "ref" && *name != "key" {
                                    UseSite::JsxAttr
                                } else {
                                    UseSite::Other
                                };
                                use_sites.entry(place.identifier).or_default().push(site);
                            }
                            JsxAttribute::SpreadAttribute { argument, .. } => {
                                use_sites
                                    .entry(argument.identifier)
                                    .or_default()
                                    .push(UseSite::Other);
                            }
                        }
                    }
                    if let Some(kids) = children {
                        for child in kids {
                            use_sites.entry(child.identifier).or_default().push(UseSite::Other);
                        }
                    }
                }
                InstructionValue::ObjectExpression { properties, .. } => {
                    let is_pure = is_pure_object_shape(properties);
                    for prop in properties {
                        match prop {
                            ObjectPropertyOrSpread::Property(obj_prop) => {
                                if let ObjectPropertyKey::Computed { name, .. } = &obj_prop.key {
                                    use_sites
                                        .entry(name.identifier)
                                        .or_default()
                                        .push(UseSite::Other);
                                }
                                use_sites.entry(obj_prop.place.identifier).or_default().push(
                                    if is_pure {
                                        UseSite::PureLiteralOperand(lval_id)
                                    } else {
                                        UseSite::Other
                                    },
                                );
                            }
                            ObjectPropertyOrSpread::Spread(spread) => {
                                use_sites
                                    .entry(spread.place.identifier)
                                    .or_default()
                                    .push(UseSite::Other);
                            }
                        }
                    }
                }
                InstructionValue::ArrayExpression { elements, .. } => {
                    let is_pure = is_pure_array_shape(elements);
                    for elem in elements {
                        match elem {
                            ArrayElement::Place(p) => {
                                use_sites.entry(p.identifier).or_default().push(if is_pure {
                                    UseSite::PureLiteralOperand(lval_id)
                                } else {
                                    UseSite::Other
                                });
                            }
                            ArrayElement::Spread(s) => {
                                use_sites
                                    .entry(s.place.identifier)
                                    .or_default()
                                    .push(UseSite::Other);
                            }
                            ArrayElement::Hole => {}
                        }
                    }
                }
                InstructionValue::StoreLocal { lvalue, value, .. } => {
                    let target_id = lvalue.place.identifier;
                    let decl_id = env.identifiers[target_id].declaration_id;
                    let site = if lvalue.kind == InstructionKind::Const
                        && !outer_ctx.reassigned_decls.contains(&decl_id)
                    {
                        UseSite::ConstStoreLocal { target_id, instr_eval: instr.id }
                    } else {
                        UseSite::Other
                    };
                    use_sites.entry(value.identifier).or_default().push(site);
                }
                InstructionValue::LoadLocal { place, .. } => {
                    use_sites
                        .entry(place.identifier)
                        .or_default()
                        .push(UseSite::LoadLocalAlias(lval_id));
                }
                InstructionValue::FunctionExpression { lowered_func, .. } => {
                    for ctx in &env.functions[lowered_func.func].context {
                        let site = if hoisted_frozen_ids.contains(&ctx.identifier) {
                            UseSite::HoistedNestedCapture
                        } else {
                            UseSite::Other
                        };
                        use_sites.entry(ctx.identifier).or_default().push(site);
                    }
                }
                _ => {
                    for op_id in visitors::each_instruction_value_operand_ids(&instr.value, env) {
                        use_sites.entry(op_id).or_default().push(UseSite::Other);
                    }
                }
            }
        }

        for op_id in visitors::each_terminal_operand_ids(&block.terminal) {
            use_sites.entry(op_id).or_default().push(UseSite::Other);
        }
    }

    // 3. Compute least fixed point of `frozen_ids` in O(V + E) using a reverse-use
    // dependency worklist: values that are never mutated after creation and flow
    // exclusively into non-ref, non-key JSX attributes.
    let mut frozen_ids: FxHashSet<IdentifierId> = FxHashSet::default();
    let mut remaining_deps: FxHashMap<IdentifierId, usize> = FxHashMap::default();
    let mut reverse_deps: FxHashMap<IdentifierId, Vec<IdentifierId>> = FxHashMap::default();
    let mut worklist: Vec<IdentifierId> = Vec::new();

    for (&id, sites) in &use_sites {
        if sites.is_empty() || sites.iter().any(|site| matches!(site, UseSite::Other)) {
            continue;
        }
        // Verify `id` is not mutated after its defining point inside `inner_func`.
        let not_mutated = if let Some(&iid) = def_instr.get(&id) {
            let eval = inner_func.instructions[iid.index()].id;
            env.identifiers[id].mutable_range.end <= eval + 1
        } else if let Some(&(_, store_eval)) = const_store_rhs.get(&id) {
            env.identifiers[id].mutable_range.end <= store_eval + 1
        } else if let Some(&first_eval) = phi_block_first_eval.get(&id) {
            env.identifiers[id].mutable_range.end <= first_eval
        } else {
            false
        };
        if !not_mutated {
            continue;
        }

        let mut pending: usize = 0;
        let mut disqualified = false;
        for site in sites {
            match *site {
                UseSite::JsxAttr | UseSite::HoistedNestedCapture => {}
                UseSite::PureLiteralOperand(dep_id)
                | UseSite::LoadLocalAlias(dep_id)
                | UseSite::PhiOperand(dep_id) => {
                    pending += 1;
                    reverse_deps.entry(dep_id).or_default().push(id);
                }
                UseSite::ConstStoreLocal { target_id, instr_eval } => {
                    if env.identifiers[target_id].mutable_range.end > instr_eval + 1 {
                        disqualified = true;
                        break;
                    }
                    pending += 1;
                    reverse_deps.entry(target_id).or_default().push(id);
                }
                UseSite::Other => {
                    disqualified = true;
                    break;
                }
            }
        }
        if disqualified {
            continue;
        }
        if pending == 0 {
            if frozen_ids.insert(id) {
                worklist.push(id);
            }
        } else {
            remaining_deps.insert(id, pending);
        }
    }

    while let Some(frozen_dep) = worklist.pop() {
        if let Some(dependents) = reverse_deps.get(&frozen_dep) {
            for &dependent in dependents {
                if let Some(rem) = remaining_deps.get_mut(&dependent) {
                    *rem -= 1;
                    if *rem == 0 && frozen_ids.insert(dependent) {
                        worklist.push(dependent);
                    }
                }
            }
        }
    }

    if frozen_ids.is_empty() {
        return Vec::new();
    }

    // 4. Determine which operands / literals inside `inner_func` are hoistable.
    let outer_ctx_map: FxHashMap<IdentifierId, Place> =
        inner_func.context.iter().map(|p| (p.identifier, *p)).collect();

    let mut hoistable_cache: FxHashMap<IdentifierId, bool> = FxHashMap::default();
    let mut safe_lit_block_cache: FxHashMap<BlockId, bool> = FxHashMap::default();

    let all_instr_ids: Vec<InstructionId> =
        inner_func.body.blocks.values().flat_map(|b| b.instructions.iter().copied()).collect();

    for &iid in &all_instr_ids {
        let instr = &inner_func.instructions[iid.index()];
        if matches!(
            instr.value,
            InstructionValue::ObjectExpression { .. } | InstructionValue::ArrayExpression { .. }
        ) {
            can_hoist_operand(
                instr.lvalue.identifier,
                inner_func,
                env,
                outer_ctx,
                &outer_ctx_map,
                &def_instr,
                &lit_instr_block,
                &const_store_rhs,
                &frozen_ids,
                &mut safe_lit_block_cache,
                &mut hoistable_cache,
            );
        }
    }

    // 5. Select maximal hoistable literal roots in deterministic evaluation order.
    let mut roots: Vec<(InstructionId, IdentifierId)> = Vec::new();
    for &iid in &all_instr_ids {
        let instr = &inner_func.instructions[iid.index()];
        if !matches!(
            instr.value,
            InstructionValue::ObjectExpression { .. } | InstructionValue::ArrayExpression { .. }
        ) {
            continue;
        }
        let id = instr.lvalue.identifier;
        if !hoistable_cache.get(&id).copied().unwrap_or(false) {
            continue;
        }
        // If every use of `id` is as an operand of another hoistable literal,
        // it will be emitted as part of that parent literal instead of as a separate root.
        let all_uses_in_hoistable_parents = use_sites.get(&id).is_some_and(|sites| {
            !sites.is_empty()
                && sites.iter().all(|site| match *site {
                    UseSite::PureLiteralOperand(parent_id) => {
                        hoistable_cache.get(&parent_id).copied().unwrap_or(false)
                    }
                    _ => false,
                })
        });
        if !all_uses_in_hoistable_parents {
            roots.push((iid, id));
        }
    }

    if roots.is_empty() {
        return Vec::new();
    }

    // 6. Emit hoisted instructions for each root, and collect inner rewrites.
    let mut emitted_instrs: Vec<Instruction<'a>> = Vec::new();
    let mut emitted_subexprs: FxHashMap<IdentifierId, Place> = FxHashMap::default();
    let mut hoisted_roots: Vec<(InstructionId, IdentifierId, Place)> = Vec::new();
    let mut consumed_inner_ids: FxHashSet<IdentifierId> = FxHashSet::default();

    for (root_iid, root_id) in roots {
        let root_place = emit_hoisted_operand(
            root_id,
            inner_func,
            env,
            &outer_ctx_map,
            &def_instr,
            &const_store_rhs,
            &mut emitted_subexprs,
            &mut emitted_instrs,
            &mut consumed_inner_ids,
        );
        hoisted_frozen_ids.insert(root_place.identifier);
        hoisted_roots.push((root_iid, root_id, root_place));
    }

    // 7. Rewrite `inner_func` to load the hoisted outer variables instead of constructing
    // the literals locally, clean up dead hoisted sub-expressions, and prune unused context entries.
    let mut removed_inner_iids: FxHashSet<InstructionId> = FxHashSet::default();
    let mut forwarded_hoists: FxHashMap<IdentifierId, Place> = FxHashMap::default();

    for (root_iid, root_id, root_place) in &hoisted_roots {
        let span = inner_func.instructions[root_iid.index()].span;
        if hoisted_frozen_ids.contains(root_id) {
            // `root_id` itself was hoisted from a deeper nested function into `inner_func`;
            // forward references directly to `root_place` and remove the intermediate instruction.
            forwarded_hoists.insert(*root_id, *root_place);
            removed_inner_iids.insert(*root_iid);
        } else {
            let load_place = Place {
                identifier: root_place.identifier,
                effect: Effect::Read,
                reactive: root_place.reactive,
                span,
            };
            inner_func.instructions[root_iid.index()].value =
                InstructionValue::LoadLocal { place: load_place, span };
            env.identifiers[*root_id].scope = None;
        }
        if !inner_func.context.iter().any(|p| p.identifier == root_place.identifier) {
            inner_func.context.push(Place {
                identifier: root_place.identifier,
                effect: Effect::Read,
                reactive: root_place.reactive,
                span,
            });
        }
    }

    if !forwarded_hoists.is_empty() {
        rewrite_forwarded_places(inner_func, env, &forwarded_hoists);
    }

    // Remove dead consumed sub-expressions in O(V + E) using use counts and a worklist.
    let mut use_counts: FxHashMap<IdentifierId, usize> = FxHashMap::default();
    for block in inner_func.body.blocks.values() {
        for phi in &block.phis {
            for (_, op) in &phi.operands {
                *use_counts.entry(op.identifier).or_default() += 1;
            }
        }
        for &iid in &block.instructions {
            if removed_inner_iids.contains(&iid) {
                continue;
            }
            let instr = &inner_func.instructions[iid.index()];
            for op_id in visitors::each_instruction_value_operand_ids(&instr.value, env) {
                *use_counts.entry(op_id).or_default() += 1;
            }
        }
        for op_id in visitors::each_terminal_operand_ids(&block.terminal) {
            *use_counts.entry(op_id).or_default() += 1;
        }
    }

    let is_removable_consumed =
        |iid: InstructionId,
         inner_func: &HirFunction<'_>,
         env: &Environment<'_>,
         consumed: &FxHashSet<IdentifierId>,
         removed: &FxHashSet<InstructionId>| {
            if removed.contains(&iid) {
                return false;
            }
            let instr = &inner_func.instructions[iid.index()];
            let lval_id = instr.lvalue.identifier;
            consumed.contains(&lval_id)
                && env.identifiers[lval_id].name.is_none()
                && matches!(
                    instr.value,
                    InstructionValue::Primitive { .. }
                        | InstructionValue::LoadLocal { .. }
                        | InstructionValue::LoadContext { .. }
                        | InstructionValue::ObjectExpression { .. }
                        | InstructionValue::ArrayExpression { .. }
                )
        };

    let mut dead_worklist: Vec<InstructionId> = Vec::new();
    for &iid in &all_instr_ids {
        let lval_id = inner_func.instructions[iid.index()].lvalue.identifier;
        if use_counts.get(&lval_id).copied().unwrap_or(0) == 0
            && is_removable_consumed(iid, inner_func, env, &consumed_inner_ids, &removed_inner_iids)
        {
            dead_worklist.push(iid);
        }
    }

    while let Some(iid) = dead_worklist.pop() {
        if !removed_inner_iids.insert(iid) {
            continue;
        }
        let instr = &inner_func.instructions[iid.index()];
        for op_id in visitors::each_instruction_value_operand_ids(&instr.value, env) {
            if let Some(count) = use_counts.get_mut(&op_id) {
                *count = count.saturating_sub(1);
                if *count == 0
                    && let Some(&def_iid) = def_instr.get(&op_id)
                    && is_removable_consumed(
                        def_iid,
                        inner_func,
                        env,
                        &consumed_inner_ids,
                        &removed_inner_iids,
                    )
                {
                    dead_worklist.push(def_iid);
                }
            }
        }
    }

    if !removed_inner_iids.is_empty() {
        for block in inner_func.body.blocks.values_mut() {
            block.instructions.retain(|iid| !removed_inner_iids.contains(iid));
        }
    }

    // Prune any context entries of `inner_func` that are no longer referenced anywhere inside it.
    let final_uses = collect_used_ids(inner_func, env, &FxHashSet::default());
    inner_func.context.retain(|p| final_uses.contains(&p.identifier));

    mark_instruction_ids(&mut inner_func.body, &mut inner_func.instructions);

    emitted_instrs
}

#[allow(clippy::too_many_arguments)]
fn can_hoist_operand(
    root_id: IdentifierId,
    inner_func: &HirFunction<'_>,
    env: &Environment<'_>,
    outer_ctx: &HoistOuterContext<'_>,
    outer_ctx_map: &FxHashMap<IdentifierId, Place>,
    def_instr: &FxHashMap<IdentifierId, InstructionId>,
    lit_instr_block: &FxHashMap<InstructionId, BlockId>,
    const_store_rhs: &FxHashMap<IdentifierId, (IdentifierId, EvaluationOrder)>,
    frozen_ids: &FxHashSet<IdentifierId>,
    safe_lit_block_cache: &mut FxHashMap<BlockId, bool>,
    cache: &mut FxHashMap<IdentifierId, bool>,
) -> bool {
    if let Some(&cached) = cache.get(&root_id) {
        return cached;
    }

    let mut is_safe_lit_instr = |iid: InstructionId| -> bool {
        let Some(&lit_block) = lit_instr_block.get(&iid) else {
            return false;
        };
        *safe_lit_block_cache.entry(lit_block).or_insert_with(|| {
            !can_reach_avoiding(inner_func, lit_block, lit_block, None)
                && post_dominates_normal_returns(inner_func, inner_func.body.entry, lit_block)
        })
    };

    let mut stack: Vec<(IdentifierId, bool)> = vec![(root_id, false)];
    let mut in_progress: FxHashSet<IdentifierId> = FxHashSet::default();

    while let Some((id, children_ready)) = stack.pop() {
        if cache.contains_key(&id) {
            continue;
        }
        if !children_ready {
            if !in_progress.insert(id) {
                cache.insert(id, false);
                continue;
            }
            let Some(&iid) = def_instr.get(&id) else {
                let res = outer_ctx_map.contains_key(&id)
                    && (outer_ctx.is_safe_outer_load_local(id, env)
                        || outer_ctx.is_safe_outer_load_context(id, env));
                in_progress.remove(&id);
                cache.insert(id, res);
                continue;
            };
            let instr = &inner_func.instructions[iid.index()];
            match &instr.value {
                InstructionValue::Primitive { .. } => {
                    in_progress.remove(&id);
                    cache.insert(id, true);
                }
                InstructionValue::LoadLocal { place, .. } => {
                    if outer_ctx_map.contains_key(&place.identifier) {
                        let res = outer_ctx.is_safe_outer_load_local(place.identifier, env);
                        in_progress.remove(&id);
                        cache.insert(id, res);
                    } else if let Some(&(rhs_id, _)) = const_store_rhs.get(&place.identifier) {
                        stack.push((id, true));
                        if !cache.contains_key(&rhs_id) {
                            stack.push((rhs_id, false));
                        }
                    } else {
                        in_progress.remove(&id);
                        cache.insert(id, false);
                    }
                }
                InstructionValue::LoadContext { place, .. } => {
                    let res = outer_ctx_map.contains_key(&place.identifier)
                        && outer_ctx.is_safe_outer_load_context(place.identifier, env);
                    in_progress.remove(&id);
                    cache.insert(id, res);
                }
                InstructionValue::ObjectExpression { properties, .. } => {
                    if !frozen_ids.contains(&id)
                        || !is_safe_lit_instr(iid)
                        || !is_pure_object_shape(properties)
                    {
                        in_progress.remove(&id);
                        cache.insert(id, false);
                    } else {
                        stack.push((id, true));
                        for prop in properties {
                            if let ObjectPropertyOrSpread::Property(obj_prop) = prop {
                                let child = obj_prop.place.identifier;
                                if !cache.contains_key(&child) {
                                    stack.push((child, false));
                                }
                            }
                        }
                    }
                }
                InstructionValue::ArrayExpression { elements, .. } => {
                    if !frozen_ids.contains(&id)
                        || !is_safe_lit_instr(iid)
                        || !is_pure_array_shape(elements)
                    {
                        in_progress.remove(&id);
                        cache.insert(id, false);
                    } else {
                        stack.push((id, true));
                        for elem in elements {
                            if let ArrayElement::Place(p) = elem
                                && !cache.contains_key(&p.identifier)
                            {
                                stack.push((p.identifier, false));
                            }
                        }
                    }
                }
                _ => {
                    in_progress.remove(&id);
                    cache.insert(id, false);
                }
            }
        } else {
            in_progress.remove(&id);
            let iid = def_instr[&id];
            let instr = &inner_func.instructions[iid.index()];
            let res = match &instr.value {
                InstructionValue::LoadLocal { place, .. } => {
                    let (rhs_id, _) = const_store_rhs[&place.identifier];
                    cache.get(&rhs_id).copied().unwrap_or(false)
                }
                InstructionValue::ObjectExpression { properties, .. } => {
                    properties.iter().all(|prop| match prop {
                        ObjectPropertyOrSpread::Property(obj_prop) => {
                            cache.get(&obj_prop.place.identifier).copied().unwrap_or(false)
                        }
                        ObjectPropertyOrSpread::Spread(_) => false,
                    })
                }
                InstructionValue::ArrayExpression { elements, .. } => {
                    elements.iter().all(|elem| match elem {
                        ArrayElement::Place(p) => {
                            cache.get(&p.identifier).copied().unwrap_or(false)
                        }
                        ArrayElement::Hole => true,
                        ArrayElement::Spread(_) => false,
                    })
                }
                _ => false,
            };
            cache.insert(id, res);
        }
    }

    cache.get(&root_id).copied().unwrap_or(false)
}

#[allow(clippy::too_many_arguments)]
fn emit_hoisted_operand<'a>(
    root_id: IdentifierId,
    inner_func: &HirFunction<'a>,
    env: &mut Environment<'a>,
    outer_ctx_map: &FxHashMap<IdentifierId, Place>,
    def_instr: &FxHashMap<IdentifierId, InstructionId>,
    const_store_rhs: &FxHashMap<IdentifierId, (IdentifierId, EvaluationOrder)>,
    emitted_subexprs: &mut FxHashMap<IdentifierId, Place>,
    emitted_instrs: &mut Vec<Instruction<'a>>,
    consumed_inner_ids: &mut FxHashSet<IdentifierId>,
) -> Place {
    let mut stack: Vec<(IdentifierId, bool, bool)> = vec![(root_id, true, false)];

    while let Some((id, is_root, children_ready)) = stack.pop() {
        if !is_root && emitted_subexprs.contains_key(&id) {
            continue;
        }

        let Some(&iid) = def_instr.get(&id) else {
            let outer_place = outer_ctx_map[&id];
            let place = Place {
                identifier: outer_place.identifier,
                effect: Effect::Read,
                reactive: outer_place.reactive,
                span: outer_place.span,
            };
            emitted_subexprs.insert(id, place);
            continue;
        };
        let instr = &inner_func.instructions[iid.index()];
        let orig_span = instr.span;
        let orig_type = env.identifiers[id].type_;

        if !children_ready {
            if !is_root {
                consumed_inner_ids.insert(id);
            }
            match &instr.value {
                InstructionValue::Primitive { value, span } => {
                    let new_id = env.next_identifier_id();
                    env.identifiers[new_id].type_ = orig_type;
                    env.identifiers[new_id].span = orig_span;
                    let lvalue = Place {
                        identifier: new_id,
                        effect: Effect::Mutate,
                        reactive: false,
                        span: orig_span,
                    };
                    emitted_instrs.push(Instruction {
                        id: EvaluationOrder::UNSET,
                        lvalue,
                        value: InstructionValue::Primitive { value: *value, span: *span },
                        span: orig_span,
                        effects: None,
                    });
                    emitted_subexprs.insert(
                        id,
                        Place {
                            identifier: new_id,
                            effect: Effect::Read,
                            reactive: false,
                            span: orig_span,
                        },
                    );
                }
                InstructionValue::LoadLocal { place, .. } => {
                    if let Some(&outer_place) = outer_ctx_map.get(&place.identifier) {
                        emitted_subexprs.insert(
                            id,
                            Place {
                                identifier: outer_place.identifier,
                                effect: Effect::Read,
                                reactive: outer_place.reactive,
                                span: place.span.or(outer_place.span),
                            },
                        );
                    } else {
                        let (rhs_id, _) = const_store_rhs[&place.identifier];
                        stack.push((id, is_root, true));
                        if !emitted_subexprs.contains_key(&rhs_id) {
                            stack.push((rhs_id, false, false));
                        }
                    }
                }
                InstructionValue::LoadContext { place, .. } => {
                    let outer_place = outer_ctx_map[&place.identifier];
                    emitted_subexprs.insert(
                        id,
                        Place {
                            identifier: outer_place.identifier,
                            effect: Effect::Read,
                            reactive: outer_place.reactive,
                            span: place.span.or(outer_place.span),
                        },
                    );
                }
                InstructionValue::ObjectExpression { properties, .. } => {
                    stack.push((id, is_root, true));
                    for prop in properties.iter().rev() {
                        if let ObjectPropertyOrSpread::Property(obj_prop) = prop {
                            let child = obj_prop.place.identifier;
                            if !emitted_subexprs.contains_key(&child) {
                                stack.push((child, false, false));
                            }
                        }
                    }
                }
                InstructionValue::ArrayExpression { elements, .. } => {
                    stack.push((id, is_root, true));
                    for elem in elements.iter().rev() {
                        if let ArrayElement::Place(p) = elem
                            && !emitted_subexprs.contains_key(&p.identifier)
                        {
                            stack.push((p.identifier, false, false));
                        }
                    }
                }
                _ => unreachable!("validated hoistable operand"),
            }
        } else {
            let place = match &instr.value {
                InstructionValue::LoadLocal { place, .. } => {
                    let (rhs_id, _) = const_store_rhs[&place.identifier];
                    emitted_subexprs[&rhs_id]
                }
                InstructionValue::ObjectExpression { properties, span } => {
                    let mut new_props = ArenaVec::new_in(&env.allocator);
                    let mut reactive = false;
                    for prop in properties {
                        let ObjectPropertyOrSpread::Property(obj_prop) = prop else {
                            unreachable!("validated pure object shape");
                        };
                        let new_val = emitted_subexprs[&obj_prop.place.identifier];
                        reactive |= new_val.reactive;
                        new_props.push(ObjectPropertyOrSpread::Property(ObjectProperty {
                            key: obj_prop.key,
                            property_type: obj_prop.property_type,
                            place: Place {
                                identifier: new_val.identifier,
                                effect: Effect::Capture,
                                reactive: new_val.reactive,
                                span: obj_prop.place.span.or(new_val.span),
                            },
                        }));
                    }
                    let new_id = env.next_identifier_id();
                    env.identifiers[new_id].type_ = orig_type;
                    env.identifiers[new_id].span = orig_span;
                    if is_root {
                        let name = format_ident!(env.allocator, "#t{}", new_id.index());
                        env.identifiers[new_id].name = Some(IdentifierName::Promoted(name));
                    }
                    let lvalue = Place {
                        identifier: new_id,
                        effect: Effect::Mutate,
                        reactive,
                        span: orig_span,
                    };
                    emitted_instrs.push(Instruction {
                        id: EvaluationOrder::UNSET,
                        lvalue,
                        value: InstructionValue::ObjectExpression {
                            properties: new_props,
                            span: *span,
                        },
                        span: orig_span,
                        effects: None,
                    });
                    Place { identifier: new_id, effect: Effect::Read, reactive, span: orig_span }
                }
                InstructionValue::ArrayExpression { elements, span } => {
                    let mut new_elems = ArenaVec::new_in(&env.allocator);
                    let mut reactive = false;
                    for elem in elements {
                        match elem {
                            ArrayElement::Place(p) => {
                                let new_val = emitted_subexprs[&p.identifier];
                                reactive |= new_val.reactive;
                                new_elems.push(ArrayElement::Place(Place {
                                    identifier: new_val.identifier,
                                    effect: Effect::Capture,
                                    reactive: new_val.reactive,
                                    span: p.span.or(new_val.span),
                                }));
                            }
                            ArrayElement::Hole => new_elems.push(ArrayElement::Hole),
                            ArrayElement::Spread(_) => unreachable!("validated pure array shape"),
                        }
                    }
                    let new_id = env.next_identifier_id();
                    env.identifiers[new_id].type_ = orig_type;
                    env.identifiers[new_id].span = orig_span;
                    if is_root {
                        let name = format_ident!(env.allocator, "#t{}", new_id.index());
                        env.identifiers[new_id].name = Some(IdentifierName::Promoted(name));
                    }
                    let lvalue = Place {
                        identifier: new_id,
                        effect: Effect::Mutate,
                        reactive,
                        span: orig_span,
                    };
                    emitted_instrs.push(Instruction {
                        id: EvaluationOrder::UNSET,
                        lvalue,
                        value: InstructionValue::ArrayExpression {
                            elements: new_elems,
                            span: *span,
                        },
                        span: orig_span,
                        effects: None,
                    });
                    Place { identifier: new_id, effect: Effect::Read, reactive, span: orig_span }
                }
                _ => unreachable!("validated hoistable operand"),
            };
            emitted_subexprs.insert(id, place);
        }
    }

    emitted_subexprs[&root_id]
}

fn rewrite_forwarded_places(
    func: &mut HirFunction<'_>,
    env: &mut Environment<'_>,
    forwarded: &FxHashMap<IdentifierId, Place>,
) {
    let mut worklist: Vec<FunctionId> = Vec::new();
    let rewrite_body = |target: &mut HirFunction<'_>, worklist: &mut Vec<FunctionId>| {
        for block in target.body.blocks.values() {
            for &iid in &block.instructions {
                let instr = &mut target.instructions[iid.index()];
                visitors::for_each_instruction_value_operand_mut(&mut instr.value, &mut |place| {
                    if let Some(&new_place) = forwarded.get(&place.identifier) {
                        place.identifier = new_place.identifier;
                        place.reactive = new_place.reactive;
                    }
                });
                match &instr.value {
                    InstructionValue::FunctionExpression { lowered_func, .. }
                    | InstructionValue::ObjectMethod { lowered_func, .. } => {
                        worklist.push(lowered_func.func);
                    }
                    _ => {}
                }
            }
        }
    };

    rewrite_body(func, &mut worklist);

    while let Some(nested_id) = worklist.pop() {
        let mut nested =
            replace(&mut env.functions[nested_id], placeholder_function(env.allocator));
        let mut updated_ctx = false;
        for ctx in &mut nested.context {
            if let Some(&new_place) = forwarded.get(&ctx.identifier) {
                ctx.identifier = new_place.identifier;
                ctx.reactive = new_place.reactive;
                updated_ctx = true;
            }
        }
        if updated_ctx {
            rewrite_body(&mut nested, &mut worklist);
        }
        env.functions[nested_id] = nested;
    }
}

fn is_pure_object_shape(properties: &[ObjectPropertyOrSpread]) -> bool {
    properties.iter().all(|prop| match prop {
        ObjectPropertyOrSpread::Property(obj_prop) => {
            obj_prop.property_type == ObjectPropertyType::Property
                && !matches!(obj_prop.key, ObjectPropertyKey::Computed { .. })
        }
        ObjectPropertyOrSpread::Spread(_) => false,
    })
}

fn is_pure_array_shape(elements: &[ArrayElement]) -> bool {
    elements.iter().all(|elem| !matches!(elem, ArrayElement::Spread(_)))
}

fn is_macro_tag_name(name: &str, env: &Environment<'_>) -> bool {
    if name == "fbt" || name == "fbs" || name.starts_with("fbt:") || name.starts_with("fbs:") {
        return true;
    }
    env.config.custom_macros.as_ref().is_some_and(|macros| macros.iter().any(|m| m == name))
}

fn is_macro_jsx_tag(
    tag: &JsxTag<'_>,
    macro_tag_ids: &FxHashSet<IdentifierId>,
    env: &Environment<'_>,
) -> bool {
    match tag {
        JsxTag::Builtin(tag) => is_macro_tag_name(tag.name.as_str(), env),
        JsxTag::Place(place) => macro_tag_ids.contains(&place.identifier),
    }
}

fn collect_used_ids(
    func: &HirFunction<'_>,
    env: &Environment<'_>,
    removed_iids: &FxHashSet<InstructionId>,
) -> FxHashSet<IdentifierId> {
    let mut used: FxHashSet<IdentifierId> = FxHashSet::default();
    for block in func.body.blocks.values() {
        for phi in &block.phis {
            for (_, op) in &phi.operands {
                used.insert(op.identifier);
            }
        }
        for &iid in &block.instructions {
            if removed_iids.contains(&iid) {
                continue;
            }
            let instr = &func.instructions[iid.index()];
            for op_id in visitors::each_instruction_value_operand_ids(&instr.value, env) {
                used.insert(op_id);
            }
        }
        for op_id in visitors::each_terminal_operand_ids(&block.terminal) {
            used.insert(op_id);
        }
    }
    used
}

fn collect_owned_function_identifiers(
    func: &HirFunction<'_>,
    env: &Environment<'_>,
) -> FxHashSet<IdentifierId> {
    let context_ids: FxHashSet<IdentifierId> =
        func.context.iter().map(|ctx| ctx.identifier).collect();
    let mut ids: FxHashSet<IdentifierId> = FxHashSet::default();
    if let Some(self_binding) = &func.self_binding {
        ids.insert(self_binding.identifier);
    }
    for param in &func.params {
        let place = match param {
            ParamPattern::Place(p) => p,
            ParamPattern::Spread(s) => &s.place,
        };
        ids.insert(place.identifier);
    }
    ids.insert(func.returns.identifier);
    for block in func.body.blocks.values() {
        for phi in &block.phis {
            ids.insert(phi.place.identifier);
            for (_, op) in &phi.operands {
                ids.insert(op.identifier);
            }
        }
        for &iid in &block.instructions {
            let instr = &func.instructions[iid.index()];
            for lv_id in visitors::each_instruction_lvalue_ids(instr) {
                ids.insert(lv_id);
            }
            for op_id in visitors::each_instruction_value_operand_ids(&instr.value, env) {
                ids.insert(op_id);
            }
        }
        for op_id in visitors::each_terminal_operand_ids(&block.terminal) {
            ids.insert(op_id);
        }
    }
    ids.retain(|id| !context_ids.contains(id));
    ids
}

fn collect_reassigned_and_context_writes(
    root_func: &HirFunction<'_>,
    env: &Environment<'_>,
    store_context_counts: &mut FxHashMap<DeclarationId, usize>,
    reassigned: &mut FxHashSet<DeclarationId>,
) {
    let mut worklist: Vec<FunctionId> = Vec::new();
    let mut scan = |func: &HirFunction<'_>, worklist: &mut Vec<FunctionId>| {
        for block in func.body.blocks.values() {
            for &iid in &block.instructions {
                let instr = &func.instructions[iid.index()];
                match &instr.value {
                    InstructionValue::StoreLocal { lvalue, .. } => {
                        if lvalue.kind == InstructionKind::Reassign {
                            reassigned
                                .insert(env.identifiers[lvalue.place.identifier].declaration_id);
                        }
                    }
                    InstructionValue::StoreContext { lvalue, .. } => {
                        let decl_id = env.identifiers[lvalue.place.identifier].declaration_id;
                        *store_context_counts.entry(decl_id).or_default() += 1;
                        if lvalue.kind == InstructionKind::Reassign {
                            reassigned.insert(decl_id);
                        }
                    }
                    InstructionValue::Destructure { lvalue, .. } => {
                        if lvalue.kind == InstructionKind::Reassign {
                            for place in visitors::each_pattern_operand(&lvalue.pattern) {
                                reassigned.insert(env.identifiers[place.identifier].declaration_id);
                            }
                        }
                    }
                    InstructionValue::PostfixUpdateLocal { lvalue, .. }
                    | InstructionValue::PrefixUpdateLocal { lvalue, .. }
                    | InstructionValue::PostfixUpdateContext { lvalue, .. }
                    | InstructionValue::PrefixUpdateContext { lvalue, .. } => {
                        reassigned.insert(env.identifiers[lvalue.identifier].declaration_id);
                    }
                    InstructionValue::FunctionExpression { lowered_func, .. }
                    | InstructionValue::ObjectMethod { lowered_func, .. } => {
                        worklist.push(lowered_func.func);
                    }
                    _ => {}
                }
            }
        }
    };

    scan(root_func, &mut worklist);
    while let Some(fn_id) = worklist.pop() {
        scan(&env.functions[fn_id], &mut worklist);
    }
}

/// Compact forward dominator tree computed via Cooper/Harvey/Kennedy.
struct ForwardDominators {
    entry: BlockId,
    idom: FxHashMap<BlockId, BlockId>,
}

impl ForwardDominators {
    fn compute(func: &HirFunction<'_>) -> Self {
        let entry = func.body.entry;

        // Iterative postorder DFS from entry to compute reverse postorder (RPO).
        let mut visited: FxHashSet<BlockId> = FxHashSet::default();
        let mut postorder: Vec<BlockId> = Vec::new();
        let mut stack: Vec<(BlockId, bool)> = vec![(entry, false)];
        while let Some((bid, expanded)) = stack.pop() {
            if expanded {
                postorder.push(bid);
                continue;
            }
            if !visited.insert(bid) {
                continue;
            }
            stack.push((bid, true));
            if let Some(block) = func.body.blocks.get(&bid) {
                let succs = visitors::each_terminal_successor(&block.terminal);
                for succ in succs.into_iter().rev() {
                    if !visited.contains(&succ) {
                        stack.push((succ, false));
                    }
                }
            }
        }

        let mut rpo = postorder;
        rpo.reverse();
        let mut rpo_index: FxHashMap<BlockId, usize> =
            FxHashMap::with_capacity_and_hasher(rpo.len(), Default::default());
        for (idx, &bid) in rpo.iter().enumerate() {
            rpo_index.insert(bid, idx);
        }

        let mut preds: FxHashMap<BlockId, Vec<BlockId>> = FxHashMap::default();
        for &bid in &rpo {
            if let Some(block) = func.body.blocks.get(&bid) {
                for succ in visitors::each_terminal_successor(&block.terminal) {
                    if rpo_index.contains_key(&succ) {
                        preds.entry(succ).or_default().push(bid);
                    }
                }
            }
        }

        let mut idom: FxHashMap<BlockId, BlockId> =
            FxHashMap::with_capacity_and_hasher(rpo.len(), Default::default());
        idom.insert(entry, entry);

        let intersect = |mut a: BlockId, mut b: BlockId, idom: &FxHashMap<BlockId, BlockId>| {
            while a != b {
                while rpo_index[&a] > rpo_index[&b] {
                    a = idom[&a];
                }
                while rpo_index[&b] > rpo_index[&a] {
                    b = idom[&b];
                }
            }
            a
        };

        let mut changed = true;
        while changed {
            changed = false;
            for &bid in &rpo {
                if bid == entry {
                    continue;
                }
                let Some(block_preds) = preds.get(&bid) else {
                    continue;
                };
                let mut new_idom: Option<BlockId> = None;
                for &pred in block_preds {
                    if idom.contains_key(&pred) {
                        new_idom = Some(match new_idom {
                            None => pred,
                            Some(cur) => intersect(pred, cur, &idom),
                        });
                    }
                }
                if let Some(new_idom) = new_idom
                    && idom.get(&bid) != Some(&new_idom)
                {
                    idom.insert(bid, new_idom);
                    changed = true;
                }
            }
        }

        Self { entry, idom }
    }

    fn is_reachable(&self, block: BlockId) -> bool {
        self.idom.contains_key(&block)
    }

    fn dominates(&self, dom_block: BlockId, target: BlockId) -> bool {
        if !self.idom.contains_key(&target) {
            return false;
        }
        if dom_block == target || dom_block == self.entry {
            return true;
        }
        let mut cur = target;
        while cur != self.entry {
            let Some(&parent) = self.idom.get(&cur) else {
                return false;
            };
            if parent == dom_block {
                return true;
            }
            if parent == cur {
                break;
            }
            cur = parent;
        }
        false
    }
}
