// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

//! Propagates scope dependencies through the HIR, computing which values each
//! reactive scope depends on.
//!
//! Ported from TypeScript:
//! - `src/HIR/PropagateScopeDependenciesHIR.ts`
//! - `src/HIR/CollectOptionalChainDependencies.ts`
//! - `src/HIR/CollectHoistablePropertyLoads.ts`
//! - `src/HIR/DeriveMinimalDependenciesHIR.ts`

use std::rc::Rc;

use crate::react_compiler_ssa::enter_ssa::placeholder_function;
use crate::react_compiler_utils::{DenseBitSet, FxIndexMap};
use oxc_allocator::{Allocator, ArenaVec, CloneIn};
use oxc_index::IndexVec;
use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;

use crate::react_compiler_hir::environment::Environment;
use crate::react_compiler_hir::visitors::{ScopeBlockInfo, ScopeBlockTraversal};
use crate::react_compiler_hir::{
    BasicBlock, BlockId, DeclarationId, DependencyPathEntry, EvaluationOrder, FunctionId,
    GotoVariant, HirFunction, IdentifierId, Instruction, InstructionId, InstructionKind,
    InstructionValue, ManualMemoDependencyRoot, MutableRange, ParamPattern, Place, PlaceOrSpread,
    PropertyLiteral, ReactFunctionType, ReactiveScopeDeclaration, ReactiveScopeDependency, ScopeId,
    Terminal, Type, is_ref_value_type, is_use_ref_type, visitors,
};
use crate::react_compiler_optimization::dead_code_elimination::find_semantic_only_caught_instructions;
use oxc_span::Span;

// =============================================================================
// Public entry point
// =============================================================================

/// Sidemap from temporary identifiers to the dependency they represent,
/// indexed densely by identifier id.
type TemporariesMap<'a> = IndexVec<IdentifierId, Option<ReactiveScopeDependency<'a>>>;

/// Main entry point: propagate scope dependencies through the HIR.
/// Corresponds to TS `propagateScopeDependenciesHIR(fn)`.
pub fn propagate_scope_dependencies_hir<'a>(func: &mut HirFunction<'a>, env: &mut Environment<'a>) {
    let used_outside_declaring_scope = find_temporaries_used_outside_declaring_scope(func, env);
    let temporaries = collect_temporaries_sidemap(func, env, &used_outside_declaring_scope);

    let OptionalChainSidemap {
        temporaries_read_in_optional,
        processed_instrs_in_optional,
        hoistable_objects,
    } = collect_optional_chain_sidemap(func, env);

    let (working, registry) =
        collect_hoistable_and_propagate(func, env, &temporaries, &hoistable_objects);
    let mut scope_to_block_idx: FxHashMap<ScopeId, usize> = FxHashMap::default();
    for (_block_id, block) in &func.body.blocks {
        if let Terminal::Scope { scope, block: inner_block, .. } = &block.terminal
            && let Some(inner_idx) = func.body.blocks.get_index_of(inner_block)
        {
            scope_to_block_idx.insert(*scope, inner_idx);
        }
    }

    // Merge temporaries + temporariesReadInOptional
    let mut merged_temporaries = temporaries;
    for (k, v) in temporaries_read_in_optional.into_iter_enumerated() {
        if v.is_some() {
            merged_temporaries[k] = v;
        }
    }

    let scope_deps =
        collect_dependencies(func, env, &merged_temporaries, &processed_instrs_in_optional);

    // Derive the minimal set of hoistable dependencies for each scope.
    let mut filtered_hoistables: Vec<&ReactiveScopeDependency<'a>> = Vec::new();
    let mut dep_roots_small: SmallVec<[IdentifierId; 8]> = SmallVec::new();
    for (scope_id, deps) in &scope_deps {
        if deps.is_empty() {
            continue;
        }

        let inner_idx = *scope_to_block_idx
            .get(scope_id)
            .expect("[PropagateScopeDependencies] Scope not found in tracked blocks");
        let hoistables_bitset = &working[inner_idx];

        // Filter hoistables to only roots referenced by `deps` without cloning full paths.
        filtered_hoistables.clear();
        if deps.len() <= 16 {
            dep_roots_small.clear();
            for dep in deps {
                if !dep_roots_small.contains(&dep.identifier) {
                    dep_roots_small.push(dep.identifier);
                }
            }
            for &root_id in &dep_roots_small {
                if let Some(root_nodes) = registry.nodes_by_root.get(&root_id) {
                    for &node_idx in root_nodes {
                        if hoistables_bitset.contains(node_idx) {
                            filtered_hoistables.push(&registry.nodes[node_idx].full_path);
                        }
                    }
                }
            }
        } else {
            let mut dep_roots_set: FxHashSet<IdentifierId> = FxHashSet::default();
            for dep in deps {
                if dep_roots_set.insert(dep.identifier)
                    && let Some(root_nodes) = registry.nodes_by_root.get(&dep.identifier)
                {
                    for &node_idx in root_nodes {
                        if hoistables_bitset.contains(node_idx) {
                            filtered_hoistables.push(&registry.nodes[node_idx].full_path);
                        }
                    }
                }
            }
        }

        // Step 2: Calculate hoistable dependencies using the tree.
        let mut tree = ReactiveScopeDependencyTreeHIR::new(filtered_hoistables.iter().copied());
        for dep in deps {
            tree.add_dependency(dep);
        }

        // Step 3: Reduce dependencies to a minimal set with O(D) dedup.
        let candidates = tree.derive_minimal_dependencies(env.allocator);
        let scope = &mut env.scopes[*scope_id];
        if scope.dependencies.len() + candidates.len() <= 8 {
            for candidate_dep in candidates {
                let candidate_decl_id = env.identifiers[candidate_dep.identifier].declaration_id;
                let already_exists = scope.dependencies.iter().any(|existing_dep| {
                    let existing_decl_id = env.identifiers[existing_dep.identifier].declaration_id;
                    existing_decl_id == candidate_decl_id
                        && are_equal_paths(&existing_dep.path, &candidate_dep.path)
                });
                if !already_exists {
                    scope.dependencies.push(candidate_dep);
                }
            }
        } else {
            type DepPathKey<'p> = SmallVec<[(PropertyLiteral<'p>, bool); 4]>;
            let mut seen_deps: FxHashSet<(DeclarationId, DepPathKey<'a>)> =
                FxHashSet::with_capacity_and_hasher(
                    scope.dependencies.len() + candidates.len(),
                    Default::default(),
                );
            for existing_dep in &scope.dependencies {
                let decl_id = env.identifiers[existing_dep.identifier].declaration_id;
                let path_key: DepPathKey<'a> =
                    existing_dep.path.iter().map(|e| (e.property, e.optional)).collect();
                seen_deps.insert((decl_id, path_key));
            }
            for candidate_dep in candidates {
                let decl_id = env.identifiers[candidate_dep.identifier].declaration_id;
                let path_key: DepPathKey<'a> =
                    candidate_dep.path.iter().map(|e| (e.property, e.optional)).collect();
                if seen_deps.insert((decl_id, path_key)) {
                    scope.dependencies.push(candidate_dep);
                }
            }
        }
    }
}

fn are_equal_paths(a: &[DependencyPathEntry], b: &[DependencyPathEntry]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b.iter())
            .all(|(ai, bi)| ai.property == bi.property && ai.optional == bi.optional)
}

// =============================================================================
// findTemporariesUsedOutsideDeclaringScope
// =============================================================================

/// Corresponds to TS `findTemporariesUsedOutsideDeclaringScope`.
fn find_temporaries_used_outside_declaring_scope(
    func: &HirFunction,
    env: &Environment,
) -> DenseBitSet {
    // Declaring scope per declaration, indexed densely by declaration id
    // (declaration ids share the identifier id space).
    let mut declarations: IndexVec<DeclarationId, Option<ScopeId>> =
        IndexVec::from_vec(vec![None; env.identifiers.len()]);
    let mut pruned_scopes = DenseBitSet::with_capacity(env.scopes.len());
    let mut traversal = ScopeBlockTraversal::new();
    let mut used_outside_declaring_scope = DenseBitSet::with_capacity(env.identifiers.len());

    let handle_place = |place_id: IdentifierId,
                        declarations: &IndexVec<DeclarationId, Option<ScopeId>>,
                        traversal: &ScopeBlockTraversal,
                        pruned_scopes: &DenseBitSet,
                        used_outside: &mut DenseBitSet,
                        env: &Environment| {
        let decl_id = env.identifiers[place_id].declaration_id;
        if let Some(declaring_scope) = declarations[decl_id]
            && !traversal.is_scope_active(declaring_scope)
            && !pruned_scopes.contains(declaring_scope.index())
        {
            used_outside.insert(decl_id.index());
        }
    };

    for (block_id, block) in &func.body.blocks {
        // recordScopes
        traversal.record_scopes(block);

        let scope_start_info = traversal.block_infos.get(block_id);
        if let Some(ScopeBlockInfo::Begin { scope, pruned: true, .. }) = scope_start_info {
            pruned_scopes.insert(scope.index());
        }

        for &instr_id in &block.instructions {
            let instr = &func.instructions[instr_id.index()];
            // Handle operands
            for op in visitors::each_instruction_operand(instr, env) {
                handle_place(
                    op.identifier,
                    &declarations,
                    &traversal,
                    &pruned_scopes,
                    &mut used_outside_declaring_scope,
                    env,
                );
            }
            // Handle instruction (track declarations)
            let current_scope = traversal.current_scope();
            if let Some(scope) = current_scope
                && !pruned_scopes.contains(scope.index())
            {
                match &instr.value {
                    InstructionValue::LoadLocal { .. }
                    | InstructionValue::LoadContext { .. }
                    | InstructionValue::PropertyLoad { .. } => {
                        let decl_id = env.identifiers[instr.lvalue.identifier].declaration_id;
                        declarations[decl_id] = Some(scope);
                    }
                    _ => {}
                }
            }
        }

        // Terminal operands
        for op in visitors::each_terminal_operand(&block.terminal) {
            handle_place(
                op.identifier,
                &declarations,
                &traversal,
                &pruned_scopes,
                &mut used_outside_declaring_scope,
                env,
            );
        }
    }

    used_outside_declaring_scope
}

