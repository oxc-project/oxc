// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

//! PruneNonEscapingScopes — prunes reactive scopes that are not necessary
//! to bound downstream computation.
//!
//! Corresponds to `src/ReactiveScopes/PruneNonEscapingScopes.ts`.

use rustc_hash::FxHashMap;
use rustc_hash::FxHashSet;
use smallvec::{SmallVec, smallvec};

use oxc_diagnostics::OxcDiagnostic;

use crate::diagnostics;
use crate::react_compiler_hir::ArrayPatternElement;
use crate::react_compiler_hir::DeclarationId;
use crate::react_compiler_hir::EvaluationOrder;
use crate::react_compiler_hir::IdentifierId;
use crate::react_compiler_hir::InstructionKind;
use crate::react_compiler_hir::InstructionValue;
use crate::react_compiler_hir::JsxAttribute;
use crate::react_compiler_hir::JsxTag;
use crate::react_compiler_hir::ObjectPropertyOrSpread;
use crate::react_compiler_hir::ParamPattern;
use crate::react_compiler_hir::Pattern;
use crate::react_compiler_hir::PlaceOrSpread;
use crate::react_compiler_hir::ReactiveFunction;
use crate::react_compiler_hir::ReactiveInstruction;
use crate::react_compiler_hir::ReactiveScopeBlock;
use crate::react_compiler_hir::ReactiveStatement;
use crate::react_compiler_hir::ReactiveTerminal;
use crate::react_compiler_hir::ReactiveTerminalStatement;
use crate::react_compiler_hir::ReactiveValue;
use crate::react_compiler_hir::ScopeId;
use crate::react_compiler_hir::environment::Environment;
use crate::react_compiler_hir::is_set_state_type;
use crate::react_compiler_hir::visitors::each_instruction_value_operand;
use crate::react_compiler_utils::DenseBitSet;

use crate::react_compiler_reactive_scopes::visitors::ReactiveFunctionTransform;
use crate::react_compiler_reactive_scopes::visitors::ReactiveFunctionVisitor;
use crate::react_compiler_reactive_scopes::visitors::Transformed;
use crate::react_compiler_reactive_scopes::visitors::transform_reactive_function;
use crate::react_compiler_reactive_scopes::visitors::visit_reactive_function;

type LValueList = SmallVec<[LValueMemoization; 2]>;
type RValueList = SmallVec<[(IdentifierId, EvaluationOrder); 4]>;

/// Compact insertion-ordered set of `DeclarationId`s stored inline up to 4 items
/// and spilling to an auxiliary hash set for deduplication past 16 items.
#[derive(Default)]
struct SmallDeclSet {
    items: SmallVec<[DeclarationId; 4]>,
    seen: Option<Box<FxHashSet<DeclarationId>>>,
}

impl SmallDeclSet {
    #[inline]
    fn insert(&mut self, id: DeclarationId) {
        if let Some(seen) = &mut self.seen {
            if seen.insert(id) {
                self.items.push(id);
            }
        } else {
            if self.items.contains(&id) {
                return;
            }
            self.items.push(id);
            if self.items.len() >= 16 {
                let set: FxHashSet<DeclarationId> = self.items.iter().copied().collect();
                self.seen = Some(Box::new(set));
            }
        }
    }
}

// =============================================================================
// Public entry point
// =============================================================================

/// Prunes reactive scopes whose outputs don't escape.
/// TS: `pruneNonEscapingScopes`
pub fn prune_non_escaping_scopes<'a>(
    func: &mut ReactiveFunction<'a>,
    env: &mut Environment<'a>,
) -> Result<(), OxcDiagnostic> {
    // First build up a map of which instructions are involved in creating which values,
    // and which values are returned.
    let mut state = CollectState::new(env.identifiers.len(), env.scopes.len());
    // A named function expression's private name is available on entry, even
    // when it is only captured by a nested function.
    if let Some(self_binding) = &func.self_binding {
        state.declare(env.identifiers[self_binding.identifier].declaration_id);
    }
    for param in &func.params {
        let place = match param {
            ParamPattern::Place(p) => p,
            ParamPattern::Spread(s) => &s.place,
        };
        let identifier = &env.identifiers[place.identifier];
        state.declare(identifier.declaration_id);
    }
    let visitor = CollectDependenciesVisitor::new(env);
    let mut visitor_state = (state, SmallVec::<[ScopeId; 4]>::new());
    visit_reactive_function(func, &visitor, &mut visitor_state);
    let (state, _) = visitor_state;

    // Then walk outward from the returned values in place (zero graph cloning)
    // to find all captured operands.
    let mut memoized = compute_memoized_identifiers(state)?;

    // Prune scopes that do not declare/reassign any escaping values
    let mut transform = PruneScopesTransform {
        env,
        pruned_scopes: DenseBitSet::with_capacity(env.scopes.len()),
        reassignments: FxHashMap::default(),
    };
    transform_reactive_function(func, &mut transform, &mut memoized)
}

// =============================================================================
// MemoizationLevel
// =============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MemoizationLevel {
    /// The value should be memoized if it escapes
    Memoized,
    /// Values that are memoized if their dependencies are memoized
    Conditional,
    /// Values that cannot be compared with Object.is, but which by default don't need to be memoized
    Unmemoized,
    /// The value will never be memoized: used for values that can be cheaply compared w Object.is
    Never,
}

