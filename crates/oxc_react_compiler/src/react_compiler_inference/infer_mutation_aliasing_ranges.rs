// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

//! Infers mutable ranges for identifiers and populates Place effects.
//!
//! Ported from TypeScript `src/Inference/InferMutationAliasingRanges.ts`.
//!
//! This pass builds an abstract model of the heap and interprets the effects of
//! the given function in order to determine:
//! - The mutable ranges of all identifiers in the function
//! - The externally-visible effects of the function (mutations of params/context
//!   vars, aliasing between params/context-vars/return-value)
//! - The legacy `Effect` to store on each Place

use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;

use oxc_allocator::CloneIn;
use oxc_diagnostics::OxcDiagnostic;
use oxc_span::Span;

use crate::{
    diagnostics,
    react_compiler_hir::{
        AliasingEffect, BlockId, DeclarationId, Effect, EvaluationOrder, FunctionId, HirFunction,
        IdentifierId, InstructionValue, MutationReason, ParamPattern, Place, Terminal, Type,
        environment::Environment,
        is_jsx_type, is_primitive_type,
        type_config::{ValueKind, ValueReason},
        visitors::{
            each_instruction_value_lvalue, for_each_instruction_value_lvalue_mut,
            for_each_instruction_value_operand_mut, for_each_terminal_operand_mut,
        },
    },
    react_compiler_utils::DenseBitSet,
};

// =============================================================================
// MutationKind & Subsumption Lattice
// =============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum MutationKind {
    Conditional = 1,
    Definite = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Backwards,
    Forwards,
}

#[inline]
fn state_bit(direction: Direction, transitive: bool, kind: MutationKind, may_call: bool) -> u8 {
    u8::from(direction == Direction::Backwards)
        | (u8::from(transitive) << 1)
        | (u8::from(kind == MutationKind::Definite) << 2)
        | (u8::from(may_call) << 3)
}

/// For each 4-bit BFS state `s in 0..16`, `SUBMASKS[s]` has bit `sub` set for every
/// state `sub` dominated by `s` (i.e. `(sub & !s) == 0`).
const SUBMASKS: [u16; 16] = {
    let mut table = [0u16; 16];
    let mut s = 0usize;
    while s < 16 {
        let mut mask = 0u16;
        let mut sub = 0usize;
        while sub < 16 {
            if (sub & !s) == 0 {
                mask |= 1u16 << sub;
            }
            sub += 1;
        }
        table[s] = mask;
        s += 1;
    }
    table
};

// =============================================================================
// Compact Local Adjacency & Operand Effect Maps
// =============================================================================

/// Insertion-ordered `(node_idx, first_edge_index)` map stored inline up to 4
/// entries and spilling to an auxiliary hash set for deduplication past 16 entries.
#[derive(Debug, Default)]
struct SmallIdxMap {
    entries: SmallVec<[(u32, usize); 4]>,
    seen: Option<Box<FxHashSet<u32>>>,
}

impl SmallIdxMap {
    #[inline]
    fn insert_if_absent(&mut self, key: u32, val: usize) {
        if let Some(seen) = &mut self.seen {
            if seen.insert(key) {
                self.entries.push((key, val));
            }
        } else {
            if self.entries.iter().any(|&(k, _)| k == key) {
                return;
            }
            self.entries.push((key, val));
            if self.entries.len() >= 16 {
                let set: FxHashSet<u32> = self.entries.iter().map(|&(k, _)| k).collect();
                self.seen = Some(Box::new(set));
            }
        }
    }

    #[inline]
    fn as_slice(&self) -> &[(u32, usize)] {
        &self.entries
    }
}

/// Small per-instruction `IdentifierId -> Effect` map kept on the stack for the
/// typical <= 16 entries and spilling to `FxHashMap` on large instructions.
enum OperandEffects {
    Small(SmallVec<[(IdentifierId, Effect); 8]>),
    Large(FxHashMap<IdentifierId, Effect>),
}

impl OperandEffects {
    #[inline]
    fn new() -> Self {
        Self::Small(SmallVec::new())
    }

    #[inline]
    fn insert(&mut self, id: IdentifierId, effect: Effect) {
        match self {
            Self::Small(entries) => {
                for (k, v) in entries.iter_mut() {
                    if *k == id {
                        *v = effect;
                        return;
                    }
                }
                entries.push((id, effect));
                if entries.len() >= 16 {
                    let map: FxHashMap<IdentifierId, Effect> = entries.iter().copied().collect();
                    *self = Self::Large(map);
                }
            }
            Self::Large(map) => {
                map.insert(id, effect);
            }
        }
    }

    #[inline]
    fn get(&self, id: IdentifierId) -> Option<Effect> {
        match self {
            Self::Small(entries) => entries.iter().find_map(|&(k, v)| (k == id).then_some(v)),
            Self::Large(map) => map.get(&id).copied(),
        }
    }
}

// =============================================================================
// Node and AliasingState (dense local u32 graph)
// =============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EdgeKind {
    Capture,
    Alias,
    MaybeAlias,
}

#[derive(Debug, Clone, Copy)]
struct Edge {
    index: usize,
    node: u32,
    kind: EdgeKind,
}

#[derive(Debug, Clone, Copy)]
struct MutationInfo {
    kind: MutationKind,
    span: Option<Span>,
}

#[derive(Debug, Clone, Copy)]
enum NodeValue {
    Object,
    Phi,
    Function { function_id: FunctionId },
}

