// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

//! Dominator and post-dominator tree computation.
//!
//! Port of Dominator.ts and ComputeUnconditionalBlocks.ts.
//! Uses the Cooper/Harvey/Kennedy algorithm from
//! https://www.cs.rice.edu/~keith/Embed/dom.pdf

use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;

use oxc_diagnostics::OxcDiagnostic;

use crate::diagnostics;
use crate::react_compiler_hir::visitors::{TerminalBlockList, each_terminal_successor};
use crate::react_compiler_hir::{BasicBlock, BlockId, HirFunction, Terminal};

// =============================================================================
// Forward dominator Euler tour (O(1) dominance queries)
// =============================================================================

/// Euler-tour interval `(tree_id, tin, tout)` in a function's forward dominator tree.
/// `tin == 0` indicates an unreachable or uncomputed block.
#[derive(Debug, Clone, Copy, Default)]
pub struct DominatorEulerEntry {
    pub tree_id: u32,
    pub tin: u32,
    pub tout: u32,
}

impl DominatorEulerEntry {
    #[inline]
    pub fn is_valid(self) -> bool {
        self.tin != 0
    }
}

/// Reusable scratch buffers for [`compute_forward_dominator_euler_into`].
/// Sized strictly to each function's local block count (`func.body.blocks.len()`),
/// never `env.next_block_id_counter`, so nested closures stay O(|B_inner|).
#[derive(Default)]
pub struct ForwardDominatorScratch {
    visited: Vec<bool>,
    dfs_stack: Vec<(u32, TerminalBlockList, usize)>,
    rpo: Vec<u32>,
    local_to_rpo: Vec<u32>,
    rpo_preds: Vec<SmallVec<[u32; 2]>>,
    idom: Vec<u32>,
    first_child: Vec<u32>,
    next_sibling: Vec<u32>,
    euler_stack: Vec<(u32, u32)>,
}