/// Given an identifier that appears as an lvalue multiple times with different memoization levels,
/// determines the final memoization level.
fn join_aliases(kind1: MemoizationLevel, kind2: MemoizationLevel) -> MemoizationLevel {
    if kind1 == MemoizationLevel::Memoized || kind2 == MemoizationLevel::Memoized {
        MemoizationLevel::Memoized
    } else if kind1 == MemoizationLevel::Conditional || kind2 == MemoizationLevel::Conditional {
        MemoizationLevel::Conditional
    } else if kind1 == MemoizationLevel::Unmemoized || kind2 == MemoizationLevel::Unmemoized {
        MemoizationLevel::Unmemoized
    } else {
        MemoizationLevel::Never
    }
}

// =============================================================================
// Graph nodes
// =============================================================================

/// A node in the graph describing the memoization level of a given identifier
/// as well as its dependencies and scopes.
struct IdentifierNode {
    level: MemoizationLevel,
    memoized: bool,
    dependencies: SmallDeclSet,
    scopes: SmallVec<[ScopeId; 2]>,
    seen: bool,
}

impl IdentifierNode {
    #[inline]
    fn add_scope(&mut self, scope_id: ScopeId) {
        if !self.scopes.contains(&scope_id) {
            self.scopes.push(scope_id);
        }
    }
}

/// A scope node describing its dependencies.
struct ScopeNode {
    dependencies: SmallVec<[DeclarationId; 4]>,
    seen: bool,
}

// =============================================================================
// CollectState (TS: State class)
// =============================================================================

struct CollectState {
    /// Maps lvalues for LoadLocal to the identifier being loaded, to resolve indirections.
    definitions: Vec<Option<DeclarationId>>,
    identifiers: Vec<Option<IdentifierNode>>,
    scopes: Vec<Option<ScopeNode>>,
    escaping_values: Vec<DeclarationId>,
    escaping_seen: DenseBitSet,
}

impl CollectState {
    fn new(num_identifiers: usize, num_scopes: usize) -> Self {
        let mut identifiers = Vec::with_capacity(num_identifiers);
        identifiers.resize_with(num_identifiers, || None);
        let mut scopes = Vec::with_capacity(num_scopes);
        scopes.resize_with(num_scopes, || None);
        CollectState {
            definitions: vec![None; num_identifiers],
            identifiers,
            scopes,
            escaping_values: Vec::new(),
            escaping_seen: DenseBitSet::with_capacity(num_identifiers),
        }
    }

    #[inline]
    fn add_escaping(&mut self, id: DeclarationId) {
        if self.escaping_seen.insert(id.index()) {
            self.escaping_values.push(id);
        }
    }

    #[inline]
    fn get_or_insert_identifier(&mut self, id: DeclarationId) -> &mut IdentifierNode {
        let idx = id.index();
        if idx >= self.identifiers.len() {
            self.identifiers.resize_with(idx + 1, || None);
        }
        self.identifiers[idx].get_or_insert_with(|| IdentifierNode {
            level: MemoizationLevel::Never,
            memoized: false,
            dependencies: SmallDeclSet::default(),
            scopes: SmallVec::new(),
            seen: false,
        })
    }

    /// Declare a new identifier, used for function id and params.
    fn declare(&mut self, id: DeclarationId) {
        let idx = id.index();
        if idx >= self.identifiers.len() {
            self.identifiers.resize_with(idx + 1, || None);
        }
        self.identifiers[idx] = Some(IdentifierNode {
            level: MemoizationLevel::Never,
            memoized: false,
            dependencies: SmallDeclSet::default(),
            scopes: SmallVec::new(),
            seen: false,
        });
    }

    /// Associates the identifier with its scope, if there is one and it is active for
    /// the given instruction id.
    fn visit_operand<'a>(
        &mut self,
        env: &Environment<'a>,
        id: EvaluationOrder,
        place_id: IdentifierId,
        identifier: DeclarationId,
    ) {
        if let Some(scope_id) = get_place_scope(env, id, place_id) {
            let s_idx = scope_id.index();
            if s_idx >= self.scopes.len() {
                self.scopes.resize_with(s_idx + 1, || None);
            }
            if self.scopes[s_idx].is_none() {
                let scope_data = &env.scopes[scope_id];
                let dependencies = scope_data
                    .dependencies
                    .iter()
                    .map(|dep| env.identifiers[dep.identifier].declaration_id)
                    .collect();
                self.scopes[s_idx] = Some(ScopeNode { dependencies, seen: false });
            }
            let identifier_node = self.identifiers[identifier.index()]
                .as_mut()
                .expect("Expected identifier to be initialized");
            identifier_node.add_scope(scope_id);
        }
    }

    /// Resolve an identifier through definitions (LoadLocal indirections).
    #[inline]
    fn resolve(&self, id: DeclarationId) -> DeclarationId {
        self.definitions.get(id.index()).copied().flatten().unwrap_or(id)
    }

    #[inline]
    fn set_definition(&mut self, id: DeclarationId, target: DeclarationId) {
        let idx = id.index();
        if idx >= self.definitions.len() {
            self.definitions.resize(idx + 1, None);
        }
        self.definitions[idx] = Some(target);
    }
}

// =============================================================================
// MemoizationOptions
// =============================================================================

struct MemoizationOptions {
    memoize_jsx_elements: bool,
    force_memoize_primitives: bool,
}

