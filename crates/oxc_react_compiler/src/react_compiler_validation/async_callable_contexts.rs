use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::rc::Rc;

use oxc_span::Span;
use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;

use super::validate_locals_not_reassigned_after_render::no_alias_callback_parameters;
use crate::react_compiler_hir::environment::Environment;
use crate::react_compiler_hir::visitors::{
    each_instruction_value_lvalue, each_instruction_value_operand, each_terminal_operand,
};
use crate::react_compiler_hir::{
    ArrayElement, ArrayPatternElement, BlockId, HirFunction, IdentifierId, Instruction,
    InstructionId, InstructionKind, InstructionValue, ObjectPropertyKey, ObjectPropertyOrSpread,
    ParamPattern, Pattern, PlaceOrSpread, PrimitiveValue, Terminal,
};
use crate::react_compiler_utils::{CowRadixTree, DenseBitSet};

type Captures = FxHashMap<IdentifierId, FxHashSet<IdentifierId>>;
type PersistentCaptures = CowRadixTree<Rc<FxHashSet<IdentifierId>>>;
type Properties = FxHashMap<Option<String>, Values>;

#[inline]
fn id_key(id: IdentifierId) -> u32 {
    id.index() as u32
}

#[inline]
fn key_id(key: u32) -> IdentifierId {
    IdentifierId::from_usize(key as usize)
}

fn identities_to_set(tree: &CowRadixTree<()>) -> FxHashSet<IdentifierId> {
    let mut set = FxHashSet::default();
    tree.for_each(|k, ()| {
        set.insert(key_id(k));
    });
    set
}

fn captures_to_map(tree: &PersistentCaptures) -> Captures {
    let mut map = Captures::default();
    tree.for_each(|k, set| {
        map.insert(key_id(k), (**set).clone());
    });
    map
}

fn merge_rc_id_set(
    dst: &mut Rc<FxHashSet<IdentifierId>>,
    src: &Rc<FxHashSet<IdentifierId>>,
) -> bool {
    if Rc::ptr_eq(dst, src) || src.iter().all(|id| dst.contains(id)) {
        return false;
    }
    Rc::make_mut(dst).extend(src.iter().copied());
    true
}