// =============================================================================
// collectTemporariesSidemap
// =============================================================================

/// Corresponds to TS `collectTemporariesSidemap`.
fn collect_temporaries_sidemap<'a>(
    func: &HirFunction<'a>,
    env: &Environment<'a>,
    used_outside_declaring_scope: &DenseBitSet,
) -> TemporariesMap<'a> {
    let mut temporaries = IndexVec::from_vec((0..env.identifiers.len()).map(|_| None).collect());
    collect_temporaries_sidemap_impl(
        func,
        env,
        used_outside_declaring_scope,
        &mut temporaries,
        None,
    );
    temporaries
}

/// Corresponds to TS `isLoadContextMutable`.
fn is_load_context_mutable(
    value: &InstructionValue,
    id: EvaluationOrder,
    env: &Environment,
) -> bool {
    if let InstructionValue::LoadContext { place, .. } = value
        && let Some(scope_id) = env.identifiers[place.identifier].scope
    {
        let scope_range = &env.scopes[scope_id].range;
        return id >= scope_range.end;
    }
    false
}

/// Corresponds to TS `convertHoistedLValueKind` — returns None for non-hoisted kinds.
fn convert_hoisted_lvalue_kind(kind: InstructionKind) -> Option<InstructionKind> {
    match kind {
        InstructionKind::HoistedLet => Some(InstructionKind::Let),
        InstructionKind::HoistedConst => Some(InstructionKind::Const),
        InstructionKind::HoistedFunction => Some(InstructionKind::Function),
        _ => None,
    }
}

/// Recursive implementation. Corresponds to TS `collectTemporariesSidemapImpl`.
fn collect_temporaries_sidemap_impl<'a>(
    func: &HirFunction<'a>,
    env: &Environment<'a>,
    used_outside_declaring_scope: &DenseBitSet,
    temporaries: &mut TemporariesMap<'a>,
    inner_fn_context: Option<EvaluationOrder>,
) {
    for (_block_id, block) in &func.body.blocks {
        for &instr_id in &block.instructions {
            let instr = &func.instructions[instr_id.index()];
            let instr_eval_order =
                if let Some(outer_id) = inner_fn_context { outer_id } else { instr.id };
            let lvalue_decl_id = env.identifiers[instr.lvalue.identifier].declaration_id;
            let used_outside = used_outside_declaring_scope.contains(lvalue_decl_id.index());

            match &instr.value {
                InstructionValue::PropertyLoad {
                    object,
                    property,
                    computed,
                    property_span,
                    span,
                } if !used_outside => {
                    if inner_fn_context.is_none() || temporaries[object.identifier].is_some() {
                        let prop = get_property(
                            object,
                            PropertyAccess {
                                property: *property,
                                computed: *computed,
                                optional: false,
                                span: *span,
                                property_span: *property_span,
                            },
                            temporaries,
                            env.allocator,
                        );
                        temporaries[instr.lvalue.identifier] = Some(prop);
                    }
                }
                InstructionValue::LoadLocal { place, span, .. }
                    if env.identifiers[instr.lvalue.identifier].name.is_none()
                        && env.identifiers[place.identifier].name.is_some()
                        && !used_outside =>
                {
                    if inner_fn_context.is_none()
                        || func.context.iter().any(|ctx| ctx.identifier == place.identifier)
                    {
                        temporaries[instr.lvalue.identifier] = Some(ReactiveScopeDependency {
                            identifier: place.identifier,
                            reactive: place.reactive,
                            path: ArenaVec::new_in(&env.allocator),
                            span: *span,
                        });
                    }
                }
                value @ InstructionValue::LoadContext { place, span, .. }
                    if is_load_context_mutable(value, instr_eval_order, env)
                        && env.identifiers[instr.lvalue.identifier].name.is_none()
                        && env.identifiers[place.identifier].name.is_some()
                        && !used_outside =>
                {
                    if inner_fn_context.is_none()
                        || func.context.iter().any(|ctx| ctx.identifier == place.identifier)
                    {
                        temporaries[instr.lvalue.identifier] = Some(ReactiveScopeDependency {
                            identifier: place.identifier,
                            reactive: place.reactive,
                            path: ArenaVec::new_in(&env.allocator),
                            span: *span,
                        });
                    }
                }
                InstructionValue::FunctionExpression { lowered_func, .. }
                | InstructionValue::ObjectMethod { lowered_func, .. } => {
                    let inner_func = &env.functions[lowered_func.func];
                    let ctx = inner_fn_context.unwrap_or(instr.id);
                    collect_temporaries_sidemap_impl(
                        inner_func,
                        env,
                        used_outside_declaring_scope,
                        temporaries,
                        Some(ctx),
                    );
                }
                _ => {}
            }
        }
    }
}

/// Corresponds to TS `getProperty`.
#[derive(Clone, Copy)]
struct PropertyAccess<'a> {
    property: PropertyLiteral<'a>,
    computed: bool,
    optional: bool,
    span: Option<Span>,
    property_span: Option<Span>,
}

fn get_property<'a>(
    object: &Place,
    access: PropertyAccess<'a>,
    temporaries: &TemporariesMap<'a>,
    alloc: &'a Allocator,
) -> ReactiveScopeDependency<'a> {
    let property_span = access.property_span.or(access.span);
    let resolved = temporaries[object.identifier].as_ref();
    if let Some(resolved) = resolved {
        let mut path = resolved.path.clone_in(alloc);
        path.push(DependencyPathEntry {
            property: access.property,
            computed: access.computed,
            optional: access.optional,
            span: property_span,
        });
        ReactiveScopeDependency {
            identifier: resolved.identifier,
            reactive: resolved.reactive,
            path,
            span: access.span,
        }
    } else {
        ReactiveScopeDependency {
            identifier: object.identifier,
            reactive: object.reactive,
            path: ArenaVec::from_array_in(
                [DependencyPathEntry {
                    property: access.property,
                    computed: access.computed,
                    optional: access.optional,
                    span: property_span,
                }],
                &alloc,
            ),
            span: access.span,
        }
    }
}

// =============================================================================
// CollectOptionalChainDependencies
// =============================================================================

struct OptionalChainSidemap<'a> {
    temporaries_read_in_optional: TemporariesMap<'a>,
    processed_instrs_in_optional: FxHashSet<ProcessedInstr>,
    hoistable_objects: FxHashMap<BlockId, ReactiveScopeDependency<'a>>,
}

/// We track processed instructions/terminals by their lvalue IdentifierId + block id.
/// In TS this uses reference identity (Set<Instruction | Terminal>).
/// We use IdentifierId for instructions (globally unique across functions) and
/// BlockId for terminals. Note: EvaluationOrder (instruction id) is NOT unique
/// across functions, so we cannot use it here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum ProcessedInstr {
    Instruction(IdentifierId),
    Terminal(BlockId),
}

fn collect_optional_chain_sidemap<'a>(
    func: &HirFunction<'a>,
    env: &Environment<'a>,
) -> OptionalChainSidemap<'a> {
    let mut ctx = OptionalTraversalContext {
        seen_optionals: FxHashSet::default(),
        processed_instrs_in_optional: FxHashSet::default(),
        temporaries_read_in_optional: IndexVec::from_vec(
            (0..env.identifiers.len()).map(|_| None).collect(),
        ),
        hoistable_objects: FxHashMap::default(),
        alloc: env.allocator,
    };

    traverse_function_optional(func, env, &mut ctx);

    OptionalChainSidemap {
        temporaries_read_in_optional: ctx.temporaries_read_in_optional,
        processed_instrs_in_optional: ctx.processed_instrs_in_optional,
        hoistable_objects: ctx.hoistable_objects,
    }
}

struct OptionalTraversalContext<'a> {
    seen_optionals: FxHashSet<BlockId>,
    processed_instrs_in_optional: FxHashSet<ProcessedInstr>,
    temporaries_read_in_optional: TemporariesMap<'a>,
    hoistable_objects: FxHashMap<BlockId, ReactiveScopeDependency<'a>>,
    alloc: &'a Allocator,
}

fn traverse_function_optional<'a>(
    func: &HirFunction<'a>,
    env: &Environment<'a>,
    ctx: &mut OptionalTraversalContext<'a>,
) {
    for (_block_id, block) in &func.body.blocks {
        for &instr_id in &block.instructions {
            let instr = &func.instructions[instr_id.index()];
            match &instr.value {
                InstructionValue::FunctionExpression { lowered_func, .. }
                | InstructionValue::ObjectMethod { lowered_func, .. } => {
                    let inner_func = &env.functions[lowered_func.func];
                    traverse_function_optional(inner_func, env, ctx);
                }
                _ => {}
            }
        }
        if let Terminal::Optional { .. } = &block.terminal
            && !ctx.seen_optionals.contains(&block.id)
        {
            traverse_optional_block(block, func, ctx, None);
        }
    }
}

struct MatchConsequentResult<'a> {
    consequent_id: IdentifierId,
    property: PropertyLiteral<'a>,
    computed: bool,
    property_id: IdentifierId,
    store_local_lvalue_id: IdentifierId,
    consequent_goto: BlockId,
    property_load_span: Option<Span>,
    property_span: Option<Span>,
}