// =============================================================================
// LValueMemoization
// =============================================================================

struct LValueMemoization {
    place_identifier: IdentifierId,
    level: MemoizationLevel,
}

// =============================================================================
// Helper: get_place_scope
// =============================================================================

fn get_place_scope<'a>(
    env: &Environment<'a>,
    id: EvaluationOrder,
    identifier_id: IdentifierId,
) -> Option<ScopeId> {
    let scope_id = env.identifiers[identifier_id].scope?;
    if env.scopes[scope_id].range.contains(id) { Some(scope_id) } else { None }
}

// =============================================================================
// Helper: get_function_call_signature (for noAlias check)
// =============================================================================

// =============================================================================
// Helper: compute pattern lvalues
// =============================================================================

fn compute_pattern_lvalues(pattern: &Pattern, lvalues: &mut LValueList) {
    match pattern {
        Pattern::Array(array_pattern) => {
            for item in &array_pattern.items {
                match item {
                    ArrayPatternElement::Place(place) => {
                        lvalues.push(LValueMemoization {
                            place_identifier: place.identifier,
                            level: MemoizationLevel::Conditional,
                        });
                    }
                    ArrayPatternElement::Spread(spread) => {
                        lvalues.push(LValueMemoization {
                            place_identifier: spread.place.identifier,
                            level: MemoizationLevel::Memoized,
                        });
                    }
                    ArrayPatternElement::Hole => {}
                }
            }
        }
        Pattern::Object(object_pattern) => {
            for property in &object_pattern.properties {
                match property {
                    ObjectPropertyOrSpread::Property(prop) => {
                        lvalues.push(LValueMemoization {
                            place_identifier: prop.place.identifier,
                            level: MemoizationLevel::Conditional,
                        });
                    }
                    ObjectPropertyOrSpread::Spread(spread) => {
                        lvalues.push(LValueMemoization {
                            place_identifier: spread.place.identifier,
                            level: MemoizationLevel::Memoized,
                        });
                    }
                }
            }
        }
    }
}

// =============================================================================
// CollectDependenciesVisitor
// =============================================================================

struct CollectDependenciesVisitor<'a, 'e> {
    env: &'e Environment<'a>,
    options: MemoizationOptions,
}

impl<'a, 'e> CollectDependenciesVisitor<'a, 'e> {
    fn new(env: &'e Environment<'a>) -> Self {
        CollectDependenciesVisitor {
            env,
            options: MemoizationOptions {
                memoize_jsx_elements: !env.config.enable_forest,
                force_memoize_primitives: env.config.enable_forest
                    || env.enable_preserve_existing_memoization_guarantees,
            },
        }
    }

