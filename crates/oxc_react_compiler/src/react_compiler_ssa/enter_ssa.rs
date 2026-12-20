use std::mem::replace;

use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;

use oxc_allocator::{Allocator, ArenaVec};
use oxc_diagnostics::OxcDiagnostic;

use crate::diagnostics;
use crate::react_compiler_hir::dominator::{self, DominatorEulerEntry, ForwardDominatorScratch};
use crate::react_compiler_hir::environment::Environment;
use crate::react_compiler_hir::visitors;
use crate::react_compiler_hir::*;
use crate::react_compiler_utils::OrderedMap;
use crate::react_compiler_utils::ordered_map::ArenaOrderedMap;

// =============================================================================
// Definition pre-pass (identifies single-definition variables for O(1) SSA)
// =============================================================================

/// Counts SSA lvalue definitions per pre-SSA `IdentifierId` (saturating at 2),
/// matching every `define_place` site in `enter_ssa_impl` across `func` and all
/// nested functions.
fn count_definitions(func: &HirFunction<'_>, env: &Environment<'_>) -> Vec<u8> {
    let mut def_counts = vec![0u8; env.identifiers.len()];
    let mut worklist: SmallVec<[&HirFunction<'_>; 4]> = SmallVec::new();
    worklist.push(func);

    let bump = |id: IdentifierId, counts: &mut [u8]| {
        if let Some(slot) = counts.get_mut(id.index()) {
            *slot = (*slot).saturating_add(1).min(2);
        }
    };

    while let Some(f) = worklist.pop() {
        if let Some(self_binding) = f.self_binding {
            bump(self_binding.identifier, &mut def_counts);
        }
        for param in &f.params {
            let place = match param {
                ParamPattern::Place(p) => p,
                ParamPattern::Spread(s) => &s.place,
            };
            bump(place.identifier, &mut def_counts);
        }
        for block in f.body.blocks.values() {
            for &instr_id in &block.instructions {
                let instr = &f.instructions[instr_id.index()];
                match &instr.value {
                    InstructionValue::DeclareLocal { lvalue, .. }
                    | InstructionValue::StoreLocal { lvalue, .. } => {
                        bump(lvalue.place.identifier, &mut def_counts);
                    }
                    InstructionValue::Destructure { lvalue, .. } => {
                        for place in visitors::each_pattern_operand(&lvalue.pattern) {
                            bump(place.identifier, &mut def_counts);
                        }
                    }
                    InstructionValue::PostfixUpdateLocal { lvalue, .. }
                    | InstructionValue::PrefixUpdateLocal { lvalue, .. } => {
                        bump(lvalue.identifier, &mut def_counts);
                    }
                    InstructionValue::FunctionExpression { lowered_func, .. }
                    | InstructionValue::ObjectMethod { lowered_func, .. } => {
                        worklist.push(&env.functions[lowered_func.func]);
                    }
                    _ => {}
                }
                bump(instr.lvalue.identifier, &mut def_counts);
            }
        }
    }

    def_counts
}

// =============================================================================
// SSABuilder
// =============================================================================

struct IncompletePhi {
    old_place: Place,
    new_place: Place,
}

#[derive(Default)]
struct State {
    defs: FxHashMap<IdentifierId, IdentifierId>,
    incomplete_phis: SmallVec<[IncompletePhi; 2]>,
    visited: bool,
}

struct ActivePhi {
    block_idx: usize,
    old_id: IdentifierId,
    /// Lazily minted only if a cycle re-enters `(block_idx, old_id)` during
    /// predecessor resolution; stays `None` on acyclic joins, enabling
    /// zero-allocation trivial-phi elision.
    lazy_new_id: Option<IdentifierId>,
}

struct SSABuilder<'a> {
    /// Dense `BlockId -> local index` table allocated once per top-level `enter_ssa`.
    block_id_to_local: Vec<u32>,
    /// Per-block SSA state indexed by local block index `0..num_registered_blocks`.
    states: Vec<State>,
    /// Per-block predecessors stored inline (`SmallVec<[BlockId; 2]>`) to avoid cloning.
    block_preds: Vec<SmallVec<[BlockId; 2]>>,
    /// Remaining unsealed predecessor count per local block (`u32::MAX` = not yet tracked).
    unsealed_preds: Vec<u32>,
    /// Forward dominator Euler-tour interval per local block.
    euler: Vec<DominatorEulerEntry>,
    /// Parent enclosing block for each function's dominator tree (`tree_id -> parent block`).
    tree_parent: SmallVec<[Option<BlockId>; 4]>,
    /// Reusable per-function dominator scratch buffers (sized strictly to each function's blocks).
    dom_scratch: ForwardDominatorScratch,
    /// Current `(BlockId, local_idx)`.
    current: Option<(BlockId, usize)>,
    /// Pre-SSA lvalue definition count per `old_id` (`1` enables the O(1) dominance fast path).
    def_counts: Vec<u8>,
    /// Recorded `(def_block, new_id)` for reachable single-definition variables.
    single_def: Vec<Option<(BlockId, IdentifierId)>>,
    /// Reusable stack for iterative single-predecessor chain walks.
    walk_path: Vec<usize>,
    /// Active sealed-join phi resolutions for cycle detection and inline trivial-phi elision.
    active_phi_stack: SmallVec<[ActivePhi; 4]>,
    unknown: FxHashSet<IdentifierId>,
    pending_phis: FxHashMap<BlockId, SmallVec<[Phi<'a>; 2]>>,
    processed_functions: Vec<FunctionId>,
}

impl<'a> SSABuilder<'a> {
    fn new(func: &HirFunction<'a>, env: &Environment<'a>) -> Self {
        let def_counts = count_definitions(func, env);
        let pre_ssa_idents = def_counts.len();
        let initial_blocks = func.body.blocks.len();
        let mut builder = Self {
            block_id_to_local: vec![u32::MAX; env.next_block_id_counter as usize],
            states: Vec::with_capacity(initial_blocks),
            block_preds: Vec::with_capacity(initial_blocks),
            unsealed_preds: Vec::with_capacity(initial_blocks),
            euler: Vec::with_capacity(initial_blocks),
            tree_parent: SmallVec::new(),
            dom_scratch: ForwardDominatorScratch::default(),
            current: None,
            def_counts,
            single_def: vec![None; pre_ssa_idents],
            walk_path: Vec::new(),
            active_phi_stack: SmallVec::new(),
            unknown: FxHashSet::default(),
            pending_phis: FxHashMap::default(),
            processed_functions: Vec::new(),
        };
        builder.register_function(func, None);
        builder
    }

    fn register_function(&mut self, func: &HirFunction<'a>, enclosing_block: Option<BlockId>) {
        let tree_id = self.tree_parent.len() as u32;
        self.tree_parent.push(enclosing_block);

        let base_local = self.states.len();
        let num_blocks = func.body.blocks.len();
        self.states.reserve(num_blocks);
        self.block_preds.reserve(num_blocks);
        self.unsealed_preds.reserve(num_blocks);
        self.euler.reserve(num_blocks);

        for (&id, block) in &func.body.blocks {
            let local_idx = self.states.len();
            let raw_idx = id.index();
            if raw_idx >= self.block_id_to_local.len() {
                self.block_id_to_local.resize(raw_idx + 1, u32::MAX);
            }
            self.block_id_to_local[raw_idx] = local_idx as u32;
            self.states.push(State::default());
            self.block_preds.push(block.preds.iter().copied().collect());
            self.unsealed_preds.push(u32::MAX);
            self.euler.push(DominatorEulerEntry::default());
        }

        dominator::compute_forward_dominator_euler_into(
            func,
            tree_id,
            &mut self.dom_scratch,
            &mut self.euler[base_local..base_local + num_blocks],
        );
    }

    #[inline]
    fn local_block_idx(&self, block_id: BlockId) -> usize {
        self.block_id_to_local[block_id.index()] as usize
    }

    #[inline]
    fn try_local_block_idx(&self, block_id: BlockId) -> Option<usize> {
        let idx = *self.block_id_to_local.get(block_id.index())?;
        if idx == u32::MAX { None } else { Some(idx as usize) }
    }

    #[inline]
    fn clear_block_preds(&mut self, block_id: BlockId) {
        let idx = self.local_block_idx(block_id);
        self.block_preds[idx].clear();
    }

    #[inline]
    fn single_def_if_defined(&self, old_id: IdentifierId) -> Option<(BlockId, IdentifierId)> {
        self.single_def.get(old_id.index()).copied().flatten()
    }

    /// O(1) forward dominance check using Euler-tour intervals (walking enclosing
    /// function trees when `def_block` belongs to an outer function).
    #[inline]
    fn dominates(&self, def_block: BlockId, use_block: BlockId) -> bool {
        let Some(def_idx) = self.try_local_block_idx(def_block) else {
            return false;
        };
        let def = self.euler[def_idx];
        if !def.is_valid() {
            return false;
        }
        let mut cur_block = use_block;
        loop {
            let Some(u_idx) = self.try_local_block_idx(cur_block) else {
                return false;
            };
            let u = self.euler[u_idx];
            if !u.is_valid() {
                return false;
            }
            if def.tree_id == u.tree_id {
                return def.tin <= u.tin && u.tout <= def.tout;
            }
            if def.tree_id > u.tree_id {
                return false;
            }
            match self.tree_parent[u.tree_id as usize] {
                Some(parent_block) => cur_block = parent_block,
                None => return false,
            }
        }
    }

    fn make_id(old_id: IdentifierId, env: &mut Environment<'a>) -> IdentifierId {
        let new_id = env.next_identifier_id();
        let old = &env.identifiers[old_id];
        let declaration_id = old.declaration_id;
        let name = old.name;
        let span = old.span;
        let new_ident = &mut env.identifiers[new_id];
        new_ident.declaration_id = declaration_id;
        new_ident.name = name;
        new_ident.span = span;
        new_id
    }

    fn define_place(
        &mut self,
        old_place: &Place,
        env: &mut Environment<'a>,
    ) -> Result<Place, OxcDiagnostic> {
        let old_id = old_place.identifier;

        if !self.unknown.is_empty() && self.unknown.contains(&old_id) {
            let ident = &env.identifiers[old_id];
            let name = match &ident.name {
                Some(name) => format!("{}${}", name.value(), old_id.index()),
                None => format!("${}", old_id.index()),
            };
            return Err(diagnostics::undefined_ssa_identifier(&name, old_place.span));
        }

        let new_id = Self::make_id(old_id, env);
        let (cur_block_id, cur_idx) =
            self.current.expect("we need to be in a block to access state!");

        let old_idx = old_id.index();
        if old_idx < self.def_counts.len()
            && self.def_counts[old_idx] == 1
            && self.euler[cur_idx].is_valid()
        {
            self.single_def[old_idx] = Some((cur_block_id, new_id));
            // If an earlier read in this block installed an incomplete phi entry in `defs`,
            // overwrite it so subsequent reads in the same block observe `new_id`.
            if !self.states[cur_idx].defs.is_empty()
                && let Some(slot) = self.states[cur_idx].defs.get_mut(&old_id)
            {
                *slot = new_id;
            }
        } else {
            self.states[cur_idx].defs.insert(old_id, new_id);
        }

        Ok(Place {
            identifier: new_id,
            effect: old_place.effect,
            reactive: old_place.reactive,
            span: old_place.span,
        })
    }

    /// A function's context places capture a *binding*, not a value: the
    /// variable is only read when the function is later called, so a context
    /// place may reference a binding that is declared after the function
    /// expression itself (eg `const colgroup = useMemo(() => <colgroup>...)`,
    /// where the JSX tag name resolves to the variable being assigned). Unmark
    /// such identifiers so the later declaration doesn't error; if the function
    /// body actually *reads* the variable before it is defined, visiting the
    /// body re-marks it and the hoisting bailout in define_place still applies.
    #[inline]
    fn unmark_unknown(&mut self, id: IdentifierId) {
        if !self.unknown.is_empty() {
            self.unknown.remove(&id);
        }
    }

    #[inline]
    fn get_place(&mut self, old_place: &Place, env: &mut Environment<'a>) -> Place {
        let (current_id, current_idx) = self.current.expect("must be in a block");
        let new_id = self.get_id_at(old_place, current_id, current_idx, env);
        Place {
            identifier: new_id,
            effect: old_place.effect,
            reactive: old_place.reactive,
            span: old_place.span,
        }
    }

    fn get_id_at(
        &mut self,
        old_place: &Place,
        start_block_id: BlockId,
        start_idx: usize,
        env: &mut Environment<'a>,
    ) -> IdentifierId {
        let old_id = old_place.identifier;

        // Fast path 1: already defined/cached in this block's local map.
        if !self.states[start_idx].defs.is_empty()
            && let Some(&new_id) = self.states[start_idx].defs.get(&old_id)
        {
            if new_id == old_id {
                self.unknown.insert(old_id);
            }
            return new_id;
        }

        // Fast path 2: O(1) single-definition forward-dominance lookup.
        if let Some((def_block, new_id)) = self.single_def_if_defined(old_id)
            && self.dominates(def_block, start_block_id)
        {
            return new_id;
        }

        // Iterative walk along sealed single-predecessor chains.
        let path_start = self.walk_path.len();
        let mut cur_block_id = start_block_id;
        let mut cur_idx = start_idx;

        let resolved_id = loop {
            if !self.states[cur_idx].defs.is_empty()
                && let Some(&new_id) = self.states[cur_idx].defs.get(&old_id)
            {
                if new_id == old_id {
                    self.unknown.insert(old_id);
                }
                break new_id;
            }

            if let Some((def_block, new_id)) = self.single_def_if_defined(old_id)
                && self.dominates(def_block, cur_block_id)
            {
                break new_id;
            }

            let preds_len = self.block_preds[cur_idx].len();
            if preds_len == 0 {
                self.unknown.insert(old_id);
                break old_id;
            }

            let unsealed = self.unsealed_preds[cur_idx];
            if unsealed != u32::MAX && unsealed > 0 {
                let new_id = Self::make_id(old_id, env);
                let new_place = Place {
                    identifier: new_id,
                    effect: old_place.effect,
                    reactive: old_place.reactive,
                    span: old_place.span,
                };
                let state = &mut self.states[cur_idx];
                state.incomplete_phis.push(IncompletePhi { old_place: *old_place, new_place });
                state.defs.insert(old_id, new_id);
                break new_id;
            }

            if preds_len == 1 {
                let pred = self.block_preds[cur_idx][0];
                self.walk_path.push(cur_idx);
                if self.walk_path.len() - path_start > self.states.len() {
                    self.unknown.insert(old_id);
                    break old_id;
                }
                cur_block_id = pred;
                cur_idx = self.local_block_idx(pred);
                continue;
            }

            // Sealed join block (`preds_len > 1`, `unsealed == 0`).
            // If we re-entered an active phi resolution (cycle through a sealed loop header),
            // lazily mint its phi identifier and cache it so the cycle terminates cleanly.
            if let Some(active) = self
                .active_phi_stack
                .iter_mut()
                .rev()
                .find(|a| a.block_idx == cur_idx && a.old_id == old_id)
            {
                let states = &mut self.states;
                let new_id = *active.lazy_new_id.get_or_insert_with(|| {
                    let id = Self::make_id(old_id, env);
                    states[cur_idx].defs.insert(old_id, id);
                    id
                });
                break new_id;
            }

            self.active_phi_stack.push(ActivePhi { block_idx: cur_idx, old_id, lazy_new_id: None });

            let mut pred_ids: SmallVec<[(BlockId, IdentifierId); 4]> =
                SmallVec::with_capacity(preds_len);
            for p_i in 0..preds_len {
                let pred_block_id = self.block_preds[cur_idx][p_i];
                let pred_idx = self.local_block_idx(pred_block_id);
                let pred_id = self.get_id_at(old_place, pred_block_id, pred_idx, env);
                pred_ids.push((pred_block_id, pred_id));
            }

            let active = self.active_phi_stack.pop().unwrap();
            let first_id = pred_ids[0].1;
            if active.lazy_new_id.is_none() && pred_ids.iter().all(|&(_, id)| id == first_id) {
                // Trivial phi with no self-cycle reference: elide inline without creating a phi.
                self.states[cur_idx].defs.insert(old_id, first_id);
                break first_id;
            }

            let new_id = active.lazy_new_id.unwrap_or_else(|| Self::make_id(old_id, env));
            self.states[cur_idx].defs.insert(old_id, new_id);
            let new_place = Place {
                identifier: new_id,
                effect: old_place.effect,
                reactive: old_place.reactive,
                span: old_place.span,
            };
            self.push_phi(cur_block_id, old_place, &new_place, &pred_ids, env);
            break new_id;
        };

        for i in path_start..self.walk_path.len() {
            let idx = self.walk_path[i];
            self.states[idx].defs.insert(old_id, resolved_id);
        }
        self.walk_path.truncate(path_start);

        resolved_id
    }

    fn push_phi(
        &mut self,
        block_id: BlockId,
        old_place: &Place,
        new_place: &Place,
        pred_ids: &[(BlockId, IdentifierId)],
        env: &Environment<'a>,
    ) {
        let mut pred_defs: ArenaOrderedMap<'a, BlockId, Place> =
            ArenaOrderedMap::new_in(env.allocator);
        for &(pred_block_id, pred_id) in pred_ids {
            pred_defs.insert(
                pred_block_id,
                Place {
                    identifier: pred_id,
                    effect: old_place.effect,
                    reactive: old_place.reactive,
                    span: old_place.span,
                },
            );
        }
        self.pending_phis
            .entry(block_id)
            .or_default()
            .push(Phi { place: *new_place, operands: pred_defs });
    }

    fn add_phi(
        &mut self,
        block_idx: usize,
        block_id: BlockId,
        old_place: &Place,
        new_place: &Place,
        env: &mut Environment<'a>,
    ) {
        let preds_len = self.block_preds[block_idx].len();
        let mut pred_defs: ArenaOrderedMap<'a, BlockId, Place> =
            ArenaOrderedMap::new_in(env.allocator);
        for i in 0..preds_len {
            let pred_block_id = self.block_preds[block_idx][i];
            let pred_idx = self.local_block_idx(pred_block_id);
            let pred_id = self.get_id_at(old_place, pred_block_id, pred_idx, env);
            pred_defs.insert(
                pred_block_id,
                Place {
                    identifier: pred_id,
                    effect: old_place.effect,
                    reactive: old_place.reactive,
                    span: old_place.span,
                },
            );
        }

        let phi = Phi { place: *new_place, operands: pred_defs };
        self.pending_phis.entry(block_id).or_default().push(phi);
    }

    fn fix_incomplete_phis(
        &mut self,
        block_idx: usize,
        block_id: BlockId,
        env: &mut Environment<'a>,
    ) {
        let incomplete_phis = std::mem::take(&mut self.states[block_idx].incomplete_phis);
        for phi in &incomplete_phis {
            self.add_phi(block_idx, block_id, &phi.old_place, &phi.new_place, env);
        }
    }

    #[inline]
    fn start_block(&mut self, block_id: BlockId, block_idx: usize) {
        self.current = Some((block_id, block_idx));
        self.states[block_idx].visited = true;
    }
}

// =============================================================================
// Public entry point
// =============================================================================

pub fn enter_ssa<'a>(
    func: &mut HirFunction<'a>,
    env: &mut Environment<'a>,
) -> Result<(), OxcDiagnostic> {
    let mut builder = SSABuilder::new(func, env);
    let root_entry = func.body.entry;
    enter_ssa_impl(func, &mut builder, env, root_entry)?;

    // Apply all pending phis to the actual blocks
    apply_pending_phis(func, env, &mut builder);

    Ok(())
}