fn match_optional_test_block<'a>(
    test: &Terminal,
    func: &HirFunction<'a>,
) -> Option<MatchConsequentResult<'a>> {
    let (test_place, consequent_block_id, alternate_block_id) = match test {
        Terminal::Branch { test, consequent, alternate, .. } => (test, *consequent, *alternate),
        _ => return None,
    };

    let consequent_block = func.body.blocks.get(&consequent_block_id)?;
    if consequent_block.instructions.len() != 2 {
        return None;
    }

    let instr0 = &func.instructions[consequent_block.instructions[0].index()];
    let instr1 = &func.instructions[consequent_block.instructions[1].index()];

    let (property_load_object, property, computed, property_load_span, property_span) =
        match &instr0.value {
            InstructionValue::PropertyLoad { object, property, computed, property_span, span } => {
                (object, property, computed, span, property_span)
            }
            _ => return None,
        };

    let store_local_value = match &instr1.value {
        InstructionValue::StoreLocal { value, lvalue, .. } => {
            // Verify the store local's value matches the property load's lvalue
            if value.identifier != instr0.lvalue.identifier {
                return None;
            }
            &lvalue.place
        }
        _ => return None,
    };

    // Verify property load's object matches the test
    if property_load_object.identifier != test_place.identifier {
        return None;
    }

    // Check consequent block terminal is goto break
    match &consequent_block.terminal {
        Terminal::Goto { variant: GotoVariant::Break, block: goto_block, .. } => {
            // Verify alternate block structure
            let alternate_block = func.body.blocks.get(&alternate_block_id)?;
            if alternate_block.instructions.len() != 2 {
                return None;
            }
            let alt_instr0 = &func.instructions[alternate_block.instructions[0].index()];
            let alt_instr1 = &func.instructions[alternate_block.instructions[1].index()];
            match (&alt_instr0.value, &alt_instr1.value) {
                (InstructionValue::Primitive { .. }, InstructionValue::StoreLocal { .. }) => {}
                _ => return None,
            }

            Some(MatchConsequentResult {
                consequent_id: store_local_value.identifier,
                property: *property,
                computed: *computed,
                property_id: instr0.lvalue.identifier,
                store_local_lvalue_id: instr1.lvalue.identifier,
                consequent_goto: *goto_block,
                property_load_span: *property_load_span,
                property_span: *property_span,
            })
        }
        _ => None,
    }
}

fn traverse_optional_block<'a>(
    optional_block: &BasicBlock,
    func: &HirFunction<'a>,
    ctx: &mut OptionalTraversalContext<'a>,
    outer_alternate: Option<BlockId>,
) -> Option<(IdentifierId, BlockId)> {
    ctx.seen_optionals.insert(optional_block.id);

    let (test_block_id, is_optional, fallthrough_block_id) = match &optional_block.terminal {
        Terminal::Optional { test, optional, fallthrough, .. } => (*test, *optional, *fallthrough),
        _ => return None,
    };

    let maybe_test_block = func.body.blocks.get(&test_block_id)?;
    let mut inner_guard = None;

    let (test_block, base_object) = match &maybe_test_block.terminal {
        Terminal::Branch { .. } => {
            // Base case: optional must be true
            if !is_optional {
                return None;
            }
            // Match base expression that is straightforward PropertyLoad chain
            if maybe_test_block.instructions.is_empty() {
                return None;
            }
            let first_instr = &func.instructions[maybe_test_block.instructions[0].index()];
            if !matches!(&first_instr.value, InstructionValue::LoadLocal { .. }) {
                return None;
            }

            let mut path = ArenaVec::new_in(&ctx.alloc);
            for i in 1..maybe_test_block.instructions.len() {
                let curr_instr = &func.instructions[maybe_test_block.instructions[i].index()];
                let prev_instr = &func.instructions[maybe_test_block.instructions[i - 1].index()];
                match &curr_instr.value {
                    InstructionValue::PropertyLoad {
                        object,
                        property,
                        computed,
                        property_span,
                        span,
                    } if object.identifier == prev_instr.lvalue.identifier => {
                        path.push(DependencyPathEntry {
                            property: *property,
                            computed: *computed,
                            optional: false,
                            span: property_span.or(*span),
                        });
                    }
                    _ => return None,
                }
            }

            // Verify test expression matches last instruction's lvalue
            let last_instr_id = *maybe_test_block.instructions.last().unwrap();
            let last_instr = &func.instructions[last_instr_id.index()];
            let test_ident = match &maybe_test_block.terminal {
                Terminal::Branch { test, .. } => test.identifier,
                _ => return None,
            };
            if test_ident != last_instr.lvalue.identifier {
                return None;
            }

            let first_place = match &first_instr.value {
                InstructionValue::LoadLocal { place, .. } => place,
                _ => return None,
            };

            let base = ReactiveScopeDependency {
                identifier: first_place.identifier,
                reactive: first_place.reactive,
                path,
                span: first_place.span,
            };
            (maybe_test_block, base)
        }
        Terminal::Optional {
            fallthrough: inner_fallthrough, optional: _inner_optional, ..
        } => {
            let test_block = func.body.blocks.get(inner_fallthrough)?;
            if !matches!(&test_block.terminal, Terminal::Branch { .. }) {
                return None;
            }

            // Recurse into inner optional
            let inner_alternate = match &test_block.terminal {
                Terminal::Branch { alternate, .. } => Some(*alternate),
                _ => None,
            };
            let inner_optional_result =
                traverse_optional_block(maybe_test_block, func, ctx, inner_alternate);
            let (inner_optional_id, inner_guard_block_id) = inner_optional_result?;
            if !is_optional {
                // Keep the guard unless the continuation can be represented as
                // a property path. This also covers independently lowered TS wrappers.
                ctx.processed_instrs_in_optional
                    .remove(&ProcessedInstr::Terminal(inner_guard_block_id));
                inner_guard = Some(inner_guard_block_id);
            }

            // Check that inner optional is part of the same chain
            let test_ident = match &test_block.terminal {
                Terminal::Branch { test, .. } => test.identifier,
                _ => return None,
            };
            if test_ident != inner_optional_id {
                return None;
            }

            if !is_optional {
                // Non-optional load: record that PropertyLoads from inner optional are hoistable
                if let Some(inner_dep) = &ctx.temporaries_read_in_optional[inner_optional_id] {
                    let inner_dep = inner_dep.clone_in(ctx.alloc);
                    ctx.hoistable_objects.insert(optional_block.id, inner_dep);
                }
            }

            let base = ctx.temporaries_read_in_optional[inner_optional_id]
                .as_ref()
                .map(|d| d.clone_in(ctx.alloc))?;
            (test_block, base)
        }
        _ => return None,
    };
    let test_terminal = &test_block.terminal;

    // Verify alternate matches outer_alternate if present
    if let Some(outer_alt) = outer_alternate {
        let test_alternate = match test_terminal {
            Terminal::Branch { alternate, .. } => *alternate,
            _ => return None,
        };
        if test_alternate == outer_alt {
            // Verify optional block has no instructions
            if !optional_block.instructions.is_empty() {
                return None;
            }
        }
    }

    let match_result = match_optional_test_block(test_terminal, func)?;

    // Verify consequent goto matches optional fallthrough
    if match_result.consequent_goto != fallthrough_block_id {
        return None;
    }

    let load = ReactiveScopeDependency {
        identifier: base_object.identifier,
        reactive: base_object.reactive,
        path: {
            let mut p = base_object.path;
            p.push(DependencyPathEntry {
                property: match_result.property,
                computed: match_result.computed,
                optional: is_optional,
                span: match_result.property_span.or(match_result.property_load_span),
            });
            p
        },
        span: match_result.property_load_span,
    };

    if let Some(inner_guard) = inner_guard {
        ctx.processed_instrs_in_optional.insert(ProcessedInstr::Terminal(inner_guard));
    }
    ctx.processed_instrs_in_optional
        .insert(ProcessedInstr::Instruction(match_result.store_local_lvalue_id));
    ctx.processed_instrs_in_optional.insert(ProcessedInstr::Terminal(test_block.id));
    ctx.temporaries_read_in_optional[match_result.consequent_id] = Some(load.clone_in(ctx.alloc));
    ctx.temporaries_read_in_optional[match_result.property_id] = Some(load);

    Some((match_result.consequent_id, test_block.id))
}

// =============================================================================
// CollectHoistablePropertyLoads
// =============================================================================