    /// Given a value, returns a description of how it should be memoized.
    fn compute_memoization_inputs(
        &self,
        id: EvaluationOrder,
        value: &ReactiveValue<'a>,
        lvalue: Option<IdentifierId>,
        state: &mut CollectState,
    ) -> (LValueList, RValueList) {
        match value {
            ReactiveValue::ConditionalExpression { consequent, alternate, .. } => {
                let (_, cons_rvalues) =
                    self.compute_memoization_inputs(id, consequent, None, state);
                let (_, alt_rvalues) = self.compute_memoization_inputs(id, alternate, None, state);
                let mut rvalues = cons_rvalues;
                rvalues.extend(alt_rvalues);
                let lvalues = if let Some(lv) = lvalue {
                    smallvec![LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Conditional,
                    }]
                } else {
                    SmallVec::new()
                };
                (lvalues, rvalues)
            }
            ReactiveValue::LogicalExpression { left, right, .. } => {
                let (_, left_rvalues) = self.compute_memoization_inputs(id, left, None, state);
                let (_, right_rvalues) = self.compute_memoization_inputs(id, right, None, state);
                let mut rvalues = left_rvalues;
                rvalues.extend(right_rvalues);
                let lvalues = if let Some(lv) = lvalue {
                    smallvec![LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Conditional,
                    }]
                } else {
                    SmallVec::new()
                };
                (lvalues, rvalues)
            }
            ReactiveValue::SequenceExpression { instructions, value: inner, .. } => {
                for instr in instructions {
                    self.visit_value_for_memoization(
                        instr.id,
                        &instr.value,
                        instr.lvalue.as_ref().map(|lv| lv.identifier),
                        state,
                    );
                }
                let (_, rvalues) = self.compute_memoization_inputs(id, inner, None, state);
                let lvalues = if let Some(lv) = lvalue {
                    smallvec![LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Conditional,
                    }]
                } else {
                    SmallVec::new()
                };
                (lvalues, rvalues)
            }
            ReactiveValue::OptionalExpression { value: inner, .. } => {
                let (_, rvalues) = self.compute_memoization_inputs(id, inner, None, state);
                let lvalues = if let Some(lv) = lvalue {
                    smallvec![LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Conditional,
                    }]
                } else {
                    SmallVec::new()
                };
                (lvalues, rvalues)
            }
            ReactiveValue::Instruction(instr_value) => {
                self.compute_instruction_memoization_inputs(id, instr_value, lvalue)
            }
        }
    }

    /// Compute memoization inputs for an InstructionValue.
    fn compute_instruction_memoization_inputs(
        &self,
        id: EvaluationOrder,
        value: &InstructionValue<'a>,
        lvalue: Option<IdentifierId>,
    ) -> (LValueList, RValueList) {
        let env = self.env;
        let options = &self.options;

        match value {
            InstructionValue::JsxExpression { tag, props, children, .. } => {
                let mut rvalues: RValueList = SmallVec::new();
                if let JsxTag::Place(place) = tag {
                    rvalues.push((place.identifier, id));
                }
                for prop in props {
                    match prop {
                        JsxAttribute::Attribute { place, .. } => {
                            rvalues.push((place.identifier, id));
                        }
                        JsxAttribute::SpreadAttribute { argument, .. } => {
                            rvalues.push((argument.identifier, id));
                        }
                    }
                }
                if let Some(children) = children {
                    for child in children {
                        rvalues.push((child.identifier, id));
                    }
                }
                let level = if options.memoize_jsx_elements {
                    MemoizationLevel::Memoized
                } else {
                    MemoizationLevel::Unmemoized
                };
                let lvalues = if let Some(lv) = lvalue {
                    smallvec![LValueMemoization { place_identifier: lv, level }]
                } else {
                    SmallVec::new()
                };
                (lvalues, rvalues)
            }
            InstructionValue::JsxFragment { children, .. } => {
                let level = if options.memoize_jsx_elements {
                    MemoizationLevel::Memoized
                } else {
                    MemoizationLevel::Unmemoized
                };
                let rvalues: RValueList = children.iter().map(|c| (c.identifier, id)).collect();
                let lvalues = if let Some(lv) = lvalue {
                    smallvec![LValueMemoization { place_identifier: lv, level }]
                } else {
                    SmallVec::new()
                };
                (lvalues, rvalues)
            }
            InstructionValue::TSEnumDeclaration { .. } => {
                let lvalues = lvalue.map_or_else(SmallVec::new, |place_identifier| {
                    smallvec![LValueMemoization {
                        place_identifier,
                        level: MemoizationLevel::Never
                    }]
                });
                (lvalues, SmallVec::new())
            }
            InstructionValue::NextPropertyOf { .. }
            | InstructionValue::StartMemoize { .. }
            | InstructionValue::FinishMemoize { .. }
            | InstructionValue::Debugger { .. }
            | InstructionValue::ComputedDelete { .. }
            | InstructionValue::PropertyDelete { .. }
            | InstructionValue::LoadGlobal { .. }
            | InstructionValue::MetaProperty { .. }
            | InstructionValue::TemplateLiteral { .. }
            | InstructionValue::Primitive { .. }
            | InstructionValue::JSXText { .. }
            | InstructionValue::BinaryExpression { .. }
            | InstructionValue::UnaryExpression { .. } => {
                if options.force_memoize_primitives {
                    let level = MemoizationLevel::Conditional;
                    let operands = each_instruction_value_operand(value, env);
                    let rvalues: RValueList = operands.iter().map(|p| (p.identifier, id)).collect();
                    let lvalues = if let Some(lv) = lvalue {
                        smallvec![LValueMemoization { place_identifier: lv, level }]
                    } else {
                        SmallVec::new()
                    };
                    (lvalues, rvalues)
                } else {
                    let level = MemoizationLevel::Never;
                    let lvalues = if let Some(lv) = lvalue {
                        smallvec![LValueMemoization { place_identifier: lv, level }]
                    } else {
                        SmallVec::new()
                    };
                    (lvalues, SmallVec::new())
                }
            }
            InstructionValue::Await { value: inner, .. }
            | InstructionValue::TypeCastExpression { value: inner, .. } => {
                let lvalues = if let Some(lv) = lvalue {
                    smallvec![LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Conditional,
                    }]
                } else {
                    SmallVec::new()
                };
                (lvalues, smallvec![(inner.identifier, id)])
            }
            InstructionValue::IteratorNext { iterator, collection, .. } => {
                let lvalues = if let Some(lv) = lvalue {
                    smallvec![LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Conditional,
                    }]
                } else {
                    SmallVec::new()
                };
                (lvalues, smallvec![(iterator.identifier, id), (collection.identifier, id)])
            }
            InstructionValue::GetIterator { collection, .. } => {
                let lvalues = if let Some(lv) = lvalue {
                    smallvec![LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Conditional,
                    }]
                } else {
                    SmallVec::new()
                };
                (lvalues, smallvec![(collection.identifier, id)])
            }
            InstructionValue::LoadLocal { place, .. } => {
                let lvalues = if let Some(lv) = lvalue {
                    smallvec![LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Conditional,
                    }]
                } else {
                    SmallVec::new()
                };
                (lvalues, smallvec![(place.identifier, id)])
            }
            InstructionValue::LoadContext { place, .. } => {
                let lvalues = if let Some(lv) = lvalue {
                    smallvec![LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Conditional,
                    }]
                } else {
                    SmallVec::new()
                };
                (lvalues, smallvec![(place.identifier, id)])
            }
            InstructionValue::DeclareContext { lvalue: decl_lvalue, .. } => {
                let mut lvalues: LValueList = smallvec![LValueMemoization {
                    place_identifier: decl_lvalue.place.identifier,
                    level: MemoizationLevel::Memoized,
                }];
                if let Some(lv) = lvalue {
                    lvalues.push(LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Unmemoized,
                    });
                }
                (lvalues, SmallVec::new())
            }
            InstructionValue::DeclareLocal { lvalue: decl_lvalue, .. } => {
                let mut lvalues: LValueList = smallvec![LValueMemoization {
                    place_identifier: decl_lvalue.place.identifier,
                    level: MemoizationLevel::Unmemoized,
                }];
                if let Some(lv) = lvalue {
                    lvalues.push(LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Unmemoized,
                    });
                }
                (lvalues, SmallVec::new())
            }
            InstructionValue::PrefixUpdateLocal {
                lvalue: upd_lvalue, value: upd_value, ..
            }
            | InstructionValue::PrefixUpdateContext {
                lvalue: upd_lvalue, value: upd_value, ..
            }
            | InstructionValue::PostfixUpdateLocal {
                lvalue: upd_lvalue, value: upd_value, ..
            }
            | InstructionValue::PostfixUpdateContext {
                lvalue: upd_lvalue, value: upd_value, ..
            } => {
                let mut lvalues: LValueList = smallvec![LValueMemoization {
                    place_identifier: upd_lvalue.identifier,
                    level: MemoizationLevel::Conditional,
                }];
                if let Some(lv) = lvalue {
                    lvalues.push(LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Conditional,
                    });
                }
                (lvalues, smallvec![(upd_value.identifier, id)])
            }
            InstructionValue::StoreLocal { lvalue: store_lvalue, value: store_value, .. } => {
                let mut lvalues: LValueList = smallvec![LValueMemoization {
                    place_identifier: store_lvalue.place.identifier,
                    level: MemoizationLevel::Conditional,
                }];
                if let Some(lv) = lvalue {
                    lvalues.push(LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Conditional,
                    });
                }
                (lvalues, smallvec![(store_value.identifier, id)])
            }
            InstructionValue::StoreContext { lvalue: store_lvalue, value: store_value, .. } => {
                let mut lvalues: LValueList = smallvec![LValueMemoization {
                    place_identifier: store_lvalue.place.identifier,
                    level: MemoizationLevel::Memoized,
                }];
                if let Some(lv) = lvalue {
                    lvalues.push(LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Conditional,
                    });
                }
                (lvalues, smallvec![(store_value.identifier, id)])
            }
            InstructionValue::StoreGlobal { value: store_value, .. } => {
                let lvalues = if let Some(lv) = lvalue {
                    smallvec![LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Unmemoized,
                    }]
                } else {
                    SmallVec::new()
                };
                (lvalues, smallvec![(store_value.identifier, id)])
            }
            InstructionValue::Destructure { lvalue: dest_lvalue, value: dest_value, .. } => {
                let mut lvalues: LValueList = SmallVec::new();
                if let Some(lv) = lvalue {
                    lvalues.push(LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Conditional,
                    });
                }
                compute_pattern_lvalues(&dest_lvalue.pattern, &mut lvalues);
                (lvalues, smallvec![(dest_value.identifier, id)])
            }
            InstructionValue::ComputedLoad { object, .. }
            | InstructionValue::PropertyLoad { object, .. } => {
                let level = MemoizationLevel::Conditional;
                let lvalues = if let Some(lv) = lvalue {
                    smallvec![LValueMemoization { place_identifier: lv, level }]
                } else {
                    SmallVec::new()
                };
                (lvalues, smallvec![(object.identifier, id)])
            }
            InstructionValue::ComputedStore { object, value: store_value, .. } => {
                let mut lvalues: LValueList = smallvec![LValueMemoization {
                    place_identifier: object.identifier,
                    level: MemoizationLevel::Conditional,
                }];
                if let Some(lv) = lvalue {
                    lvalues.push(LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Conditional,
                    });
                }
                (lvalues, smallvec![(store_value.identifier, id)])
            }
            InstructionValue::TaggedTemplateExpression { tag, .. } => {
                let no_alias = env.has_no_alias_signature(tag.identifier);
                let mut lvalues: LValueList = SmallVec::new();
                if let Some(lv) = lvalue {
                    lvalues.push(LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Memoized,
                    });
                }
                if no_alias {
                    return (lvalues, SmallVec::new());
                }
                let operands = each_instruction_value_operand(value, env);
                for op in &operands {
                    if op.effect.is_mutable() {
                        lvalues.push(LValueMemoization {
                            place_identifier: op.identifier,
                            level: MemoizationLevel::Memoized,
                        });
                    }
                }
                let rvalues: RValueList = operands.iter().map(|p| (p.identifier, id)).collect();
                (lvalues, rvalues)
            }
            InstructionValue::CallExpression { callee, .. } => {
                let no_alias = env.has_no_alias_signature(callee.identifier);
                let mut lvalues: LValueList = SmallVec::new();
                if let Some(lv) = lvalue {
                    lvalues.push(LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Memoized,
                    });
                }
                if no_alias {
                    return (lvalues, SmallVec::new());
                }
                let operands = each_instruction_value_operand(value, env);
                for op in &operands {
                    if op.effect.is_mutable() {
                        lvalues.push(LValueMemoization {
                            place_identifier: op.identifier,
                            level: MemoizationLevel::Memoized,
                        });
                    }
                }
                let rvalues: RValueList = operands.iter().map(|p| (p.identifier, id)).collect();
                (lvalues, rvalues)
            }
            InstructionValue::MethodCall { property, .. } => {
                let no_alias = env.has_no_alias_signature(property.identifier);
                let mut lvalues: LValueList = SmallVec::new();
                if let Some(lv) = lvalue {
                    lvalues.push(LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Memoized,
                    });
                }
                if no_alias {
                    return (lvalues, SmallVec::new());
                }
                let operands = each_instruction_value_operand(value, env);
                for op in &operands {
                    if op.effect.is_mutable() {
                        lvalues.push(LValueMemoization {
                            place_identifier: op.identifier,
                            level: MemoizationLevel::Memoized,
                        });
                    }
                }
                let rvalues: RValueList = operands.iter().map(|p| (p.identifier, id)).collect();
                (lvalues, rvalues)
            }
            InstructionValue::RegExpLiteral { .. }
            | InstructionValue::ArrayExpression { .. }
            | InstructionValue::NewExpression { .. }
            | InstructionValue::ObjectExpression { .. }
            | InstructionValue::PropertyStore { .. } => {
                let operands = each_instruction_value_operand(value, env);
                let mut lvalues: LValueList = operands
                    .iter()
                    .filter(|op| op.effect.is_mutable())
                    .map(|op| LValueMemoization {
                        place_identifier: op.identifier,
                        level: MemoizationLevel::Memoized,
                    })
                    .collect();
                if let Some(lv) = lvalue {
                    lvalues.push(LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Memoized,
                    });
                }
                let rvalues: RValueList = operands.iter().map(|p| (p.identifier, id)).collect();
                (lvalues, rvalues)
            }
            InstructionValue::ObjectMethod { .. } | InstructionValue::FunctionExpression { .. } => {
                // The canonical each_instruction_value_operand already includes context
                // (captured variables) for FunctionExpression/ObjectMethod.
                let operands = each_instruction_value_operand(value, env);
                let mut lvalues: LValueList = operands
                    .iter()
                    .filter(|op| op.effect.is_mutable())
                    .map(|op| LValueMemoization {
                        place_identifier: op.identifier,
                        level: MemoizationLevel::Memoized,
                    })
                    .collect();
                if let Some(lv) = lvalue {
                    lvalues.push(LValueMemoization {
                        place_identifier: lv,
                        level: MemoizationLevel::Memoized,
                    });
                }
                let rvalues: RValueList = operands.iter().map(|p| (p.identifier, id)).collect();
                (lvalues, rvalues)
            }
        }
    }

    fn visit_value_for_memoization(
        &self,
        id: EvaluationOrder,
        value: &ReactiveValue<'a>,
        lvalue: Option<IdentifierId>,
        state: &mut CollectState,
    ) {
        let env = self.env;
        // Determine the level of memoization for this value and the lvalues/rvalues
        let (aliasing_lvalues, aliasing_rvalues) =
            self.compute_memoization_inputs(id, value, lvalue, state);

        // Associate all the rvalues with the instruction's scope if it has one
        let rvalue_data: SmallVec<[(IdentifierId, DeclarationId); 4]> = aliasing_rvalues
            .iter()
            .map(|(identifier_id, _)| {
                let decl_id = env.identifiers[*identifier_id].declaration_id;
                let operand_id = state.resolve(decl_id);
                (*identifier_id, operand_id)
            })
            .collect();

        for &(identifier_id, operand_id) in &rvalue_data {
            state.visit_operand(env, id, identifier_id, operand_id);
        }

        // Add the operands as dependencies of all lvalues
        for lv in &aliasing_lvalues {
            let lvalue_decl_id = env.identifiers[lv.place_identifier].declaration_id;
            let lvalue_id = state.resolve(lvalue_decl_id);
            let node = state.get_or_insert_identifier(lvalue_id);
            node.level = join_aliases(node.level, lv.level);
            for &(_, operand_id) in &rvalue_data {
                if operand_id == lvalue_id {
                    continue;
                }
                node.dependencies.insert(operand_id);
            }

            state.visit_operand(env, id, lv.place_identifier, lvalue_id);
        }

        // Handle LoadLocal definitions and hook calls
        if let ReactiveValue::Instruction(instr_value) = value {
            if let InstructionValue::LoadLocal { place, .. } = instr_value {
                if let Some(lv_id) = lvalue {
                    let lv_decl = env.identifiers[lv_id].declaration_id;
                    let place_decl = env.identifiers[place.identifier].declaration_id;
                    state.set_definition(lv_decl, place_decl);
                }
            } else if let InstructionValue::CallExpression { callee, args, .. } = instr_value {
                if is_set_state_type(&env.types[env.identifiers[callee.identifier].type_]) {
                    // A value passed to a state setter comes back from `useState` on the
                    // next render, where code such as `if (next !== state)` compares it
                    // by identity, so it escapes.
                    for arg in args {
                        let place = match arg {
                            PlaceOrSpread::Spread(spread) => &spread.place,
                            PlaceOrSpread::Place(place) => place,
                        };
                        let decl = env.identifiers[place.identifier].declaration_id;
                        state.add_escaping(decl);
                    }
                } else if env.get_hook_kind_for_id(callee.identifier).ok().flatten().is_some() {
                    let no_alias = env.has_no_alias_signature(callee.identifier);
                    if !no_alias {
                        for arg in args {
                            let place = match arg {
                                PlaceOrSpread::Spread(spread) => &spread.place,
                                PlaceOrSpread::Place(place) => place,
                            };
                            let decl = env.identifiers[place.identifier].declaration_id;
                            state.add_escaping(decl);
                        }
                    }
                }
            } else if let InstructionValue::MethodCall { property, args, .. } = instr_value
                && env.get_hook_kind_for_id(property.identifier).ok().flatten().is_some()
            {
                let no_alias = env.has_no_alias_signature(property.identifier);
                if !no_alias {
                    for arg in args {
                        let place = match arg {
                            PlaceOrSpread::Spread(spread) => &spread.place,
                            PlaceOrSpread::Place(place) => place,
                        };
                        let decl = env.identifiers[place.identifier].declaration_id;
                        state.add_escaping(decl);
                    }
                }
            }
        }
    }
}