/// Compute Cooper/Harvey/Kennedy forward immediate dominators and an iterative
/// Euler tour `(tree_id, tin, tout)` for `func`, writing one [`DominatorEulerEntry`]
/// per block in `func.body.blocks` order into `out`.
///
/// Only populates valid (`tin != 0`) entries when every block in `func.body.blocks`
/// is reachable from `func.body.entry`, ensuring no unreachable predecessor edge
/// can bypass a dominator. Returns `true` when populated.
pub fn compute_forward_dominator_euler_into(
    func: &HirFunction,
    tree_id: u32,
    scratch: &mut ForwardDominatorScratch,
    out: &mut [DominatorEulerEntry],
) -> bool {
    let num_blocks = func.body.blocks.len();
    debug_assert_eq!(out.len(), num_blocks);
    if num_blocks == 0 {
        return false;
    }

    let Some(entry_local) = func.body.blocks.get_index_of(&func.body.entry) else {
        return false;
    };

    // Single-block fast path (covers ~73% of corpus functions and most closures).
    if num_blocks == 1 {
        out[0] = DominatorEulerEntry { tree_id, tin: 1, tout: 1 };
        return true;
    }

    let blocks: SmallVec<[&BasicBlock<'_>; 16]> = func.body.blocks.values().collect();

    // Iterative DFS postorder from `entry_local` -> reverse for true RPO.
    scratch.visited.clear();
    scratch.visited.resize(num_blocks, false);
    scratch.dfs_stack.clear();
    scratch.rpo.clear();

    scratch.visited[entry_local] = true;
    let entry_succs = each_terminal_successor(&blocks[entry_local].terminal);
    scratch.dfs_stack.push((entry_local as u32, entry_succs, 0));

    while let Some((local_u, succs, next_i)) = scratch.dfs_stack.last_mut() {
        if *next_i < succs.len() {
            let succ_bid = succs[*next_i];
            *next_i += 1;
            if let Some(succ_local) = func.body.blocks.get_index_of(&succ_bid)
                && !scratch.visited[succ_local]
            {
                scratch.visited[succ_local] = true;
                let child_succs = each_terminal_successor(&blocks[succ_local].terminal);
                scratch.dfs_stack.push((succ_local as u32, child_succs, 0));
            }
        } else {
            let finished = *local_u;
            scratch.dfs_stack.pop();
            scratch.rpo.push(finished);
        }
    }

    scratch.rpo.reverse();
    let rpo_len = scratch.rpo.len();
    if rpo_len != num_blocks {
        return false;
    }

    scratch.local_to_rpo.clear();
    scratch.local_to_rpo.resize(num_blocks, u32::MAX);
    for (rpo_i, &local_u) in scratch.rpo.iter().enumerate() {
        scratch.local_to_rpo[local_u as usize] = rpo_i as u32;
    }

    // Build RPO-indexed forward predecessor lists. Iterating `rpo_u` in ascending
    // order guarantees any duplicate edge from the same `rpo_u` is at `preds.last()`.
    scratch.rpo_preds.clear();
    scratch.rpo_preds.resize_with(rpo_len, SmallVec::new);
    for (rpo_u, &local_u) in scratch.rpo.iter().enumerate() {
        let rpo_u32 = rpo_u as u32;
        for succ_bid in each_terminal_successor(&blocks[local_u as usize].terminal) {
            if let Some(succ_local) = func.body.blocks.get_index_of(&succ_bid) {
                let rpo_v = scratch.local_to_rpo[succ_local] as usize;
                let preds = &mut scratch.rpo_preds[rpo_v];
                if preds.last() != Some(&rpo_u32) {
                    preds.push(rpo_u32);
                }
            }
        }
    }

    // Cooper/Harvey/Kennedy immediate dominator fixpoint on dense RPO indices.
    scratch.idom.clear();
    scratch.idom.resize(rpo_len, u32::MAX);
    scratch.idom[0] = 0;

    let mut changed = true;
    while changed {
        changed = false;
        for i in 1..rpo_len {
            let preds = &scratch.rpo_preds[i];
            let mut new_idom = u32::MAX;
            for &p in preds {
                if scratch.idom[p as usize] != u32::MAX {
                    new_idom = if new_idom == u32::MAX {
                        p
                    } else {
                        intersect_rpo(p, new_idom, &scratch.idom)
                    };
                }
            }
            if new_idom != u32::MAX && scratch.idom[i] != new_idom {
                scratch.idom[i] = new_idom;
                changed = true;
            }
        }
    }

    // Build flat child-sibling links for the dominator tree and run iterative Euler tour.
    scratch.first_child.clear();
    scratch.first_child.resize(rpo_len, u32::MAX);
    scratch.next_sibling.clear();
    scratch.next_sibling.resize(rpo_len, u32::MAX);
    for i in (1..rpo_len).rev() {
        let parent = scratch.idom[i] as usize;
        scratch.next_sibling[i] = scratch.first_child[parent];
        scratch.first_child[parent] = i as u32;
    }

    scratch.euler_stack.clear();
    let mut timer = 1u32;
    let root_local = scratch.rpo[0] as usize;
    out[root_local] = DominatorEulerEntry { tree_id, tin: timer, tout: 0 };
    scratch.euler_stack.push((0, scratch.first_child[0]));

    while let Some(&mut (rpo_u, ref mut next_child)) = scratch.euler_stack.last_mut() {
        if *next_child != u32::MAX {
            let child = *next_child;
            *next_child = scratch.next_sibling[child as usize];
            timer += 1;
            let child_local = scratch.rpo[child as usize] as usize;
            out[child_local] = DominatorEulerEntry { tree_id, tin: timer, tout: 0 };
            scratch.euler_stack.push((child, scratch.first_child[child as usize]));
        } else {
            let u_local = scratch.rpo[rpo_u as usize] as usize;
            out[u_local].tout = timer;
            scratch.euler_stack.pop();
        }
    }

    true
}

#[inline]
fn intersect_rpo(mut a: u32, mut b: u32, idom: &[u32]) -> u32 {
    while a != b {
        while a > b {
            a = idom[a as usize];
        }
        while b > a {
            b = idom[b as usize];
        }
    }
    a
}

// =============================================================================
// Public post-dominator types
// =============================================================================

enum PostDomStorage {
    Single { block: BlockId, dom: Option<BlockId> },
    Dense { base: usize, nodes: Vec<Option<BlockId>> },
    Sparse(FxHashMap<BlockId, BlockId>),
}

/// Stores the immediate post-dominator for each block.
pub struct PostDominator {
    /// The exit node (synthetic node representing function exit).
    pub exit: BlockId,
    /// Immediate post-dominator per block, stored compactly for this function.
    storage: PostDomStorage,
}

enum FrontierStorage {
    Empty,
    Dense { base: usize, slots: Vec<SmallVec<[BlockId; 2]>> },
    Sparse(FxHashMap<BlockId, SmallVec<[BlockId; 2]>>),
}

/// Stores the post-dominator frontier for each block.
pub struct PostDominatorFrontiers {
    storage: FrontierStorage,
}

impl PostDominatorFrontiers {
    /// Iterates over the blocks in `id`'s post-dominator frontier.
    pub fn iter(&self, id: BlockId) -> impl Iterator<Item = BlockId> + '_ {
        let slice: &[BlockId] = match &self.storage {
            FrontierStorage::Empty => &[],
            FrontierStorage::Dense { base, slots } => id
                .index()
                .checked_sub(*base)
                .and_then(|i| slots.get(i))
                .map_or(&[], SmallVec::as_slice),
            FrontierStorage::Sparse(map) => map.get(&id).map_or(&[], SmallVec::as_slice),
        };
        slice.iter().copied()
    }

    /// Adds every block in `other`'s frontiers to the frontiers of `self`.
    pub fn extend(&mut self, other: Self) {
        if matches!(other.storage, FrontierStorage::Empty) {
            return;
        }
        if matches!(self.storage, FrontierStorage::Empty) {
            self.storage = other.storage;
            return;
        }
        match (&mut self.storage, other.storage) {
            (
                FrontierStorage::Dense { base: dst_base, slots: dst_slots },
                FrontierStorage::Dense { base: src_base, slots: src_slots },
            ) if *dst_base == src_base && dst_slots.len() == src_slots.len() => {
                for (dst, src) in dst_slots.iter_mut().zip(src_slots) {
                    for bid in src {
                        if !dst.contains(&bid) {
                            dst.push(bid);
                        }
                    }
                }
            }
            (_, other_storage) => {
                let mut map = match std::mem::replace(&mut self.storage, FrontierStorage::Empty) {
                    FrontierStorage::Empty => FxHashMap::default(),
                    FrontierStorage::Sparse(m) => m,
                    FrontierStorage::Dense { base, slots } => {
                        let mut m = FxHashMap::default();
                        for (i, slot) in slots.into_iter().enumerate() {
                            if !slot.is_empty() {
                                m.insert(BlockId::from_usize(base + i), slot);
                            }
                        }
                        m
                    }
                };
                match other_storage {
                    FrontierStorage::Empty => {}
                    FrontierStorage::Sparse(other_map) => {
                        for (id, src) in other_map {
                            let dst = map.entry(id).or_default();
                            for bid in src {
                                if !dst.contains(&bid) {
                                    dst.push(bid);
                                }
                            }
                        }
                    }
                    FrontierStorage::Dense { base, slots } => {
                        for (i, src) in slots.into_iter().enumerate() {
                            if !src.is_empty() {
                                let dst = map.entry(BlockId::from_usize(base + i)).or_default();
                                for bid in src {
                                    if !dst.contains(&bid) {
                                        dst.push(bid);
                                    }
                                }
                            }
                        }
                    }
                }
                self.storage = FrontierStorage::Sparse(map);
            }
        }
    }
}