#[derive(Debug)]
enum SmallPropMap<'a> {
    Small(SmallVec<[(PropertyLiteral<'a>, usize); 2]>),
    Large(Box<FxHashMap<PropertyLiteral<'a>, usize>>),
}

impl<'a> Default for SmallPropMap<'a> {
    fn default() -> Self {
        Self::Small(SmallVec::new())
    }
}

impl<'a> SmallPropMap<'a> {
    #[inline]
    fn get(&self, key: &PropertyLiteral<'a>) -> Option<usize> {
        match self {
            Self::Small(entries) => entries.iter().find_map(|(k, v)| (k == key).then_some(*v)),
            Self::Large(map) => map.get(key).copied(),
        }
    }

    #[inline]
    fn insert(&mut self, key: PropertyLiteral<'a>, val: usize) {
        match self {
            Self::Small(entries) => {
                for (k, v) in entries.iter_mut() {
                    if *k == key {
                        *v = val;
                        return;
                    }
                }
                entries.push((key, val));
                if entries.len() >= 16 {
                    let map: FxHashMap<PropertyLiteral<'a>, usize> =
                        entries.iter().copied().collect();
                    *self = Self::Large(Box::new(map));
                }
            }
            Self::Large(map) => {
                map.insert(key, val);
            }
        }
    }
}

#[derive(Debug)]
struct PropertyPathNode<'a> {
    properties: SmallPropMap<'a>,
    optional_properties: SmallPropMap<'a>,
    full_path: ReactiveScopeDependency<'a>,
    has_optional: bool,
}

struct PropertyPathRegistry<'a> {
    nodes: Vec<PropertyPathNode<'a>>,
    roots: FxHashMap<IdentifierId, usize>,
    nodes_by_root: FxHashMap<IdentifierId, SmallVec<[usize; 4]>>,
    optional_nodes: DenseBitSet,
    has_any_optional: bool,
    alloc: &'a Allocator,
}

impl<'a> PropertyPathRegistry<'a> {
    fn new(alloc: &'a Allocator) -> Self {
        Self {
            nodes: Vec::new(),
            roots: FxHashMap::default(),
            nodes_by_root: FxHashMap::default(),
            optional_nodes: DenseBitSet::new(),
            has_any_optional: false,
            alloc,
        }
    }

    fn get_or_create_identifier(
        &mut self,
        identifier_id: IdentifierId,
        reactive: bool,
        span: Option<Span>,
    ) -> usize {
        if let Some(&idx) = self.roots.get(&identifier_id) {
            return idx;
        }
        let idx = self.nodes.len();
        self.nodes.push(PropertyPathNode {
            properties: SmallPropMap::default(),
            optional_properties: SmallPropMap::default(),
            full_path: ReactiveScopeDependency {
                identifier: identifier_id,
                reactive,
                path: ArenaVec::new_in(&self.alloc),
                span,
            },
            has_optional: false,
        });
        self.roots.insert(identifier_id, idx);
        self.nodes_by_root.entry(identifier_id).or_default().push(idx);
        idx
    }

    fn get_or_create_property_entry(
        &mut self,
        parent_idx: usize,
        entry: &DependencyPathEntry<'a>,
    ) -> usize {
        let map_key = entry.property;
        let existing = if entry.optional {
            self.nodes[parent_idx].optional_properties.get(&map_key)
        } else {
            self.nodes[parent_idx].properties.get(&map_key)
        };
        if let Some(idx) = existing {
            return idx;
        }
        let parent = &self.nodes[parent_idx];
        let parent_has_optional = parent.has_optional;
        // `identifier`/`reactive` are `Copy`, and `path` is the only field that
        // owns an arena allocation — clone it exactly once. Cloning the whole
        // parent `full_path` first (as `clone_in`) would strand a duplicate path
        // in the compilation arena that is never reclaimed.
        let identifier = parent.full_path.identifier;
        let reactive = parent.full_path.reactive;
        let mut new_path = parent.full_path.path.clone_in(self.alloc);
        let idx = self.nodes.len();
        new_path.push(*entry);
        let has_optional = parent_has_optional || entry.optional;
        self.nodes.push(PropertyPathNode {
            properties: SmallPropMap::default(),
            optional_properties: SmallPropMap::default(),
            full_path: ReactiveScopeDependency {
                identifier,
                reactive,
                path: new_path,
                span: entry.span,
            },
            has_optional,
        });
        if has_optional {
            self.has_any_optional = true;
            self.optional_nodes.insert(idx);
        }
        self.nodes_by_root.entry(identifier).or_default().push(idx);
        if entry.optional {
            self.nodes[parent_idx].optional_properties.insert(map_key, idx);
        } else {
            self.nodes[parent_idx].properties.insert(map_key, idx);
        }
        idx
    }

    fn get_or_create_property(&mut self, dep: &ReactiveScopeDependency<'a>) -> usize {
        let mut curr = self.get_or_create_identifier(dep.identifier, dep.reactive, dep.span);
        for entry in &dep.path {
            curr = self.get_or_create_property_entry(curr, entry);
        }
        curr
    }
}

/// Reduces optional chains in a bitset of property path nodes.
///
/// Any two optional chains with different operations (`.` vs `?.`) but the same set
/// of property string paths de-duplicates. If unconditional reads from `<base>` are
/// hoistable (i.e., `<base>` is in the set), we replace `<base>?.PROPERTY` with
/// `<base>.PROPERTY`.
///
/// Port of `reduceMaybeOptionalChains` from CollectHoistablePropertyLoads.ts.
fn reduce_maybe_optional_chains(
    nodes: &mut DenseBitSet,
    registry: &mut PropertyPathRegistry<'_>,
) -> bool {
    if !registry.has_any_optional || !nodes.any_in(&registry.optional_nodes) {
        return false;
    }

    let mut optional_chain_nodes = nodes.clone();
    optional_chain_nodes.intersect_with(&registry.optional_nodes);

    let mut any_changed = false;
    let mut to_process: SmallVec<[usize; 8]> = SmallVec::new();
    let mut path_buf: SmallVec<[DependencyPathEntry<'_>; 8]> = SmallVec::new();

    loop {
        let mut changed = false;
        to_process.clear();
        to_process.extend(optional_chain_nodes.iter());

        for &original_idx in &to_process {
            let (identifier, reactive, span) = {
                let fp = &registry.nodes[original_idx].full_path;
                path_buf.clear();
                path_buf.extend_from_slice(&fp.path);
                (fp.identifier, fp.reactive, fp.span)
            };

            let mut curr_node = registry.get_or_create_identifier(identifier, reactive, span);

            for &entry in &path_buf {
                // If the base is known to be non-null (in the set), replace optional with non-optional
                let next_entry = if entry.optional && nodes.contains(curr_node) {
                    DependencyPathEntry {
                        property: entry.property,
                        computed: entry.computed,
                        optional: false,
                        span: entry.span,
                    }
                } else {
                    entry
                };
                curr_node = registry.get_or_create_property_entry(curr_node, &next_entry);
            }

            if curr_node != original_idx {
                changed = true;
                any_changed = true;
                optional_chain_nodes.remove(original_idx);
                if registry.nodes[curr_node].has_optional {
                    optional_chain_nodes.insert(curr_node);
                }
                nodes.remove(original_idx);
                nodes.insert(curr_node);
            }
        }

        if !changed {
            break;
        }
    }
    any_changed
}

struct CollectHoistableContext<'a, 'e> {
    temporaries: &'e TemporariesMap<'a>,
    known_immutable_identifiers: &'e FxHashSet<IdentifierId>,
    hoistable_from_optionals: &'e FxHashMap<BlockId, ReactiveScopeDependency<'a>>,
    nested_fn_immutable_context: Option<&'e FxHashSet<IdentifierId>>,
    assumed_invoked_fns: &'e FxHashSet<FunctionId>,
}

fn is_immutable_at_instr(
    identifier_id: IdentifierId,
    instr_id: EvaluationOrder,
    env: &Environment,
    ctx: &CollectHoistableContext,
) -> bool {
    if let Some(nested_ctx) = ctx.nested_fn_immutable_context {
        return nested_ctx.contains(&identifier_id);
    }
    let ident = &env.identifiers[identifier_id];
    let mutable_at_instr =
        ident.mutable_range.end > ident.mutable_range.start + 1 && ident.scope.is_some() && {
            let scope = &env.scopes[ident.scope.unwrap()];
            in_range(instr_id, &scope.range)
        };
    !mutable_at_instr || ctx.known_immutable_identifiers.contains(&identifier_id)
}

fn in_range(id: EvaluationOrder, range: &MutableRange) -> bool {
    id >= range.start && id < range.end
}

fn get_maybe_non_null_in_instruction<'a>(
    value: &InstructionValue<'a>,
    temporaries: &TemporariesMap<'a>,
    alloc: &'a Allocator,
) -> Option<ReactiveScopeDependency<'a>> {
    match value {
        InstructionValue::PropertyLoad { object, .. } => {
            Some(temporaries[object.identifier].as_ref().map(|d| d.clone_in(alloc)).unwrap_or_else(
                || ReactiveScopeDependency {
                    identifier: object.identifier,
                    reactive: object.reactive,
                    path: ArenaVec::new_in(&alloc),
                    span: object.span,
                },
            ))
        }
        InstructionValue::Destructure { value: val, .. } => {
            temporaries[val.identifier].as_ref().map(|d| d.clone_in(alloc))
        }
        InstructionValue::ComputedLoad { object, .. } => {
            temporaries[object.identifier].as_ref().map(|d| d.clone_in(alloc))
        }
        _ => None,
    }
}

/// Corresponds to TS `getAssumedInvokedFunctions`.
/// Returns the set of LoweredFunction FunctionIds that are assumed to be invoked.
/// The `temporaries` map is shared across recursive calls (matching TS behavior where
/// the same Map is passed to recursive invocations for inner functions).
fn get_assumed_invoked_functions(func: &HirFunction, env: &Environment) -> FxHashSet<FunctionId> {
    let mut temporaries: FxHashMap<IdentifierId, (FunctionId, FxHashSet<FunctionId>)> =
        FxHashMap::default();
    get_assumed_invoked_functions_impl(func, env, &mut temporaries)
}