// =============================================================================
// ReactiveFunctionVisitor impl for CollectDependenciesVisitor
// =============================================================================

impl<'a, 'e> ReactiveFunctionVisitor<'a> for CollectDependenciesVisitor<'a, 'e> {
    type State = (CollectState, SmallVec<[ScopeId; 4]>);

    fn env(&self) -> &Environment<'a> {
        self.env
    }

    fn visit_instruction(&self, instruction: &ReactiveInstruction<'a>, state: &mut Self::State) {
        self.visit_value_for_memoization(
            instruction.id,
            &instruction.value,
            instruction.lvalue.as_ref().map(|lv| lv.identifier),
            &mut state.0,
        );
    }

    fn visit_terminal(&self, stmt: &ReactiveTerminalStatement<'a>, state: &mut Self::State) {
        // Traverse terminal blocks first (TS: this.traverseTerminal(stmt, scopes))
        self.traverse_terminal(stmt, state);

        // Handle return terminals
        if let ReactiveTerminal::Return { value, .. } = &stmt.terminal {
            let env = self.env;
            let decl = env.identifiers[value.identifier].declaration_id;
            state.0.add_escaping(decl);

            // If the return is within a scope, associate those scopes with the returned value
            let identifier_node = state.0.identifiers[decl.index()]
                .as_mut()
                .expect("Expected identifier to be initialized");
            for &scope_id in &state.1 {
                identifier_node.add_scope(scope_id);
            }
        }
    }

    fn visit_scope(&self, scope: &ReactiveScopeBlock<'a>, state: &mut Self::State) {
        let env = self.env;
        let scope_id = scope.scope;
        let scope_data = &env.scopes[scope_id];

        // If a scope reassigns any variables, set the chain of active scopes as a dependency
        // of those variables.
        for reassignment_id in &scope_data.reassignments {
            let decl = env.identifiers[*reassignment_id].declaration_id;
            let identifier_node = state.0.identifiers[decl.index()]
                .as_mut()
                .expect("Expected identifier to be initialized");
            for &s in &state.1 {
                identifier_node.add_scope(s);
            }
            identifier_node.add_scope(scope_id);
        }

        // TS: this.traverseScope(scope, [...scopes, scope.scope])
        state.1.push(scope_id);
        self.traverse_scope(scope, state);
        state.1.pop();
    }
}