impl PostDominator {
    /// Returns the immediate post-dominator of the given block, or None if
    /// the block post-dominates itself (i.e., it is the exit node).
    pub fn get(&self, id: BlockId) -> Option<BlockId> {
        if id == self.exit {
            return None;
        }
        let dominator = match &self.storage {
            PostDomStorage::Single { block, dom } if *block == id => *dom,
            PostDomStorage::Single { .. } => None,
            PostDomStorage::Dense { base, nodes } => {
                id.index().checked_sub(*base).and_then(|i| nodes.get(i).copied().flatten())
            }
            PostDomStorage::Sparse(map) => map.get(&id).copied(),
        }
        .expect("Unknown node in post-dominator tree");
        if dominator == id { None } else { Some(dominator) }
    }

    /// Iterates over `id` and its ancestors in the post-dominator tree.
    fn ancestors(&self, id: BlockId) -> impl Iterator<Item = BlockId> + '_ {
        std::iter::successors(Some(id), |&id| self.get(id))
    }
}

// =============================================================================
// Post-dominator tree computation
// =============================================================================

/// Compute the post-dominator tree for a function.
///
/// If `include_throws_as_exit_node` is true, throw terminals are treated as
/// exit nodes (like return). Otherwise, only return terminals feed into exit.
pub fn compute_post_dominator_tree(
    func: &HirFunction,
    next_block_id_counter: u32,
    include_throws_as_exit_node: bool,
) -> Result<PostDominator, OxcDiagnostic> {
    post_dominator_tree(func, next_block_id_counter, include_throws_as_exit_node, true)
}