fn get_assumed_invoked_functions_impl(
    func: &HirFunction,
    env: &Environment,
    temporaries: &mut FxHashMap<IdentifierId, (FunctionId, FxHashSet<FunctionId>)>,
) -> FxHashSet<FunctionId> {
    let mut hoistable: FxHashSet<FunctionId> = FxHashSet::default();

    let mut has_call_expression = false;
    // Step 1: Collect identifier to function expression mappings
    for (_block_id, block) in &func.body.blocks {
        for &instr_id in &block.instructions {
            let instr = &func.instructions[instr_id.index()];
            match &instr.value {
                InstructionValue::FunctionExpression { lowered_func, .. } => {
                    temporaries
                        .insert(instr.lvalue.identifier, (lowered_func.func, FxHashSet::default()));
                }
                InstructionValue::StoreLocal { value: val, lvalue, .. } => {
                    if let Some(entry) = temporaries.get(&val.identifier).cloned() {
                        temporaries.insert(lvalue.place.identifier, entry);
                    }
                }
                InstructionValue::LoadLocal { place, .. } => {
                    if let Some(entry) = temporaries.get(&place.identifier).cloned() {
                        temporaries.insert(instr.lvalue.identifier, entry);
                    }
                }
                InstructionValue::CallExpression { .. } => {
                    has_call_expression = true;
                }
                _ => {}
            }
        }
    }

    if temporaries.is_empty() {
        return hoistable;
    }

    // Unlike the TS implementation, a call inside a conditional or a loop does
    // not prove that a closure runs during render. Hoisting its property reads
    // can throw even when the branch or loop body never executes.
    // Single-block functions execute their entry block unconditionally, and
    // functions without CallExpression never query `unconditional`; skipping
    // `compute_unconditional_blocks` avoids O(env.next_block_id_counter)
    // allocations for every inner closure.
    let single_block = func.body.blocks.len() <= 1;
    let unconditional = if single_block || !has_call_expression {
        None
    } else {
        Some(
            crate::react_compiler_hir::dominator::compute_unconditional_blocks(
                func,
                env.next_block_id_counter,
            )
            .unwrap_or_default(),
        )
    };

    // Step 2: Forward pass to analyze assumed function calls
    for (block_id, block) in &func.body.blocks {
        let block_is_unconditional =
            single_block || unconditional.as_ref().is_some_and(|u| u.contains(block_id));
        for &instr_id in &block.instructions {
            let instr = &func.instructions[instr_id.index()];
            match &instr.value {
                InstructionValue::CallExpression { callee, args, .. } if block_is_unconditional => {
                    let callee_ty = &env.types[env.identifiers[callee.identifier].type_];
                    let maybe_hook = env.get_hook_kind_for_type(callee_ty).ok().flatten();
                    if let Some(entry) = temporaries.get(&callee.identifier) {
                        // Direct calls
                        hoistable.insert(entry.0);
                    } else if maybe_hook.is_some() {
                        // Assume arguments to all hooks are safe to invoke
                        for arg in args {
                            if let PlaceOrSpread::Place(p) = arg
                                && let Some(entry) = temporaries.get(&p.identifier)
                            {
                                hoistable.insert(entry.0);
                            }
                        }
                    }
                }
                // Unlike the TS implementation, functions passed to JSX are not assumed
                // invoked: event handlers run after render, if at all, so their property
                // reads must not become cache guards that run during render.
                InstructionValue::FunctionExpression { lowered_func, .. } => {
                    // Recursively traverse into other function expressions
                    // TS passes the shared temporaries map to the recursive call
                    let inner_func = &env.functions[lowered_func.func];
                    let lambdas_called =
                        get_assumed_invoked_functions_impl(inner_func, env, temporaries);
                    if let Some(entry) = temporaries.get_mut(&instr.lvalue.identifier) {
                        for called in lambdas_called {
                            entry.1.insert(called);
                        }
                    }
                }
                _ => {}
            }
        }

        // Assume directly returned functions are safe to call
        if let Terminal::Return { value, .. } = &block.terminal
            && let Some(entry) = temporaries.get(&value.identifier)
        {
            hoistable.insert(entry.0);
        }
    }

    // Step 3: Propagate assumed-invoked status through mayInvoke chains
    let mut changed = true;
    while changed {
        changed = false;
        // Two-phase: collect then insert
        let mut to_add = Vec::new();
        for (func_id, may_invoke) in temporaries.values() {
            if hoistable.contains(func_id) {
                for &called in may_invoke {
                    if !hoistable.contains(&called) {
                        to_add.push(called);
                    }
                }
            }
        }
        for id in to_add {
            changed = true;
            hoistable.insert(id);
        }
        if !changed {
            break;
        }
    }

    hoistable
}

fn collect_non_nulls_in_blocks<'a>(
    func: &HirFunction<'a>,
    env: &Environment<'a>,
    ctx: &CollectHoistableContext<'a, '_>,
    registry: &mut PropertyPathRegistry<'a>,
) -> Vec<DenseBitSet> {
    // Known non-null identifiers (e.g. component props)
    let mut known_non_null = DenseBitSet::new();
    if func.fn_type == ReactFunctionType::Component
        && !func.params.is_empty()
        && let ParamPattern::Place(place) = &func.params[0]
    {
        let node_idx = registry.get_or_create_identifier(place.identifier, true, place.span);
        known_non_null.insert(node_idx);
    }

    let mut nodes: Vec<DenseBitSet> = Vec::with_capacity(func.body.blocks.len());

    for (block_id, block) in &func.body.blocks {
        let mut assumed = known_non_null.clone();

        // Check hoistable from optionals
        if let Some(optional_chain) = ctx.hoistable_from_optionals.get(block_id) {
            let node_idx = registry.get_or_create_property(optional_chain);
            assumed.insert(node_idx);
        }

        for &instr_id in &block.instructions {
            let instr = &func.instructions[instr_id.index()];
            if let Some(path) =
                get_maybe_non_null_in_instruction(&instr.value, ctx.temporaries, env.allocator)
            {
                let path_ident = path.identifier;
                if is_immutable_at_instr(path_ident, instr.id, env, ctx) {
                    let node_idx = registry.get_or_create_property(&path);
                    assumed.insert(node_idx);
                }
            }

            // Handle StartMemoize deps for enablePreserveExistingMemoizationGuarantees
            if env.enable_preserve_existing_memoization_guarantees
                && let InstructionValue::StartMemoize { deps: Some(deps), .. } = &instr.value
            {
                for dep in deps {
                    if let ManualMemoDependencyRoot::NamedLocal { value: val, .. } = &dep.root {
                        if !is_immutable_at_instr(val.identifier, instr.id, env, ctx) {
                            continue;
                        }
                        let mut curr = registry.get_or_create_identifier(
                            val.identifier,
                            val.reactive,
                            dep.span,
                        );
                        for i in 0..dep.path.len() {
                            if dep.path[i].optional {
                                break;
                            }
                            assumed.insert(curr);
                            curr = registry.get_or_create_property_entry(curr, &dep.path[i]);
                        }
                    }
                }
            }

            // Handle assumed-invoked inner functions
            if let InstructionValue::FunctionExpression { lowered_func, .. } = &instr.value
                && ctx.assumed_invoked_fns.contains(&lowered_func.func)
            {
                let inner_func = &env.functions[lowered_func.func];
                // Build nested fn immutable context
                let nested_fn_immutable_context: FxHashSet<IdentifierId> = if let Some(existing) =
                    ctx.nested_fn_immutable_context
                {
                    // Already in a nested fn context, use existing
                    existing.clone()
                } else {
                    inner_func
                        .context
                        .iter()
                        .filter(|place| is_immutable_at_instr(place.identifier, instr.id, env, ctx))
                        .map(|place| place.identifier)
                        .collect()
                };
                let inner_assumed = get_assumed_invoked_functions(inner_func, env);
                let inner_ctx = CollectHoistableContext {
                    temporaries: ctx.temporaries,
                    known_immutable_identifiers: &FxHashSet::default(),
                    hoistable_from_optionals: ctx.hoistable_from_optionals,
                    nested_fn_immutable_context: Some(&nested_fn_immutable_context),
                    assumed_invoked_fns: &inner_assumed,
                };
                let inner_nodes =
                    collect_non_nulls_in_blocks(inner_func, env, &inner_ctx, registry);
                // Propagate non-null from inner function
                let inner_working = propagate_non_null(inner_func, inner_nodes, registry);
                // Get hoistables from inner function's entry block (after propagation)
                if let Some(entry_idx) = inner_func.body.blocks.get_index_of(&inner_func.body.entry)
                {
                    assumed.union_with(&inner_working[entry_idx]);
                }
            }
        }

        nodes.push(assumed);
    }

    nodes
}

/// Iterative DFS propagation of non-null information through the CFG using word-parallel
/// `DenseBitSet` operations over compact `0..num_blocks` indices.
///
/// Uses `UNVISITED`/`ACTIVE`/`DONE` state tracking to handle cycles identically to TS
/// `propagateNonNull` (`recursivelyPropagateNonNull`), intersecting only `DONE` neighbors
/// while avoiding native stack overflow on deep CFGs.
fn propagate_non_null(
    func: &HirFunction,
    mut working: Vec<DenseBitSet>,
    registry: &mut PropertyPathRegistry<'_>,
) -> Vec<DenseBitSet> {
    let num_blocks = func.body.blocks.len();
    if num_blocks <= 1 {
        if let Some(objects) = working.first_mut() {
            reduce_maybe_optional_chains(objects, registry);
        }
        return working;
    }

    // Build compact 0..num_blocks predecessor and successor adjacency lists.
    // Sort successors by BlockId to preserve exact BTreeSet iteration order.
    let mut preds: Vec<SmallVec<[usize; 2]>> = vec![SmallVec::new(); num_blocks];
    let mut succs_with_id: Vec<SmallVec<[(BlockId, usize); 2]>> = vec![SmallVec::new(); num_blocks];
    for (b_idx, (&block_id, block)) in func.body.blocks.iter().enumerate() {
        for pred_id in &block.preds {
            if let Some(p_idx) = func.body.blocks.get_index_of(pred_id) {
                preds[b_idx].push(p_idx);
                succs_with_id[p_idx].push((block_id, b_idx));
            }
        }
    }
    let mut succs: Vec<SmallVec<[usize; 2]>> = Vec::with_capacity(num_blocks);
    for mut list in succs_with_id {
        if list.len() > 1 {
            list.sort_unstable_by_key(|&(bid, _)| bid);
            list.dedup_by_key(|(bid, _)| *bid);
        }
        succs.push(list.into_iter().map(|(_, idx)| idx).collect());
    }

    const UNVISITED: u8 = 0;
    const ACTIVE: u8 = 1;
    const DONE: u8 = 2;

    let mut traversal_state = vec![UNVISITED; num_blocks];
    let mut dfs_stack: Vec<(usize, usize)> = Vec::with_capacity(num_blocks);
    let mut neighbor_intersection = DenseBitSet::new();

    let run_pass = |order_forward: bool,
                    adj: &[SmallVec<[usize; 2]>],
                    traversal_state: &mut [u8],
                    dfs_stack: &mut Vec<(usize, usize)>,
                    neighbor_intersection: &mut DenseBitSet,
                    working: &mut [DenseBitSet],
                    registry: &mut PropertyPathRegistry<'_>|
     -> bool {
        traversal_state.fill(UNVISITED);
        let mut changed = false;
        let len = working.len();
        for step in 0..len {
            let start = if order_forward { step } else { len - 1 - step };
            if traversal_state[start] != UNVISITED {
                continue;
            }
            traversal_state[start] = ACTIVE;
            dfs_stack.push((start, 0));

            while let Some((node_idx, next_pos)) = dfs_stack.last_mut() {
                let cur = *node_idx;
                let neighbors = &adj[cur];
                let mut pushed = false;
                while *next_pos < neighbors.len() {
                    let nb = neighbors[*next_pos];
                    *next_pos += 1;
                    if traversal_state[nb] == UNVISITED {
                        traversal_state[nb] = ACTIVE;
                        dfs_stack.push((nb, 0));
                        pushed = true;
                        break;
                    }
                }
                if pushed {
                    continue;
                }

                dfs_stack.pop();

                // Intersect all DONE neighbors using word-parallel bitset ops.
                neighbor_intersection.clear();
                let mut has_done_neighbor = false;
                for &nb in &adj[cur] {
                    if traversal_state[nb] != DONE {
                        continue;
                    }
                    if has_done_neighbor {
                        neighbor_intersection.intersect_with(&working[nb]);
                    } else {
                        neighbor_intersection.clone_from(&working[nb]);
                        has_done_neighbor = true;
                    }
                }

                let objects = &mut working[cur];
                let previous = registry.has_any_optional.then(|| objects.clone());
                let mut node_changed = false;
                if has_done_neighbor {
                    node_changed |= objects.union_with(neighbor_intersection);
                }
                if registry.has_any_optional {
                    node_changed |= reduce_maybe_optional_chains(objects, registry);
                }
                // The union can re-add an optional path that the reduction collapses again;
                // compare the net state so the fixpoint converges immediately.
                if let Some(previous) = previous {
                    node_changed = previous != *objects;
                }
                traversal_state[cur] = DONE;
                changed |= node_changed;
            }
        }
        changed
    };

    for _ in 0..100 {
        let mut changed = false;
        changed |= run_pass(
            true,
            &preds,
            &mut traversal_state,
            &mut dfs_stack,
            &mut neighbor_intersection,
            &mut working,
            registry,
        );
        changed |= run_pass(
            false,
            &succs,
            &mut traversal_state,
            &mut dfs_stack,
            &mut neighbor_intersection,
            &mut working,
            registry,
        );
        if !changed {
            break;
        }
    }

    working
}