fn apply_pending_phis<'a>(
    func: &mut HirFunction<'a>,
    env: &mut Environment<'a>,
    builder: &mut SSABuilder<'a>,
) {
    if builder.pending_phis.is_empty() {
        return;
    }
    let mut added_outer_phi = false;
    for (block_id, block) in func.body.blocks.iter_mut() {
        if let Some(phis) = builder.pending_phis.remove(block_id)
            && !phis.is_empty()
        {
            block.phis.extend(phis);
            added_outer_phi = true;
        }
    }
    if added_outer_phi {
        func.features.insert(crate::react_compiler_hir::HirFeatures::HAS_PHIS);
        env.all_fn_features.insert(crate::react_compiler_hir::HirFeatures::HAS_PHIS);
    }
    if builder.pending_phis.is_empty() {
        return;
    }
    for &fid in &builder.processed_functions {
        let inner_func = &mut env.functions[fid];
        let mut added_inner_phi = false;
        for (block_id, block) in inner_func.body.blocks.iter_mut() {
            if let Some(phis) = builder.pending_phis.remove(block_id)
                && !phis.is_empty()
            {
                block.phis.extend(phis);
                added_inner_phi = true;
            }
        }
        if added_inner_phi {
            inner_func.features.insert(crate::react_compiler_hir::HirFeatures::HAS_PHIS);
            env.nested_fn_features.insert(crate::react_compiler_hir::HirFeatures::HAS_PHIS);
            env.all_fn_features.insert(crate::react_compiler_hir::HirFeatures::HAS_PHIS);
        }
    }
}