#[derive(Debug)]
struct Node {
    id: IdentifierId,
    created_from: SmallIdxMap,
    captures: SmallIdxMap,
    aliases: SmallIdxMap,
    maybe_aliases: SmallIdxMap,
    edges: SmallVec<[Edge; 4]>,
    transitive: Option<MutationInfo>,
    local: Option<MutationInfo>,
    last_mutated: usize,
    mutation_reason: Option<MutationReason>,
    value: NodeValue,
    /// Whether a mutation that may call this value has reached it. A captured
    /// callback is mutated along with the closure that captures it, but is only
    /// called when that closure calls it directly.
    called: bool,
}

impl Node {
    fn new(id: IdentifierId, value: NodeValue) -> Self {
        Node {
            id,
            created_from: SmallIdxMap::default(),
            captures: SmallIdxMap::default(),
            aliases: SmallIdxMap::default(),
            maybe_aliases: SmallIdxMap::default(),
            edges: SmallVec::new(),
            transitive: None,
            local: None,
            last_mutated: 0,
            mutation_reason: None,
            value,
            called: false,
        }
    }
}

#[derive(Clone, Copy)]
struct QueueEntry {
    node_idx: u32,
    transitive: bool,
    direction: Direction,
    kind: MutationKind,
    may_call: bool,
}

struct AliasingState {
    nodes: Vec<Node>,
    id_to_idx: FxHashMap<IdentifierId, u32>,
    called_declarations: FxHashMap<FunctionId, FxHashSet<DeclarationId>>,
    // Reusable BFS scratch buffers
    queue: Vec<QueueEntry>,
    seen_epoch: Vec<u32>,
    seen_state: Vec<u8>,
    seen_full_mask: Vec<u16>,
    subsumed_mask: Vec<u16>,
    touched_nodes: Vec<u32>,
    epoch: u32,
}

impl AliasingState {
    fn new() -> Self {
        AliasingState {
            nodes: Vec::new(),
            id_to_idx: FxHashMap::default(),
            called_declarations: FxHashMap::default(),
            queue: Vec::new(),
            seen_epoch: Vec::new(),
            seen_state: Vec::new(),
            seen_full_mask: Vec::new(),
            subsumed_mask: Vec::new(),
            touched_nodes: Vec::new(),
            epoch: 0,
        }
    }

    fn ensure_scratch_len(&mut self) {
        let len = self.nodes.len();
        if self.seen_epoch.len() < len {
            self.seen_epoch.resize(len, 0);
            self.seen_state.resize(len, 0);
            self.seen_full_mask.resize(len, 0);
            self.subsumed_mask.resize(len, 0);
        }
    }

    #[inline]
    fn next_epoch(&mut self) -> u32 {
        self.epoch = self.epoch.wrapping_add(1);
        if self.epoch == 0 {
            self.seen_epoch.fill(0);
            self.epoch = 1;
        }
        self.epoch
    }

    #[inline]
    fn node_idx(&self, id: IdentifierId) -> Option<u32> {
        self.id_to_idx.get(&id).copied()
    }

    #[inline]
    fn get_node(&self, id: IdentifierId) -> Option<&Node> {
        self.node_idx(id).map(|idx| &self.nodes[idx as usize])
    }

    fn create(&mut self, place: &Place, value: NodeValue) -> u32 {
        if let Some(&idx) = self.id_to_idx.get(&place.identifier) {
            self.nodes[idx as usize] = Node::new(place.identifier, value);
            idx
        } else {
            let idx = self.nodes.len() as u32;
            self.nodes.push(Node::new(place.identifier, value));
            self.id_to_idx.insert(place.identifier, idx);
            idx
        }
    }

    fn link_created_from(&mut self, index: usize, from: &Place, into_idx: u32) {
        if let Some(from_idx) = self.node_idx(from.identifier) {
            self.nodes[from_idx as usize].edges.push(Edge {
                index,
                node: into_idx,
                kind: EdgeKind::Alias,
            });
            self.nodes[into_idx as usize].created_from.insert_if_absent(from_idx, index);
        }
    }

    fn capture(&mut self, index: usize, from: &Place, into: &Place) {
        let (Some(from_idx), Some(into_idx)) =
            (self.node_idx(from.identifier), self.node_idx(into.identifier))
        else {
            return;
        };
        self.nodes[from_idx as usize].edges.push(Edge {
            index,
            node: into_idx,
            kind: EdgeKind::Capture,
        });
        self.nodes[into_idx as usize].captures.insert_if_absent(from_idx, index);
    }

    fn assign(&mut self, index: usize, from: &Place, into: &Place) {
        let (Some(from_idx), Some(into_idx)) =
            (self.node_idx(from.identifier), self.node_idx(into.identifier))
        else {
            return;
        };
        self.nodes[from_idx as usize].edges.push(Edge {
            index,
            node: into_idx,
            kind: EdgeKind::Alias,
        });
        self.nodes[into_idx as usize].aliases.insert_if_absent(from_idx, index);
    }

    fn maybe_alias(&mut self, index: usize, from: &Place, into: &Place) {
        let (Some(from_idx), Some(into_idx)) =
            (self.node_idx(from.identifier), self.node_idx(into.identifier))
        else {
            return;
        };
        self.nodes[from_idx as usize].edges.push(Edge {
            index,
            node: into_idx,
            kind: EdgeKind::MaybeAlias,
        });
        self.nodes[into_idx as usize].maybe_aliases.insert_if_absent(from_idx, index);
    }