fn collect_hoistable_and_propagate<'a>(
    func: &HirFunction<'a>,
    env: &Environment<'a>,
    temporaries: &TemporariesMap<'a>,
    hoistable_from_optionals: &FxHashMap<BlockId, ReactiveScopeDependency<'a>>,
) -> (Vec<DenseBitSet>, PropertyPathRegistry<'a>) {
    let mut registry = PropertyPathRegistry::new(env.allocator);
    let assumed_invoked_fns = get_assumed_invoked_functions(func, env);
    let known_immutable_identifiers: FxHashSet<IdentifierId> = if func.fn_type
        == ReactFunctionType::Component
        || func.fn_type == ReactFunctionType::Hook
    {
        func.params
            .iter()
            .filter_map(|p| match p {
                ParamPattern::Place(place) => Some(place.identifier),
                _ => None,
            })
            .collect()
    } else {
        FxHashSet::default()
    };

    let ctx = CollectHoistableContext {
        temporaries,
        known_immutable_identifiers: &known_immutable_identifiers,
        hoistable_from_optionals,
        nested_fn_immutable_context: None,
        assumed_invoked_fns: &assumed_invoked_fns,
    };

    let nodes = collect_non_nulls_in_blocks(func, env, &ctx, &mut registry);
    let working = propagate_non_null(func, nodes, &mut registry);

    (working, registry)
}

// =============================================================================
// DeriveMinimalDependenciesHIR
// =============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PropertyAccessType {
    OptionalAccess,
    UnconditionalAccess,
    OptionalDependency,
    UnconditionalDependency,
}

fn is_optional_access(access: PropertyAccessType) -> bool {
    matches!(access, PropertyAccessType::OptionalAccess | PropertyAccessType::OptionalDependency)
}

fn is_dependency_access(access: PropertyAccessType) -> bool {
    matches!(
        access,
        PropertyAccessType::OptionalDependency | PropertyAccessType::UnconditionalDependency
    )
}

fn merge_access(a: PropertyAccessType, b: PropertyAccessType) -> PropertyAccessType {
    let is_unconditional = !(is_optional_access(a) && is_optional_access(b));
    let is_dep = is_dependency_access(a) || is_dependency_access(b);
    match (is_unconditional, is_dep) {
        (true, true) => PropertyAccessType::UnconditionalDependency,
        (true, false) => PropertyAccessType::UnconditionalAccess,
        (false, true) => PropertyAccessType::OptionalDependency,
        (false, false) => PropertyAccessType::OptionalAccess,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HoistableAccessType {
    Optional,
    NonNull,
}

struct HoistableNode<'a> {
    properties: FxHashMap<PropertyLiteral<'a>, Box<HoistableNodeEntry<'a>>>,
    access_type: HoistableAccessType,
}

struct HoistableNodeEntry<'a> {
    node: HoistableNode<'a>,
}

struct DependencyNode<'a> {
    properties: FxIndexMap<PropertyLiteral<'a>, Box<DependencyNodeEntry<'a>>>,
    access_type: PropertyAccessType,
    computed: bool,
    span: Option<Span>,
}

struct DependencyNodeEntry<'a> {
    node: DependencyNode<'a>,
}