fn enter_ssa_impl<'a>(
    func: &mut HirFunction<'a>,
    builder: &mut SSABuilder<'a>,
    env: &mut Environment<'a>,
    root_entry: BlockId,
) -> Result<(), OxcDiagnostic> {
    let HirFunction { params, self_binding, context, body, instructions, .. } = func;

    for (&block_id, block) in body.blocks.iter_mut() {
        let block_idx = builder.local_block_idx(block_id);
        if builder.states[block_idx].visited {
            return Err(diagnostics::enter_ssa_cycle(block_id.index()));
        }

        builder.start_block(block_id, block_idx);

        // Handle params at the root entry
        if block_id == root_entry {
            if !context.is_empty() {
                return Err(diagnostics::invariant_expected_function_context_empty_outer_function_declarations());
            }
            let alloc = env.allocator;
            if let Some(sb) = *self_binding {
                *self_binding = Some(builder.define_place(&sb, env)?);
            }
            let old_params = replace(params, ArenaVec::new_in(&alloc));
            let mut new_params = ArenaVec::with_capacity_in(old_params.len(), &alloc);
            for param in old_params {
                new_params.push(match param {
                    ParamPattern::Place(p) => ParamPattern::Place(builder.define_place(&p, env)?),
                    ParamPattern::Spread(s) => ParamPattern::Spread(SpreadPattern {
                        place: builder.define_place(&s.place, env)?,
                        span: s.span,
                    }),
                });
            }
            *params = new_params;
        }

        // Process instructions
        for &instr_id in &block.instructions {
            let instr_idx = instr_id.index();
            let instr = &mut instructions[instr_idx];

            // For FunctionExpression/ObjectMethod, we need to handle context
            // mapping specially because env.functions is borrowed by the closure.
            let func_expr_id = match &instr.value {
                InstructionValue::FunctionExpression { lowered_func, .. }
                | InstructionValue::ObjectMethod { lowered_func, .. } => Some(lowered_func.func),
                _ => None,
            };

            // Map context places for function expressions before other operands
            if let Some(fid) = func_expr_id {
                let alloc = env.allocator;
                let fn_context = replace(&mut env.functions[fid].context, ArenaVec::new_in(&alloc));
                let new_context = ArenaVec::from_iter_in(
                    fn_context.into_iter().map(|place| builder.get_place(&place, env)),
                    &alloc,
                );
                env.functions[fid].context = new_context;
            }

            // Map non-context operands
            visitors::for_each_instruction_value_operand_mut(&mut instr.value, &mut |place| {
                *place = builder.get_place(place, env);
            });

            // Map lvalues (skip DeclareContext/StoreContext — context variables
            // don't participate in SSA renaming)
            let instr = &mut instructions[instr_idx];
            let mut lvalue_err: Option<OxcDiagnostic> = None;
            visitors::for_each_instruction_lvalue_mut(instr, &mut |place| {
                if lvalue_err.is_none() {
                    match builder.define_place(place, env) {
                        Ok(new_place) => *place = new_place,
                        Err(e) => lvalue_err = Some(e),
                    }
                }
            });
            if let Some(e) = lvalue_err {
                return Err(e);
            }

            // Handle inner function SSA
            if let Some(fid) = func_expr_id {
                for place in &env.functions[fid].context {
                    builder.unmark_unknown(place.identifier);
                }
                builder.processed_functions.push(fid);
                let inner_func = &mut env.functions[fid];
                let inner_entry = inner_func.body.entry;
                let entry_block = inner_func.body.blocks.get_mut(&inner_entry).unwrap();

                if !entry_block.preds.is_empty() {
                    return Err(diagnostics::invariant_expected_function_expression_entry_block_have_zero_predecessors());
                }
                entry_block.preds.insert(block_id);

                builder.register_function(inner_func, Some(block_id));

                let saved_current = builder.current;

                // A named function expression's private name is initialized at
                // function entry, alongside its parameters.
                if let Some(sb) = env.functions[fid].self_binding {
                    env.functions[fid].self_binding = Some(builder.define_place(&sb, env)?);
                }

                // Map inner function params
                let alloc = env.allocator;
                let inner_params =
                    replace(&mut env.functions[fid].params, ArenaVec::new_in(&alloc));
                let mut new_inner_params = ArenaVec::with_capacity_in(inner_params.len(), &alloc);
                for param in inner_params {
                    new_inner_params.push(match param {
                        ParamPattern::Place(p) => {
                            ParamPattern::Place(builder.define_place(&p, env)?)
                        }
                        ParamPattern::Spread(s) => ParamPattern::Spread(SpreadPattern {
                            place: builder.define_place(&s.place, env)?,
                            span: s.span,
                        }),
                    });
                }
                env.functions[fid].params = new_inner_params;

                // Take the inner function out of the arena to process it
                let mut inner_func =
                    replace(&mut env.functions[fid], placeholder_function(env.allocator));

                enter_ssa_impl(&mut inner_func, builder, env, root_entry)?;

                // Put it back
                env.functions[fid] = inner_func;

                builder.current = saved_current;

                // Clear entry preds
                env.functions[fid].body.blocks.get_mut(&inner_entry).unwrap().preds.clear();
                builder.clear_block_preds(inner_entry);
            }
        }

        // Map terminal operands
        visitors::for_each_terminal_operand_mut(&mut block.terminal, &mut |place| {
            *place = builder.get_place(place, env);
        });

        // Handle successors
        for output_id in visitors::each_terminal_successor(&block.terminal) {
            if let Some(output_idx) = builder.try_local_block_idx(output_id) {
                let output_preds_len = builder.block_preds[output_idx].len() as u32;
                let cur = builder.unsealed_preds[output_idx];
                let count = if cur != u32::MAX { cur - 1 } else { output_preds_len - 1 };
                builder.unsealed_preds[output_idx] = count;

                if count == 0 && builder.states[output_idx].visited {
                    builder.fix_incomplete_phis(output_idx, output_id, env);
                }
            }
        }
    }

    Ok(())
}

/// Create a placeholder HirFunction for temporarily swapping an inner function
/// out of `env.functions` via `std::mem::replace`. The placeholder is never
/// read — the real function is swapped back immediately after processing.
pub fn placeholder_function<'a>(alloc: &'a Allocator) -> HirFunction<'a> {
    HirFunction {
        span: None,
        body_span: None,
        id: None,
        id_span: None,
        self_binding: None,
        name_hint: None,
        fn_type: ReactFunctionType::Other,
        params: ArenaVec::new_in(&alloc),
        returns: Place {
            identifier: IdentifierId::from_usize(0),
            effect: Effect::Unknown,
            reactive: false,
            span: None,
        },
        context: ArenaVec::new_in(&alloc),
        has_outer_lexical_reference: false,
        body: HIR { entry: BlockId::ENTRY, blocks: OrderedMap::default() },
        instructions: ArenaVec::new_in(&alloc),
        generator: false,
        is_async: false,
        is_memo_callback: false,
        preserve_memo_callback_scope: false,
        directives: ArenaVec::new_in(&alloc),
        aliasing_effects: None,
        features: crate::react_compiler_hir::HirFeatures::empty(),
    }
}