/// Compute the post-dominator tree, optionally ignoring `MaybeThrow` handler edges.
fn post_dominator_tree(
    func: &HirFunction,
    next_block_id_counter: u32,
    include_throws_as_exit_node: bool,
    include_exception_edges: bool,
) -> Result<PostDominator, OxcDiagnostic> {
    let exit_id = BlockId::from_usize(next_block_id_counter as usize);
    let num_blocks = func.body.blocks.len();

    if num_blocks == 1 {
        let (&block_id, block) = func.body.blocks.iter().next().unwrap();
        let is_return = matches!(&block.terminal, Terminal::Return { .. });
        let is_throw = matches!(&block.terminal, Terminal::Throw { .. });
        let dom = if is_return || (is_throw && include_throws_as_exit_node) {
            Some(exit_id)
        } else if !include_throws_as_exit_node {
            Some(block_id)
        } else {
            None
        };
        return Ok(PostDominator {
            exit: exit_id,
            storage: PostDomStorage::Single { block: block_id, dom },
        });
    }

    let blocks: SmallVec<[&BasicBlock<'_>; 16]> = func.body.blocks.values().collect();
    let local_exit = num_blocks;
    let total_nodes = num_blocks + 1;

    let mut rev_preds: Vec<SmallVec<[u32; 2]>> = vec![SmallVec::new(); total_nodes];
    let mut rev_succs: Vec<SmallVec<[u32; 2]>> = vec![SmallVec::new(); total_nodes];

    for (local_u, block) in blocks.iter().enumerate() {
        let successors = terminal_successors(&block.terminal, include_exception_edges);
        let preds_u = &mut rev_preds[local_u];
        for succ_bid in successors {
            if let Some(local_s) = func.body.blocks.get_index_of(&succ_bid) {
                let s32 = local_s as u32;
                if !preds_u.contains(&s32) {
                    preds_u.push(s32);
                }
            }
        }

        let succs_u = &mut rev_succs[local_u];
        for &pred_bid in &block.preds {
            if !include_exception_edges
                && matches!(
                    func.body.blocks.get(&pred_bid).map(|pred| &pred.terminal),
                    Some(Terminal::MaybeThrow { continuation, .. }) if *continuation != block.id
                )
            {
                continue;
            }
            if let Some(local_p) = func.body.blocks.get_index_of(&pred_bid) {
                succs_u.push(local_p as u32);
            }
        }

        let is_return = matches!(&block.terminal, Terminal::Return { .. });
        let is_throw = matches!(&block.terminal, Terminal::Throw { .. });
        if is_return || (is_throw && include_throws_as_exit_node) {
            rev_preds[local_u].push(local_exit as u32);
            rev_succs[local_exit].push(local_u as u32);
        }
    }

    // Iterative DFS postorder from `local_exit` to compute reverse-graph RPO.
    let mut visited = vec![false; total_nodes];
    let mut postorder = Vec::with_capacity(total_nodes);
    let mut dfs_stack: Vec<(u32, usize)> = Vec::with_capacity(total_nodes);

    visited[local_exit] = true;
    dfs_stack.push((local_exit as u32, 0));
    while let Some(&mut (u, ref mut next_i)) = dfs_stack.last_mut() {
        let succs = &rev_succs[u as usize];
        if *next_i < succs.len() {
            let v = succs[*next_i];
            *next_i += 1;
            if !visited[v as usize] {
                visited[v as usize] = true;
                dfs_stack.push((v, 0));
            }
        } else {
            postorder.push(u);
            dfs_stack.pop();
        }
    }

    postorder.reverse();
    let rpo = postorder;
    let rpo_len = rpo.len();

    let mut local_to_rpo = vec![u32::MAX; total_nodes];
    for (rpo_i, &local_u) in rpo.iter().enumerate() {
        local_to_rpo[local_u as usize] = rpo_i as u32;
    }

    let mut idom = vec![u32::MAX; rpo_len];
    idom[0] = 0;

    let mut changed = true;
    while changed {
        changed = false;
        for i in 1..rpo_len {
            let local_u = rpo[i] as usize;
            let mut new_idom = u32::MAX;
            for &local_p in &rev_preds[local_u] {
                let rpo_p = local_to_rpo[local_p as usize];
                if rpo_p != u32::MAX && idom[rpo_p as usize] != u32::MAX {
                    new_idom = if new_idom == u32::MAX {
                        rpo_p
                    } else {
                        intersect_rpo(rpo_p, new_idom, &idom)
                    };
                }
            }
            if new_idom == u32::MAX {
                return Err(diagnostics::unvisited_dominator_predecessor(blocks[local_u].id));
            }
            if idom[i] != new_idom {
                idom[i] = new_idom;
                changed = true;
            }
        }
    }

    let (min_id, max_id) = block_id_bounds(&blocks);
    let span = max_id.saturating_sub(min_id) + 1;

    let storage = if num_blocks > 0 && span <= num_blocks.saturating_mul(4) {
        let mut nodes = vec![None; span];
        for rpo_i in 1..rpo_len {
            let local_u = rpo[rpo_i] as usize;
            let dom_local = rpo[idom[rpo_i] as usize] as usize;
            let dom_bid = if dom_local == local_exit { exit_id } else { blocks[dom_local].id };
            nodes[blocks[local_u].id.index() - min_id] = Some(dom_bid);
        }
        if !include_throws_as_exit_node {
            for b in &blocks {
                nodes[b.id.index() - min_id].get_or_insert(b.id);
            }
        }
        PostDomStorage::Dense { base: min_id, nodes }
    } else {
        let mut map = FxHashMap::with_capacity_and_hasher(num_blocks, Default::default());
        for rpo_i in 1..rpo_len {
            let local_u = rpo[rpo_i] as usize;
            let dom_local = rpo[idom[rpo_i] as usize] as usize;
            let dom_bid = if dom_local == local_exit { exit_id } else { blocks[dom_local].id };
            map.insert(blocks[local_u].id, dom_bid);
        }
        if !include_throws_as_exit_node {
            for b in &blocks {
                map.entry(b.id).or_insert(b.id);
            }
        }
        PostDomStorage::Sparse(map)
    };

    Ok(PostDominator { exit: exit_id, storage })
}

#[inline]
fn block_id_bounds(blocks: &[&BasicBlock<'_>]) -> (usize, usize) {
    let mut min_id = usize::MAX;
    let mut max_id = 0usize;
    for b in blocks {
        let idx = b.id.index();
        if idx < min_id {
            min_id = idx;
        }
        if idx > max_id {
            max_id = idx;
        }
    }
    if min_id == usize::MAX { (0, 0) } else { (min_id, max_id) }
}

/// Returns the successors of `terminal`, without a `MaybeThrow`'s edge to its exception
/// handler unless `include_exception_edges` is set.
fn terminal_successors(terminal: &Terminal, include_exception_edges: bool) -> TerminalBlockList {
    match terminal {
        Terminal::MaybeThrow { continuation, .. } if !include_exception_edges => {
            TerminalBlockList::from_slice(&[*continuation])
        }
        _ => each_terminal_successor(terminal),
    }
}

// =============================================================================
// Post-dominator frontier
// =============================================================================

/// Computes the post-dominator frontiers of all blocks using the Cytron algorithm.
///
/// The frontier of a block contains the earliest blocks from which execution branches
/// such that it may or may not reach that block. Walking each CFG edge up the immediate
/// post-dominator chain avoids separately reverse-walking the whole CFG for every block.
pub fn compute_post_dominator_frontiers(
    func: &HirFunction,
    next_block_id_counter: u32,
    include_throws_as_exit_node: bool,
) -> Result<PostDominatorFrontiers, OxcDiagnostic> {
    post_dominator_frontiers(func, next_block_id_counter, include_throws_as_exit_node, true)
}

/// Like [`compute_post_dominator_frontiers`], but over normal control flow only: the edge
/// from each `MaybeThrow` terminal to its exception handler is ignored.
///
/// Inside `try`, the handler edge of a `MaybeThrow` lets execution bypass everything after
/// it, so with that edge the frontiers stop at the nearest `MaybeThrow` and never reach a
/// branch terminal that runs before it. Without it, a block's frontiers name the branches
/// that pick which path reaches it, as they would outside `try`.
pub fn compute_normal_flow_post_dominator_frontiers(
    func: &HirFunction,
    next_block_id_counter: u32,
    include_throws_as_exit_node: bool,
) -> Result<PostDominatorFrontiers, OxcDiagnostic> {
    post_dominator_frontiers(func, next_block_id_counter, include_throws_as_exit_node, false)
}

fn post_dominator_frontiers(
    func: &HirFunction,
    next_block_id_counter: u32,
    include_throws_as_exit_node: bool,
    include_exception_edges: bool,
) -> Result<PostDominatorFrontiers, OxcDiagnostic> {
    let num_blocks = func.body.blocks.len();
    if num_blocks == 0 {
        return Ok(PostDominatorFrontiers { storage: FrontierStorage::Empty });
    }
    if num_blocks == 1 {
        let (_, block) = func.body.blocks.iter().next().unwrap();
        if terminal_successors(&block.terminal, include_exception_edges).is_empty() {
            return Ok(PostDominatorFrontiers { storage: FrontierStorage::Empty });
        }
    }

    let post_dominators = post_dominator_tree(
        func,
        next_block_id_counter,
        include_throws_as_exit_node,
        include_exception_edges,
    )?;

    let mut storage = match &post_dominators.storage {
        PostDomStorage::Dense { base, nodes } => {
            FrontierStorage::Dense { base: *base, slots: vec![SmallVec::new(); nodes.len()] }
        }
        PostDomStorage::Single { block, .. } => {
            FrontierStorage::Dense { base: block.index(), slots: vec![SmallVec::new()] }
        }
        PostDomStorage::Sparse(_) => FrontierStorage::Sparse(FxHashMap::default()),
    };

    // Apply Cytron's dominance-frontier algorithm to the reverse CFG. An original
    // edge `block_id -> successor` is `successor -> block_id` in the reverse CFG,
    // whose dominator tree is the post-dominator tree computed above.
    for (&block_id, block) in &func.body.blocks {
        let stop = post_dominators.get(block_id);
        for successor in terminal_successors(&block.terminal, include_exception_edges) {
            for runner in
                post_dominators.ancestors(successor).take_while(|&runner| Some(runner) != stop)
            {
                if runner == post_dominators.exit {
                    continue;
                }
                // Because the outer loop visits each unique `block_id` once, any duplicate
                // insertion of `block_id` into `runner`'s frontier is at `slot.last()`.
                match &mut storage {
                    FrontierStorage::Dense { base, slots } => {
                        let slot = &mut slots[runner.index() - *base];
                        if slot.last() != Some(&block_id) {
                            slot.push(block_id);
                        }
                    }
                    FrontierStorage::Sparse(map) => {
                        let slot = map.entry(runner).or_default();
                        if slot.last() != Some(&block_id) {
                            slot.push(block_id);
                        }
                    }
                    FrontierStorage::Empty => unreachable!(),
                }
            }
        }
    }

    Ok(PostDominatorFrontiers { storage })
}

// =============================================================================
// Unconditional blocks
// =============================================================================

/// Compute the set of blocks that are unconditionally executed from the entry.
///
/// Port of ComputeUnconditionalBlocks.ts. Walks the immediate post-dominator
/// chain starting from the function entry. A block is unconditional if it lies
/// on this chain (meaning every path through the function must pass through it).
pub fn compute_unconditional_blocks(
    func: &HirFunction,
    next_block_id_counter: u32,
) -> Result<FxHashSet<BlockId>, OxcDiagnostic> {
    if func.body.blocks.len() == 1 && func.body.blocks.contains_key(&func.body.entry) {
        let mut unconditional = FxHashSet::default();
        unconditional.insert(func.body.entry);
        return Ok(unconditional);
    }

    let mut unconditional = FxHashSet::default();
    let dominators = compute_post_dominator_tree(func, next_block_id_counter, false)?;
    let exit = dominators.exit;
    let mut current: Option<BlockId> = Some(func.body.entry);

    while let Some(block_id) = current {
        if block_id == exit {
            break;
        }
        assert!(
            !unconditional.contains(&block_id),
            "Internal error: non-terminating loop in ComputeUnconditionalBlocks"
        );
        unconditional.insert(block_id);
        current = dominators.get(block_id);
    }

    Ok(unconditional)
}