struct ReactiveScopeDependencyTreeHIR<'a> {
    hoistable_roots: FxHashMap<IdentifierId, (HoistableNode<'a>, bool)>, // node + reactive
    dep_roots: FxIndexMap<IdentifierId, (DependencyNode<'a>, bool)>, // node + reactive (preserves insertion order like JS Map)
}

impl<'a> ReactiveScopeDependencyTreeHIR<'a> {
    fn new<'i>(hoistable_objects: impl Iterator<Item = &'i ReactiveScopeDependency<'a>>) -> Self
    where
        'a: 'i,
    {
        let mut hoistable_roots: FxHashMap<IdentifierId, (HoistableNode<'a>, bool)> =
            FxHashMap::default();

        // Sort hoistable objects so that entries with optional first path come
        // before non-optional ones. This matches the TS behavior where
        // hoistableFromOptionals entries are inserted into the JS Set before
        // instruction-based entries, and the first insertion determines the
        // root access type.
        let mut sorted_deps: Vec<&ReactiveScopeDependency> = hoistable_objects.collect();
        sorted_deps.sort_unstable_by(|a, b| {
            let a_optional = !a.path.is_empty() && a.path[0].optional;
            let b_optional = !b.path.is_empty() && b.path[0].optional;
            b_optional.cmp(&a_optional)
        });

        for dep in sorted_deps {
            let root = hoistable_roots.entry(dep.identifier).or_insert_with(|| {
                let access_type = if !dep.path.is_empty() && dep.path[0].optional {
                    HoistableAccessType::Optional
                } else {
                    HoistableAccessType::NonNull
                };
                (HoistableNode { properties: FxHashMap::default(), access_type }, dep.reactive)
            });

            let mut curr = &mut root.0;
            for i in 0..dep.path.len() {
                let access_type = if i + 1 < dep.path.len() && dep.path[i + 1].optional {
                    HoistableAccessType::Optional
                } else {
                    HoistableAccessType::NonNull
                };
                let entry = curr.properties.entry(dep.path[i].property).or_insert_with(|| {
                    Box::new(HoistableNodeEntry {
                        node: HoistableNode { properties: FxHashMap::default(), access_type },
                    })
                });
                curr = &mut entry.node;
            }
        }

        Self { hoistable_roots, dep_roots: FxIndexMap::default() }
    }

    fn add_dependency(&mut self, dep: &ReactiveScopeDependency<'a>) {
        let mut hoistable_ptr = self.hoistable_roots.get(&dep.identifier).map(|(node, _)| node);
        let mut path_len = dep.path.len();
        for (index, entry) in dep.path.iter().enumerate() {
            if !matches!(
                hoistable_ptr.map(|node| node.access_type),
                Some(HoistableAccessType::NonNull)
            ) && !entry.optional
            {
                // A conditionally evaluated continuation cannot be hoisted. Track
                // the last optional guard rather than its possibly undefined result,
                // so a cached short circuit cannot hide a later throwing access.
                path_len =
                    dep.path[..index].iter().rposition(|entry| entry.optional).unwrap_or(index);
                break;
            }
            hoistable_ptr = hoistable_ptr
                .and_then(|node| node.properties.get(&entry.property).map(|entry| &entry.node));
        }

        let root = self.dep_roots.entry(dep.identifier).or_insert_with(|| {
            (
                DependencyNode {
                    properties: FxIndexMap::default(),
                    access_type: PropertyAccessType::UnconditionalAccess,
                    computed: false,
                    span: dep.span,
                },
                dep.reactive,
            )
        });

        let mut dep_cursor = &mut root.0;
        let hoistable_cursor_root = self.hoistable_roots.get(&dep.identifier);
        let mut hoistable_ptr: Option<&HoistableNode> = hoistable_cursor_root.map(|(n, _)| n);

        for entry in &dep.path[..path_len] {
            let next_hoistable =
                hoistable_ptr.and_then(|h| h.properties.get(&entry.property).map(|e| &e.node));
            let access_type = match hoistable_ptr.map(|h| h.access_type) {
                Some(HoistableAccessType::NonNull) => PropertyAccessType::UnconditionalAccess,
                _ if entry.optional => PropertyAccessType::OptionalAccess,
                _ => {
                    // Break: truncate dependency
                    break;
                }
            };

            // make_or_merge_property
            let child = dep_cursor.properties.entry(entry.property).or_insert_with(|| {
                Box::new(DependencyNodeEntry {
                    node: DependencyNode {
                        properties: FxIndexMap::default(),
                        access_type,
                        computed: entry.computed,
                        span: entry.span,
                    },
                })
            });
            child.node.access_type = merge_access(child.node.access_type, access_type);
            child.node.computed |= entry.computed;

            dep_cursor = &mut child.node;
            hoistable_ptr = next_hoistable;
        }

        // Mark final node as dependency
        dep_cursor.access_type =
            merge_access(dep_cursor.access_type, PropertyAccessType::OptionalDependency);
    }

    fn derive_minimal_dependencies(
        &self,
        alloc: &'a Allocator,
    ) -> Vec<ReactiveScopeDependency<'a>> {
        let mut results = Vec::new();
        for (&root_id, (root_node, reactive)) in &self.dep_roots {
            collect_minimal_deps_in_subtree(
                root_node,
                *reactive,
                root_id,
                &[],
                &mut results,
                alloc,
            );
        }
        results
    }
}

fn collect_minimal_deps_in_subtree<'a>(
    node: &DependencyNode<'a>,
    reactive: bool,
    root_id: IdentifierId,
    path: &[DependencyPathEntry<'a>],
    results: &mut Vec<ReactiveScopeDependency<'a>>,
    alloc: &'a Allocator,
) {
    if is_dependency_access(node.access_type) {
        results.push(ReactiveScopeDependency {
            identifier: root_id,
            reactive,
            path: ArenaVec::from_iter_in(path.iter().copied(), &alloc),
            span: node.span,
        });
    }
    // An optional prefix can be undefined either because its guard short-circuited
    // or because the property itself was undefined. A nonoptional descendant can
    // throw only in the latter case, so the prefix cannot subsume that dependency.
    let preserve_continuations = path.iter().any(|entry| entry.optional);
    if !is_dependency_access(node.access_type) || preserve_continuations {
        for (child_name, child_entry) in &node.properties {
            if is_dependency_access(node.access_type)
                && is_optional_access(child_entry.node.access_type)
            {
                continue;
            }
            let mut new_path = path.to_vec();
            new_path.push(DependencyPathEntry {
                property: *child_name,
                computed: child_entry.node.computed,
                optional: is_optional_access(child_entry.node.access_type),
                span: child_entry.node.span,
            });
            collect_minimal_deps_in_subtree(
                &child_entry.node,
                reactive,
                root_id,
                &new_path,
                results,
                alloc,
            );
        }
    }
}

// =============================================================================
// collectDependencies
// =============================================================================

/// A declaration record: instruction id + shared scope stack snapshot at declaration time.
#[derive(Clone)]
struct Decl {
    id: EvaluationOrder,
    scope_stack: Rc<[ScopeId]>,
}

/// Context for dependency collection.
struct DependencyCollectionContext<'a, 'e> {
    /// Declaration record per declaration id (declaration ids share the
    /// identifier id space).
    declarations: IndexVec<DeclarationId, Option<Decl>>,
    /// Latest reassignment record per identifier id.
    reassignments: IndexVec<IdentifierId, Option<Decl>>,
    scope_stack: Vec<ScopeId>,
    scope_stack_snapshot: Rc<[ScopeId]>,
    dep_stack: Vec<Vec<ReactiveScopeDependency<'a>>>,
    deps: FxIndexMap<ScopeId, Vec<ReactiveScopeDependency<'a>>>,
    temporaries: &'e TemporariesMap<'a>,
    processed_instrs_in_optional: &'e FxHashSet<ProcessedInstr>,
    inner_fn_context: Option<EvaluationOrder>,
}

impl<'a, 'e> DependencyCollectionContext<'a, 'e> {
    fn new(
        num_identifiers: usize,
        temporaries: &'e TemporariesMap<'a>,
        processed_instrs_in_optional: &'e FxHashSet<ProcessedInstr>,
    ) -> Self {
        Self {
            declarations: IndexVec::from_vec(vec![None; num_identifiers]),
            reassignments: IndexVec::from_vec(vec![None; num_identifiers]),
            scope_stack: Vec::new(),
            scope_stack_snapshot: Rc::from([]),
            dep_stack: Vec::new(),
            deps: FxIndexMap::default(),
            temporaries,
            processed_instrs_in_optional,
            inner_fn_context: None,
        }
    }

    fn enter_scope(&mut self, scope_id: ScopeId) {
        self.dep_stack.push(Vec::new());
        self.scope_stack.push(scope_id);
        self.scope_stack_snapshot = Rc::from(self.scope_stack.as_slice());
    }

    fn exit_scope(&mut self, scope_id: ScopeId, pruned: bool, env: &mut Environment<'a>) {
        let scoped_deps =
            self.dep_stack.pop().expect("[PropagateScopeDeps]: Unexpected scope mismatch");
        self.scope_stack.pop();
        self.scope_stack_snapshot = Rc::from(self.scope_stack.as_slice());

        // Propagate dependencies upward
        for dep in &scoped_deps {
            if self.check_valid_dependency(dep, env)
                && let Some(top) = self.dep_stack.last_mut()
            {
                top.push(dep.clone_in(env.allocator));
            }
        }

        if !pruned {
            self.deps.insert(scope_id, scoped_deps);
        }
    }

    fn current_scope(&self) -> Option<ScopeId> {
        self.scope_stack.last().copied()
    }

    #[inline]
    fn current_decl(&self, id: EvaluationOrder) -> Decl {
        Decl { id, scope_stack: Rc::clone(&self.scope_stack_snapshot) }
    }

    fn declare(&mut self, identifier_id: IdentifierId, decl: Decl, env: &Environment) {
        if self.inner_fn_context.is_some() {
            return;
        }
        let decl_id = env.identifiers[identifier_id].declaration_id;
        let slot = &mut self.declarations[decl_id];
        if slot.is_none() {
            *slot = Some(decl.clone());
        }
        self.reassignments[identifier_id] = Some(decl);
    }

    fn has_declared(&self, identifier_id: IdentifierId, env: &Environment) -> bool {
        let decl_id = env.identifiers[identifier_id].declaration_id;
        self.declarations[decl_id].is_some()
    }

    fn check_valid_dependency(&self, dep: &ReactiveScopeDependency, env: &Environment) -> bool {
        self.current_scope()
            .is_some_and(|scope| self.check_valid_dependency_in_scope(dep, scope, env))
    }

    fn check_valid_dependency_in_scope(
        &self,
        dep: &ReactiveScopeDependency,
        scope: ScopeId,
        env: &Environment,
    ) -> bool {
        // Ref value is not a valid dep
        let ty = &env.types[env.identifiers[dep.identifier].type_];
        if is_ref_value_type(ty) {
            return false;
        }
        // Object methods are not deps
        if matches!(ty, Type::ObjectMethod) {
            return false;
        }

        let ident = &env.identifiers[dep.identifier];
        let current_declaration = self.reassignments[dep.identifier]
            .as_ref()
            .or(self.declarations[ident.declaration_id].as_ref());

        current_declaration.is_some_and(|decl| decl.id < env.scopes[scope].range.start)
    }

    fn visit_operand(&mut self, place: &Place, env: &mut Environment<'a>) {
        let dep = self.temporaries[place.identifier]
            .as_ref()
            .map(|d| d.clone_in(env.allocator))
            .unwrap_or_else(|| ReactiveScopeDependency {
                identifier: place.identifier,
                reactive: place.reactive,
                path: ArenaVec::new_in(&env.allocator),
                span: place.span,
            });
        self.visit_dependency(dep, env);
    }

    fn visit_operand_root(&mut self, place: &Place, env: &mut Environment<'a>) {
        let dep = self.temporaries[place.identifier]
            .as_ref()
            .map(|resolved| ReactiveScopeDependency {
                identifier: resolved.identifier,
                reactive: resolved.reactive,
                path: ArenaVec::new_in(&env.allocator),
                span: resolved.span,
            })
            .unwrap_or_else(|| ReactiveScopeDependency {
                identifier: place.identifier,
                reactive: place.reactive,
                path: ArenaVec::new_in(&env.allocator),
                span: place.span,
            });
        self.visit_dependency(dep, env);
    }

    fn visit_property(
        &mut self,
        object: &Place,
        access: PropertyAccess<'a>,
        env: &mut Environment<'a>,
    ) {
        let dep = get_property(object, access, self.temporaries, env.allocator);
        self.visit_dependency(dep, env);
    }

    fn visit_dependency(&mut self, dep: ReactiveScopeDependency<'a>, env: &mut Environment<'a>) {
        let ident = &env.identifiers[dep.identifier];
        let decl_id = ident.declaration_id;

        // Record scope declarations for values used outside their declaring scope
        if let Some(original_decl) = &self.declarations[decl_id]
            && !original_decl.scope_stack.is_empty()
        {
            let orig_scope_stack = Rc::clone(&original_decl.scope_stack);
            for &scope_id in orig_scope_stack.iter() {
                if !self.scope_stack.contains(&scope_id) {
                    // Check if already declared in this scope
                    let scope = &env.scopes[scope_id];
                    let already_declared = scope
                        .declarations
                        .iter()
                        .any(|(_, d)| env.identifiers[d.identifier].declaration_id == decl_id);
                    if !already_declared {
                        let orig_scope_id = *orig_scope_stack.last().unwrap();
                        let new_decl = ReactiveScopeDeclaration {
                            identifier: dep.identifier,
                            scope: orig_scope_id,
                        };
                        env.scopes[scope_id].declarations.push((dep.identifier, new_decl));
                    }
                }
            }
        }

        // Handle ref.current access
        let dep = if is_use_ref_type(&env.types[env.identifiers[dep.identifier].type_])
            && dep.path.first().map(|p| p.property.is_string("current")).unwrap_or(false)
        {
            ReactiveScopeDependency {
                identifier: dep.identifier,
                reactive: dep.reactive,
                path: ArenaVec::new_in(&env.allocator),
                span: dep.span,
            }
        } else if self.inner_fn_context.is_some()
            && let Some(index) =
                dep.path.iter().position(|entry| entry.property.is_string("current"))
        {
            // A function reads `x.current` when it runs, not during render, and `x` may
            // be a ref the compiler could not type. Depend on the path up to `.current`
            // so that the cache guard does not read the ref during render.
            let mut dep = dep;
            dep.path.truncate(index);
            dep
        } else {
            dep
        };

        if self.check_valid_dependency(&dep, env)
            && let Some(top) = self.dep_stack.last_mut()
        {
            top.push(dep);
        }
    }

    fn visit_reassignment(&mut self, place: &Place, env: &mut Environment<'a>) {
        let dep = ReactiveScopeDependency {
            identifier: place.identifier,
            reactive: place.reactive,
            path: ArenaVec::new_in(&env.allocator),
            span: place.span,
        };
        let declaration_id = env.identifiers[place.identifier].declaration_id;
        // Every enclosing scope that starts after the declaration must restore the
        // variable when it is skipped, not only the innermost one, which may be
        // pruned (for example inside a loop).
        for &scope in &self.scope_stack {
            let already = env.scopes[scope]
                .reassignments
                .iter()
                .any(|id| env.identifiers[*id].declaration_id == declaration_id);
            if !already && self.check_valid_dependency_in_scope(&dep, scope, env) {
                env.scopes[scope].reassignments.push(place.identifier);
            }
        }
    }

    fn is_deferred_dependency_instr(&self, instr: &Instruction) -> bool {
        self.processed_instrs_in_optional
            .contains(&ProcessedInstr::Instruction(instr.lvalue.identifier))
            || self.temporaries[instr.lvalue.identifier].is_some()
    }

    fn is_deferred_dependency_terminal(&self, block_id: BlockId) -> bool {
        self.processed_instrs_in_optional.contains(&ProcessedInstr::Terminal(block_id))
    }
}

/// Recursively visit an inner function's blocks, processing all instructions
/// including nested FunctionExpressions. This mirrors the TS pattern of
/// `context.enterInnerFn(instr, () => handleFunction(innerFn))`.
fn visit_inner_function_blocks<'a>(
    func_id: FunctionId,
    ctx: &mut DependencyCollectionContext<'a, '_>,
    env: &mut Environment<'a>,
) {
    let semantic_only_caught_instructions =
        find_semantic_only_caught_instructions(&env.functions[func_id], env);

    // Temporarily move the inner function out of `env.functions` instead of
    // cloning all instructions and terminals into the arena.
    let inner = std::mem::replace(&mut env.functions[func_id], placeholder_function(env.allocator));

    for (&inner_bid, blk) in &inner.body.blocks {
        for phi in &blk.phis {
            for place in phi.operands.values() {
                if let Some(maybe_optional) = &ctx.temporaries[place.identifier] {
                    let maybe_optional = maybe_optional.clone_in(env.allocator);
                    ctx.visit_dependency(maybe_optional, env);
                }
            }
        }

        for &iid in &blk.instructions {
            let inner_instr = &inner.instructions[iid.index()];
            match &inner_instr.value {
                InstructionValue::FunctionExpression { lowered_func, .. }
                | InstructionValue::ObjectMethod { lowered_func, .. } => {
                    // Recursively visit nested function expressions
                    let decl = ctx.current_decl(inner_instr.id);
                    ctx.declare(inner_instr.lvalue.identifier, decl, env);
                    visit_inner_function_blocks(lowered_func.func, ctx, env);
                }
                _ => {
                    handle_instruction(
                        inner_instr,
                        semantic_only_caught_instructions.as_ref().is_some_and(|loads| loads[iid]),
                        ctx,
                        env,
                    );
                }
            }
        }

        if !ctx.is_deferred_dependency_terminal(inner_bid) {
            let terminal_ops = visitors::each_terminal_operand(&blk.terminal);
            for op in &terminal_ops {
                ctx.visit_operand(op, env);
            }
        }
    }

    env.functions[func_id] = inner;
}