fn merge_persistent_captures(dst: &mut PersistentCaptures, src: &PersistentCaptures) -> bool {
    dst.merge_with_fn(src, merge_rc_id_set)
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct Projection {
    object: IdentifierId,
    key: Option<String>,
}

// Parameter member reads retain their source until a caller supplies the object.
// Instruction identities make this graph finite even for cyclic property walks.
type Projections = FxHashMap<IdentifierId, FxHashSet<Projection>>;

#[derive(Clone, PartialEq, Eq)]
struct Arguments {
    elements: Properties,
    length: Option<usize>,
}

impl Default for Arguments {
    fn default() -> Self {
        Self { elements: Properties::default(), length: Some(0) }
    }
}

impl Arguments {
    fn append(&mut self, other: &Self) {
        for (key, values) in &other.elements {
            let key = self.length.and_then(|offset| {
                key.as_ref()?.parse::<usize>().ok()?.checked_add(offset).map(|i| i.to_string())
            });
            self.elements.entry(key).or_default().extend(values);
        }
        self.length = self.length.zip(other.length).and_then(|(a, b)| a.checked_add(b));
    }

    fn merge(&mut self, other: &Self) -> bool {
        let mut changed = merge_properties(&mut self.elements, &other.elements);
        if self.length != other.length && self.length.is_some() {
            self.length = None;
            changed = true;
        }
        changed
    }

    fn skip(mut self, count: usize) -> Self {
        self.elements = self
            .elements
            .into_iter()
            .filter_map(|(key, value)| {
                let key = match key {
                    Some(key) => Some(key.parse::<usize>().ok()?.checked_sub(count)?.to_string()),
                    None => None,
                };
                Some((key, value))
            })
            .collect();
        self.length = self.length.map(|length| length.saturating_sub(count));
        self
    }
}

/// A captured factory is resolved at its caller, where the live callee and its
/// returned-callable summary are available. Instruction identities bound cycles.
#[derive(Clone, Default, PartialEq, Eq)]
struct DeferredCall {
    callees: FxHashSet<IdentifierId>,
    arguments: Arguments,
}

impl DeferredCall {
    fn merge(&mut self, other: &Self) -> bool {
        let old_len = self.callees.len();
        self.callees.extend(&other.callees);
        let callees_changed = self.callees.len() != old_len;
        let args_changed = self.arguments.merge(&other.arguments);
        callees_changed || args_changed
    }
}

type DeferredCalls = FxHashMap<IdentifierId, DeferredCall>;

/// Calls executed by a function are distinct from its returned values. A caller
/// resolves captured or parameter callees before applying nested async effects.
#[derive(Clone, PartialEq, Eq)]
struct Call {
    callees: Values,
    arguments: Option<Arguments>,
}

/// Non-plain parameters are temporaries followed by prologue binding stores.
/// Declaration locations identify those bindings without including body aliases.
fn parameter_bindings(func: &HirFunction, env: &Environment<'_>) -> FxHashSet<IdentifierId> {
    let parameters: Vec<_> = func
        .params
        .iter()
        .map(|param| match param {
            ParamPattern::Place(place) => place.identifier,
            ParamPattern::Spread(spread) => spread.place.identifier,
        })
        .collect();
    let spans: Vec<_> = parameters.iter().filter_map(|&id| env.identifiers[id].span).collect();
    let mut bindings: FxHashSet<_> = parameters.into_iter().collect();
    for instruction in &func.instructions {
        for place in each_instruction_value_lvalue(&instruction.value) {
            if env.identifiers[place.identifier].span.is_some_and(|span| {
                spans
                    .iter()
                    .any(|parameter| parameter.start <= span.start && span.end <= parameter.end)
            }) {
                bindings.insert(place.identifier);
            }
        }
    }
    // Temporary parameter inputs are observed through their initialized bindings.
    // Counting the whole prologue input would include unused sibling properties.
    for param in &func.params {
        match param {
            ParamPattern::Place(place) if place.span.is_none() => {
                bindings.remove(&place.identifier);
            }
            ParamPattern::Spread(spread) => {
                bindings.remove(&spread.place.identifier);
            }
            _ => {}
        }
    }
    bindings
}

/// Preserve capture provenance through local snapshots, including object
/// projections. Instruction identities keep cyclic CFGs finite.
fn propagate_capture_origins(
    func: &HirFunction,
    origins: &mut Captures,
    stop_at: &FxHashSet<IdentifierId>,
) {
    loop {
        let mut changed = false;
        let mut copy = |from, into| {
            if stop_at.contains(&into) {
                return;
            }
            let values = origins.get(&from).cloned().unwrap_or_default();
            let target = origins.entry(into).or_default();
            let old_len = target.len();
            target.extend(values);
            changed |= old_len != target.len();
        };
        for (_, block) in &func.body.blocks {
            for phi in &block.phis {
                for operand in phi.operands.values() {
                    copy(operand.identifier, phi.place.identifier);
                }
            }
            for &id in &block.instructions {
                let instruction = &func.instructions[id.index()];
                let into = instruction.lvalue.identifier;
                match &instruction.value {
                    InstructionValue::LoadLocal { place, .. }
                    | InstructionValue::LoadContext { place, .. }
                        if !stop_at.contains(&place.identifier) =>
                    {
                        copy(place.identifier, into)
                    }
                    InstructionValue::TypeCastExpression { value, .. } => {
                        copy(value.identifier, into)
                    }
                    InstructionValue::PropertyLoad { object, .. }
                    | InstructionValue::ComputedLoad { object, .. } => {
                        copy(object.identifier, into)
                    }
                    InstructionValue::StoreLocal { lvalue, value, .. }
                    | InstructionValue::StoreContext { lvalue, value, .. } => {
                        copy(value.identifier, lvalue.place.identifier);
                        copy(value.identifier, into);
                    }
                    _ => {}
                }
            }
        }
        if !changed {
            break;
        }
    }
}

/// Track binding reads and member observations separately: a saved object keeps
/// its identity before await, but its members are observed after suspension.
fn infer_capture_phases(
    func: &HirFunction,
    invocations: &FxHashMap<InstructionId, Vec<AsyncInvocation>>,
    member_reads: &FxHashMap<IdentifierId, FxHashSet<String>>,
    parameters: &FxHashSet<IdentifierId>,
) -> (FxHashSet<IdentifierId>, FxHashSet<IdentifierId>, FxHashSet<IdentifierId>) {
    const EAGER: u8 = 1;
    const DEFERRED: u8 = 2;
    let contexts: FxHashSet<_> = func
        .context
        .iter()
        .map(|place| place.identifier)
        .chain(parameters.iter().copied())
        .collect();
    let mut eager = FxHashSet::default();
    let mut deferred = FxHashSet::default();
    let mut snapshots = FxHashSet::default();
    if contexts.is_empty() {
        return (eager, deferred, snapshots);
    }
    let mut phases = FxHashMap::default();
    let mut instruction_phases = FxHashMap::default();
    loop {
        let mut changed = false;
        for (&id, block) in &func.body.blocks {
            let mut phase = if id == func.body.entry { EAGER } else { 0 };
            for predecessor in &block.preds {
                phase |= phases.get(predecessor).copied().unwrap_or_default();
            }
            if phase == 0 {
                continue;
            }
            for &id in &block.instructions {
                instruction_phases.insert(id, phase);
                if matches!(func.instructions[id.index()].value, InstructionValue::Await { .. }) {
                    phase = DEFERRED;
                }
            }
            if phases.get(&id) != Some(&phase) {
                phases.insert(id, phase);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let mut origins: Captures =
        contexts.iter().map(|&id| (id, FxHashSet::from_iter([id]))).collect();
    propagate_capture_origins(func, &mut origins, &FxHashSet::default());
    let mut before = Captures::default();
    let mut after = Captures::default();
    for (&id, &phase) in &instruction_phases {
        let instruction = &func.instructions[id.index()];
        if let InstructionValue::LoadContext { place, .. }
        | InstructionValue::LoadLocal { place, .. } = &instruction.value
            && contexts.contains(&place.identifier)
        {
            if phase & EAGER != 0 {
                before.entry(instruction.lvalue.identifier).or_default().insert(place.identifier);
            }
            if phase & DEFERRED != 0 {
                after.entry(instruction.lvalue.identifier).or_default().insert(place.identifier);
            }
        }
    }
    propagate_capture_origins(func, &mut before, &contexts);
    propagate_capture_origins(func, &mut after, &contexts);
    for (&id, &phase) in &instruction_phases {
        for invocation in invocations.get(&id).into_iter().flatten() {
            if phase & EAGER != 0 {
                eager.extend(invocation.eager_captures.intersection(&contexts).copied());
                snapshots.extend(invocation.snapshot_captures.intersection(&contexts).copied());
            }
            if phase & DEFERRED != 0 {
                deferred.extend(invocation.eager_captures.intersection(&contexts).copied());
                deferred.extend(invocation.snapshot_captures.intersection(&contexts).copied());
            }
            deferred.extend(invocation.deferred_captures.intersection(&contexts).copied());
        }
        match &func.instructions[id.index()].value {
            InstructionValue::LoadContext { place, .. }
            | InstructionValue::LoadLocal { place, .. }
                if contexts.contains(&place.identifier)
                    && !member_reads.contains_key(&place.identifier) =>
            {
                if phase & EAGER != 0 {
                    eager.insert(place.identifier);
                }
                if phase & DEFERRED != 0 {
                    deferred.insert(place.identifier);
                }
            }
            InstructionValue::PropertyLoad { object, .. }
            | InstructionValue::ComputedLoad { object, .. }
            | InstructionValue::Destructure { value: object, .. } => {
                for &binding in origins.get(&object.identifier).into_iter().flatten() {
                    if phase & EAGER != 0 {
                        eager.insert(binding);
                    }
                    if phase & DEFERRED != 0 {
                        let saved = before
                            .get(&object.identifier)
                            .is_some_and(|origins| origins.contains(&binding));
                        if saved {
                            snapshots.insert(binding);
                        }
                        if !saved
                            || after
                                .get(&object.identifier)
                                .is_some_and(|origins| origins.contains(&binding))
                        {
                            deferred.insert(binding);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    (eager, deferred, snapshots)
}

/// Refine captures used only through named members. A direct escape, unknown
/// property, or nested closure keeps the whole capture. This lets a returned
/// closure select individual rest arguments without taint from unused siblings.
fn infer_capture_members(
    func: &HirFunction,
    env: &Environment<'_>,
    rest_arguments: bool,
) -> FxHashMap<IdentifierId, FxHashSet<String>> {
    let mut members: FxHashMap<_, FxHashSet<String>> = func
        .context
        .iter()
        .map(|place| place.identifier)
        .chain(parameter_bindings(func, env))
        .map(|id| (id, FxHashSet::default()))
        .collect();
    if members.is_empty() {
        return members;
    }
    let mut origins: Captures =
        members.keys().map(|&id| (id, FxHashSet::from_iter([id]))).collect();
    let mut keys = FxHashMap::default();
    let mut receivers = FxHashMap::default();
    for instruction in &func.instructions {
        match &instruction.value {
            InstructionValue::Primitive { value: PrimitiveValue::String(value), .. } => {
                if let Some(value) = value.as_str() {
                    keys.insert(instruction.lvalue.identifier, value.to_string());
                }
            }
            InstructionValue::Primitive { value: PrimitiveValue::Number(value), .. } => {
                keys.insert(instruction.lvalue.identifier, value.to_string());
            }
            InstructionValue::PropertyLoad { object, property, .. } => {
                if !rest_arguments || property.to_string().parse::<usize>().is_ok() {
                    receivers.insert(instruction.lvalue.identifier, object.identifier);
                }
            }
            InstructionValue::ComputedLoad { object, property, .. }
                if !rest_arguments
                    || keys
                        .get(&property.identifier)
                        .is_some_and(|key| key.parse::<usize>().is_ok()) =>
            {
                receivers.insert(instruction.lvalue.identifier, object.identifier);
            }
            _ => {}
        }
    }
    loop {
        let mut changed = false;
        let mut copy = |from, into| {
            let values = origins.get(&from).cloned().unwrap_or_default();
            let target = origins.entry(into).or_default();
            let old_len = target.len();
            target.extend(values);
            changed |= old_len != target.len();
        };
        for (_, block) in &func.body.blocks {
            for phi in &block.phis {
                for operand in phi.operands.values() {
                    copy(operand.identifier, phi.place.identifier);
                }
            }
            for &id in &block.instructions {
                let instruction = &func.instructions[id.index()];
                match &instruction.value {
                    InstructionValue::LoadLocal { place, .. }
                    | InstructionValue::LoadContext { place, .. } => {
                        copy(place.identifier, instruction.lvalue.identifier)
                    }
                    InstructionValue::TypeCastExpression { value, .. } => {
                        copy(value.identifier, instruction.lvalue.identifier)
                    }
                    InstructionValue::StoreLocal { lvalue, value, .. }
                    | InstructionValue::StoreContext { lvalue, value, .. } => {
                        copy(value.identifier, lvalue.place.identifier);
                        copy(value.identifier, instruction.lvalue.identifier);
                    }
                    _ => {}
                }
            }
        }
        if !changed {
            break;
        }
    }
    let remove = |id, members: &mut FxHashMap<IdentifierId, FxHashSet<String>>| {
        for origin in origins.get(&id).into_iter().flatten() {
            members.remove(origin);
        }
    };
    for instruction in &func.instructions {
        match &instruction.value {
            InstructionValue::PropertyLoad { object, property, .. } => {
                for origin in origins.get(&object.identifier).into_iter().flatten() {
                    if let Some(members) = members.get_mut(origin) {
                        members.insert(property.to_string());
                    }
                }
            }
            InstructionValue::ComputedLoad { object, property, .. } => {
                if let Some(key) = keys.get(&property.identifier) {
                    for origin in origins.get(&object.identifier).into_iter().flatten() {
                        if let Some(members) = members.get_mut(origin) {
                            members.insert(key.clone());
                        }
                    }
                } else {
                    remove(object.identifier, &mut members);
                }
            }
            InstructionValue::LoadLocal { .. }
            | InstructionValue::LoadContext { .. }
            | InstructionValue::StoreLocal { .. }
            | InstructionValue::StoreContext { .. }
            | InstructionValue::TypeCastExpression { .. } => {}
            InstructionValue::FunctionExpression { lowered_func, .. }
            | InstructionValue::ObjectMethod { lowered_func, .. } => {
                for context in &env.functions[lowered_func.func].context {
                    remove(context.identifier, &mut members);
                }
            }
            value => {
                for operand in each_instruction_value_operand(value, env) {
                    if let InstructionValue::MethodCall { receiver, property, .. } = value
                        && operand.identifier == receiver.identifier
                        && receivers.get(&property.identifier) == Some(&receiver.identifier)
                    {
                        continue;
                    }
                    remove(operand.identifier, &mut members);
                }
            }
        }
    }
    for (_, block) in &func.body.blocks {
        for operand in each_terminal_operand(&block.terminal) {
            remove(operand.identifier, &mut members);
        }
    }
    members
}

// Named members include every reaching write to that member. The unknown-key
// bucket is only the fallback for names that have not been written explicitly.
fn merge_properties(into: &mut Properties, other: &Properties) -> bool {
    let mut changed = false;
    let fallback = into.get(&None).cloned().unwrap_or_default();
    for (key, values) in into.iter_mut() {
        if let Some(other) = other.get(key).or_else(|| other.get(&None)) {
            changed |= values.extend(other);
        }
    }
    for (key, values) in other {
        if !into.contains_key(key) {
            let mut values = values.clone();
            values.extend(&fallback);
            into.insert(key.clone(), values);
            changed = true;
        }
    }
    changed
}

fn properties_has_callables(props: &Properties) -> bool {
    props.values().any(Values::has_callables)
}

fn merge_rc_properties(dst: &mut Rc<Properties>, src: &Rc<Properties>) -> bool {
    if Rc::ptr_eq(dst, src) {
        return false;
    }
    if dst == src {
        return false;
    }
    merge_properties(Rc::make_mut(dst), src)
}

pub(super) struct AsyncInvocation {
    pub reassignment: Option<(IdentifierId, Option<Span>)>,
    pub deferred_captures: FxHashSet<IdentifierId>,
    pub snapshot_captures: FxHashSet<IdentifierId>,
    pub eager_captures: FxHashSet<IdentifierId>,
    pub context_values: Rc<Captures>,
}

pub(super) struct AsyncCallables {
    pub identifiers: FxHashSet<IdentifierId>,
    pub invocations: FxHashMap<InstructionId, Vec<AsyncInvocation>>,
    pub returning_callbacks: FxHashMap<InstructionId, FxHashSet<IdentifierId>>,
    pub returned: ReturnedCallables,
    pub pending_before: FxHashMap<InstructionId, AsyncInvocation>,
    pub pending_at_exit: FxHashMap<BlockId, AsyncInvocation>,
}

#[derive(Clone, Default, PartialEq, Eq)]
pub(super) struct ReturnedCallables {
    calls: FxHashMap<InstructionId, Vec<Call>>,
    pub generator: bool,
    pub generator_reassignment: Option<(IdentifierId, Option<Span>)>,
    values: Values,
    external_contexts: FxHashSet<IdentifierId>,
    params: Vec<(IdentifierId, bool)>,
    capture_members: FxHashMap<IdentifierId, FxHashSet<String>>,
    capture_reads: FxHashMap<IdentifierId, FxHashSet<String>>,
    eager_captures: FxHashSet<IdentifierId>,
    deferred_captures: FxHashSet<IdentifierId>,
    snapshot_captures: FxHashSet<IdentifierId>,
    projections: Projections,
    deferred_calls: DeferredCalls,
    parameter_values: Captures,
}

#[derive(Clone, PartialEq, Eq)]
struct CallableMeta {
    is_async: bool,
    deferred_captures: FxHashSet<IdentifierId>,
    snapshot_captures: FxHashSet<IdentifierId>,
    returned: Option<Rc<ReturnedCallables>>,
    capture_members: FxHashMap<IdentifierId, FxHashSet<String>>,
    capture_reads: FxHashMap<IdentifierId, FxHashSet<String>>,
    eager_captures: FxHashSet<IdentifierId>,
    /// `Some(bindings)` when this callable can only ever observe context writes
    /// to `bindings`; `None` when it may transitively observe any context binding.
    watched_bindings: Option<FxHashSet<IdentifierId>>,
}

#[derive(Clone, PartialEq, Eq)]
struct Callable {
    meta: Rc<CallableMeta>,
    generator: bool,
    context_values: PersistentCaptures,
    bound_arguments: Arguments,
}

impl Callable {
    #[inline]
    fn watches_binding(&self, binding: IdentifierId) -> bool {
        self.meta.watched_bindings.as_ref().is_none_or(|watched| watched.contains(&binding))
    }
}

fn merge_rc_callable(dst: &mut Rc<Callable>, src: &Rc<Callable>) -> bool {
    if Rc::ptr_eq(dst, src) {
        return false;
    }
    if dst.bound_arguments == src.bound_arguments && dst.context_values == src.context_values {
        return false;
    }
    let into = Rc::make_mut(dst);
    let args_changed = into.bound_arguments.merge(&src.bound_arguments);
    let ctx_changed = merge_persistent_captures(&mut into.context_values, &src.context_values);
    args_changed || ctx_changed
}

/// Pair each possible function with the live bindings on the paths where
/// that function is selected. Merging another callable must not mix its bindings
/// into this function's captures.
#[derive(Clone, Default, PartialEq, Eq)]
struct Values {
    identities: CowRadixTree<()>,
    contexts: CowRadixTree<Rc<Callable>>,
    iterators: CowRadixTree<Rc<Callable>>,
}

impl Values {
    fn single(identifier: IdentifierId) -> Self {
        let mut identities = CowRadixTree::new();
        identities.insert(id_key(identifier), ());
        Self { identities, contexts: CowRadixTree::new(), iterators: CowRadixTree::new() }
    }

    #[inline]
    fn has_callables(&self) -> bool {
        !self.contexts.is_empty() || !self.iterators.is_empty()
    }

    fn extend(&mut self, other: &Self) -> bool {
        let c1 = self.identities.merge_with(&other.identities, |_, _| false, |_, _| {});
        let c2 = self.contexts.merge_with_fn(&other.contexts, merge_rc_callable);
        let c3 = self.iterators.merge_with_fn(&other.iterators, merge_rc_callable);
        c1 || c2 || c3
    }

    fn update_context(&mut self, binding: IdentifierId, values: &Rc<FxHashSet<IdentifierId>>) {
        let b_key = id_key(binding);
        if !self.contexts.is_empty() {
            let mut keys: SmallVec<[u32; 4]> = SmallVec::new();
            self.contexts.for_each(|k, c| {
                if c.watches_binding(binding)
                    && c.context_values
                        .get(b_key)
                        .is_none_or(|existing| !Rc::ptr_eq(existing, values) && existing != values)
                {
                    keys.push(k);
                }
            });
            for k in keys {
                if let Some(c) = self.contexts.get_mut(k) {
                    Rc::make_mut(c).context_values.insert(b_key, Rc::clone(values));
                }
            }
        }
        if !self.iterators.is_empty() {
            let mut keys: SmallVec<[u32; 4]> = SmallVec::new();
            self.iterators.for_each(|k, c| {
                if c.watches_binding(binding)
                    && c.context_values
                        .get(b_key)
                        .is_none_or(|existing| !Rc::ptr_eq(existing, values) && existing != values)
                {
                    keys.push(k);
                }
            });
            for k in keys {
                if let Some(c) = self.iterators.get_mut(k) {
                    Rc::make_mut(c).context_values.insert(b_key, Rc::clone(values));
                }
            }
        }
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
struct PendingCapture {
    roots: FxHashSet<IdentifierId>,
    snapshots: FxHashSet<IdentifierId>,
    live: bool,
    members: Option<FxHashSet<String>>,
    observed: FxHashSet<IdentifierId>,
    dependencies: FxHashMap<IdentifierId, Option<FxHashSet<String>>>,
}

fn merge_members(into: &mut Option<FxHashSet<String>>, other: &Option<FxHashSet<String>>) -> bool {
    if let Some(into_members) = into {
        if let Some(other) = other {
            let old_len = into_members.len();
            into_members.extend(other.iter().cloned());
            into_members.len() != old_len
        } else {
            *into = None;
            true
        }
    } else {
        false
    }
}

impl PendingCapture {
    fn merge(&mut self, other: &Self) -> bool {
        let mut changed = false;
        let old = self.roots.len();
        self.roots.extend(&other.roots);
        changed |= self.roots.len() != old;
        let old = self.snapshots.len();
        self.snapshots.extend(&other.snapshots);
        changed |= self.snapshots.len() != old;
        if !self.live && other.live {
            self.live = true;
            changed = true;
        }
        changed |= merge_members(&mut self.members, &other.members);
        let old = self.observed.len();
        self.observed.extend(&other.observed);
        changed |= self.observed.len() != old;
        for (&id, members) in &other.dependencies {
            if let Some(into) = self.dependencies.get_mut(&id) {
                changed |= merge_members(into, members);
            } else {
                self.dependencies.insert(id, members.clone());
                changed = true;
            }
        }
        changed
    }
}

fn merge_rc_pending(dst: &mut Rc<PendingCapture>, src: &Rc<PendingCapture>) -> bool {
    if Rc::ptr_eq(dst, src) || dst == src {
        return false;
    }
    Rc::make_mut(dst).merge(src)
}

#[derive(Clone, Default, PartialEq, Eq)]
struct CollectionContents {
    keys: Values,
    values: Values,
}

impl CollectionContents {
    fn extend(&mut self, other: &Self) -> bool {
        let c1 = self.keys.extend(&other.keys);
        let c2 = self.values.extend(&other.values);
        c1 || c2
    }

    #[inline]
    fn has_callables(&self) -> bool {
        self.keys.has_callables() || self.values.has_callables()
    }
}

fn merge_rc_collection(dst: &mut Rc<CollectionContents>, src: &Rc<CollectionContents>) -> bool {
    if Rc::ptr_eq(dst, src) || dst == src {
        return false;
    }
    Rc::make_mut(dst).extend(src)
}

fn merge_rc_deferred_call(dst: &mut Rc<DeferredCall>, src: &Rc<DeferredCall>) -> bool {
    if Rc::ptr_eq(dst, src) || dst == src {
        return false;
    }
    Rc::make_mut(dst).merge(src)
}

fn merge_rc_projections(
    dst: &mut Rc<FxHashSet<Projection>>,
    src: &Rc<FxHashSet<Projection>>,
) -> bool {
    if Rc::ptr_eq(dst, src) || src.iter().all(|p| dst.contains(p)) {
        return false;
    }
    Rc::make_mut(dst).extend(src.iter().cloned());
    true
}

#[derive(Clone, Default, PartialEq, Eq)]
struct CallableState {
    values: CowRadixTree<Values>,
    callable_value_ids: CowRadixTree<()>,
    watch_all_callables: bool,
    watched_by_any_callable: CowRadixTree<()>,
    context_values: PersistentCaptures,
    properties: CowRadixTree<Rc<Properties>>,
    callable_property_ids: CowRadixTree<()>,
    keys: CowRadixTree<Rc<str>>,
    builtin_function_methods: CowRadixTree<Rc<str>>,
    array_lengths: CowRadixTree<usize>,
    arrays: CowRadixTree<()>,
    collections: CowRadixTree<Rc<CollectionContents>>,
    callable_collection_ids: CowRadixTree<()>,
    projections: CowRadixTree<Rc<FxHashSet<Projection>>>,
    deferred_calls: CowRadixTree<Rc<DeferredCall>>,
    pending: CowRadixTree<Rc<PendingCapture>>,
}

impl CallableState {
    #[inline]
    fn register_callable_watches(&mut self, meta: &CallableMeta) {
        if self.watch_all_callables {
            return;
        }
        match &meta.watched_bindings {
            None => self.watch_all_callables = true,
            Some(watched) => {
                for &b in watched {
                    self.watched_by_any_callable.insert(id_key(b), ());
                }
            }
        }
    }

    fn build_callable_contexts(
        &self,
        meta: &CallableMeta,
        extra_captures: Option<&FxHashSet<IdentifierId>>,
    ) -> PersistentCaptures {
        if let Some(watched) = &meta.watched_bindings {
            let mut contexts = PersistentCaptures::new();
            for &b in watched {
                let bk = id_key(b);
                if let Some(vals) = self.context_values.get(bk) {
                    contexts.insert(bk, Rc::clone(vals));
                } else if extra_captures.is_some_and(|ec| ec.contains(&b)) {
                    contexts.insert(bk, Rc::new(FxHashSet::from_iter([b])));
                }
            }
            contexts
        } else {
            let mut contexts = self.context_values.clone();
            for &capture in extra_captures.into_iter().flatten() {
                let cap_key = id_key(capture);
                if !contexts.contains_key(cap_key) {
                    contexts.insert(cap_key, Rc::new(FxHashSet::from_iter([capture])));
                }
            }
            contexts
        }
    }
    #[inline]
    fn set_value(&mut self, identifier: IdentifierId, values: Values) {
        let key = id_key(identifier);
        let has_callables = values.has_callables();
        self.values.insert(key, values);
        if has_callables {
            self.callable_value_ids.insert(key, ());
        } else {
            self.callable_value_ids.remove(key);
        }
    }

    #[inline]
    fn set_properties(&mut self, identifier: IdentifierId, props: Properties) {
        let key = id_key(identifier);
        let has_callables = properties_has_callables(&props);
        self.properties.insert(key, Rc::new(props));
        if has_callables {
            self.callable_property_ids.insert(key, ());
        } else {
            self.callable_property_ids.remove(key);
        }
    }

    #[inline]
    fn set_collection(&mut self, identifier: IdentifierId, contents: CollectionContents) {
        let key = id_key(identifier);
        let has_callables = contents.has_callables();
        self.collections.insert(key, Rc::new(contents));
        if has_callables {
            self.callable_collection_ids.insert(key, ());
        } else {
            self.callable_collection_ids.remove(key);
        }
    }

    fn refresh_capture(&self, capture: &mut PendingCapture) {
        capture.observed.clear();
        capture.dependencies.clear();
        let mut pending: Vec<_> = capture
            .roots
            .iter()
            .chain(&capture.snapshots)
            .map(|&id| (id, capture.members.clone()))
            .collect();
        while let Some((id, mut members)) = pending.pop() {
            let key = id_key(id);
            let mut collection_callback = false;
            if members.as_ref().is_some_and(|members| members.contains("forEach"))
                && !self.properties.get(key).is_some_and(|properties| {
                    properties.contains_key(&Some("forEach".to_string()))
                        || properties.contains_key(&None)
                })
                && let Some(contents) = self.collections.get(key)
            {
                collection_callback = true;
                contents.keys.identities.for_each(|v, ()| pending.push((key_id(v), None)));
                contents.values.identities.for_each(|v, ()| pending.push((key_id(v), None)));
            }
            if self.arrays.contains_key(key)
                && members.as_ref().is_some_and(|members| {
                    members.iter().any(|member| {
                        matches!(
                            member.as_str(),
                            "forEach"
                                | "map"
                                | "flatMap"
                                | "filter"
                                | "find"
                                | "findIndex"
                                | "findLast"
                                | "findLastIndex"
                                | "some"
                                | "every"
                                | "reduce"
                                | "reduceRight"
                                | "sort"
                                | "toSorted"
                        ) && self.properties.get(key).is_some_and(|properties| {
                            !properties.contains_key(&Some(member.clone()))
                        })
                    })
                })
            {
                // Inherited array callback consumers can pass any element to
                // their callback. An own method still selects only that field.
                members = None;
            }
            if let Some(existing) = capture.dependencies.get_mut(&id) {
                if !merge_members(existing, &members) {
                    continue;
                }
            } else {
                capture.dependencies.insert(id, members.clone());
            }
            let callable = self.values.get(key).filter(|values| !values.contexts.is_empty());
            if members.is_none()
                && let Some(callable) = callable
            {
                capture.observed.insert(id);
                callable.contexts.for_each(|k, _| {
                    capture.observed.insert(key_id(k));
                });
                continue;
            }
            let Some(properties) = self.properties.get(key) else {
                if !collection_callback {
                    capture.observed.insert(id);
                }
                continue;
            };
            let mut add = |values: &Values| {
                values.identities.for_each(|v, ()| pending.push((key_id(v), None)));
            };
            if let Some(members) = &members {
                for member in members {
                    if let Some(values) =
                        properties.get(&Some(member.clone())).or_else(|| properties.get(&None))
                    {
                        add(values);
                    }
                }
            } else {
                for values in properties.values() {
                    add(values);
                }
            }
        }
    }

    fn capture(&self, binding: IdentifierId, callable: &Callable) -> PendingCapture {
        let mut capture = PendingCapture {
            roots: callable
                .context_values
                .get(id_key(binding))
                .map_or_else(|| FxHashSet::from_iter([binding]), |s| (**s).clone()),
            members: callable.meta.capture_reads.get(&binding).cloned(),
            ..PendingCapture::default()
        };
        self.refresh_capture(&mut capture);
        capture
    }

    fn invocation(
        &mut self,
        mut callable: Callable,
        arguments: Option<&Arguments>,
    ) -> AsyncInvocation {
        if let Some(arguments) = arguments
            && let Some(summary) = callable.meta.returned.clone()
        {
            let (substitutions, rest) = self.call_substitutions(&callable, &summary, arguments);
            for (&binding, sources) in &summary.parameter_values {
                let mut flattened_rest = false;
                let identities: FxHashSet<IdentifierId> = sources
                    .iter()
                    .flat_map(|&source| {
                        if let Some(elements) = rest.get(&source) {
                            flattened_rest = true;
                            let members = summary.capture_reads.get(&binding);
                            let mut ids = FxHashSet::default();
                            for (key, values) in elements {
                                if key.as_ref().is_none_or(|key| {
                                    members.is_none_or(|members| members.contains(key))
                                }) {
                                    values.identities.for_each(|v, ()| {
                                        ids.insert(key_id(v));
                                    });
                                }
                            }
                            return ids;
                        }
                        self.substitute(
                            source,
                            &substitutions,
                            &summary.projections,
                            &summary.deferred_calls,
                            &rest,
                            &mut FxHashSet::default(),
                        )
                        .map_or_else(
                            || FxHashSet::from_iter([source]),
                            |values| identities_to_set(&values.identities),
                        )
                    })
                    .collect();
                if flattened_rest {
                    Rc::make_mut(&mut callable.meta).capture_reads.remove(&binding);
                }
                callable.context_values.insert(id_key(binding), Rc::new(identities));
            }
            for &(parameter, _) in &summary.params {
                if !summary.parameter_values.contains_key(&parameter)
                    && let Some(values) = substitutions.get(&parameter)
                {
                    callable
                        .context_values
                        .insert(id_key(parameter), Rc::new(identities_to_set(&values.identities)));
                }
                if let Some(elements) = rest.get(&parameter)
                    && let Some(members) = summary.capture_members.get(&parameter)
                {
                    let mut identities = FxHashSet::default();
                    for member in members {
                        if member.parse::<usize>().is_ok() {
                            for values in elements
                                .get(&Some(member.clone()))
                                .into_iter()
                                .chain(elements.get(&None))
                            {
                                values.identities.for_each(|v, ()| {
                                    identities.insert(key_id(v));
                                });
                            }
                        }
                    }
                    callable.context_values.insert(id_key(parameter), Rc::new(identities));
                }
            }
        }
        let mut contexts = captures_to_map(&callable.context_values);
        for &binding in &callable.meta.eager_captures {
            contexts.insert(binding, self.capture(binding, &callable).observed);
        }
        for &binding in callable.meta.deferred_captures.union(&callable.meta.snapshot_captures) {
            let mut capture = self.capture(binding, &callable);
            capture.live = callable.meta.deferred_captures.contains(&binding);
            if callable.meta.snapshot_captures.contains(&binding) {
                capture.snapshots.clone_from(&capture.roots);
                if !capture.live {
                    capture.roots.clear();
                }
            }
            let b_key = id_key(binding);
            if let Some(current) = self.pending.get_mut(b_key) {
                Rc::make_mut(current).merge(&capture);
            } else {
                self.pending.insert(b_key, Rc::new(capture));
            }
        }
        AsyncInvocation {
            reassignment: callable
                .meta
                .returned
                .as_ref()
                .and_then(|summary| summary.generator_reassignment),
            eager_captures: callable.meta.eager_captures.clone(),
            deferred_captures: callable.meta.deferred_captures.clone(),
            snapshot_captures: callable.meta.snapshot_captures.clone(),
            context_values: Rc::new(contexts),
        }
    }

    fn execute_call(
        &mut self,
        call: &Call,
        visiting: &mut FxHashSet<IdentifierId>,
        invocations: &mut Vec<AsyncInvocation>,
    ) {
        let mut entries: SmallVec<[(IdentifierId, Rc<Callable>); 4]> = SmallVec::new();
        call.callees.contexts.for_each(|k, c| {
            entries.push((key_id(k), Rc::clone(c)));
        });
        for (id, callable) in entries {
            if callable.generator || !visiting.insert(id) {
                continue;
            }
            if callable.meta.is_async {
                invocations.push(self.invocation((*callable).clone(), call.arguments.as_ref()));
            } else if let Some(summary) = &callable.meta.returned {
                let empty = Arguments::default();
                let (substitutions, rest) = self.call_substitutions(
                    &callable,
                    summary,
                    call.arguments.as_ref().unwrap_or(&empty),
                );
                for nested in summary.calls.values().flatten() {
                    let callees = self.substitute_values(
                        &nested.callees,
                        summary,
                        &substitutions,
                        &rest,
                        &mut FxHashSet::default(),
                    );
                    let arguments = nested.arguments.as_ref().map(|arguments| Arguments {
                        length: arguments.length,
                        elements: arguments
                            .elements
                            .iter()
                            .map(|(key, values)| {
                                (
                                    key.clone(),
                                    self.substitute_values(
                                        values,
                                        summary,
                                        &substitutions,
                                        &rest,
                                        &mut FxHashSet::default(),
                                    ),
                                )
                            })
                            .collect(),
                    });
                    self.execute_call(&Call { callees, arguments }, visiting, invocations);
                }
            }
            visiting.remove(&id);
        }
    }

    fn pending_observation(&self) -> AsyncInvocation {
        if self.pending.is_empty() {
            return AsyncInvocation {
                reassignment: None,
                eager_captures: FxHashSet::default(),
                deferred_captures: FxHashSet::default(),
                snapshot_captures: FxHashSet::default(),
                context_values: Rc::new(Captures::default()),
            };
        }
        let mut contexts = captures_to_map(&self.context_values);
        let mut deferred_captures = FxHashSet::default();
        self.pending.for_each(|k, capture| {
            let binding = key_id(k);
            deferred_captures.insert(binding);
            contexts.insert(binding, capture.observed.clone());
        });
        AsyncInvocation {
            reassignment: None,
            eager_captures: FxHashSet::default(),
            deferred_captures,
            snapshot_captures: FxHashSet::default(),
            context_values: Rc::new(contexts),
        }
    }

    fn invoked_callbacks(
        &self,
        instruction: &InstructionValue<'_>,
        env: &Environment<'_>,
        require_result_flow: bool,
    ) -> Values {
        let args = match instruction {
            InstructionValue::CallExpression { args, .. }
            | InstructionValue::MethodCall { args, .. } => args,
            _ => return Values::default(),
        };
        let arguments = self.arguments(args);
        let count = arguments.length.unwrap_or_else(|| {
            arguments
                .elements
                .keys()
                .filter_map(|key| key.as_ref()?.parse::<usize>().ok())
                .max()
                .unwrap_or(0)
                + 1
        });
        let mut result = Values::default();
        for index in no_alias_callback_parameters(instruction, env, require_result_flow, count) {
            if let Some(values) = arguments.elements.get(&Some(index.to_string())) {
                result.extend(values);
            }
            if let Some(values) = arguments.elements.get(&None) {
                result.extend(values);
            }
        }
        result
    }

    fn callback_arguments(
        &self,
        instruction: &InstructionValue<'_>,
        env: &Environment<'_>,
    ) -> Option<Arguments> {
        let InstructionValue::MethodCall { receiver, property, .. } = instruction else {
            return None;
        };
        let ty = &env.types[env.identifiers[property.identifier].type_];
        let signature = env.get_function_signature(ty).ok().flatten()?;
        if !matches!(
            signature.canonical_name.as_deref(),
            Some(
                "Array.map"
                    | "Array.flatMap"
                    | "Array.forEach"
                    | "Array.filter"
                    | "Array.every"
                    | "Array.some"
                    | "Array.find"
                    | "Array.findIndex"
                    | "Set.forEach"
                    | "Map.forEach"
            )
        ) {
            return None;
        }
        let mut items = Values::default();
        let mut keys = Values::default();
        let collection_callback =
            matches!(signature.canonical_name.as_deref(), Some("Set.forEach" | "Map.forEach"));
        if collection_callback {
            let recv_values = self.values(receiver.identifier);
            recv_values.identities.for_each(|id, ()| {
                if let Some(contents) = self.collections.get(id) {
                    items.extend(&contents.values);
                    keys.extend(&contents.keys);
                }
            });
        } else {
            for (key, values) in self.properties(receiver.identifier) {
                if key.as_ref().is_none_or(|key| key.parse::<usize>().is_ok()) {
                    items.extend(&values);
                }
            }
        }
        Some(Arguments {
            elements: FxHashMap::from_iter([
                (Some("0".to_string()), items),
                (Some("1".to_string()), keys),
                (Some("2".to_string()), self.values(receiver.identifier)),
            ]),
            length: Some(3),
        })
    }

    fn update_collection(&mut self, instruction: &Instruction<'_>, env: &Environment<'_>) {
        let (callee, args) = match &instruction.value {
            InstructionValue::NewExpression { callee, args, .. } => (callee.identifier, args),
            InstructionValue::MethodCall { property, args, .. } => (property.identifier, args),
            _ => return,
        };
        let ty = &env.types[env.identifiers[callee].type_];
        let Some(signature) = env.get_function_signature(ty).ok().flatten() else { return };
        let arguments = self.arguments(args);
        let argument = |index: usize| {
            let mut values =
                arguments.elements.get(&Some(index.to_string())).cloned().unwrap_or_default();
            if let Some(unknown) = arguments.elements.get(&None) {
                values.extend(unknown);
            }
            values
        };
        match (&instruction.value, signature.canonical_name.as_deref()) {
            (InstructionValue::NewExpression { .. }, Some(name @ ("Set" | "Map"))) => {
                let mut contents = CollectionContents::default();
                let arg0 = argument(0);
                arg0.identities.for_each(|source, ()| {
                    if let Some(existing) = self.collections.get(source) {
                        contents.extend(existing);
                    } else if let Some(properties) = self.properties.get(source) {
                        for (key, item) in properties.iter() {
                            if key.as_ref().is_some_and(|key| key.parse::<usize>().is_err()) {
                                continue;
                            }
                            if name == "Map" {
                                contents.keys.extend(&self.project(item, &Some("0".to_string())));
                                contents.values.extend(&self.project(item, &Some("1".to_string())));
                            } else {
                                contents.keys.extend(item);
                                contents.values.extend(item);
                            }
                        }
                    }
                });
                self.allocate(instruction.lvalue.identifier);
                self.set_collection(instruction.lvalue.identifier, contents);
            }
            (
                InstructionValue::MethodCall { receiver, .. },
                Some(name @ ("Set.add" | "Map.set" | "Set.clear" | "Map.clear")),
            ) => {
                let objects = self.values(receiver.identifier);
                let key = argument(0);
                let value = if name == "Map.set" { argument(1) } else { key.clone() };
                let is_single = objects.identities.has_single_entry();
                let mut object_keys: SmallVec<[u32; 4]> = SmallVec::new();
                objects.identities.for_each(|k, ()| object_keys.push(k));
                for obj_key in object_keys {
                    if let Some(contents_rc) = self.collections.get_mut(obj_key) {
                        let contents = Rc::make_mut(contents_rc);
                        if name.ends_with(".clear") {
                            if is_single {
                                *contents = CollectionContents::default();
                            }
                        } else {
                            contents.keys.extend(&key);
                            contents.values.extend(&value);
                        }
                        if contents.has_callables() {
                            self.callable_collection_ids.insert(obj_key, ());
                        } else {
                            self.callable_collection_ids.remove(obj_key);
                        }
                    }
                }
                self.refresh_pending(&objects, Some(&"forEach".to_string()));
                if matches!(name, "Set.add" | "Map.set") {
                    self.set_value(instruction.lvalue.identifier, objects);
                }
            }
            _ => {}
        }
    }

    #[inline]
    fn values(&self, identifier: IdentifierId) -> Values {
        self.values.get(id_key(identifier)).cloned().unwrap_or_default()
    }

    fn copy(&mut self, from: IdentifierId, into: IdentifierId) {
        let from_key = id_key(from);
        let into_key = id_key(into);
        let vals = self.values.get(from_key).cloned().unwrap_or_default();
        self.set_value(into, vals);
        if let Some(key) = self.keys.get(from_key).cloned() {
            self.keys.insert(into_key, key);
        } else {
            self.keys.remove(into_key);
        }
        if let Some(method) = self.builtin_function_methods.get(from_key).cloned() {
            self.builtin_function_methods.insert(into_key, method);
        } else {
            self.builtin_function_methods.remove(into_key);
        }
    }

    #[inline]
    fn allocate(&mut self, identifier: IdentifierId) {
        self.set_value(identifier, Values::single(identifier));
    }

    fn update_context(&mut self, binding: IdentifierId) {
        let b_key = id_key(binding);
        let values = self
            .values
            .get(b_key)
            .map_or_else(FxHashSet::default, |v| identities_to_set(&v.identities));
        if let Some(mut capture) = self.pending.remove(b_key) {
            if capture.live {
                let c = Rc::make_mut(&mut capture);
                c.roots.clone_from(&values);
                self.refresh_capture(c);
            }
            self.pending.insert(b_key, capture);
        }
        let values_rc = Rc::new(values);
        self.context_values.insert(b_key, Rc::clone(&values_rc));

        if !self.watch_all_callables && !self.watched_by_any_callable.contains_key(b_key) {
            return;
        }

        if !self.callable_value_ids.is_empty() {
            let mut val_keys: SmallVec<[u32; 8]> = SmallVec::new();
            self.callable_value_ids.for_each(|k, ()| val_keys.push(k));
            for k in val_keys {
                if let Some(v) = self.values.get_mut(k) {
                    v.update_context(binding, &values_rc);
                }
            }
        }
        if !self.callable_collection_ids.is_empty() {
            let mut col_keys: SmallVec<[u32; 4]> = SmallVec::new();
            self.callable_collection_ids.for_each(|k, ()| col_keys.push(k));
            for k in col_keys {
                if let Some(contents) = self.collections.get_mut(k) {
                    let c = Rc::make_mut(contents);
                    c.keys.update_context(binding, &values_rc);
                    c.values.update_context(binding, &values_rc);
                }
            }
        }
        if !self.callable_property_ids.is_empty() {
            let mut prop_keys: SmallVec<[u32; 4]> = SmallVec::new();
            self.callable_property_ids.for_each(|k, ()| prop_keys.push(k));
            for k in prop_keys {
                if let Some(props) = self.properties.get_mut(k) {
                    for value in Rc::make_mut(props).values_mut() {
                        if value.has_callables() {
                            value.update_context(binding, &values_rc);
                        }
                    }
                }
            }
        }
    }

    fn merge(&mut self, other: &Self) {
        self.pending.merge_with_fn(&other.pending, merge_rc_pending);
        merge_persistent_captures(&mut self.context_values, &other.context_values);
        self.values.merge_with_fn(&other.values, Values::extend);
        self.callable_value_ids.merge_with(&other.callable_value_ids, |_, _| false, |_, _| {});
        self.watch_all_callables |= other.watch_all_callables;
        if !self.watch_all_callables {
            self.watched_by_any_callable.merge_with(
                &other.watched_by_any_callable,
                |_, _| false,
                |_, _| {},
            );
        }
        self.properties.merge_with_fn(&other.properties, merge_rc_properties);
        self.callable_property_ids.merge_with(
            &other.callable_property_ids,
            |_, _| false,
            |_, _| {},
        );
        self.keys.intersect_eq(&other.keys);
        self.builtin_function_methods.intersect_eq(&other.builtin_function_methods);
        self.array_lengths.intersect_eq(&other.array_lengths);
        self.arrays.merge_with(&other.arrays, |_, _| false, |_, _| {});
        self.collections.merge_with_fn(&other.collections, merge_rc_collection);
        self.callable_collection_ids.merge_with(
            &other.callable_collection_ids,
            |_, _| false,
            |_, _| {},
        );
        self.deferred_calls.merge_with_fn(&other.deferred_calls, merge_rc_deferred_call);
        self.projections.merge_with_fn(&other.projections, merge_rc_projections);
    }

    fn key(&self, property: &ObjectPropertyKey<'_>) -> Option<String> {
        match property {
            ObjectPropertyKey::Identifier { name, .. } | ObjectPropertyKey::String { name, .. } => {
                Some(name.to_string())
            }
            ObjectPropertyKey::Computed { name, .. } => {
                self.keys.get(id_key(name.identifier)).map(|s| s.to_string())
            }
        }
    }

    fn properties(&self, identifier: IdentifierId) -> Properties {
        let mut result = Properties::default();
        if let Some(values) = self.values.get(id_key(identifier)) {
            values.identities.for_each(|object, ()| {
                if let Some(properties) = self.properties.get(object) {
                    merge_properties(&mut result, properties);
                }
            });
        }
        result
    }

    fn load(&mut self, object: IdentifierId, key: Option<String>, into: IdentifierId) {
        let obj_key = id_key(object);
        let into_key = id_key(into);
        let properties = self.properties(object);
        if let Some(key_str) = &key
            && ((matches!(key_str.as_str(), "call" | "apply" | "bind")
                && self.values.get(obj_key).is_some_and(|v| !v.contexts.is_empty()))
                || (key_str == "next"
                    && self.values.get(obj_key).is_some_and(|v| !v.iterators.is_empty())))
            && !properties.contains_key(&Some(key_str.clone()))
            && !properties.contains_key(&None)
        {
            self.builtin_function_methods.insert(into_key, Rc::from(key_str.as_str()));
        } else {
            self.builtin_function_methods.remove(into_key);
        }
        let mut values = if key.is_some() {
            properties.get(&key).or_else(|| properties.get(&None)).cloned().unwrap_or_default()
        } else {
            properties.into_values().fold(Values::default(), |mut result, values| {
                result.extend(&values);
                result
            })
        };
        if !self.projections.is_empty()
            && let Some(obj_vals) = self.values.get(obj_key)
        {
            let mut proj_objs: SmallVec<[IdentifierId; 4]> = SmallVec::new();
            obj_vals.identities.for_each(|k, ()| {
                if self.projections.contains_key(k) {
                    proj_objs.push(key_id(k));
                }
            });
            for obj_id in proj_objs {
                let entry = Projection { object: obj_id, key: key.clone() };
                if let Some(existing) = self.projections.get_mut(into_key) {
                    Rc::make_mut(existing).insert(entry);
                } else {
                    self.projections.insert(into_key, Rc::new(FxHashSet::from_iter([entry])));
                }
                values.identities.insert(into_key, ());
            }
        }
        self.set_value(into, values);
        self.keys.remove(into_key);
    }

    fn invoked(&self, instruction: &InstructionValue<'_>) -> Values {
        match instruction {
            InstructionValue::CallExpression { callee, .. }
            | InstructionValue::NewExpression { callee, .. } => self.values(callee.identifier),
            InstructionValue::MethodCall { receiver, property, .. } => {
                if let Some(method) = self.builtin_function_methods.get(id_key(property.identifier))
                    && method.as_ref() != "bind"
                {
                    let mut values = self.values(receiver.identifier);
                    if method.as_ref() == "next" {
                        let old_iterators = std::mem::take(&mut values.iterators);
                        let mut next_contexts = CowRadixTree::new();
                        old_iterators.for_each(|k, callable| {
                            let mut c = (**callable).clone();
                            c.generator = false;
                            next_contexts.insert(k, Rc::new(c));
                        });
                        values.contexts = next_contexts;
                    }
                    values
                } else {
                    self.values(property.identifier)
                }
            }
            InstructionValue::TaggedTemplateExpression { tag, .. } => self.values(tag.identifier),
            _ => Values::default(),
        }
    }

    fn array_length(&self, values: &Values) -> Option<usize> {
        let mut first: Option<usize> = None;
        let mut mismatch = false;
        values.identities.for_each(|id, ()| {
            if mismatch {
                return;
            }
            match (first, self.array_lengths.get(id).copied()) {
                (_, None) => mismatch = true,
                (None, Some(len)) => first = Some(len),
                (Some(prev), Some(len)) if prev != len => mismatch = true,
                _ => {}
            }
        });
        if mismatch { None } else { first }
    }

    fn arguments(&self, args: &[PlaceOrSpread]) -> Arguments {
        let mut result = Arguments::default();
        for argument in args {
            let next = match argument {
                PlaceOrSpread::Place(place) => Arguments {
                    elements: FxHashMap::from_iter([(
                        Some("0".to_string()),
                        self.values(place.identifier),
                    )]),
                    length: Some(1),
                },
                PlaceOrSpread::Spread(spread) => {
                    let spread_vals = self.values(spread.place.identifier);
                    Arguments {
                        elements: self.properties(spread.place.identifier),
                        length: self.array_length(&spread_vals),
                    }
                }
            };
            result.append(&next);
        }
        result
    }

    fn project(&self, objects: &Values, key: &Option<String>) -> Values {
        let mut result = Values::default();
        objects.identities.for_each(|object, ()| {
            let Some(properties) = self.properties.get(object) else { return };
            if key.is_some() {
                if let Some(values) = properties.get(key).or_else(|| properties.get(&None)) {
                    result.extend(values);
                }
            } else {
                for values in properties.values() {
                    result.extend(values);
                }
            }
        });
        result
    }

    fn substitute(
        &self,
        id: IdentifierId,
        substitutions: &FxHashMap<IdentifierId, Values>,
        projections: &Projections,
        deferred_calls: &DeferredCalls,
        rest_arguments: &FxHashMap<IdentifierId, Properties>,
        visiting: &mut FxHashSet<IdentifierId>,
    ) -> Option<Values> {
        if let Some(values) = substitutions.get(&id) {
            return Some(values.clone());
        }
        if let Some(call) = deferred_calls.get(&id) {
            if !visiting.insert(id) {
                return None;
            }
            let mut callees = Values::default();
            for &callee in &call.callees {
                let selected = self
                    .substitute(
                        callee,
                        substitutions,
                        projections,
                        deferred_calls,
                        rest_arguments,
                        visiting,
                    )
                    .unwrap_or_else(|| self.values(callee));
                callees.extend(&selected);
            }
            let mut arguments = call.arguments.clone();
            for values in arguments.elements.values_mut() {
                let idents: SmallVec<[IdentifierId; 4]> = {
                    let mut v = SmallVec::new();
                    values.identities.for_each(|k, ()| v.push(key_id(k)));
                    v
                };
                for value in idents {
                    if let Some(selected) = self.substitute(
                        value,
                        substitutions,
                        projections,
                        deferred_calls,
                        rest_arguments,
                        visiting,
                    ) {
                        values.identities.remove(id_key(value));
                        values.extend(&selected);
                    }
                }
            }
            let mut result = Values::default();
            callees.contexts.for_each(|_, callable| {
                result.extend(&self.returned_values(callable, &arguments, visiting));
            });
            if callees.contexts.is_empty() {
                result.identities.insert(id_key(id), ());
            }
            visiting.remove(&id);
            return Some(result);
        }
        let sources = projections.get(&id)?;
        if sources.is_empty() || !visiting.insert(id) {
            return None;
        }
        let mut result = Values::default();
        for source in sources {
            if let Some(elements) = rest_arguments.get(&source.object) {
                if source.key.is_some() {
                    if let Some(values) = elements.get(&source.key).or_else(|| elements.get(&None))
                    {
                        result.extend(values);
                    }
                } else {
                    for values in elements.values() {
                        result.extend(values);
                    }
                }
                continue;
            }
            if let Some(objects) = self.substitute(
                source.object,
                substitutions,
                projections,
                deferred_calls,
                rest_arguments,
                visiting,
            ) {
                result.extend(&self.project(&objects, &source.key));
            } else {
                result.identities.insert(id_key(id), ());
            }
        }
        visiting.remove(&id);
        Some(result)
    }

    fn call_substitutions(
        &self,
        callable: &Callable,
        returned: &ReturnedCallables,
        arguments: &Arguments,
    ) -> (FxHashMap<IdentifierId, Values>, FxHashMap<IdentifierId, Properties>) {
        let mut arguments = {
            let mut bound = callable.bound_arguments.clone();
            bound.append(arguments);
            bound
        };
        for values in arguments.elements.values_mut() {
            let idents: SmallVec<[IdentifierId; 4]> = {
                let mut v = SmallVec::new();
                values.identities.for_each(|k, ()| v.push(key_id(k)));
                v
            };
            for identity in idents {
                values.extend(&self.values(identity));
            }
        }
        let mut substitutions = FxHashMap::default();
        let mut rest_arguments = FxHashMap::default();
        for &binding in &returned.external_contexts {
            if let Some(identities) = callable.context_values.get(id_key(binding)) {
                let mut values = Values::default();
                for &id in identities.iter() {
                    values.identities.insert(id_key(id), ());
                    values.extend(&self.values(id));
                }
                substitutions.insert(binding, values);
            }
        }
        for (index, &(parameter, is_rest)) in returned.params.iter().enumerate() {
            if is_rest {
                let elements: Properties = arguments
                    .elements
                    .iter()
                    .filter_map(|(key, value)| {
                        let key = match key {
                            Some(key) => {
                                Some(key.parse::<usize>().ok()?.checked_sub(index)?.to_string())
                            }
                            None => None,
                        };
                        Some((key, value.clone()))
                    })
                    .collect();
                let mut values = Values::default();
                for element in elements.values() {
                    values.extend(element);
                }
                substitutions.insert(parameter, values);
                rest_arguments.insert(parameter, elements);
            } else {
                let mut values =
                    arguments.elements.get(&Some(index.to_string())).cloned().unwrap_or_default();
                if let Some(unknown) = arguments.elements.get(&None) {
                    values.extend(unknown);
                }
                substitutions.insert(parameter, values);
            }
        }
        (substitutions, rest_arguments)
    }

    fn call_arguments(&self, instruction: &Instruction<'_>) -> (Arguments, Option<IdentifierId>) {
        let mut binding = None;
        let arguments = match &instruction.value {
            InstructionValue::CallExpression { args, .. }
            | InstructionValue::NewExpression { args, .. } => self.arguments(args),
            InstructionValue::MethodCall { receiver, property, args, .. } => {
                match self
                    .builtin_function_methods
                    .get(id_key(property.identifier))
                    .map(|s| s.as_ref())
                {
                    Some("bind") => {
                        binding = Some(receiver.identifier);
                        self.arguments(args).skip(1)
                    }
                    Some("call") => self.arguments(args).skip(1),
                    Some("next") => Arguments::default(),
                    Some("apply") => args.get(1).map_or_else(Arguments::default, |argument| {
                        let place = match argument {
                            PlaceOrSpread::Place(place) => place,
                            PlaceOrSpread::Spread(spread) => &spread.place,
                        };
                        let vals = self.values(place.identifier);
                        Arguments {
                            elements: self.properties(place.identifier),
                            length: self.array_length(&vals),
                        }
                    }),
                    _ => self.arguments(args),
                }
            }
            InstructionValue::TaggedTemplateExpression { subexprs, .. } => Arguments {
                elements: subexprs
                    .iter()
                    .enumerate()
                    .map(|(index, place)| {
                        (Some((index + 1).to_string()), self.values(place.identifier))
                    })
                    .collect(),
                length: Some(subexprs.len() + 1),
            },
            _ => Arguments::default(),
        };
        (arguments, binding)
    }

    fn call_result(&mut self, instruction: &Instruction<'_>) {
        let (arguments, binding) = self.call_arguments(instruction);
        let lvalue_id = instruction.lvalue.identifier;
        if let Some(receiver) = binding {
            let mut values = self.values(receiver);
            // Bound arguments snapshot their values. Keep identities here so
            // binding a function to itself cannot build recursive summaries.
            let mut arguments = arguments;
            for values in arguments.elements.values_mut() {
                values.contexts = CowRadixTree::new();
                values.iterators = CowRadixTree::new();
            }
            let mut updated_contexts = CowRadixTree::new();
            values.contexts.for_each(|k, callable| {
                let mut c = (**callable).clone();
                c.bound_arguments.append(&arguments);
                updated_contexts.insert(k, Rc::new(c));
            });
            values.contexts = updated_contexts;
            values.identities = CowRadixTree::new();
            values.identities.insert(id_key(lvalue_id), ());
            self.set_value(lvalue_id, values);
            return;
        }
        let invoked = self.invoked(&instruction.value);
        let mut result = Values::default();
        invoked.contexts.for_each(|_, callable| {
            if callable.generator {
                // Calling a generator snapshots its arguments, but neither runs
                // its body nor observes its live captured bindings yet.
                let mut c = (**callable).clone();
                let mut args_snap = arguments.clone();
                for values in args_snap.elements.values_mut() {
                    values.contexts = CowRadixTree::new();
                    values.iterators = CowRadixTree::new();
                }
                c.bound_arguments.append(&args_snap);
                let lkey = id_key(lvalue_id);
                let mut iterator = Values::single(lvalue_id);
                iterator.iterators.insert(lkey, Rc::new(c));
                result.extend(&iterator);
                return;
            }
            result.extend(&self.returned_values(callable, &arguments, &mut FxHashSet::default()));
        });
        if !self.projections.is_empty() {
            let mut callees = FxHashSet::default();
            invoked.identities.for_each(|k, ()| {
                if self.projections.contains_key(k) {
                    callees.insert(key_id(k));
                }
            });
            if !callees.is_empty() {
                let lkey = id_key(lvalue_id);
                self.deferred_calls.insert(lkey, Rc::new(DeferredCall { callees, arguments }));
                if !self.projections.contains_key(lkey) {
                    self.projections.insert(lkey, Rc::new(FxHashSet::default()));
                }
                result.identities.insert(lkey, ());
            }
        }
        self.set_value(lvalue_id, result);
    }

    fn returned_values(
        &self,
        callable: &Callable,
        arguments: &Arguments,
        visiting: &mut FxHashSet<IdentifierId>,
    ) -> Values {
        // Async calls produce promises, not the eventual returned callable.
        if callable.meta.is_async {
            return Values::default();
        }
        let Some(returned) = &callable.meta.returned else {
            return Values::default();
        };
        let (substitutions, rest_arguments) =
            self.call_substitutions(callable, returned, arguments);
        self.substitute_values(
            &returned.values,
            returned,
            &substitutions,
            &rest_arguments,
            visiting,
        )
    }

    fn substitute_values(
        &self,
        original: &Values,
        returned: &ReturnedCallables,
        substitutions: &FxHashMap<IdentifierId, Values>,
        rest_arguments: &FxHashMap<IdentifierId, Properties>,
        visiting: &mut FxHashSet<IdentifierId>,
    ) -> Values {
        let mut values = original.clone();
        // Returning a parameter snapshots the selected callable; a newly
        // returned closure retains the caller's live binding information.
        original.identities.for_each(|k, ()| {
            let identity = key_id(k);
            if let Some(selected) = self.substitute(
                identity,
                substitutions,
                &returned.projections,
                &returned.deferred_calls,
                rest_arguments,
                visiting,
            ) {
                values.identities.remove(k);
                values.extend(&selected);
            }
        });
        let update_closure_tree =
            |tree: &mut CowRadixTree<Rc<Callable>>, visiting: &mut FxHashSet<IdentifierId>| {
                if tree.is_empty() {
                    return;
                }
                let mut next_tree = CowRadixTree::new();
                tree.for_each(|k, closure| {
                    let mut updated = (**closure).clone();
                    let mut next_ctx = PersistentCaptures::new();
                    closure.context_values.for_each(|bk, cur_vals| {
                        let binding = key_id(bk);
                        if returned.external_contexts.contains(&binding)
                            && let Some(current) = substitutions.get(&binding)
                        {
                            next_ctx.insert(bk, Rc::new(identities_to_set(&current.identities)));
                        } else {
                            let mut new_set = FxHashSet::default();
                            for &value in cur_vals.iter() {
                                if let Some(elements) = rest_arguments.get(&value)
                                    && let Some(members) =
                                        closure.meta.capture_members.get(&binding)
                                {
                                    for member in members {
                                        if member.parse::<usize>().is_ok() {
                                            for elem_val in elements
                                                .get(&Some(member.clone()))
                                                .into_iter()
                                                .chain(elements.get(&None))
                                            {
                                                elem_val.identities.for_each(|v, ()| {
                                                    new_set.insert(key_id(v));
                                                });
                                            }
                                        }
                                    }
                                    continue;
                                }
                                if let Some(sub_vals) = self.substitute(
                                    value,
                                    substitutions,
                                    &returned.projections,
                                    &returned.deferred_calls,
                                    rest_arguments,
                                    visiting,
                                ) {
                                    sub_vals.identities.for_each(|v, ()| {
                                        new_set.insert(key_id(v));
                                    });
                                } else {
                                    new_set.insert(value);
                                }
                            }
                            next_ctx.insert(bk, Rc::new(new_set));
                        }
                    });
                    updated.context_values = next_ctx;
                    next_tree.insert(k, Rc::new(updated));
                });
                *tree = next_tree;
            };
        update_closure_tree(&mut values.contexts, visiting);
        update_closure_tree(&mut values.iterators, visiting);
        values
    }

    fn store(&mut self, object: IdentifierId, key: Option<String>, values: Values) {
        let objects = self.values(object);
        let definite = objects.identities.has_single_entry() && key.is_some();
        let mut obj_keys: SmallVec<[u32; 4]> = SmallVec::new();
        objects.identities.for_each(|k, ()| obj_keys.push(k));
        let val_has_callables = values.has_callables();
        for obj_key in obj_keys {
            self.array_lengths.remove(obj_key);
            let mut props =
                self.properties.get(obj_key).map_or_else(Properties::default, |p| (**p).clone());
            if key.is_none() {
                for property in props.values_mut() {
                    property.extend(&values);
                }
                props.entry(None).or_default().extend(&values);
            } else if definite {
                props.insert(key.clone(), values.clone());
            } else {
                let fallback = props.get(&None).cloned().unwrap_or_default();
                props.entry(key.clone()).or_insert(fallback).extend(&values);
            }
            let has_callables = if val_has_callables {
                true
            } else if definite {
                properties_has_callables(&props)
            } else {
                self.callable_property_ids.contains_key(obj_key)
            };
            self.properties.insert(obj_key, Rc::new(props));
            if has_callables {
                self.callable_property_ids.insert(obj_key, ());
            } else {
                self.callable_property_ids.remove(obj_key);
            }
        }
        self.refresh_pending(&objects, key.as_ref());
    }

    fn refresh_pending(&mut self, objects: &Values, key: Option<&String>) {
        if self.pending.is_empty() {
            return;
        }
        // Update only pending reads touched by this write. Recomputing every
        // capture after a CFG join would mix in stores from non-invoking paths.
        let mut affected: SmallVec<[u32; 4]> = SmallVec::new();
        self.pending.for_each(|binding, capture| {
            let mut matched = false;
            objects.identities.for_each(|obj_key, ()| {
                if matched {
                    return;
                }
                if capture.dependencies.get(&key_id(obj_key)).is_some_and(|members| {
                    key.is_none_or(|key| {
                        members.as_ref().is_none_or(|members| members.contains(key))
                    })
                }) {
                    matched = true;
                }
            });
            if matched {
                affected.push(binding);
            }
        });
        for binding in affected {
            let mut capture = self.pending.remove(binding).unwrap();
            self.refresh_capture(Rc::make_mut(&mut capture));
            self.pending.insert(binding, capture);
        }
    }

    fn destructure(&mut self, pattern: &Pattern<'_>, source: IdentifierId) {
        match pattern {
            Pattern::Object(pattern) => {
                let mut excluded = FxHashSet::default();
                for property in &pattern.properties {
                    match property {
                        ObjectPropertyOrSpread::Property(property) => {
                            let key = self.key(&property.key);
                            if let Some(key) = &key {
                                excluded.insert(key.clone());
                            }
                            self.load(source, key, property.place.identifier);
                        }
                        ObjectPropertyOrSpread::Spread(spread) => {
                            let mut properties = self.properties(source);
                            properties.retain(|key, _| {
                                key.as_ref().is_none_or(|key| !excluded.contains(key))
                            });
                            self.allocate(spread.place.identifier);
                            self.set_properties(spread.place.identifier, properties);
                        }
                    }
                }
            }
            Pattern::Array(pattern) => {
                for (index, element) in pattern.items.iter().enumerate() {
                    match element {
                        ArrayPatternElement::Place(place) => {
                            self.load(source, Some(index.to_string()), place.identifier)
                        }
                        ArrayPatternElement::Spread(spread) => {
                            let properties = self
                                .properties(source)
                                .into_iter()
                                .filter_map(|(key, values)| {
                                    let key = match key {
                                        Some(key) => Some(
                                            key.parse::<usize>()
                                                .ok()?
                                                .checked_sub(index)?
                                                .to_string(),
                                        ),
                                        None => None,
                                    };
                                    Some((key, values))
                                })
                                .collect();
                            self.allocate(spread.place.identifier);
                            self.set_properties(spread.place.identifier, properties);
                        }
                        ArrayPatternElement::Hole => {}
                    }
                }
            }
        }
    }

    fn apply(
        &mut self,
        instruction: &Instruction<'_>,
        hoisted: &FxHashMap<IdentifierId, IdentifierId>,
        captured_contexts: &Captures,
        callable_metas: &FxHashMap<IdentifierId, Rc<CallableMeta>>,
        captured_bindings: &FxHashSet<IdentifierId>,
        used_ids: &FxHashSet<IdentifierId>,
    ) {
        let id = instruction.lvalue.identifier;
        let id_k = id_key(id);
        match &instruction.value {
            InstructionValue::FunctionExpression { .. } | InstructionValue::ObjectMethod { .. } => {
                let meta = Rc::clone(&callable_metas[&id]);
                self.register_callable_watches(&meta);
                let contexts = self.build_callable_contexts(&meta, captured_contexts.get(&id));
                let generator = meta.returned.as_ref().is_some_and(|s| s.generator);
                let callable = Rc::new(Callable {
                    meta,
                    generator,
                    context_values: contexts,
                    bound_arguments: Arguments::default(),
                });
                let mut vals = Values::single(id);
                vals.contexts.insert(id_k, callable);
                self.set_value(id, vals);
            }
            InstructionValue::Primitive { value, .. } => {
                let key = match value {
                    PrimitiveValue::String(value) => value.as_str().map(Rc::<str>::from),
                    PrimitiveValue::Number(value) => Some(Rc::<str>::from(value.to_string())),
                    PrimitiveValue::BigInt { value, .. } => Some(Rc::<str>::from(value.as_str())),
                    PrimitiveValue::Boolean(value) => Some(Rc::<str>::from(value.to_string())),
                    PrimitiveValue::Null => Some(Rc::<str>::from("null")),
                    PrimitiveValue::Undefined => Some(Rc::<str>::from("undefined")),
                };
                if let Some(key) = key {
                    self.keys.insert(id_k, key);
                } else {
                    self.keys.remove(id_k);
                }
                self.set_value(id, Values::default());
            }
            InstructionValue::LoadLocal { place, .. }
            | InstructionValue::LoadContext { place, .. } => self.copy(place.identifier, id),
            InstructionValue::TypeCastExpression { value, .. } => self.copy(value.identifier, id),
            InstructionValue::StoreLocal { lvalue, value, .. }
            | InstructionValue::StoreContext { lvalue, value, .. } => {
                if matches!(instruction.value, InstructionValue::StoreContext { .. })
                    && lvalue.kind == InstructionKind::Function
                    && hoisted.contains_key(&lvalue.place.identifier)
                {
                    return;
                }
                self.copy(value.identifier, lvalue.place.identifier);
                if used_ids.contains(&id) {
                    self.copy(value.identifier, id);
                }
                if matches!(instruction.value, InstructionValue::StoreContext { .. })
                    || captured_bindings.contains(&lvalue.place.identifier)
                {
                    self.update_context(lvalue.place.identifier);
                }
            }
            InstructionValue::DeclareContext { lvalue, .. } => {
                if lvalue.kind == InstructionKind::HoistedFunction
                    && let Some(&value) = hoisted.get(&lvalue.place.identifier)
                {
                    let meta = Rc::clone(&callable_metas[&value]);
                    self.register_callable_watches(&meta);
                    let contexts = self.build_callable_contexts(&meta, None);
                    let generator = meta.returned.as_ref().is_some_and(|s| s.generator);
                    let mut values = Values::single(value);
                    values.contexts.insert(
                        id_key(value),
                        Rc::new(Callable {
                            meta,
                            generator,
                            context_values: contexts,
                            bound_arguments: Arguments::default(),
                        }),
                    );
                    self.set_value(lvalue.place.identifier, values);
                } else {
                    self.set_value(lvalue.place.identifier, Values::default());
                }
                self.keys.remove(id_key(lvalue.place.identifier));
                self.update_context(lvalue.place.identifier);
            }
            InstructionValue::ObjectExpression { properties, .. } => {
                self.allocate(id);
                self.set_properties(id, Properties::default());
                for property in properties {
                    match property {
                        ObjectPropertyOrSpread::Property(property) => {
                            self.store(
                                id,
                                self.key(&property.key),
                                self.values(property.place.identifier),
                            );
                        }
                        ObjectPropertyOrSpread::Spread(spread) => {
                            let mut properties = self.properties(spread.place.identifier);
                            if let Some(values) = properties.remove(&None) {
                                self.store(id, None, values);
                            }
                            for (key, values) in properties {
                                self.store(id, key, values);
                            }
                        }
                    }
                }
            }
            InstructionValue::ArrayExpression { elements, .. } => {
                self.allocate(id);
                self.arrays.insert(id_k, ());
                let mut contents = Arguments::default();
                for element in elements {
                    let next = match element {
                        ArrayElement::Place(place) => Arguments {
                            elements: FxHashMap::from_iter([(
                                Some("0".to_string()),
                                self.values(place.identifier),
                            )]),
                            length: Some(1),
                        },
                        ArrayElement::Spread(spread) => {
                            let spread_vals = self.values(spread.place.identifier);
                            Arguments {
                                elements: self.properties(spread.place.identifier),
                                length: self.array_length(&spread_vals),
                            }
                        }
                        ArrayElement::Hole => {
                            Arguments { elements: Properties::default(), length: Some(1) }
                        }
                    };
                    contents.append(&next);
                }
                self.set_properties(id, contents.elements);
                if let Some(length) = contents.length {
                    self.array_lengths.insert(id_k, length);
                } else {
                    self.array_lengths.remove(id_k);
                }
            }
            InstructionValue::PropertyLoad { object, property, .. } => {
                self.load(object.identifier, Some(property.to_string()), id)
            }
            InstructionValue::ComputedLoad { object, property, .. } => {
                let key = self.keys.get(id_key(property.identifier)).map(|s| s.to_string());
                self.load(object.identifier, key, id)
            }
            InstructionValue::PropertyStore { object, property, value, .. } => self.store(
                object.identifier,
                Some(property.to_string()),
                self.values(value.identifier),
            ),
            InstructionValue::ComputedStore { object, property, value, .. } => {
                let key = self.keys.get(id_key(property.identifier)).map(|s| s.to_string());
                self.store(object.identifier, key, self.values(value.identifier))
            }
            InstructionValue::PropertyDelete { object, property, .. } => {
                self.store(object.identifier, Some(property.to_string()), Values::default())
            }
            InstructionValue::ComputedDelete { object, property, .. } => {
                let key = self.keys.get(id_key(property.identifier)).map(|s| s.to_string());
                self.store(object.identifier, key, Values::default())
            }
            InstructionValue::Destructure { lvalue, value, .. } => {
                self.destructure(&lvalue.pattern, value.identifier);
                self.copy(value.identifier, id);
            }
            InstructionValue::PrefixUpdateContext { lvalue, .. }
            | InstructionValue::PostfixUpdateContext { lvalue, .. } => {
                self.set_value(lvalue.identifier, Values::default());
                self.keys.remove(id_key(lvalue.identifier));
                self.update_context(lvalue.identifier);
            }
            InstructionValue::CallExpression { .. }
            | InstructionValue::NewExpression { .. }
            | InstructionValue::MethodCall { .. }
            | InstructionValue::TaggedTemplateExpression { .. } => self.call_result(instruction),
            _ => {}
        }
    }
}

/// Returns `true` when every `Terminal::Return` in `func` returns a temporary
/// defined solely by `InstructionValue::Primitive` (so its returned `Values`
/// is provably empty when no async/generator callable exists).
fn returns_only_primitives(func: &HirFunction) -> bool {
    let mut return_ids: SmallVec<[IdentifierId; 4]> = SmallVec::new();
    for block in func.body.blocks.values() {
        if let Terminal::Return { value, .. } = &block.terminal {
            return_ids.push(value.identifier);
        }
    }
    if return_ids.is_empty() {
        return true;
    }
    for param in &func.params {
        let pid = match param {
            ParamPattern::Place(p) => p.identifier,
            ParamPattern::Spread(s) => s.place.identifier,
        };
        if return_ids.contains(&pid) {
            return false;
        }
    }
    for ctx in &func.context {
        if return_ids.contains(&ctx.identifier) {
            return false;
        }
    }
    for block in func.body.blocks.values() {
        for phi in &block.phis {
            if return_ids.contains(&phi.place.identifier) {
                return false;
            }
        }
    }
    for &ret_id in &return_ids {
        let mut saw_primitive = false;
        for instr in &func.instructions {
            if instr.lvalue.identifier == ret_id {
                if matches!(instr.value, InstructionValue::Primitive { .. }) {
                    saw_primitive = true;
                } else {
                    return false;
                }
            }
            for lv in each_instruction_value_lvalue(&instr.value) {
                if lv.identifier == ret_id {
                    return false;
                }
            }
        }
        if !saw_primitive {
            return false;
        }
    }
    true
}

/// Conservatively identify bindings that may hold a local closure or an object
/// into which a local closure could be stored. Bindings NOT in this set can never
/// transitively reach another context variable's value via `captured_contexts`.
fn compute_may_hold_closure(func: &HirFunction, env: &Environment<'_>) -> FxHashSet<IdentifierId> {
    let mut prim_lvalues: FxHashSet<IdentifierId> = FxHashSet::default();
    for instr in &func.instructions {
        if matches!(
            instr.value,
            InstructionValue::Primitive { .. }
                | InstructionValue::BinaryExpression { .. }
                | InstructionValue::UnaryExpression { .. }
                | InstructionValue::JSXText { .. }
                | InstructionValue::TemplateLiteral { .. }
        ) {
            prim_lvalues.insert(instr.lvalue.identifier);
        }
    }

    let mut may_hold: FxHashSet<IdentifierId> = FxHashSet::default();
    let mut load_origin: FxHashMap<IdentifierId, IdentifierId> = FxHashMap::default();
    let resolve_origin = |id: IdentifierId, map: &FxHashMap<IdentifierId, IdentifierId>| {
        let mut cur = id;
        let mut steps = 0;
        while let Some(&next) = map.get(&cur) {
            cur = next;
            steps += 1;
            if steps > 16 {
                break;
            }
        }
        cur
    };

    for block in func.body.blocks.values() {
        for phi in &block.phis {
            if phi.operands.values().any(|op| !prim_lvalues.contains(&op.identifier)) {
                may_hold.insert(phi.place.identifier);
            }
        }
        for &iid in &block.instructions {
            let instr = &func.instructions[iid.index()];
            match &instr.value {
                InstructionValue::LoadLocal { place, .. }
                | InstructionValue::LoadContext { place, .. } => {
                    load_origin.insert(instr.lvalue.identifier, place.identifier);
                }
                InstructionValue::TypeCastExpression { value, .. } => {
                    load_origin.insert(instr.lvalue.identifier, value.identifier);
                }
                InstructionValue::StoreLocal { lvalue, value, .. }
                | InstructionValue::StoreContext { lvalue, value, .. } => {
                    if !prim_lvalues.contains(&value.identifier) {
                        may_hold.insert(lvalue.place.identifier);
                        may_hold.insert(instr.lvalue.identifier);
                    }
                }
                InstructionValue::Destructure { .. } => {
                    for lv in each_instruction_value_lvalue(&instr.value) {
                        may_hold.insert(lv.identifier);
                    }
                    may_hold.insert(instr.lvalue.identifier);
                }
                InstructionValue::PropertyLoad { .. }
                | InstructionValue::ComputedLoad { .. }
                | InstructionValue::BinaryExpression { .. }
                | InstructionValue::UnaryExpression { .. }
                | InstructionValue::JsxExpression { .. }
                | InstructionValue::JsxFragment { .. }
                | InstructionValue::TemplateLiteral { .. }
                | InstructionValue::DeclareLocal { .. }
                | InstructionValue::DeclareContext { .. }
                | InstructionValue::PrefixUpdateLocal { .. }
                | InstructionValue::PostfixUpdateLocal { .. }
                | InstructionValue::PrefixUpdateContext { .. }
                | InstructionValue::PostfixUpdateContext { .. }
                | InstructionValue::Primitive { .. }
                | InstructionValue::JSXText { .. }
                | InstructionValue::LoadGlobal { .. }
                | InstructionValue::FunctionExpression { .. }
                | InstructionValue::ObjectMethod { .. } => {}
                other => {
                    for op in each_instruction_value_operand(other, env) {
                        let root = resolve_origin(op.identifier, &load_origin);
                        may_hold.insert(root);
                        may_hold.insert(op.identifier);
                    }
                }
            }
        }
    }
    may_hold
}

/// Collect every `IdentifierId` read as an operand anywhere in `func`.
fn collect_used_operand_ids(func: &HirFunction, env: &Environment<'_>) -> FxHashSet<IdentifierId> {
    let mut used = FxHashSet::default();
    for block in func.body.blocks.values() {
        for phi in &block.phis {
            for op in phi.operands.values() {
                used.insert(op.identifier);
            }
        }
        for &iid in &block.instructions {
            let instr = &func.instructions[iid.index()];
            for op in each_instruction_value_operand(&instr.value, env) {
                used.insert(op.identifier);
            }
        }
        for op in each_terminal_operand(&block.terminal) {
            used.insert(op.identifier);
        }
    }
    used
}

/// Precompute immutable `CallableMeta` (including demand-driven `watched_bindings`)
/// once per local `FunctionExpression`/`ObjectMethod` in `func`.
fn build_callable_metas(
    func: &HirFunction,
    async_functions: &FxHashSet<IdentifierId>,
    captured_contexts: &Captures,
    hoisted: &FxHashMap<IdentifierId, IdentifierId>,
    function_returns: &FxHashMap<IdentifierId, ReturnedCallables>,
    may_hold_closure: &FxHashSet<IdentifierId>,
) -> FxHashMap<IdentifierId, Rc<CallableMeta>> {
    let mut fn_ids: FxHashSet<IdentifierId> = FxHashSet::default();
    for instr in &func.instructions {
        if matches!(
            instr.value,
            InstructionValue::FunctionExpression { .. } | InstructionValue::ObjectMethod { .. }
        ) {
            fn_ids.insert(instr.lvalue.identifier);
        }
    }
    fn_ids.extend(hoisted.values().copied());

    let mut metas = FxHashMap::with_capacity_and_hasher(fn_ids.len(), Default::default());
    for id in fn_ids {
        let summary = function_returns.get(&id);
        let is_async = async_functions.contains(&id);
        let eager_captures = summary.map_or_default(|s| s.eager_captures.clone());
        let deferred_captures = summary.map_or_default(|s| s.deferred_captures.clone());
        let snapshot_captures = summary.map_or_default(|s| s.snapshot_captures.clone());

        let has_complex_summary = summary.is_some_and(|s| {
            !s.values.contexts.is_empty()
                || !s.values.iterators.is_empty()
                || !s.values.identities.is_empty()
                || !s.projections.is_empty()
                || !s.deferred_calls.is_empty()
                || !s.calls.is_empty()
        });

        let watched_bindings = if has_complex_summary {
            None
        } else {
            let mut direct = FxHashSet::default();
            if let Some(caps) = captured_contexts.get(&id) {
                direct.extend(caps.iter().copied());
            }
            direct.extend(eager_captures.iter().copied());
            direct.extend(deferred_captures.iter().copied());
            direct.extend(snapshot_captures.iter().copied());
            if let Some(s) = summary {
                direct.extend(s.external_contexts.iter().copied());
                direct.extend(s.parameter_values.keys().copied());
            }
            if direct.iter().any(|b| may_hold_closure.contains(b)) { None } else { Some(direct) }
        };

        metas.insert(
            id,
            Rc::new(CallableMeta {
                is_async,
                deferred_captures,
                snapshot_captures,
                returned: summary.cloned().map(Rc::new),
                capture_members: summary.map_or_default(|s| s.capture_members.clone()),
                capture_reads: summary.map_or_default(|s| s.capture_reads.clone()),
                eager_captures,
                watched_bindings,
            }),
        );
    }
    metas
}

/// Resolve async identity at each value-producing instruction. Heap properties
/// use reaching values across the CFG: a load snapshots the value before later
/// writes, and a definite store replaces the old member. Containment never makes
/// a container itself callable.
pub(super) fn infer_async_callable_contexts(
    func: &HirFunction,
    async_functions: &FxHashSet<IdentifierId>,
    captured_contexts: &Captures,
    hoisted: &FxHashMap<IdentifierId, IdentifierId>,
    function_returns: &FxHashMap<IdentifierId, ReturnedCallables>,
    env: &Environment<'_>,
) -> AsyncCallables {
    let mut result = AsyncCallables {
        identifiers: FxHashSet::default(),
        invocations: FxHashMap::default(),
        returning_callbacks: FxHashMap::default(),
        returned: ReturnedCallables::default(),
        pending_before: FxHashMap::default(),
        pending_at_exit: FxHashMap::default(),
    };

    // Early exit when no async/generator function exists anywhere in the component
    // and no returning no-alias callback call needs callback-result tracking.
    let has_any_async_or_generator = func.is_async
        || func.generator
        || !async_functions.is_empty()
        || env.functions.iter().any(|f| f.is_async || f.generator);
    if !has_any_async_or_generator {
        let has_returning_no_alias = func.instructions.iter().any(|instr| {
            let arg_count = match &instr.value {
                InstructionValue::CallExpression { args, .. }
                | InstructionValue::MethodCall { args, .. } => args.len(),
                _ => return false,
            };
            !no_alias_callback_parameters(&instr.value, env, true, arg_count).is_empty()
        });
        if !has_returning_no_alias {
            let is_top_level = !env.functions.iter().any(|f| std::ptr::eq(f, func));
            if is_top_level || returns_only_primitives(func) {
                return result;
            }
        }
    }

    let num_blocks = func.body.blocks.len();
    if num_blocks == 0 {
        return result;
    }

    let parameters = parameter_bindings(func, env);
    let captured_bindings: FxHashSet<IdentifierId> =
        captured_contexts.values().flatten().copied().collect();
    let may_hold_closure = compute_may_hold_closure(func, env);
    let used_ids = collect_used_operand_ids(func, env);
    let callable_metas = build_callable_metas(
        func,
        async_functions,
        captured_contexts,
        hoisted,
        function_returns,
        &may_hold_closure,
    );

    // Compact 0..num_blocks representation (avoids sizing by `env.next_block_id_counter`).
    let block_ids: SmallVec<[BlockId; 16]> = func.body.blocks.keys().copied().collect();
    let mut block_preds: Vec<SmallVec<[usize; 2]>> = vec![SmallVec::new(); num_blocks];
    let mut block_all_deps: Vec<SmallVec<[usize; 2]>> = vec![SmallVec::new(); num_blocks];
    let mut block_succs: Vec<SmallVec<[usize; 2]>> = vec![SmallVec::new(); num_blocks];
    let mut has_back_edge = false;

    for (b_idx, (_, block)) in func.body.blocks.iter().enumerate() {
        for pred_id in &block.preds {
            if let Some(p_idx) = func.body.blocks.get_index_of(pred_id) {
                block_preds[b_idx].push(p_idx);
                if !block_all_deps[b_idx].contains(&p_idx) {
                    block_all_deps[b_idx].push(p_idx);
                }
                if !block_succs[p_idx].contains(&b_idx) {
                    block_succs[p_idx].push(b_idx);
                }
                if p_idx >= b_idx {
                    has_back_edge = true;
                }
            }
        }
        for phi in &block.phis {
            for pred_id in phi.operands.keys() {
                if let Some(p_idx) = func.body.blocks.get_index_of(pred_id) {
                    if !block_all_deps[b_idx].contains(&p_idx) {
                        block_all_deps[b_idx].push(p_idx);
                    }
                    if !block_succs[p_idx].contains(&b_idx) {
                        block_succs[p_idx].push(b_idx);
                    }
                    if p_idx >= b_idx {
                        has_back_edge = true;
                    }
                }
            }
        }
    }

    let make_initial_state = || {
        let mut state = CallableState::default();
        for place in func.context.iter().chain(func.params.iter().map(|param| match param {
            ParamPattern::Place(place) => place,
            ParamPattern::Spread(spread) => &spread.place,
        })) {
            let p_key = id_key(place.identifier);
            state.allocate(place.identifier);
            state.projections.insert(p_key, Rc::new(FxHashSet::default()));
            state.context_values.insert(p_key, Rc::new(FxHashSet::from_iter([place.identifier])));
        }
        state
    };

    let mut states: Vec<Option<CallableState>> = vec![None; num_blocks];

    let process_block = |b_idx: usize,
                         states: &[Option<CallableState>],
                         result: &mut AsyncCallables|
     -> CallableState {
        let block_id = block_ids[b_idx];
        let block = &func.body.blocks[&block_id];
        let mut pred_states = block_preds[b_idx].iter().filter_map(|&p| states[p].as_ref());
        let mut state = pred_states.next().cloned().unwrap_or_else(make_initial_state);
        for predecessor in pred_states {
            state.merge(predecessor);
        }
        for phi in &block.phis {
            let mut values = Values::default();
            let mut keys: SmallVec<[Option<&Rc<str>>; 4]> = SmallVec::new();
            for (predecessor, operand) in &phi.operands {
                if let Some(p_idx) = func.body.blocks.get_index_of(predecessor)
                    && let Some(pred_state) = &states[p_idx]
                {
                    if let Some(op_vals) = pred_state.values.get(id_key(operand.identifier)) {
                        values.extend(op_vals);
                    }
                    keys.push(pred_state.keys.get(id_key(operand.identifier)));
                }
            }
            state.set_value(phi.place.identifier, values);
            if let Some(Some(key)) = keys.first()
                && keys.iter().all(|other| *other == Some(*key))
            {
                state.keys.insert(id_key(phi.place.identifier), Rc::clone(key));
            } else {
                state.keys.remove(id_key(phi.place.identifier));
            }
        }
        for &instruction_id in &block.instructions {
            let instruction = &func.instructions[instruction_id.index()];
            if let InstructionValue::LoadLocal { place, .. }
            | InstructionValue::LoadContext { place, .. } = &instruction.value
                && parameters.contains(&place.identifier)
                && let Some(vals) = state.values.get(id_key(place.identifier))
            {
                let entry = result.returned.parameter_values.entry(place.identifier).or_default();
                vals.identities.for_each(|k, ()| {
                    entry.insert(key_id(k));
                });
            }
            let mut invocations = Vec::new();
            let (arguments, _) = state.call_arguments(instruction);
            let calls: Vec<_> = [
                Call { callees: state.invoked(&instruction.value), arguments: Some(arguments) },
                Call {
                    callees: state.invoked_callbacks(&instruction.value, env, false),
                    arguments: state.callback_arguments(&instruction.value, env),
                },
            ]
            .into_iter()
            .filter(|call| {
                let mut has_proj = false;
                if !state.projections.is_empty() {
                    call.callees.identities.for_each(|k, ()| {
                        if state.projections.contains_key(k) {
                            has_proj = true;
                        }
                    });
                }
                if has_proj {
                    return true;
                }
                let mut has_callable = false;
                call.callees.contexts.for_each(|_, callable| {
                    if !callable.generator
                        && (callable.meta.is_async
                            || callable
                                .meta
                                .returned
                                .as_ref()
                                .is_some_and(|summary| !summary.calls.is_empty()))
                    {
                        has_callable = true;
                    }
                });
                has_callable
            })
            .collect();
            for call in &calls {
                state.execute_call(call, &mut FxHashSet::default(), &mut invocations);
            }
            if calls.is_empty() {
                result.returned.calls.remove(&instruction_id);
            } else {
                result.returned.calls.insert(instruction_id, calls);
            }
            let returning = state.invoked_callbacks(&instruction.value, env, true);
            if returning.identities.is_empty() && returning.contexts.is_empty() {
                result.returning_callbacks.remove(&instruction_id);
            } else {
                let mut identifiers = identities_to_set(&returning.identities);
                returning.contexts.for_each(|k, _| {
                    identifiers.insert(key_id(k));
                });
                result.returning_callbacks.insert(instruction_id, identifiers);
            }
            result.invocations.insert(instruction_id, invocations);
            if matches!(instruction.value, InstructionValue::Await { .. }) {
                result.pending_before.insert(instruction_id, state.pending_observation());
            }
            state.apply(
                instruction,
                hoisted,
                captured_contexts,
                &callable_metas,
                &captured_bindings,
                &used_ids,
            );
            state.update_collection(instruction, env);
        }
        if matches!(block.terminal, Terminal::Return { .. } | Terminal::Throw { .. }) {
            result.pending_at_exit.insert(block_id, state.pending_observation());
        }
        state
    };

    let mut visited_value_nodes: FxHashSet<usize> = FxHashSet::default();
    let mut visited_deferred_nodes: FxHashSet<usize> = FxHashSet::default();
    let mut visited_proj_nodes: FxHashSet<usize> = FxHashSet::default();

    let harvest_state = |state: &CallableState,
                         block: &crate::react_compiler_hir::BasicBlock<'_>,
                         result: &mut AsyncCallables,
                         visited_value_nodes: &mut FxHashSet<usize>,
                         visited_deferred_nodes: &mut FxHashSet<usize>,
                         visited_proj_nodes: &mut FxHashSet<usize>| {
        state.values.for_each_dedup(visited_value_nodes, |k, values| {
            let mut has_async = false;
            values.contexts.for_each(|_, callable| {
                if callable.meta.is_async {
                    has_async = true;
                }
            });
            if has_async {
                result.identifiers.insert(key_id(k));
            }
        });
        if let Terminal::Return { value, .. } = &block.terminal {
            result.returned.values.extend(&state.values(value.identifier));
        }
        state.deferred_calls.for_each_dedup(visited_deferred_nodes, |k, call| {
            let id = key_id(k);
            if let Some(into) = result.returned.deferred_calls.get_mut(&id) {
                into.merge(call);
            } else {
                result.returned.deferred_calls.insert(id, (**call).clone());
            }
        });
        state.projections.for_each_dedup(visited_proj_nodes, |k, sources| {
            result
                .returned
                .projections
                .entry(key_id(k))
                .or_default()
                .extend(sources.iter().cloned());
        });
    };

    if !has_back_edge {
        // Acyclic single-sweep fast path: harvest each block's output immediately and
        // drop predecessor states as soon as their last consumer finishes so peak
        // live memory stays O(cutwidth) instead of O(num_blocks).
        let mut remaining_uses: Vec<usize> = block_succs.iter().map(SmallVec::len).collect();
        for b_idx in 0..num_blocks {
            let state = process_block(b_idx, &states, &mut result);
            let block = &func.body.blocks[&block_ids[b_idx]];
            harvest_state(
                &state,
                block,
                &mut result,
                &mut visited_value_nodes,
                &mut visited_deferred_nodes,
                &mut visited_proj_nodes,
            );
            for &p_idx in &block_all_deps[b_idx] {
                remaining_uses[p_idx] = remaining_uses[p_idx].saturating_sub(1);
                if remaining_uses[p_idx] == 0 {
                    states[p_idx] = None;
                }
            }
            if remaining_uses[b_idx] > 0 {
                states[b_idx] = Some(state);
            }
        }
    } else {
        // Lowest-RPO BinaryHeap worklist so inner loops converge locally before
        // propagating downstream.
        let mut in_worklist = DenseBitSet::with_capacity(num_blocks);
        let mut worklist: BinaryHeap<Reverse<usize>> = BinaryHeap::with_capacity(num_blocks);
        for b_idx in 0..num_blocks {
            in_worklist.insert(b_idx);
            worklist.push(Reverse(b_idx));
        }

        while let Some(Reverse(b_idx)) = worklist.pop() {
            in_worklist.remove(b_idx);
            let state = process_block(b_idx, &states, &mut result);
            if states[b_idx].as_ref() != Some(&state) {
                states[b_idx] = Some(state);
                for &succ_idx in &block_succs[b_idx] {
                    if in_worklist.insert(succ_idx) {
                        worklist.push(Reverse(succ_idx));
                    }
                }
            }
        }

        for (b_idx, (_, block)) in func.body.blocks.iter().enumerate() {
            if let Some(state) = &states[b_idx] {
                harvest_state(
                    state,
                    block,
                    &mut result,
                    &mut visited_value_nodes,
                    &mut visited_deferred_nodes,
                    &mut visited_proj_nodes,
                );
            }
        }
    }

    result.returned.generator = func.generator;
    result.returned.external_contexts.extend(func.context.iter().map(|place| place.identifier));
    result.returned.params.extend(func.params.iter().map(|param| match param {
        ParamPattern::Place(place) => (place.identifier, false),
        ParamPattern::Spread(spread) => (spread.place.identifier, true),
    }));
    result.returned.capture_members = infer_capture_members(func, env, true);
    result.returned.capture_reads = infer_capture_members(func, env, false);
    (
        result.returned.eager_captures,
        result.returned.deferred_captures,
        result.returned.snapshot_captures,
    ) = infer_capture_phases(
        func,
        &result.invocations,
        &result.returned.capture_reads,
        &parameters,
    );

    for calls in function_returns.values().map(|summary| &summary.deferred_calls) {
        for (&id, call) in calls {
            if let Some(into) = result.returned.deferred_calls.get_mut(&id) {
                into.merge(call);
            } else {
                result.returned.deferred_calls.insert(id, call.clone());
            }
        }
    }
    for projections in function_returns.values().map(|summary| &summary.projections) {
        for (&id, sources) in projections {
            result.returned.projections.entry(id).or_default().extend(sources.iter().cloned());
        }
    }
    result
}