// =============================================================================
// computeMemoizedIdentifiers
// =============================================================================

fn compute_memoized_identifiers(mut state: CollectState) -> Result<DenseBitSet, OxcDiagnostic> {
    let mut memoized = DenseBitSet::with_capacity(state.identifiers.len());

    fn visit(
        id: DeclarationId,
        force_memoize: bool,
        identifiers: &mut [Option<IdentifierNode>],
        scopes: &mut [Option<ScopeNode>],
        memoized: &mut DenseBitSet,
    ) -> Result<bool, OxcDiagnostic> {
        let idx = id.index();
        let Some(node) = identifiers.get_mut(idx).and_then(Option::as_mut) else {
            return Err(diagnostics::invariant_expected_node_all_identifiers(idx));
        };
        if node.seen {
            return Ok(node.memoized);
        }

        let level = node.level;
        node.seen = true;
        node.memoized = false;

        // Take dependencies in O(1) without cloning — each node is visited at most once.
        let deps = std::mem::take(&mut node.dependencies.items);
        let mut has_memoized_dependency = false;
        for dep in deps {
            let is_dep_memoized = visit(dep, false, identifiers, scopes, memoized)?;
            has_memoized_dependency |= is_dep_memoized;
        }

        if level == MemoizationLevel::Memoized
            || (level == MemoizationLevel::Conditional
                && (has_memoized_dependency || force_memoize))
            || (level == MemoizationLevel::Unmemoized && force_memoize)
        {
            let node = identifiers[idx].as_mut().unwrap();
            node.memoized = true;
            memoized.insert(idx);
            let node_scopes = std::mem::take(&mut node.scopes);
            for scope_id in node_scopes {
                force_memoize_scope_dependencies(scope_id, identifiers, scopes, memoized)?;
            }
            return Ok(true);
        }
        Ok(false)
    }

    fn force_memoize_scope_dependencies(
        id: ScopeId,
        identifiers: &mut [Option<IdentifierNode>],
        scopes: &mut [Option<ScopeNode>],
        memoized: &mut DenseBitSet,
    ) -> Result<(), OxcDiagnostic> {
        // A scope can be associated with an identifier (via a reassignment or a
        // return inside the scope) without any of its own declarations having
        // been visited as a memoization input, in which case no node was ever
        // registered for it. Upstream hits the same invariant on such inputs
        // (e.g. an inlined IIFE whose scope's only declarations sit in a
        // ternary `test` inside `try`/`catch`); it must bail out the function,
        // not abort the process.
        let Some(scope_node) = scopes.get_mut(id.index()).and_then(Option::as_mut) else {
            return Err(diagnostics::invariant_expected_node_all_scopes());
        };
        if scope_node.seen {
            return Ok(());
        }
        scope_node.seen = true;

        let deps = std::mem::take(&mut scope_node.dependencies);
        for dep in deps {
            visit(dep, true, identifiers, scopes, memoized)?;
        }
        Ok(())
    }

    // Walk from the "roots" aka returned/escaping identifiers
    let escaping = std::mem::take(&mut state.escaping_values);
    for value in escaping {
        visit(value, false, &mut state.identifiers, &mut state.scopes, &mut memoized)?;
    }

    Ok(memoized)
}