fn handle_instruction<'a>(
    instr: &Instruction<'a>,
    semantic_only_caught_instruction: bool,
    ctx: &mut DependencyCollectionContext<'a, '_>,
    env: &mut Environment<'a>,
) {
    let id = instr.id;
    let decl = ctx.current_decl(id);
    ctx.declare(instr.lvalue.identifier, decl, env);

    if semantic_only_caught_instruction {
        // The operation must remain inside the try/catch, so use its root operands as
        // dependencies instead of hoisting the potentially throwing operation into a cache guard.
        for operand in visitors::each_instruction_value_operand(&instr.value, env) {
            ctx.visit_operand_root(&operand, env);
        }
        return;
    }

    if ctx.is_deferred_dependency_instr(instr) {
        return;
    }

    match &instr.value {
        InstructionValue::PropertyLoad { object, property, computed, property_span, span } => {
            ctx.visit_property(
                object,
                PropertyAccess {
                    property: *property,
                    computed: *computed,
                    optional: false,
                    span: *span,
                    property_span: *property_span,
                },
                env,
            );
        }
        InstructionValue::StoreLocal { value: val, lvalue, .. } => {
            ctx.visit_operand(val, env);
            if lvalue.kind == InstructionKind::Reassign {
                ctx.visit_reassignment(&lvalue.place, env);
            }
            let decl = ctx.current_decl(id);
            ctx.declare(lvalue.place.identifier, decl, env);
        }
        InstructionValue::DeclareLocal { lvalue, .. }
        | InstructionValue::DeclareContext { lvalue, .. } => {
            if convert_hoisted_lvalue_kind(lvalue.kind).is_none() {
                let decl = ctx.current_decl(id);
                ctx.declare(lvalue.place.identifier, decl, env);
            }
        }
        InstructionValue::Destructure { value: val, lvalue, .. } => {
            ctx.visit_operand(val, env);
            let pattern_places = visitors::each_pattern_operand(&lvalue.pattern);
            for place in &pattern_places {
                if lvalue.kind == InstructionKind::Reassign {
                    ctx.visit_reassignment(place, env);
                }
                let decl = ctx.current_decl(id);
                ctx.declare(place.identifier, decl, env);
            }
        }
        InstructionValue::StoreContext { lvalue, value: val, .. } => {
            if !ctx.has_declared(lvalue.place.identifier, env)
                || lvalue.kind != InstructionKind::Reassign
            {
                let decl = ctx.current_decl(id);
                ctx.declare(lvalue.place.identifier, decl, env);
            }
            // Visit all operands (lvalue.place AND value)
            ctx.visit_operand(&lvalue.place, env);
            ctx.visit_operand(val, env);
        }
        _ => {
            // Visit all value operands
            let operands = visitors::each_instruction_value_operand(&instr.value, env);
            for operand in &operands {
                ctx.visit_operand(operand, env);
            }
        }
    }
}

fn collect_dependencies<'a>(
    func: &HirFunction<'a>,
    env: &mut Environment<'a>,
    temporaries: &TemporariesMap<'a>,
    processed_instrs_in_optional: &FxHashSet<ProcessedInstr>,
) -> FxIndexMap<ScopeId, Vec<ReactiveScopeDependency<'a>>> {
    let semantic_only_caught_instructions = find_semantic_only_caught_instructions(func, env);
    let mut ctx = DependencyCollectionContext::new(
        env.identifiers.len(),
        temporaries,
        processed_instrs_in_optional,
    );

    // Declare params
    for param in &func.params {
        match param {
            ParamPattern::Place(place) => {
                let decl = ctx.current_decl(EvaluationOrder::UNSET);
                ctx.declare(place.identifier, decl, env);
            }
            ParamPattern::Spread(spread) => {
                let decl = ctx.current_decl(EvaluationOrder::UNSET);
                ctx.declare(spread.place.identifier, decl, env);
            }
        }
    }

    let mut traversal = ScopeBlockTraversal::new();

    handle_function_deps(
        func,
        env,
        semantic_only_caught_instructions.as_ref(),
        &mut ctx,
        &mut traversal,
    );

    ctx.deps
}

fn handle_function_deps<'a>(
    func: &HirFunction<'a>,
    env: &mut Environment<'a>,
    semantic_only_caught_instructions: Option<&IndexVec<InstructionId, bool>>,
    ctx: &mut DependencyCollectionContext<'a, '_>,
    traversal: &mut ScopeBlockTraversal,
) {
    for (block_id, block) in &func.body.blocks {
        // Record scopes
        traversal.record_scopes(block);

        let scope_block_info = traversal.block_infos.get(block_id).cloned();
        match &scope_block_info {
            Some(ScopeBlockInfo::Begin { scope, .. }) => {
                ctx.enter_scope(*scope);
            }
            Some(ScopeBlockInfo::End { scope, pruned, .. }) => {
                ctx.exit_scope(*scope, *pruned, env);
            }
            None => {}
        }

        // Record phi operands
        for phi in &block.phis {
            for (_pred_id, operand) in &phi.operands {
                if let Some(maybe_optional_chain) = &ctx.temporaries[operand.identifier] {
                    let maybe_optional_chain = maybe_optional_chain.clone_in(env.allocator);
                    ctx.visit_dependency(maybe_optional_chain, env);
                }
            }
        }

        for &instr_id in &block.instructions {
            let instr = &func.instructions[instr_id.index()];
            match &instr.value {
                InstructionValue::FunctionExpression { lowered_func, .. }
                | InstructionValue::ObjectMethod { lowered_func, .. } => {
                    let decl = ctx.current_decl(instr.id);
                    ctx.declare(instr.lvalue.identifier, decl, env);

                    // Recursively visit inner function
                    let inner_func_id = lowered_func.func;
                    let prev_inner = ctx.inner_fn_context;
                    if ctx.inner_fn_context.is_none() {
                        ctx.inner_fn_context = Some(instr.id);
                    }

                    visit_inner_function_blocks(inner_func_id, ctx, env);

                    ctx.inner_fn_context = prev_inner;
                }
                _ => {
                    handle_instruction(
                        instr,
                        semantic_only_caught_instructions
                            .is_some_and(|instructions| instructions[instr_id]),
                        ctx,
                        env,
                    );
                }
            }
        }

        // Terminal operands
        if !ctx.is_deferred_dependency_terminal(*block_id) {
            let terminal_ops = visitors::each_terminal_operand(&block.terminal);
            for op in &terminal_ops {
                ctx.visit_operand(op, env);
            }
        }
    }
}