    fn render(&mut self, index: usize, start: IdentifierId, env: &mut Environment) {
        let Some(start_idx) = self.node_idx(start) else {
            return;
        };
        self.ensure_scratch_len();
        let epoch = self.next_epoch();
        let mut stack: SmallVec<[u32; 16]> = SmallVec::new();
        stack.push(start_idx);
        while let Some(current_idx) = stack.pop() {
            let idx = current_idx as usize;
            if self.seen_epoch[idx] == epoch {
                continue;
            }
            self.seen_epoch[idx] = epoch;
            let node = &self.nodes[idx];
            if node.called {
                continue;
            }
            if let NodeValue::Function { function_id } = node.value {
                append_function_errors(env, function_id);
            }
            for &(alias, when) in node.created_from.as_slice() {
                if when < index {
                    stack.push(alias);
                }
            }
            for &(alias, when) in node.aliases.as_slice() {
                if when < index {
                    stack.push(alias);
                }
            }
            for &(capture, when) in node.captures.as_slice() {
                if when < index {
                    stack.push(capture);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn mutate(
        &mut self,
        index: usize,
        start: IdentifierId,
        end: Option<EvaluationOrder>, // None for simulated mutations
        transitive: bool,
        start_kind: MutationKind,
        span: Option<Span>,
        reason: Option<MutationReason>,
        env: &mut Environment,
        should_record_errors: bool,
        use_subsumption: bool,
    ) {
        let Some(start_idx) = self.node_idx(start) else {
            return;
        };
        self.ensure_scratch_len();
        let epoch = self.next_epoch();
        self.queue.clear();
        self.touched_nodes.clear();
        let mut clean = use_subsumption;

        self.queue.push(QueueEntry {
            node_idx: start_idx,
            transitive,
            direction: Direction::Backwards,
            kind: start_kind,
            may_call: true,
        });

        while let Some(entry) = self.queue.pop() {
            let idx = entry.node_idx as usize;
            let s_bit = state_bit(entry.direction, entry.transitive, entry.kind, entry.may_call);
            let s_mask = 1u16 << s_bit;

            let is_seen_this_epoch = self.seen_epoch[idx] == epoch;
            let prev_packed = if is_seen_this_epoch { self.seen_state[idx] } else { 0 };
            let prev_kind = prev_packed & 0b11;
            let prev_may_call = (prev_packed & 0b100) != 0;
            let entry_kind = entry.kind as u8;
            if prev_kind >= entry_kind && (prev_may_call || !entry.may_call) {
                if clean && (self.seen_full_mask[idx] & s_mask) == 0 {
                    clean = false;
                }
                continue;
            }

            let new_packed =
                prev_kind.max(entry_kind) | if prev_may_call || entry.may_call { 0b100 } else { 0 };
            if !is_seen_this_epoch {
                self.seen_epoch[idx] = epoch;
                self.seen_full_mask[idx] = 0;
                if use_subsumption {
                    self.touched_nodes.push(entry.node_idx);
                }
            }
            self.seen_state[idx] = new_packed;

            if use_subsumption && (self.subsumed_mask[idx] & s_mask) != 0 {
                if clean {
                    self.seen_full_mask[idx] |= SUBMASKS[s_bit as usize];
                }
                continue;
            }
            if clean {
                self.seen_full_mask[idx] |= SUBMASKS[s_bit as usize];
            }

            // Phase A: mutable update of `self.nodes[idx]`.
            {
                let node = &mut self.nodes[idx];
                if node.mutation_reason.is_none() {
                    node.mutation_reason = reason;
                }
                node.last_mutated = node.last_mutated.max(index);

                if let Some(end_val) = end {
                    let ident = &mut env.identifiers[node.id];
                    ident.mutable_range.end = ident.mutable_range.end.max(end_val);
                }

                if let NodeValue::Function { function_id } = node.value
                    && entry.may_call
                    && !node.called
                    && should_record_errors
                {
                    append_function_errors(env, function_id);
                }
                node.called |= entry.may_call;

                if entry.transitive {
                    match &node.transitive {
                        None => {
                            node.transitive = Some(MutationInfo { kind: entry.kind, span });
                        }
                        Some(existing) if existing.kind < entry.kind => {
                            node.transitive = Some(MutationInfo { kind: entry.kind, span });
                        }
                        _ => {}
                    }
                } else {
                    match &node.local {
                        None => {
                            node.local = Some(MutationInfo { kind: entry.kind, span });
                        }
                        Some(existing) if existing.kind < entry.kind => {
                            node.local = Some(MutationInfo { kind: entry.kind, span });
                        }
                        _ => {}
                    }
                }
            }

            // Phase B: split-borrow immutable adjacency iteration alongside
            // `&mut self.queue` and `&mut self.called_declarations` (zero cloning).
            let node = &self.nodes[idx];
            let is_phi = matches!(node.value, NodeValue::Phi);
            let capturing_function = match node.value {
                NodeValue::Function { function_id } => Some(function_id),
                _ => None,
            };

            for edge in &node.edges {
                if edge.index >= index {
                    break;
                }
                self.queue.push(QueueEntry {
                    node_idx: edge.node,
                    transitive: entry.transitive,
                    direction: Direction::Forwards,
                    // MaybeAlias edges downgrade to conditional mutation
                    kind: if edge.kind == EdgeKind::MaybeAlias {
                        MutationKind::Conditional
                    } else {
                        entry.kind
                    },
                    // Mutating a value that a closure captured mutates the
                    // closure's captured state, but does not call the closure.
                    // Mirror the backward-capture rule above: reaching a
                    // function node through a Capture edge must not infer a call.
                    may_call: entry.may_call && edge.kind != EdgeKind::Capture,
                });
            }

            for &(alias, when) in node.created_from.as_slice() {
                if when >= index {
                    continue;
                }
                self.queue.push(QueueEntry {
                    node_idx: alias,
                    transitive: true,
                    direction: Direction::Backwards,
                    kind: entry.kind,
                    may_call: entry.may_call,
                });
            }

            if entry.direction == Direction::Backwards || !is_phi {
                // Backward alias edges
                for &(alias, when) in node.aliases.as_slice() {
                    if when >= index {
                        continue;
                    }
                    self.queue.push(QueueEntry {
                        node_idx: alias,
                        transitive: entry.transitive,
                        direction: Direction::Backwards,
                        kind: entry.kind,
                        may_call: entry.may_call,
                    });
                }
                // MaybeAlias backward edges (downgrade to conditional)
                for &(alias, when) in node.maybe_aliases.as_slice() {
                    if when >= index {
                        continue;
                    }
                    self.queue.push(QueueEntry {
                        node_idx: alias,
                        transitive: entry.transitive,
                        direction: Direction::Backwards,
                        kind: MutationKind::Conditional,
                        may_call: entry.may_call,
                    });
                }
            }

            // Only transitive mutations affect captures backward
            if entry.transitive {
                for &(capture_idx, when) in node.captures.as_slice() {
                    if when >= index {
                        continue;
                    }
                    let capture_id = self.nodes[capture_idx as usize].id;
                    // Capturing a callback does not call it: an invoked closure (for
                    // example a `map` callback) that only passes a captured `onClick`
                    // handler along still mutates it, but does not run it.
                    let may_call = entry.may_call
                        && (!matches!(
                            env.types[env.identifiers[capture_id].type_],
                            Type::Function { .. }
                        ) || capturing_function.is_some_and(|function_id| {
                            self.called_declarations
                                .entry(function_id)
                                .or_insert_with(|| directly_called_declarations(env, function_id))
                                .contains(&env.identifiers[capture_id].declaration_id)
                        }));
                    self.queue.push(QueueEntry {
                        node_idx: capture_idx,
                        transitive: entry.transitive,
                        direction: Direction::Backwards,
                        kind: entry.kind,
                        may_call,
                    });
                }
            }
        }

        if clean {
            for &node_idx in &self.touched_nodes {
                let idx = node_idx as usize;
                self.subsumed_mask[idx] |= self.seen_full_mask[idx];
            }
        }
    }
}

/// Declarations that `function_id` calls directly. A call's callee is the temporary
/// that loads the binding, so resolve it through `LoadLocal`/`LoadContext`.
fn directly_called_declarations(
    env: &Environment,
    function_id: FunctionId,
) -> FxHashSet<DeclarationId> {
    let instructions = &env.functions[function_id].instructions;
    let loaded: FxHashMap<IdentifierId, IdentifierId> = instructions
        .iter()
        .filter_map(|instr| match &instr.value {
            InstructionValue::LoadLocal { place, .. }
            | InstructionValue::LoadContext { place, .. } => {
                Some((instr.lvalue.identifier, place.identifier))
            }
            _ => None,
        })
        .collect();
    instructions
        .iter()
        .filter_map(|instr| match &instr.value {
            InstructionValue::CallExpression { callee, .. } => {
                let callee = loaded.get(&callee.identifier).copied().unwrap_or(callee.identifier);
                Some(env.identifiers[callee].declaration_id)
            }
            _ => None,
        })
        .collect()
}

// =============================================================================
// Helper: append function errors
// =============================================================================

fn append_function_errors(env: &mut Environment, function_id: FunctionId) {
    let func = &env.functions[function_id];
    // Collect diagnostic ids first to avoid borrow conflict, then resolve + record.
    let ids: SmallVec<[_; 4]> = if let Some(ref effects) = func.aliasing_effects {
        effects
            .iter()
            .filter_map(|effect| match effect {
                AliasingEffect::Impure { error, .. }
                | AliasingEffect::MutateFrozen { error, .. }
                | AliasingEffect::MutateGlobal { error, .. } => Some(*error),
                _ => None,
            })
            .collect()
    } else {
        SmallVec::new()
    };
    for id in ids {
        let diagnostic = env.aliasing_diagnostic(id);
        env.record_diagnostic(diagnostic);
    }
}

// =============================================================================
// Public entry point
// =============================================================================

/// Infers mutable ranges for identifiers and populates Place effects.
///
/// Returns the externally-visible effects of the function (mutations of
/// params/context-vars, aliasing between params/context-vars/return).
///
/// Corresponds to TS `inferMutationAliasingRanges(fn, {isFunctionExpression})`.
pub fn infer_mutation_aliasing_ranges<'a>(
    func: &mut HirFunction<'a>,
    env: &mut Environment<'a>,
    is_function_expression: bool,
) -> Result<Vec<AliasingEffect<'a>>, OxcDiagnostic> {
    let mut function_effects: Vec<AliasingEffect<'a>> = Vec::new();

    // =========================================================================
    // Part 1: Build data flow graph and infer mutable ranges
    // =========================================================================
    let mut state = AliasingState::new();

    struct PendingPhiOperand {
        from: Place,
        into: Place,
        index: usize,
    }
    let mut pending_phis: FxHashMap<BlockId, Vec<PendingPhiOperand>> = FxHashMap::default();

    struct PendingMutation {
        index: usize,
        id: EvaluationOrder,
        transitive: bool,
        kind: MutationKind,
        place: Place,
        reason: Option<MutationReason>,
    }
    let mut mutations: Vec<PendingMutation> = Vec::new();

    struct PendingRender {
        index: usize,
        place: Place,
    }
    let mut renders: Vec<PendingRender> = Vec::new();

    let mut index: usize = 0;

    let should_record_errors = !is_function_expression && env.enable_validations();

    // A named function expression's private name is an entry value just like
    // its parameters and context. Keep it in the local graph so effects that
    // capture or mutate the function through its recursive name are not lost.
    // It is intentionally excluded from `function_effects` below because the
    // private name is not an externally visible parameter or context value.
    if let Some(self_binding) = &func.self_binding {
        state.create(self_binding, NodeValue::Object);
    }

    // Create nodes for params, context vars, and return
    for param in &func.params {
        let place = match param {
            ParamPattern::Place(p) => p,
            ParamPattern::Spread(s) => &s.place,
        };
        state.create(place, NodeValue::Object);
    }
    for ctx in &func.context {
        state.create(ctx, NodeValue::Object);
    }
    state.create(&func.returns, NodeValue::Object);

    let mut seen_blocks = DenseBitSet::with_capacity(func.body.blocks.len());

    for (block_idx, (&block_id, block)) in func.body.blocks.iter().enumerate() {
        // Process phis
        for phi in &block.phis {
            state.create(&phi.place, NodeValue::Phi);
            for (&pred, operand) in &phi.operands {
                if !func
                    .body
                    .blocks
                    .get_index_of(&pred)
                    .is_some_and(|pred_idx| seen_blocks.contains(pred_idx))
                {
                    pending_phis.entry(pred).or_default().push(PendingPhiOperand {
                        from: *operand,
                        into: phi.place,
                        index,
                    });
                    index += 1;
                } else {
                    state.assign(index, operand, &phi.place);
                    index += 1;
                }
            }
        }
        seen_blocks.insert(block_idx);

        // Process instruction effects (borrowed directly — zero arena clones)
        for &instr_id in &block.instructions {
            let instr = &func.instructions[instr_id.index()];
            let instr_eval_order = instr.id;
            let Some(effects) = instr.effects.as_ref() else {
                continue;
            };
            for effect in effects {
                match effect {
                    AliasingEffect::Create { into, .. } => {
                        state.create(into, NodeValue::Object);
                    }
                    AliasingEffect::CreateFunction { into, function_id, .. } => {
                        state.create(into, NodeValue::Function { function_id: *function_id });
                    }
                    AliasingEffect::CreateFrom { from, into } => {
                        let into_idx = state.create(into, NodeValue::Object);
                        state.link_created_from(index, from, into_idx);
                        index += 1;
                    }
                    AliasingEffect::Assign { from, into } => {
                        if state.node_idx(into.identifier).is_none() {
                            state.create(into, NodeValue::Object);
                        }
                        state.assign(index, from, into);
                        index += 1;
                    }
                    AliasingEffect::Alias { from, into } => {
                        // Unlike the TS implementation, configured tags may return a nested
                        // value of any substitution. Propagate writes through its captures,
                        // keeping the result node shared by all possible sources.
                        if let InstructionValue::TaggedTemplateExpression {
                            tag,
                            fallback_type: Some(fallback),
                            ..
                        } = &instr.value
                            && env.tag_type(tag, Some(*fallback)) == *fallback
                        {
                            if let Some(into_idx) = state.node_idx(into.identifier) {
                                state.link_created_from(index, from, into_idx);
                            }
                        } else {
                            state.assign(index, from, into);
                        }
                        index += 1;
                    }
                    AliasingEffect::MaybeAlias { from, into } => {
                        state.maybe_alias(index, from, into);
                        index += 1;
                    }
                    AliasingEffect::Capture { from, into } => {
                        state.capture(index, from, into);
                        index += 1;
                    }
                    AliasingEffect::MutateTransitive { value }
                    | AliasingEffect::MutateTransitiveConditionally { value } => {
                        let is_transitive_conditional =
                            matches!(effect, AliasingEffect::MutateTransitiveConditionally { .. });
                        mutations.push(PendingMutation {
                            index,
                            id: instr_eval_order,
                            transitive: true,
                            kind: if is_transitive_conditional {
                                MutationKind::Conditional
                            } else {
                                MutationKind::Definite
                            },
                            reason: None,
                            place: *value,
                        });
                        index += 1;
                    }
                    AliasingEffect::Mutate { value, reason } => {
                        mutations.push(PendingMutation {
                            index,
                            id: instr_eval_order,
                            transitive: false,
                            kind: MutationKind::Definite,
                            reason: *reason,
                            place: *value,
                        });
                        index += 1;
                    }
                    AliasingEffect::MutateConditionally { value } => {
                        mutations.push(PendingMutation {
                            index,
                            id: instr_eval_order,
                            transitive: false,
                            kind: MutationKind::Conditional,
                            reason: None,
                            place: *value,
                        });
                        index += 1;
                    }
                    AliasingEffect::MutateFrozen { .. }
                    | AliasingEffect::MutateGlobal { .. }
                    | AliasingEffect::Impure { .. } => {
                        if should_record_errors {
                            match effect {
                                AliasingEffect::MutateFrozen { error, .. }
                                | AliasingEffect::MutateGlobal { error, .. }
                                | AliasingEffect::Impure { error, .. } => {
                                    let diagnostic = env.aliasing_diagnostic(*error);
                                    env.record_diagnostic(diagnostic);
                                }
                                _ => unreachable!(),
                            }
                        }
                        if is_function_expression {
                            function_effects.push(effect.clone_in(env.allocator));
                        }
                    }
                    AliasingEffect::Render { place } => {
                        renders.push(PendingRender { index, place: *place });
                        index += 1;
                        if is_function_expression {
                            function_effects.push(effect.clone_in(env.allocator));
                        }
                    }
                    // Other effects (Freeze, ImmutableCapture, Apply) are no-ops here
                    _ => {}
                }
            }
        }

        // Process pending phis for this block
        if let Some(block_phis) = pending_phis.remove(&block_id) {
            for pending in block_phis {
                state.assign(pending.index, &pending.from, &pending.into);
            }
        }

        // Handle return terminal
        let terminal = &block.terminal;
        if let Terminal::Return { value, .. } = terminal {
            state.assign(index, value, &func.returns);
            index += 1;
        }

        // Handle terminal effects (MaybeThrow and Return) without cloning
        let terminal_effects = match terminal {
            Terminal::MaybeThrow { effects, .. } | Terminal::Return { effects, .. } => {
                effects.as_ref()
            }
            _ => None,
        };
        if let Some(effects) = terminal_effects {
            for effect in effects {
                match effect {
                    AliasingEffect::Alias { from, into } => {
                        state.assign(index, from, into);
                        index += 1;
                    }
                    AliasingEffect::Freeze { .. } => {
                        // Expected for MaybeThrow terminals, skip
                    }
                    _ => {
                        // TS: Diagnostics.invariant(effect.kind === 'Freeze', ...)
                        // We skip non-Alias, non-Freeze effects
                    }
                }
            }
        }
    }

    // Reverse-order monotonic subsumption: on top-level functions with <= 1 erroring
    // inner closure and monotonic mutation evaluation orders, processing mutations in
    // reverse lets later mutations subsume earlier BFS traversals in O(1) via a 16-bit
    // state mask while preserving exact mutable ranges, param captures, and diagnostics.
    let erroring_fn_nodes = if should_record_errors && mutations.len() > 1 {
        state
            .nodes
            .iter()
            .filter(|n| match n.value {
                NodeValue::Function { function_id } => {
                    env.functions[function_id].aliasing_effects.as_ref().is_some_and(|effs| {
                        effs.iter().any(|e| {
                            matches!(
                                e,
                                AliasingEffect::Impure { .. }
                                    | AliasingEffect::MutateFrozen { .. }
                                    | AliasingEffect::MutateGlobal { .. }
                            )
                        })
                    })
                }
                _ => false,
            })
            .count()
    } else {
        0
    };
    let use_subsumption = !is_function_expression
        && mutations.len() > 1
        && erroring_fn_nodes <= 1
        && mutations.windows(2).all(|w| w[0].id <= w[1].id);

    // Process mutations
    if use_subsumption {
        for mutation in mutations.iter().rev() {
            state.mutate(
                mutation.index,
                mutation.place.identifier,
                Some(mutation.id + 1),
                mutation.transitive,
                mutation.kind,
                mutation.place.span,
                mutation.reason,
                env,
                should_record_errors,
                true,
            );
        }
    } else {
        for mutation in &mutations {
            state.mutate(
                mutation.index,
                mutation.place.identifier,
                Some(mutation.id + 1),
                mutation.transitive,
                mutation.kind,
                mutation.place.span,
                mutation.reason,
                env,
                should_record_errors,
                false,
            );
        }
    }

    // Process renders
    if should_record_errors {
        for render in &renders {
            state.render(render.index, render.place.identifier, env);
        }
    }

    // Collect function effects for context vars and params (only needed for inner functions).
    // NOTE: TS iterates [...fn.context, ...fn.params] — context first, then params
    if is_function_expression {
        for ctx in &func.context {
            collect_param_effects(&state, ctx, &mut function_effects);
        }
        for param in &func.params {
            let place = match param {
                ParamPattern::Place(p) => p,
                ParamPattern::Spread(s) => &s.place,
            };
            collect_param_effects(&state, place, &mut function_effects);
        }
    }

    // Mutate the effects on mutated params/context directly in place.
    for param in &mut func.params {
        let place = match param {
            ParamPattern::Place(p) => p,
            ParamPattern::Spread(s) => &mut s.place,
        };
        if let Some(node) = state.get_node(place.identifier)
            && (node.local.is_some() || node.transitive.is_some())
        {
            place.effect = Effect::Capture;
        }
    }
    for ctx in &mut func.context {
        if let Some(node) = state.get_node(ctx.identifier)
            && (node.local.is_some() || node.transitive.is_some())
        {
            ctx.effect = Effect::Capture;
        }
    }

    // =========================================================================
    // Part 2: Add legacy operand-specific effects based on instruction effects
    //         and mutable ranges. Also fix up mutable range start values.
    // =========================================================================
    let HirFunction { body, instructions, .. } = func;
    for (_, block) in body.blocks.iter_mut() {
        // Process phis
        if !block.phis.is_empty() {
            let first_instr_id = block
                .instructions
                .first()
                .map(|id| instructions[id.index()].id)
                .unwrap_or_else(|| block.terminal.evaluation_order());

            for phi in &mut block.phis {
                let phi_id = phi.place.identifier;
                let is_mutated_after_creation =
                    env.identifiers[phi_id].mutable_range.end > first_instr_id;
                phi.place.effect = Effect::Store;
                let operand_effect =
                    if is_mutated_after_creation { Effect::Capture } else { Effect::Read };
                for operand in phi.operands.values_mut() {
                    operand.effect = operand_effect;
                }
                if is_mutated_after_creation {
                    let ident = &mut env.identifiers[phi_id];
                    if ident.mutable_range.start == EvaluationOrder::UNSET {
                        ident.mutable_range.start =
                            EvaluationOrder::from_usize(first_instr_id.index().saturating_sub(1));
                    }
                }
            }
        }

        for &instr_id in &block.instructions {
            let instr = &mut instructions[instr_id.index()];
            let eval_order = instr.id;

            // Set lvalue effect to ConditionallyMutate and fix up mutable range
            let lvalue_id = instr.lvalue.identifier;
            {
                let ident = &mut env.identifiers[lvalue_id];
                if ident.mutable_range.start == EvaluationOrder::UNSET {
                    ident.mutable_range.start = eval_order;
                }
                if ident.mutable_range.end == EvaluationOrder::UNSET {
                    ident.mutable_range.end = (eval_order + 1).max(ident.mutable_range.end);
                }
            }
            instr.lvalue.effect = Effect::ConditionallyMutate;

            // Also handle value-level lvalues (DeclareLocal, StoreLocal, etc.)
            for place in each_instruction_value_lvalue(&instr.value) {
                let ident = &mut env.identifiers[place.identifier];
                if ident.mutable_range.start == EvaluationOrder::UNSET {
                    ident.mutable_range.start = eval_order;
                }
                if ident.mutable_range.end == EvaluationOrder::UNSET {
                    ident.mutable_range.end = (eval_order + 1).max(ident.mutable_range.end);
                }
            }
            for_each_instruction_value_lvalue_mut(&mut instr.value, &mut |place| {
                place.effect = Effect::ConditionallyMutate;
            });

            // Set operand effects to Read
            for_each_instruction_value_operand_mut(&mut instr.value, &mut |place| {
                place.effect = Effect::Read;
            });

            let Some(effects) = instr.effects.as_ref() else {
                continue;
            };

            // Compute operand effects directly from borrowed `instr.effects` (zero clones)
            let mut operand_effects = OperandEffects::new();
            for effect in effects {
                match effect {
                    AliasingEffect::Assign { from, into, .. }
                    | AliasingEffect::Alias { from, into }
                    | AliasingEffect::Capture { from, into }
                    | AliasingEffect::CreateFrom { from, into }
                    | AliasingEffect::MaybeAlias { from, into } => {
                        let is_mutated_or_reassigned =
                            env.identifiers[into.identifier].mutable_range.end > eval_order;
                        if is_mutated_or_reassigned {
                            operand_effects.insert(from.identifier, Effect::Capture);
                            operand_effects.insert(into.identifier, Effect::Store);
                        } else {
                            operand_effects.insert(from.identifier, Effect::Read);
                            operand_effects.insert(into.identifier, Effect::Store);
                        }
                    }
                    AliasingEffect::CreateFunction { .. } | AliasingEffect::Create { .. } => {
                        // no-op
                    }
                    AliasingEffect::Mutate { value, .. } => {
                        operand_effects.insert(value.identifier, Effect::Store);
                    }
                    AliasingEffect::Apply { .. } => {
                        return Err(diagnostics::invariant_analyze_functions_expected_apply_effects_replaced_more_precise_effects_2());
                    }
                    AliasingEffect::MutateTransitive { value, .. }
                    | AliasingEffect::MutateConditionally { value }
                    | AliasingEffect::MutateTransitiveConditionally { value } => {
                        operand_effects.insert(value.identifier, Effect::ConditionallyMutate);
                    }
                    AliasingEffect::Freeze { value, .. } => {
                        operand_effects.insert(value.identifier, Effect::Freeze);
                    }
                    AliasingEffect::ImmutableCapture { .. } => {
                        // no-op, Read is the default
                    }
                    AliasingEffect::Impure { .. }
                    | AliasingEffect::Render { .. }
                    | AliasingEffect::MutateFrozen { .. }
                    | AliasingEffect::MutateGlobal { .. } => {
                        // no-op
                    }
                }
            }

            // Apply operand effects to top-level lvalue
            if let Some(effect) = operand_effects.get(lvalue_id) {
                instr.lvalue.effect = effect;
            }
            // Apply operand effects to value-level lvalues
            for_each_instruction_value_lvalue_mut(&mut instr.value, &mut |place| {
                if let Some(effect) = operand_effects.get(place.identifier) {
                    place.effect = effect;
                }
            });

            // Apply operand effects to value operands and fix up mutable ranges
            {
                let mut apply = |place: &mut Place| {
                    let ident = &mut env.identifiers[place.identifier];
                    if ident.mutable_range.end > eval_order
                        && ident.mutable_range.start == EvaluationOrder::UNSET
                    {
                        ident.mutable_range.start = eval_order;
                    }
                    if let Some(effect) = operand_effects.get(place.identifier) {
                        place.effect = effect;
                    }
                };
                for_each_instruction_value_operand_mut(&mut instr.value, &mut apply);

                // FunctionExpression/ObjectMethod context variables are operands that
                // live in `env.functions[func_id].context`.
                if let InstructionValue::FunctionExpression { lowered_func, .. }
                | InstructionValue::ObjectMethod { lowered_func, .. } = &instr.value
                {
                    let inner_func = &mut env.functions[lowered_func.func];
                    for ctx_place in &mut inner_func.context {
                        let ctx_id = ctx_place.identifier;
                        let ident = &mut env.identifiers[ctx_id];
                        if ident.mutable_range.end > eval_order
                            && ident.mutable_range.start == EvaluationOrder::UNSET
                        {
                            ident.mutable_range.start = eval_order;
                        }
                        ctx_place.effect = operand_effects.get(ctx_id).unwrap_or(Effect::Read);
                    }
                }
            }

            // Handle StoreContext case: extend rvalue range if needed
            if let InstructionValue::StoreContext { value, .. } = &instr.value {
                let val_ident = &mut env.identifiers[value.identifier];
                if val_ident.mutable_range.end <= eval_order {
                    val_ident.mutable_range.end = eval_order + 1;
                }
            }
        }

        // Set terminal operand effects
        match &mut block.terminal {
            Terminal::Return { value, .. } => {
                value.effect = if is_function_expression { Effect::Read } else { Effect::Freeze };
            }
            terminal => {
                for_each_terminal_operand_mut(terminal, &mut |place| {
                    place.effect = Effect::Read;
                });
            }
        }
    }

    // =========================================================================
    // Part 3: Finish populating the externally visible effects
    // =========================================================================
    // Top-level callers discard the returned `Vec<AliasingEffect>`, and Part 3
    // has no observable side effects on `func` or `env`.
    if !is_function_expression {
        return Ok(function_effects);
    }

    let returns_id = func.returns.identifier;
    let returns_type_id = env.identifiers[returns_id].type_;
    let returns_type = &env.types[returns_type_id];
    let return_value_kind = if is_primitive_type(returns_type) {
        ValueKind::Primitive
    } else if is_jsx_type(returns_type) {
        ValueKind::Frozen
    } else {
        ValueKind::Mutable
    };

    function_effects.push(AliasingEffect::Create {
        into: func.returns,
        value: return_value_kind,
        reason: ValueReason::KnownReturnSignature,
    });

    // Determine precise data-flow effects by simulating transitive mutations
    let mut tracked: Vec<Place> = Vec::with_capacity(func.params.len() + func.context.len() + 1);
    for param in &func.params {
        let place = match param {
            ParamPattern::Place(p) => *p,
            ParamPattern::Spread(s) => s.place,
        };
        tracked.push(place);
    }
    for ctx in &func.context {
        tracked.push(*ctx);
    }
    tracked.push(func.returns);

    let returns_identifier_id = func.returns.identifier;

    for i in 0..tracked.len() {
        let into = tracked[i];
        let mutation_index = index;
        index += 1;

        state.mutate(
            mutation_index,
            into.identifier,
            None, // simulated mutation
            true,
            MutationKind::Conditional,
            into.span,
            None,
            env,
            false, // never record errors for simulated mutations
            false,
        );

        for from in &tracked {
            if from.identifier == into.identifier || from.identifier == returns_identifier_id {
                continue;
            }

            let from_node = state
                .get_node(from.identifier)
                .expect("Expected a node to exist for all parameters and context variables");

            if from_node.last_mutated == mutation_index {
                if into.identifier == returns_identifier_id {
                    function_effects.push(AliasingEffect::Alias { from: *from, into });
                } else {
                    function_effects.push(AliasingEffect::Capture { from: *from, into });
                }
            }
        }
    }

    Ok(function_effects)
}

// =============================================================================
// Helper: collect param/context mutation effects
// =============================================================================

fn collect_param_effects<'a>(
    state: &AliasingState,
    place: &Place,
    function_effects: &mut Vec<AliasingEffect<'a>>,
) {
    let Some(node) = state.get_node(place.identifier) else {
        return;
    };

    if let Some(ref local) = node.local {
        match local.kind {
            MutationKind::Conditional => {
                function_effects.push(AliasingEffect::MutateConditionally {
                    value: Place { span: local.span, ..*place },
                });
            }
            MutationKind::Definite => {
                function_effects.push(AliasingEffect::Mutate {
                    value: Place { span: local.span, ..*place },
                    reason: node.mutation_reason,
                });
            }
        }
    }

    if let Some(ref transitive) = node.transitive {
        match transitive.kind {
            MutationKind::Conditional => {
                function_effects.push(AliasingEffect::MutateTransitiveConditionally {
                    value: Place { span: transitive.span, ..*place },
                });
            }
            MutationKind::Definite => {
                function_effects.push(AliasingEffect::MutateTransitive {
                    value: Place { span: transitive.span, ..*place },
                });
            }
        }
    }
}