// =============================================================================
// PruneScopesTransform
// =============================================================================

struct PruneScopesTransform<'a, 'e> {
    env: &'e Environment<'a>,
    pruned_scopes: DenseBitSet,
    reassignments: FxHashMap<DeclarationId, FxHashSet<IdentifierId>>,
}

impl<'a, 'e> ReactiveFunctionTransform<'a> for PruneScopesTransform<'a, 'e> {
    type State = DenseBitSet;

    fn env(&self) -> &Environment<'a> {
        self.env
    }

    fn transform_scope(
        &mut self,
        scope: &mut ReactiveScopeBlock<'a>,
        state: &mut DenseBitSet,
    ) -> Result<Transformed<ReactiveStatement<'a>>, OxcDiagnostic> {
        self.visit_scope(scope, state)?;

        let scope_id = scope.scope;
        let scope_data = &self.env.scopes[scope_id];

        // Keep scopes that appear empty (value being memoized may be early-returned)
        // or have early return values
        if (scope_data.declarations.is_empty() && scope_data.reassignments.is_empty())
            || scope_data.early_return_value.is_some()
        {
            return Ok(Transformed::Keep);
        }

        let has_memoized_output = scope_data.declarations.iter().any(|(_, decl)| {
            let decl_id = self.env.identifiers[decl.identifier].declaration_id;
            state.contains(decl_id.index())
        }) || scope_data.reassignments.iter().any(|reassign_id| {
            let decl_id = self.env.identifiers[*reassign_id].declaration_id;
            state.contains(decl_id.index())
        });

        if has_memoized_output {
            Ok(Transformed::Keep)
        } else {
            self.pruned_scopes.insert(scope_id.index());
            // ReplaceMany keeps a std `Vec`; drain the arena block into one.
            Ok(Transformed::ReplaceMany(scope.instructions.drain(..).collect()))
        }
    }

    fn transform_instruction(
        &mut self,
        instruction: &mut ReactiveInstruction<'a>,
        state: &mut DenseBitSet,
    ) -> Result<Transformed<ReactiveStatement<'a>>, OxcDiagnostic> {
        self.traverse_instruction(instruction, state)?;

        match &mut instruction.value {
            ReactiveValue::Instruction(InstructionValue::StoreLocal {
                value: store_value,
                lvalue: store_lvalue,
                ..
            }) if store_lvalue.kind == InstructionKind::Reassign => {
                let decl_id = self.env.identifiers[store_lvalue.place.identifier].declaration_id;
                let ids = self.reassignments.entry(decl_id).or_default();
                ids.insert(store_value.identifier);
            }
            ReactiveValue::Instruction(InstructionValue::LoadLocal { place, .. }) => {
                let has_scope = self.env.identifiers[place.identifier].scope.is_some();
                let lvalue_no_scope = instruction
                    .lvalue
                    .as_ref()
                    .map(|lv| self.env.identifiers[lv.identifier].scope.is_none())
                    .unwrap_or(false);
                if has_scope
                    && lvalue_no_scope
                    && let Some(lv) = &instruction.lvalue
                {
                    let decl_id = self.env.identifiers[lv.identifier].declaration_id;
                    let ids = self.reassignments.entry(decl_id).or_default();
                    ids.insert(place.identifier);
                }
            }
            ReactiveValue::Instruction(InstructionValue::FinishMemoize {
                decl, pruned, ..
            }) => {
                let decl_has_scope = self.env.identifiers[decl.identifier].scope.is_some();
                if !decl_has_scope {
                    // If the manual memo was a useMemo that got inlined, iterate through
                    // all reassignments to the iife temporary to ensure they're memoized.
                    let decl_id = self.env.identifiers[decl.identifier].declaration_id;
                    let all_pruned = if let Some(ids) = self.reassignments.get(&decl_id) {
                        ids.iter().all(|d| {
                            let scope = self.env.identifiers[*d].scope;
                            scope.is_none_or(|s| self.pruned_scopes.contains(s.index()))
                        })
                    } else {
                        let scope = self.env.identifiers[decl.identifier].scope;
                        scope.is_none_or(|s| self.pruned_scopes.contains(s.index()))
                    };

                    if all_pruned {
                        *pruned = true;
                    }
                } else {
                    let scope = self.env.identifiers[decl.identifier].scope;
                    if let Some(scope_id) = scope
                        && self.pruned_scopes.contains(scope_id.index())
                    {
                        *pruned = true;
                    }
                }
            }
            _ => {}
        }

        Ok(Transformed::Keep)
    }
}
