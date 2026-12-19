// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is licensed under the MIT license found in the
// LICENSE file in the root directory of this source tree.

//! Type inference pass.
//!
//! Generates type equations from the HIR, unifies them, and applies the
//! resolved types back to identifiers. Analogous to TS `InferTypes.ts`.

use std::cell::RefCell;
use std::mem::replace;
use std::sync::Arc;

use rustc_hash::FxHashMap;

use oxc_allocator::Allocator;
use oxc_ast::ast::BinaryOperator;
use oxc_diagnostics::OxcDiagnostic;
use oxc_index::{IndexSlice, IndexVec};
use oxc_str::{Ident, format_ident};

use crate::diagnostics;
use crate::react_compiler_hir::environment::{Environment, is_hook_name};
use crate::react_compiler_hir::object_shape::{
    BUILT_IN_ARRAY_ID, BUILT_IN_FUNCTION_ID, BUILT_IN_JSX_ID, BUILT_IN_MIXED_READONLY_ID,
    BUILT_IN_OBJECT_ID, BUILT_IN_PROPS_ID, BUILT_IN_REF_VALUE_ID, BUILT_IN_SET_STATE_ID,
    BUILT_IN_USE_REF_ID, ShapeRegistry,
};
use crate::react_compiler_hir::{
    ArrayElement, ArrayPatternElement, FunctionId, HirFunction, Identifier, IdentifierId,
    IdentifierName, Instruction, InstructionId, InstructionKind, InstructionValue, JsxAttribute,
    JsxTag, LoweredFunction, ManualMemoDependencyRoot, NonLocalBinding, ObjectPropertyKey,
    ObjectPropertyOrSpread, ParamPattern, Pattern, PlaceOrSpread, PropertyLiteral,
    PropertyNameKind, ReactFunctionType, Terminal, Type, TypeId,
};
use crate::react_compiler_ssa::enter_ssa::placeholder_function;
use crate::react_compiler_utils::DenseBitSet;
use oxc_span::Span;

// =============================================================================
// Public API
// =============================================================================

pub fn infer_types<'a>(
    func: &mut HirFunction<'a>,
    env: &mut Environment<'a>,
) -> Result<(), OxcDiagnostic> {
    let enable_treat_ref_like_identifiers_as_refs =
        env.config.enable_treat_ref_like_identifiers_as_refs;
    let enable_treat_set_identifiers_as_state_setters =
        env.config.enable_treat_set_identifiers_as_state_setters;
    // Pre-compute custom hook type for property resolution fallback
    let custom_hook_type = env.get_custom_hook_type_opt();
    let mut unifier = Unifier::new(
        env.types.len(),
        enable_treat_ref_like_identifiers_as_refs,
        custom_hook_type,
        enable_treat_set_identifiers_as_state_setters,
    );
    generate(func, env, &mut unifier)?;

    unifier.finalize_binary_coerced_call_returns();
    apply_function(func, &env.functions, &mut env.identifiers, &mut env.types, &unifier);
    Ok(())
}

// =============================================================================
// Helpers
// =============================================================================

/// Get the type for an identifier as a TypeVar referencing its type slot.
fn get_type<'a>(
    id: IdentifierId,
    identifiers: &IndexSlice<IdentifierId, [Identifier<'a>]>,
) -> Type<'a> {
    let type_id = identifiers[id].type_;
    Type::Var { id: type_id }
}

/// Allocate a new TypeVar in the types arena (standalone, no &mut Environment needed).
fn make_type_id<'a>(types: &mut IndexVec<TypeId, Type<'a>>) -> TypeId {
    let id = TypeId::from_usize(types.len());
    types.push(Type::Var { id });
    id
}

fn make_type<'a>(types: &mut IndexVec<TypeId, Type<'a>>) -> Type<'a> {
    Type::Var { id: make_type_id(types) }
}

/// Pre-resolve LoadGlobal types for a single function's instructions.
fn pre_resolve_globals<'a>(
    func: &HirFunction<'a>,
    function_key: Option<FunctionId>,
    env: &mut Environment<'a>,
    global_types: &mut FxHashMap<(Option<FunctionId>, InstructionId), Type<'a>>,
) {
    for &instr_id in func.body.blocks.values().flat_map(|b| &b.instructions) {
        let instr = &func.instructions[instr_id.index()];
        if let InstructionValue::LoadGlobal { binding, span, .. } = &instr.value
            && let Some(global_type) = env.get_global_declaration(binding, *span).ok().flatten()
        {
            global_types.insert((function_key, instr_id), global_type);
        }
    }
}

/// Recursively pre-resolve LoadGlobal types for an inner function and its children.
fn pre_resolve_globals_recursive<'a>(
    func_id: FunctionId,
    env: &mut Environment<'a>,
    global_types: &mut FxHashMap<(Option<FunctionId>, InstructionId), Type<'a>>,
) {
    // Collect LoadGlobal bindings and child function IDs in one pass to avoid
    // borrow conflicts (we need &env.functions to read, then &mut env for
    // get_global_declaration).
    let inner = &env.functions[func_id];
    let mut load_globals: Vec<(InstructionId, NonLocalBinding, Option<Span>)> = Vec::new();
    let mut child_func_ids: Vec<FunctionId> = Vec::new();

    for block in inner.body.blocks.values() {
        for &instr_id in &block.instructions {
            let instr = &inner.instructions[instr_id.index()];
            match &instr.value {
                InstructionValue::LoadGlobal { binding, span, .. } => {
                    load_globals.push((instr_id, *binding, *span));
                }
                InstructionValue::FunctionExpression {
                    lowered_func: LoweredFunction { func: fid },
                    ..
                }
                | InstructionValue::ObjectMethod {
                    lowered_func: LoweredFunction { func: fid },
                    ..
                } => {
                    child_func_ids.push(*fid);
                }
                _ => {}
            }
        }
    }

    // Now resolve globals (no longer borrowing env.functions)
    for (instr_id, binding, span) in load_globals {
        if let Some(global_type) = env.get_global_declaration(&binding, span).ok().flatten() {
            global_types.insert((Some(func_id), instr_id), global_type);
        }
    }

    // Recurse into child functions
    for child_id in child_func_ids {
        pre_resolve_globals_recursive(child_id, env, global_types);
    }
}

fn is_primitive_binary_op(op: &BinaryOperator) -> bool {
    matches!(
        op,
        BinaryOperator::Addition
            | BinaryOperator::Subtraction
            | BinaryOperator::Division
            | BinaryOperator::Remainder
            | BinaryOperator::Multiplication
            | BinaryOperator::Exponential
            | BinaryOperator::BitwiseAnd
            | BinaryOperator::BitwiseOR
            | BinaryOperator::ShiftRight
            // Unlike the TS implementation
            // (`compiler/packages/babel-plugin-react-compiler/src/TypeInference/InferTypes.ts`
            // and `compiler/crates/react_compiler_typeinference/src/infer_types.rs` at
            // `facebook/react@d27a4db`), include `>>>` because it coerces operands to unsigned
            // 32-bit integers just like `>>` and `<<`
            // (`fixtures/date-now-in-unsigned-right-shift.js`).
            | BinaryOperator::ShiftRightZeroFill
            | BinaryOperator::ShiftLeft
            | BinaryOperator::BitwiseXOR
            | BinaryOperator::GreaterThan
            | BinaryOperator::LessThan
            | BinaryOperator::GreaterEqualThan
            | BinaryOperator::LessEqualThan
    )
}

/// Resolve a property type from the shapes registry.
/// If `custom_hook_type` is provided and the property name looks like a hook,
/// it will be used as a fallback when no matching property is found (matching
/// TS `getPropertyType` behavior).
fn resolve_property_type<'a>(
    shapes: &ShapeRegistry<'a>,
    resolved_object: &Type<'a>,
    property_name: &PropertyNameKind<'a>,
    custom_hook_type: Option<&Type<'a>>,
) -> Option<Type<'a>> {
    let shape_id = match resolved_object {
        Type::Object { shape_id } | Type::Function { shape_id, .. } => shape_id.as_deref(),
        _ => {
            // No shape, but if property name is hook-like, return hook type
            if let Some(hook_type) = custom_hook_type
                && let PropertyNameKind::Literal { value: PropertyLiteral::String(s) } =
                    property_name
                && is_hook_name(s)
            {
                return Some(hook_type.clone());
            }
            return None;
        }
    };
    let shape_id = match shape_id {
        Some(id) => id,
        None => {
            // Object/Function with no shapeId: TS getPropertyType falls through
            // to hook-name check, TS getFallthroughPropertyType returns null
            if let PropertyNameKind::Literal { value: PropertyLiteral::String(s) } = property_name
                && is_hook_name(s)
            {
                return custom_hook_type.cloned();
            }
            return None;
        }
    };
    let shape = shapes.get(shape_id)?;

    match property_name {
        PropertyNameKind::Literal { value } => match value {
            PropertyLiteral::String(s) => shape
                .properties
                .get(s.as_str())
                .or_else(|| shape.properties.get("*"))
                .cloned()
                // Hook-name fallback: if property is not found in shape but looks
                // like a hook name, return the custom hook type
                .or_else(|| if is_hook_name(s) { custom_hook_type.cloned() } else { None }),
            PropertyLiteral::Number(_) => shape.properties.get("*").cloned(),
        },
        PropertyNameKind::Computed => shape.properties.get("*").cloned(),
    }
}

/// Check if a property access looks like a ref pattern (e.g. `ref.current`, `fooRef.current`).
/// Matches TS `isRefLikeName` in InferTypes.ts.
fn is_ref_like_name(object_name: &str, property_name: &PropertyNameKind) -> bool {
    let is_current = match property_name {
        PropertyNameKind::Literal { value: PropertyLiteral::String(s) } => s == "current",
        _ => false,
    };
    if !is_current {
        return false;
    }
    // Match TS regex: /^(?:[a-zA-Z$_][a-zA-Z$_0-9]*)Ref$|^ref$/
    // "Ref" alone does NOT match — requires at least one character before "Ref"
    // (e.g., "fooRef", "aRef" match, but bare "Ref" does not).
    object_name == "ref"
        || (object_name.len() > 3
            && object_name.ends_with("Ref")
            && object_name
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic() || c == '$' || c == '_'))
}

/// Type equality matching TS `typeEquals`.
///
/// Note: Function equality only compares return types (matching TS `funcTypeEquals`
/// which ignores `shapeId` and `isConstructor`). Phi equality always returns false
/// because the TS `phiTypeEquals` has a bug where `return false` is outside the
/// `if` block, so it unconditionally returns false.
fn type_equals(a: &Type, b: &Type) -> bool {
    match (a, b) {
        (Type::Var { id: id_a }, Type::Var { id: id_b }) => id_a == id_b,
        (Type::Primitive, Type::Primitive) => true,
        (Type::Poly, Type::Poly) => true,
        (Type::ObjectMethod, Type::ObjectMethod) => true,
        (Type::Object { shape_id: sa }, Type::Object { shape_id: sb }) => sa == sb,
        (Type::Function { return_type: ra, .. }, Type::Function { return_type: rb, .. }) => {
            type_equals(ra, rb)
        }
        _ => false,
    }
}

fn set_name<'a>(
    names: &mut FxHashMap<IdentifierId, Ident<'a>>,
    id: IdentifierId,
    source: &Identifier<'a>,
) {
    if let Some(IdentifierName::Named(name)) = source.name {
        names.insert(id, name);
    }
}

fn get_name<'a>(names: &FxHashMap<IdentifierId, Ident<'a>>, id: IdentifierId) -> Ident<'a> {
    names.get(&id).copied().unwrap_or(Ident::empty())
}

// =============================================================================
// Generate equations
// =============================================================================

/// Generate type equations from a top-level function.
///
/// Takes `&mut Environment` for convenience. Inner functions use
/// `generate_for_function_id` with split borrows instead, because the
/// take/replace pattern on `env.functions` requires separate `&mut` access
/// to different fields.
fn generate<'a>(
    func: &HirFunction<'a>,
    env: &mut Environment<'a>,
    unifier: &mut Unifier<'a>,
) -> Result<(), OxcDiagnostic> {
    // Component params
    if func.fn_type == ReactFunctionType::Component {
        if let Some(ParamPattern::Place(place)) = func.params.first() {
            let ty = get_type(place.identifier, &env.identifiers);
            unifier.unify(ty, Type::Object { shape_id: Some(BUILT_IN_PROPS_ID) }, &env.shapes)?;
        }
        if let Some(ParamPattern::Place(place)) = func.params.get(1) {
            let ty = get_type(place.identifier, &env.identifiers);
            unifier.unify(ty, Type::Object { shape_id: Some(BUILT_IN_USE_REF_ID) }, &env.shapes)?;
        }
    }

    // Pre-resolve LoadGlobal types for all functions (outer + inner). We do
    // this before the instruction loop because get_global_declaration needs
    // &mut env, but generate_instruction_types takes split borrows on env fields.
    // The key is (function_key, InstructionId) where function_key is None for the
    // outer function and Some(FunctionId) for inner functions.
    let mut global_types: FxHashMap<(Option<FunctionId>, InstructionId), Type<'a>> =
        FxHashMap::default();
    pre_resolve_globals(func, None, env, &mut global_types);
    // Also pre-resolve inner functions recursively
    for &instr_id in func.body.blocks.values().flat_map(|b| &b.instructions) {
        let instr = &func.instructions[instr_id.index()];
        match &instr.value {
            InstructionValue::FunctionExpression {
                lowered_func: LoweredFunction { func: func_id },
                ..
            }
            | InstructionValue::ObjectMethod {
                lowered_func: LoweredFunction { func: func_id },
                ..
            } => {
                pre_resolve_globals_recursive(*func_id, env, &mut global_types);
            }
            _ => {}
        }
    }

    let mut names: FxHashMap<IdentifierId, Ident<'a>> = FxHashMap::default();
    let mut return_types: Vec<Type<'a>> = Vec::new();

    for (_block_id, block) in &func.body.blocks {
        // Phis
        for phi in &block.phis {
            let left = get_type(phi.place.identifier, &env.identifiers);
            let operands: Vec<Type> =
                phi.operands.values().map(|p| get_type(p.identifier, &env.identifiers)).collect();
            unifier.unify(left, Type::Phi { operands: operands.into() }, &env.shapes)?;
        }

        // Instructions — use split borrows: &env.identifiers, &env.shapes
        // are immutable, while &mut env.types and &mut env.functions are mutable.
        for &instr_id in &block.instructions {
            let instr = &func.instructions[instr_id.index()];
            generate_instruction_types(
                instr,
                instr_id,
                None,
                &env.identifiers,
                &mut env.types,
                &mut env.functions,
                &mut names,
                &global_types,
                &env.shapes,
                unifier,
                env.allocator,
            )?;
        }

        // Return terminals
        if let Terminal::Return { ref value, .. } = block.terminal {
            return_types.push(get_type(value.identifier, &env.identifiers));
        }
    }

    // Unify return types
    let returns_type = get_type(func.returns.identifier, &env.identifiers);
    if return_types.len() > 1 {
        unifier.unify(returns_type, Type::Phi { operands: return_types.into() }, &env.shapes)?;
    } else if return_types.len() == 1 {
        unifier.unify(returns_type, return_types.into_iter().next().unwrap(), &env.shapes)?;
    }
    Ok(())
}

/// Recursively generate equations for an inner function (accessed via FunctionId).
#[allow(clippy::too_many_arguments)]
fn generate_for_function_id<'a>(
    func_id: FunctionId,
    identifiers: &IndexSlice<IdentifierId, [Identifier<'a>]>,
    types: &mut IndexVec<TypeId, Type<'a>>,
    functions: &mut IndexVec<FunctionId, HirFunction<'a>>,
    global_types: &FxHashMap<(Option<FunctionId>, InstructionId), Type<'a>>,
    shapes: &ShapeRegistry<'a>,
    unifier: &mut Unifier<'a>,
    allocator: &'a Allocator,
) -> Result<(), OxcDiagnostic> {
    // Take the function out temporarily to avoid borrow conflicts
    let inner = replace(&mut functions[func_id], placeholder_function(allocator));

    // Process params for component inner functions
    if inner.fn_type == ReactFunctionType::Component {
        if let Some(ParamPattern::Place(place)) = inner.params.first() {
            let ty = get_type(place.identifier, identifiers);
            unifier.unify(ty, Type::Object { shape_id: Some(BUILT_IN_PROPS_ID) }, shapes)?;
        }
        if let Some(ParamPattern::Place(place)) = inner.params.get(1) {
            let ty = get_type(place.identifier, identifiers);
            unifier.unify(ty, Type::Object { shape_id: Some(BUILT_IN_USE_REF_ID) }, shapes)?;
        }
    }

    // TS creates a fresh `names` Map per recursive `generate` call, so inner
    // functions don't inherit or pollute the outer function's name mappings.
    let mut inner_names: FxHashMap<IdentifierId, Ident<'a>> = FxHashMap::default();
    let mut inner_return_types: Vec<Type<'a>> = Vec::new();

    for (_block_id, block) in &inner.body.blocks {
        for phi in &block.phis {
            let left = get_type(phi.place.identifier, identifiers);
            let operands: Vec<Type> =
                phi.operands.values().map(|p| get_type(p.identifier, identifiers)).collect();
            unifier.unify(left, Type::Phi { operands: operands.into() }, shapes)?;
        }

        for &instr_id in &block.instructions {
            let instr = &inner.instructions[instr_id.index()];
            generate_instruction_types(
                instr,
                instr_id,
                Some(func_id),
                identifiers,
                types,
                functions,
                &mut inner_names,
                global_types,
                shapes,
                unifier,
                allocator,
            )?;
        }

        if let Terminal::Return { ref value, .. } = block.terminal {
            inner_return_types.push(get_type(value.identifier, identifiers));
        }
    }

    let returns_type = get_type(inner.returns.identifier, identifiers);
    if inner_return_types.len() > 1 {
        unifier.unify(returns_type, Type::Phi { operands: inner_return_types.into() }, shapes)?;
    } else if inner_return_types.len() == 1 {
        unifier.unify(returns_type, inner_return_types.into_iter().next().unwrap(), shapes)?;
    }

    // Put the function back
    functions[func_id] = inner;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn generate_instruction_types<'a>(
    instr: &Instruction<'a>,
    instr_id: InstructionId,
    function_key: Option<FunctionId>,
    identifiers: &IndexSlice<IdentifierId, [Identifier<'a>]>,
    types: &mut IndexVec<TypeId, Type<'a>>,
    functions: &mut IndexVec<FunctionId, HirFunction<'a>>,
    names: &mut FxHashMap<IdentifierId, Ident<'a>>,
    global_types: &FxHashMap<(Option<FunctionId>, InstructionId), Type<'a>>,
    shapes: &ShapeRegistry<'a>,
    unifier: &mut Unifier<'a>,
    allocator: &'a Allocator,
) -> Result<(), OxcDiagnostic> {
    let left = get_type(instr.lvalue.identifier, identifiers);

    match &instr.value {
        InstructionValue::TemplateLiteral { .. }
        | InstructionValue::JSXText { .. }
        | InstructionValue::Primitive { .. } => {
            unifier.unify(left, Type::Primitive, shapes)?;
        }

        InstructionValue::UnaryExpression { .. } => {
            unifier.unify(left, Type::Primitive, shapes)?;
        }

        InstructionValue::LoadLocal { place, .. } => {
            set_name(names, instr.lvalue.identifier, &identifiers[place.identifier]);
            let place_type = get_type(place.identifier, identifiers);
            unifier.unify(left, place_type, shapes)?;
        }

        InstructionValue::DeclareContext { .. } | InstructionValue::LoadContext { .. } => {
            // Intentionally skip type inference for most context variables
        }

        InstructionValue::StoreContext { lvalue, value, .. } => {
            if lvalue.kind == InstructionKind::Const {
                let lvalue_type = get_type(lvalue.place.identifier, identifiers);
                let value_type = get_type(value.identifier, identifiers);
                unifier.unify(lvalue_type, value_type, shapes)?;
            }
        }

        InstructionValue::StoreLocal { lvalue, value, .. } => {
            let value_type = get_type(value.identifier, identifiers);
            unifier.unify(left, value_type.clone(), shapes)?;
            let lvalue_type = get_type(lvalue.place.identifier, identifiers);
            unifier.unify(lvalue_type, value_type, shapes)?;
        }

        InstructionValue::StoreGlobal { value, .. } => {
            let value_type = get_type(value.identifier, identifiers);
            unifier.unify(left, value_type, shapes)?;
        }

        InstructionValue::BinaryExpression {
            operator, left: bin_left, right: bin_right, ..
        } => {
            if is_primitive_binary_op(operator) {
                // Unlike the TS implementation
                // (`compiler/packages/babel-plugin-react-compiler/src/TypeInference/InferTypes.ts`
                // and `compiler/crates/react_compiler_typeinference/src/infer_types.rs` at
                // `facebook/react@d27a4db`), only infer `Primitive` for operands whose
                // unresolved type variable originates from a call return. Unifying arbitrary
                // operands from coercing operators can type a value used in arithmetic in one
                // branch as `Primitive` globally, suppressing mutation tracking in other branches
                // and reusing stale caches (`fixtures/sprout/arithmetic-coercion-mutable-branch.js`,
                // `fixtures/bug-type-inference-control-flow.ts`). Call-result operands keep
                // `Primitive` inference so calls such as `Date.now()` are not treated as
                // allocating and memoized in their own reactive scope, while deferring
                // coercion until type application and skipping `func.returns` so inner-function
                // return signatures cannot lose mutation tracking.
                unifier.record_binary_coerced_operand(identifiers[bin_left.identifier].type_);
                unifier.record_binary_coerced_operand(identifiers[bin_right.identifier].type_);
            }
            unifier.unify(left, Type::Primitive, shapes)?;
        }

        InstructionValue::PostfixUpdateLocal { value, lvalue, .. }
        | InstructionValue::PostfixUpdateContext { value, lvalue, .. }
        | InstructionValue::PrefixUpdateLocal { value, lvalue, .. }
        | InstructionValue::PrefixUpdateContext { value, lvalue, .. } => {
            let value_type = get_type(value.identifier, identifiers);
            unifier.unify(value_type, Type::Primitive, shapes)?;
            let lvalue_type = get_type(lvalue.identifier, identifiers);
            unifier.unify(lvalue_type, Type::Primitive, shapes)?;
            unifier.unify(left, Type::Primitive, shapes)?;
        }

        InstructionValue::LoadGlobal { .. } => {
            // Type was pre-resolved in generate() via env.get_global_declaration()
            if let Some(global_type) = global_types.get(&(function_key, instr_id)) {
                unifier.unify(left, global_type.clone(), shapes)?;
            }
        }

        InstructionValue::CallExpression { callee, .. } => {
            let return_type_id = make_type_id(types);
            let mut shape_id = None;
            if unifier.enable_treat_set_identifiers_as_state_setters
                && names.get(&callee.identifier).is_some_and(|name| name.starts_with("set"))
            {
                shape_id = Some(BUILT_IN_SET_STATE_ID);
            }
            let callee_type = get_type(callee.identifier, identifiers);
            unifier.record_call_return_if_unifiable(&callee_type, return_type_id);
            unifier.unify(
                callee_type,
                Type::Function {
                    shape_id,
                    return_type: Box::new(Type::Var { id: return_type_id }),
                    is_constructor: false,
                },
                shapes,
            )?;
            unifier.unify(left, Type::Var { id: return_type_id }, shapes)?;
        }

        InstructionValue::TaggedTemplateExpression { tag, .. } => {
            let return_type_id = make_type_id(types);
            let tag_type = get_type(tag.identifier, identifiers);
            unifier.record_call_return_if_unifiable(&tag_type, return_type_id);
            unifier.unify(
                tag_type,
                Type::Function {
                    shape_id: None,
                    return_type: Box::new(Type::Var { id: return_type_id }),
                    is_constructor: false,
                },
                shapes,
            )?;
            unifier.unify(left, Type::Var { id: return_type_id }, shapes)?;
        }

        InstructionValue::ObjectExpression { properties, .. } => {
            for prop in properties {
                if let ObjectPropertyOrSpread::Property(obj_prop) = prop
                    && let ObjectPropertyKey::Computed { name, .. } = &obj_prop.key
                {
                    let name_type = get_type(name.identifier, identifiers);
                    unifier.unify(name_type, Type::Primitive, shapes)?;
                }
            }
            unifier.unify(left, Type::Object { shape_id: Some(BUILT_IN_OBJECT_ID) }, shapes)?;
        }

        InstructionValue::ArrayExpression { .. } => {
            unifier.unify(left, Type::Object { shape_id: Some(BUILT_IN_ARRAY_ID) }, shapes)?;
        }

        InstructionValue::PropertyLoad { object, property, .. } => {
            let object_type = get_type(object.identifier, identifiers);
            let object_name = get_name(names, object.identifier);
            unifier.unify(
                left,
                Type::Property {
                    object_type: Box::new(object_type),
                    object_name,
                    property_name: PropertyNameKind::Literal { value: *property },
                },
                shapes,
            )?;
        }

        InstructionValue::ComputedLoad { object, .. } => {
            let object_type = get_type(object.identifier, identifiers);
            let object_name = get_name(names, object.identifier);
            unifier.unify(
                left,
                Type::Property {
                    object_type: Box::new(object_type),
                    object_name,
                    property_name: PropertyNameKind::Computed,
                },
                shapes,
            )?;
        }

        InstructionValue::MethodCall { property, .. } => {
            let return_type_id = make_type_id(types);
            let prop_type = get_type(property.identifier, identifiers);
            unifier.record_call_return_if_unifiable(&prop_type, return_type_id);
            unifier.unify(
                prop_type,
                Type::Function {
                    return_type: Box::new(Type::Var { id: return_type_id }),
                    shape_id: None,
                    is_constructor: false,
                },
                shapes,
            )?;
            unifier.unify(left, Type::Var { id: return_type_id }, shapes)?;
        }

        InstructionValue::Destructure { lvalue, value, .. } => match &lvalue.pattern {
            Pattern::Array(array_pattern) => {
                for (i, item) in array_pattern.items.iter().enumerate() {
                    match item {
                        ArrayPatternElement::Place(place) => {
                            let item_type = get_type(place.identifier, identifiers);
                            let value_type = get_type(value.identifier, identifiers);
                            let object_name = get_name(names, value.identifier);
                            unifier.unify(
                                item_type,
                                Type::Property {
                                    object_type: Box::new(value_type),
                                    object_name,
                                    property_name: PropertyNameKind::Literal {
                                        value: PropertyLiteral::String(format_ident!(
                                            allocator, "{i}"
                                        )),
                                    },
                                },
                                shapes,
                            )?;
                        }
                        ArrayPatternElement::Spread(spread) => {
                            let spread_type = get_type(spread.place.identifier, identifiers);
                            unifier.unify(
                                spread_type,
                                Type::Object { shape_id: Some(BUILT_IN_ARRAY_ID) },
                                shapes,
                            )?;
                        }
                        ArrayPatternElement::Hole => {
                            continue;
                        }
                    }
                }
            }
            Pattern::Object(object_pattern) => {
                for prop in &object_pattern.properties {
                    if let ObjectPropertyOrSpread::Property(obj_prop) = prop {
                        match &obj_prop.key {
                            ObjectPropertyKey::Identifier { name, .. }
                            | ObjectPropertyKey::String { name, .. } => {
                                let prop_place_type =
                                    get_type(obj_prop.place.identifier, identifiers);
                                let value_type = get_type(value.identifier, identifiers);
                                let object_name = get_name(names, value.identifier);
                                unifier.unify(
                                    prop_place_type,
                                    Type::Property {
                                        object_type: Box::new(value_type),
                                        object_name,
                                        property_name: PropertyNameKind::Literal {
                                            value: PropertyLiteral::String(*name),
                                        },
                                    },
                                    shapes,
                                )?;
                            }
                            _ => {}
                        }
                    }
                }
            }
        },

        InstructionValue::TypeCastExpression { value, .. } => {
            let value_type = get_type(value.identifier, identifiers);
            unifier.unify(left, value_type, shapes)?;
        }

        InstructionValue::PropertyDelete { .. } | InstructionValue::ComputedDelete { .. } => {
            unifier.unify(left, Type::Primitive, shapes)?;
        }

        InstructionValue::FunctionExpression {
            lowered_func: LoweredFunction { func: func_id },
            ..
        } => {
            // Recurse into inner function first
            generate_for_function_id(
                *func_id,
                identifiers,
                types,
                functions,
                global_types,
                shapes,
                unifier,
                allocator,
            )?;
            // Get the inner function's return type
            let inner_func = &functions[*func_id];
            let inner_return_type = get_type(inner_func.returns.identifier, identifiers);
            unifier.unify(
                left,
                Type::Function {
                    shape_id: Some(BUILT_IN_FUNCTION_ID),
                    return_type: Box::new(inner_return_type),
                    is_constructor: false,
                },
                shapes,
            )?;
        }

        InstructionValue::NextPropertyOf { .. } => {
            unifier.unify(left, Type::Primitive, shapes)?;
        }

        InstructionValue::ObjectMethod {
            lowered_func: LoweredFunction { func: func_id }, ..
        } => {
            generate_for_function_id(
                *func_id,
                identifiers,
                types,
                functions,
                global_types,
                shapes,
                unifier,
                allocator,
            )?;
            unifier.unify(left, Type::ObjectMethod, shapes)?;
        }

        InstructionValue::JsxExpression { props, .. } => {
            if unifier.enable_treat_ref_like_identifiers_as_refs {
                for prop in props {
                    if let JsxAttribute::Attribute { name, place, .. } = prop
                        && name == "ref"
                    {
                        let ref_type = get_type(place.identifier, identifiers);
                        unifier.unify(
                            ref_type,
                            Type::Object { shape_id: Some(BUILT_IN_USE_REF_ID) },
                            shapes,
                        )?;
                    }
                }
            }
            unifier.unify(left, Type::Object { shape_id: Some(BUILT_IN_JSX_ID) }, shapes)?;
        }

        InstructionValue::JsxFragment { .. } => {
            unifier.unify(left, Type::Object { shape_id: Some(BUILT_IN_JSX_ID) }, shapes)?;
        }

        InstructionValue::NewExpression { callee, .. } => {
            let return_type = make_type(types);
            let callee_type = get_type(callee.identifier, identifiers);
            unifier.unify(
                callee_type,
                Type::Function {
                    return_type: Box::new(return_type.clone()),
                    shape_id: None,
                    is_constructor: true,
                },
                shapes,
            )?;
            unifier.unify(left, return_type, shapes)?;
        }

        InstructionValue::PropertyStore { object, property, .. } => {
            let dummy = make_type(types);
            let object_type = get_type(object.identifier, identifiers);
            let object_name = get_name(names, object.identifier);
            unifier.unify(
                dummy,
                Type::Property {
                    object_type: Box::new(object_type),
                    object_name,
                    property_name: PropertyNameKind::Literal { value: *property },
                },
                shapes,
            )?;
        }

        InstructionValue::DeclareLocal { .. }
        | InstructionValue::RegExpLiteral { .. }
        | InstructionValue::MetaProperty { .. }
        | InstructionValue::ComputedStore { .. }
        | InstructionValue::Await { .. }
        | InstructionValue::GetIterator { .. }
        | InstructionValue::IteratorNext { .. }
        | InstructionValue::Debugger { .. }
        | InstructionValue::TSEnumDeclaration { .. }
        | InstructionValue::FinishMemoize { .. } => {
            // No type equations for these
        }

        InstructionValue::StartMemoize { .. } => {
            // No type equations for StartMemoize itself
        }
    }
    Ok(())
}

// =============================================================================
// Apply resolved types
// =============================================================================

fn apply_function<'a>(
    func: &HirFunction<'a>,
    functions: &IndexSlice<FunctionId, [HirFunction<'a>]>,
    identifiers: &mut IndexSlice<IdentifierId, [Identifier<'a>]>,
    types: &mut IndexSlice<TypeId, [Type<'a>]>,
    unifier: &Unifier<'a>,
) {
    for (_block_id, block) in &func.body.blocks {
        // Phi places
        for phi in &block.phis {
            resolve_identifier(phi.place.identifier, identifiers, types, unifier);
        }

        for &instr_id in &block.instructions {
            let instr = &func.instructions[instr_id.index()];

            // Instruction lvalue
            resolve_identifier(instr.lvalue.identifier, identifiers, types, unifier);

            // LValues from instruction values (StoreLocal, StoreContext, DeclareLocal, DeclareContext, Destructure)
            apply_instruction_lvalues(&instr.value, identifiers, types, unifier);

            // Operands
            apply_instruction_operands(&instr.value, identifiers, types, unifier);

            // Recurse into inner functions
            match &instr.value {
                InstructionValue::FunctionExpression {
                    lowered_func: LoweredFunction { func: func_id },
                    ..
                }
                | InstructionValue::ObjectMethod {
                    lowered_func: LoweredFunction { func: func_id },
                    ..
                } => {
                    let inner_func = &functions[*func_id];
                    // Resolve types for captured context variable places (matching TS
                    // where eachInstructionValueOperand yields func.context places)
                    for ctx in &inner_func.context {
                        resolve_identifier(ctx.identifier, identifiers, types, unifier);
                    }
                    apply_function(inner_func, functions, identifiers, types, unifier);
                }
                _ => {}
            }
        }
    }

    // Resolve return type
    let return_type_id = identifiers[func.returns.identifier].type_;
    let current_return_type = types[return_type_id].clone();
    types[return_type_id] = unifier.get(&current_return_type);
}

fn resolve_identifier<'a>(
    id: IdentifierId,
    identifiers: &mut IndexSlice<IdentifierId, [Identifier<'a>]>,
    types: &mut IndexSlice<TypeId, [Type<'a>]>,
    unifier: &Unifier<'a>,
) {
    let type_id = identifiers[id].type_;
    let current_type = types[type_id].clone();
    let resolved = unifier.get_applied(&current_type);
    types[type_id] = resolved;
}

/// Resolve types for instruction lvalues (mirrors TS eachInstructionLValue).
fn apply_instruction_lvalues<'a>(
    value: &InstructionValue<'a>,
    identifiers: &mut IndexSlice<IdentifierId, [Identifier<'a>]>,
    types: &mut IndexSlice<TypeId, [Type<'a>]>,
    unifier: &Unifier<'a>,
) {
    match value {
        InstructionValue::StoreLocal { lvalue, .. }
        | InstructionValue::StoreContext { lvalue, .. } => {
            resolve_identifier(lvalue.place.identifier, identifiers, types, unifier);
        }
        InstructionValue::DeclareLocal { lvalue, .. }
        | InstructionValue::DeclareContext { lvalue, .. } => {
            resolve_identifier(lvalue.place.identifier, identifiers, types, unifier);
        }
        InstructionValue::Destructure { lvalue, .. } => match &lvalue.pattern {
            Pattern::Array(array_pattern) => {
                for item in &array_pattern.items {
                    match item {
                        ArrayPatternElement::Place(place) => {
                            resolve_identifier(place.identifier, identifiers, types, unifier);
                        }
                        ArrayPatternElement::Spread(spread) => {
                            resolve_identifier(
                                spread.place.identifier,
                                identifiers,
                                types,
                                unifier,
                            );
                        }
                        ArrayPatternElement::Hole => {}
                    }
                }
            }
            Pattern::Object(object_pattern) => {
                for prop in &object_pattern.properties {
                    match prop {
                        ObjectPropertyOrSpread::Property(obj_prop) => {
                            resolve_identifier(
                                obj_prop.place.identifier,
                                identifiers,
                                types,
                                unifier,
                            );
                        }
                        ObjectPropertyOrSpread::Spread(spread) => {
                            resolve_identifier(
                                spread.place.identifier,
                                identifiers,
                                types,
                                unifier,
                            );
                        }
                    }
                }
            }
        },
        _ => {}
    }
}

/// Resolve types for instruction operands (mirrors TS eachInstructionOperand).
fn apply_instruction_operands<'a>(
    value: &InstructionValue<'a>,
    identifiers: &mut IndexSlice<IdentifierId, [Identifier<'a>]>,
    types: &mut IndexSlice<TypeId, [Type<'a>]>,
    unifier: &Unifier<'a>,
) {
    match value {
        InstructionValue::LoadLocal { place, .. } | InstructionValue::LoadContext { place, .. } => {
            resolve_identifier(place.identifier, identifiers, types, unifier);
        }
        InstructionValue::StoreLocal { value: val, .. } => {
            resolve_identifier(val.identifier, identifiers, types, unifier);
        }
        InstructionValue::StoreContext { value: val, .. } => {
            resolve_identifier(val.identifier, identifiers, types, unifier);
        }
        InstructionValue::StoreGlobal { value: val, .. } => {
            resolve_identifier(val.identifier, identifiers, types, unifier);
        }
        InstructionValue::Destructure { value: val, .. } => {
            resolve_identifier(val.identifier, identifiers, types, unifier);
        }
        InstructionValue::BinaryExpression { left, right, .. } => {
            resolve_identifier(left.identifier, identifiers, types, unifier);
            resolve_identifier(right.identifier, identifiers, types, unifier);
        }
        InstructionValue::UnaryExpression { value: val, .. } => {
            resolve_identifier(val.identifier, identifiers, types, unifier);
        }
        InstructionValue::TypeCastExpression { value: val, .. } => {
            resolve_identifier(val.identifier, identifiers, types, unifier);
        }
        InstructionValue::CallExpression { callee, args, .. } => {
            resolve_identifier(callee.identifier, identifiers, types, unifier);
            for arg in args {
                match arg {
                    PlaceOrSpread::Place(p) => {
                        resolve_identifier(p.identifier, identifiers, types, unifier);
                    }
                    PlaceOrSpread::Spread(s) => {
                        resolve_identifier(s.place.identifier, identifiers, types, unifier);
                    }
                }
            }
        }
        InstructionValue::MethodCall { receiver, property, args, .. } => {
            resolve_identifier(receiver.identifier, identifiers, types, unifier);
            resolve_identifier(property.identifier, identifiers, types, unifier);
            for arg in args {
                match arg {
                    PlaceOrSpread::Place(p) => {
                        resolve_identifier(p.identifier, identifiers, types, unifier);
                    }
                    PlaceOrSpread::Spread(s) => {
                        resolve_identifier(s.place.identifier, identifiers, types, unifier);
                    }
                }
            }
        }
        InstructionValue::NewExpression { callee, args, .. } => {
            resolve_identifier(callee.identifier, identifiers, types, unifier);
            for arg in args {
                match arg {
                    PlaceOrSpread::Place(p) => {
                        resolve_identifier(p.identifier, identifiers, types, unifier);
                    }
                    PlaceOrSpread::Spread(s) => {
                        resolve_identifier(s.place.identifier, identifiers, types, unifier);
                    }
                }
            }
        }
        InstructionValue::TaggedTemplateExpression { tag, subexprs, .. } => {
            resolve_identifier(tag.identifier, identifiers, types, unifier);
            for sub in subexprs {
                resolve_identifier(sub.identifier, identifiers, types, unifier);
            }
        }
        InstructionValue::PropertyLoad { object, .. } => {
            resolve_identifier(object.identifier, identifiers, types, unifier);
        }
        InstructionValue::PropertyStore { object, value: val, .. } => {
            resolve_identifier(object.identifier, identifiers, types, unifier);
            resolve_identifier(val.identifier, identifiers, types, unifier);
        }
        InstructionValue::PropertyDelete { object, .. } => {
            resolve_identifier(object.identifier, identifiers, types, unifier);
        }
        InstructionValue::ComputedLoad { object, property, .. } => {
            resolve_identifier(object.identifier, identifiers, types, unifier);
            resolve_identifier(property.identifier, identifiers, types, unifier);
        }
        InstructionValue::ComputedStore { object, property, value: val, .. } => {
            resolve_identifier(object.identifier, identifiers, types, unifier);
            resolve_identifier(property.identifier, identifiers, types, unifier);
            resolve_identifier(val.identifier, identifiers, types, unifier);
        }
        InstructionValue::ComputedDelete { object, property, .. } => {
            resolve_identifier(object.identifier, identifiers, types, unifier);
            resolve_identifier(property.identifier, identifiers, types, unifier);
        }
        InstructionValue::ObjectExpression { properties, .. } => {
            for prop in properties {
                match prop {
                    ObjectPropertyOrSpread::Property(obj_prop) => {
                        resolve_identifier(obj_prop.place.identifier, identifiers, types, unifier);
                        if let ObjectPropertyKey::Computed { name, .. } = &obj_prop.key {
                            resolve_identifier(name.identifier, identifiers, types, unifier);
                        }
                    }
                    ObjectPropertyOrSpread::Spread(spread) => {
                        resolve_identifier(spread.place.identifier, identifiers, types, unifier);
                    }
                }
            }
        }
        InstructionValue::ArrayExpression { elements, .. } => {
            for elem in elements {
                match elem {
                    ArrayElement::Place(p) => {
                        resolve_identifier(p.identifier, identifiers, types, unifier);
                    }
                    ArrayElement::Spread(s) => {
                        resolve_identifier(s.place.identifier, identifiers, types, unifier);
                    }
                    ArrayElement::Hole => {}
                }
            }
        }
        InstructionValue::JsxExpression { tag, props, children, .. } => {
            if let JsxTag::Place(p) = tag {
                resolve_identifier(p.identifier, identifiers, types, unifier);
            }
            for attr in props {
                match attr {
                    JsxAttribute::Attribute { place, .. } => {
                        resolve_identifier(place.identifier, identifiers, types, unifier);
                    }
                    JsxAttribute::SpreadAttribute { argument, .. } => {
                        resolve_identifier(argument.identifier, identifiers, types, unifier);
                    }
                }
            }
            if let Some(children) = children {
                for child in children {
                    resolve_identifier(child.identifier, identifiers, types, unifier);
                }
            }
        }
        InstructionValue::JsxFragment { children, .. } => {
            for child in children {
                resolve_identifier(child.identifier, identifiers, types, unifier);
            }
        }
        InstructionValue::FunctionExpression { .. } | InstructionValue::ObjectMethod { .. } => {
            // Inner functions are handled separately via recursion in apply_function
        }
        InstructionValue::TemplateLiteral { subexprs, .. } => {
            for sub in subexprs {
                resolve_identifier(sub.identifier, identifiers, types, unifier);
            }
        }
        InstructionValue::PrefixUpdateLocal { value: val, lvalue, .. }
        | InstructionValue::PrefixUpdateContext { value: val, lvalue, .. }
        | InstructionValue::PostfixUpdateLocal { value: val, lvalue, .. }
        | InstructionValue::PostfixUpdateContext { value: val, lvalue, .. } => {
            resolve_identifier(val.identifier, identifiers, types, unifier);
            resolve_identifier(lvalue.identifier, identifiers, types, unifier);
        }
        InstructionValue::Await { value: val, .. } => {
            resolve_identifier(val.identifier, identifiers, types, unifier);
        }
        InstructionValue::GetIterator { collection, .. } => {
            resolve_identifier(collection.identifier, identifiers, types, unifier);
        }
        InstructionValue::IteratorNext { iterator, collection, .. } => {
            resolve_identifier(iterator.identifier, identifiers, types, unifier);
            resolve_identifier(collection.identifier, identifiers, types, unifier);
        }
        InstructionValue::NextPropertyOf { value: val, .. } => {
            resolve_identifier(val.identifier, identifiers, types, unifier);
        }
        InstructionValue::FinishMemoize { decl, .. } => {
            resolve_identifier(decl.identifier, identifiers, types, unifier);
        }
        InstructionValue::StartMemoize { deps, .. } => {
            // Resolve types for deps with NamedLocal kind (matching TS
            // eachInstructionOperand which yields dep.root.value for NamedLocal deps)
            if let Some(deps) = deps {
                for dep in deps {
                    if let ManualMemoDependencyRoot::NamedLocal { value, .. } = &dep.root {
                        resolve_identifier(value.identifier, identifiers, types, unifier);
                    }
                }
            }
        }
        InstructionValue::Primitive { .. }
        | InstructionValue::JSXText { .. }
        | InstructionValue::LoadGlobal { .. }
        | InstructionValue::DeclareLocal { .. }
        | InstructionValue::DeclareContext { .. }
        | InstructionValue::RegExpLiteral { .. }
        | InstructionValue::MetaProperty { .. }
        | InstructionValue::TSEnumDeclaration { .. }
        | InstructionValue::Debugger { .. } => {
            // No operand places
        }
    }
}

// =============================================================================
// Unifier
// =============================================================================

struct Unifier<'a> {
    substitutions: Vec<Option<Type<'a>>>,
    /// `TypeId`s that have appeared directly on the RHS of any substitution.
    /// When `v` is not in `rhs_vars`, `occurs_check(v, ty)` cannot reach `v`
    /// through `substitutions`, reducing the check to `O(1)` direct inspection.
    rhs_vars: DenseBitSet,
    /// Keeps `Arc`s of `Phi` operand lists whose direct `Type::Var`s have
    /// already been recorded into `rhs_vars`, so pointer keys stay live.
    marked_rhs_phis: FxHashMap<*const Type<'a>, Arc<[Type<'a>]>>,
    /// Persistent cache of resolved ground types (immutable forever during
    /// unification) and all resolved types once `finalized == true`.
    ground_cache: RefCell<TypeCache<'a, Type<'a>>>,
    finalized: bool,
    /// Phi operand lists built while resolving, interned so equal lists share
    /// one allocation. Path compression stores resolved copies; without
    /// sharing, copies of copies grow exponentially (#27417).
    phis: RefCell<PhiInterner<'a>>,
    /// Return type variable IDs from call instructions eligible for primitive
    /// binary-operand inference.
    call_return_type_ids: DenseBitSet,
    /// Operand type slots seen in coercing binary expressions, resolved after
    /// unification completes so `Type::Primitive` never flows into `substitutions`.
    binary_coerced_type_ids: Vec<TypeId>,
    /// Unbound root `call_return_type_ids` coerced by a primitive binary operator,
    /// applied only when materializing non-return identifier types.
    coerced_call_return_roots: DenseBitSet,
    enable_treat_ref_like_identifiers_as_refs: bool,
    enable_treat_set_identifiers_as_state_setters: bool,
    custom_hook_type: Option<Type<'a>>,
}

impl<'a> Unifier<'a> {
    fn new(
        num_types: usize,
        enable_treat_ref_like_identifiers_as_refs: bool,
        custom_hook_type: Option<Type<'a>>,
        enable_treat_set_identifiers_as_state_setters: bool,
    ) -> Self {
        let mut substitutions = Vec::with_capacity(num_types);
        substitutions.resize_with(num_types, || None);
        Unifier {
            substitutions,
            rhs_vars: DenseBitSet::with_capacity(num_types),
            marked_rhs_phis: FxHashMap::default(),
            ground_cache: RefCell::default(),
            finalized: false,
            phis: RefCell::default(),
            call_return_type_ids: DenseBitSet::with_capacity(num_types),
            binary_coerced_type_ids: Vec::new(),
            coerced_call_return_roots: DenseBitSet::with_capacity(num_types),
            enable_treat_ref_like_identifiers_as_refs,
            enable_treat_set_identifiers_as_state_setters,
            custom_hook_type,
        }
    }

    #[inline]
    fn get_substitution(&self, id: TypeId) -> Option<&Type<'a>> {
        self.substitutions.get(id.index()).and_then(Option::as_ref)
    }

    #[inline]
    fn insert_substitution(&mut self, id: TypeId, ty: Type<'a>) {
        self.record_rhs_vars(&ty);
        let idx = id.index();
        if idx >= self.substitutions.len() {
            self.substitutions.resize_with(idx + 1, || None);
        }
        self.substitutions[idx] = Some(ty);
    }

    fn record_rhs_vars(&mut self, ty: &Type<'a>) {
        match ty {
            Type::Var { id } => {
                self.rhs_vars.insert(id.index());
            }
            Type::Phi { operands } => {
                let ptr = operands.as_ptr();
                if self.marked_rhs_phis.contains_key(&ptr) {
                    return;
                }
                self.marked_rhs_phis.insert(ptr, Arc::clone(operands));
                for op in operands.iter() {
                    self.record_rhs_vars(op);
                }
            }
            Type::Function { return_type, .. } => {
                self.record_rhs_vars(return_type);
            }
            Type::Property { object_type, .. } => {
                self.record_rhs_vars(object_type);
            }
            Type::Primitive | Type::Poly | Type::Object { .. } | Type::ObjectMethod => {}
        }
    }

    fn resolve_var<'b>(&'b self, mut ty: &'b Type<'a>) -> &'b Type<'a> {
        while let Type::Var { id } = ty {
            match self.get_substitution(*id) {
                Some(substitution) => ty = substitution,
                None => return ty,
            }
        }
        ty
    }

    fn record_call_return_if_unifiable(&mut self, callee_type: &Type<'a>, return_type_id: TypeId) {
        let is_unifiable = match self.resolve_var(callee_type) {
            Type::Function { return_type: callee_ret, is_constructor: false, .. } => {
                match self.resolve_var(callee_ret) {
                    Type::Poly => true,
                    Type::Var { id } => self.call_return_type_ids.contains(id.index()),
                    _ => false,
                }
            }
            _ => true,
        };
        if is_unifiable {
            self.call_return_type_ids.insert(return_type_id.index());
        }
    }

    fn record_binary_coerced_operand(&mut self, type_id: TypeId) {
        self.binary_coerced_type_ids.push(type_id);
    }

    fn finalize_binary_coerced_call_returns(&mut self) {
        for &type_id in &self.binary_coerced_type_ids {
            if let Type::Var { id } = self.resolve_var(&Type::Var { id: type_id })
                && self.call_return_type_ids.contains(id.index())
            {
                self.coerced_call_return_roots.insert(id.index());
            }
        }
        self.finalized = true;
    }

    fn get_applied(&self, ty: &Type<'a>) -> Type<'a> {
        let resolved = self.get(ty);
        if let Type::Var { id } = &resolved
            && self.coerced_call_return_roots.contains(id.index())
        {
            return Type::Primitive;
        }
        resolved
    }

    fn unify(
        &mut self,
        t_a: Type<'a>,
        t_b: Type<'a>,
        shapes: &ShapeRegistry<'a>,
    ) -> Result<(), OxcDiagnostic> {
        // Handle Property in the RHS position
        if let Type::Property { ref object_type, ref object_name, ref property_name } = t_b {
            // Check enableTreatRefLikeIdentifiersAsRefs
            if self.enable_treat_ref_like_identifiers_as_refs
                && is_ref_like_name(object_name, property_name)
            {
                self.unify(
                    *object_type.clone(),
                    Type::Object { shape_id: Some(BUILT_IN_USE_REF_ID) },
                    shapes,
                )?;
                self.unify(t_a, Type::Object { shape_id: Some(BUILT_IN_REF_VALUE_ID) }, shapes)?;
                return Ok(());
            }

            // Resolve property type via the shapes registry
            let resolved_object = self.get(object_type);
            let property_type = resolve_property_type(
                shapes,
                &resolved_object,
                property_name,
                self.custom_hook_type.as_ref(),
            );
            if let Some(property_type) = property_type {
                self.unify(t_a, property_type, shapes)?;
            }
            return Ok(());
        }

        if type_equals(&t_a, &t_b) {
            return Ok(());
        }

        if let Type::Var { .. } = &t_a {
            self.bind_variable_to(t_a, t_b, shapes)?;
            return Ok(());
        }

        if let Type::Var { .. } = &t_b {
            self.bind_variable_to(t_b, t_a, shapes)?;
            return Ok(());
        }

        if let (
            Type::Function { return_type: ret_a, is_constructor: con_a, .. },
            Type::Function { return_type: ret_b, is_constructor: con_b, .. },
        ) = (&t_a, &t_b)
            && con_a == con_b
        {
            self.unify(*ret_a.clone(), *ret_b.clone(), shapes)?;
        }
        Ok(())
    }

    fn bind_variable_to(
        &mut self,
        v: Type<'a>,
        ty: Type<'a>,
        shapes: &ShapeRegistry<'a>,
    ) -> Result<(), OxcDiagnostic> {
        let v_id = match &v {
            Type::Var { id } => *id,
            _ => return Ok(()),
        };

        if let Type::Poly = &ty {
            // Ignore PolyType
            return Ok(());
        }

        if let Some(existing) = self.get_substitution(v_id).cloned() {
            self.unify(existing, ty, shapes)?;
            return Ok(());
        }

        if let Type::Var { id: ty_id } = &ty
            && let Some(existing) = self.get_substitution(*ty_id).cloned()
        {
            self.unify(v, existing, shapes)?;
            return Ok(());
        }

        if let Type::Phi { ref operands } = ty {
            if operands.is_empty() {
                return Err(diagnostics::invariant_there_should_at_least_one_operand());
            }

            // `type_equals` and `try_union_types` both return false/None whenever either
            // side is `Type::Phi`. If there are at least 2 operands and any resolves
            // directly to a `Phi`, no single candidate type can exist — skip resolving
            // the full nested Phi DAG.
            let has_phi_operand = operands.len() >= 2
                && operands.iter().any(|op| matches!(self.resolve_var(op), Type::Phi { .. }));

            if !has_phi_operand {
                let mut candidate_type: Option<Type> = None;
                for operand in operands.iter() {
                    let resolved = self.get(operand);
                    match &candidate_type {
                        None => {
                            candidate_type = Some(resolved);
                        }
                        Some(candidate) => {
                            if !type_equals(&resolved, candidate) {
                                let union_type = try_union_types(&resolved, candidate);
                                if let Some(union) = union_type {
                                    candidate_type = Some(union);
                                } else {
                                    candidate_type = None;
                                    break;
                                }
                            }
                            // else same type, continue
                        }
                    }
                }

                if let Some(candidate) = candidate_type {
                    self.unify(v, candidate, shapes)?;
                    return Ok(());
                }
            }
        }

        if self.occurs_check(&v, &ty) {
            let resolved_type = self.try_resolve_type(&v, &ty);
            if let Some(resolved) = resolved_type {
                self.insert_substitution(v_id, resolved);
                return Ok(());
            }
            return Err(diagnostics::invariant_cycle_detected());
        }

        self.insert_substitution(v_id, ty);
        Ok(())
    }

    fn try_resolve_type(&mut self, v: &Type<'a>, ty: &Type<'a>) -> Option<Type<'a>> {
        self.try_resolve_type_cached(v, ty, &mut TypeCache::default())
    }

    fn try_resolve_type_cached(
        &mut self,
        v: &Type<'a>,
        ty: &Type<'a>,
        cache: &mut TypeCache<'a, Type<'a>>,
    ) -> Option<Type<'a>> {
        if let Some(resolved) = cache.get(ty) {
            return Some(resolved);
        }
        let resolved = match ty {
            Type::Phi { operands } => {
                let mut new_operands = Vec::new();
                for operand in operands.iter() {
                    if let Type::Var { id } = operand
                        && let Type::Var { id: v_id } = v
                        && id == v_id
                    {
                        continue; // skip self-reference
                    }
                    let resolved = self.try_resolve_type_cached(v, operand, cache)?;
                    new_operands.push(resolved);
                }
                self.make_phi(new_operands)
            }
            Type::Var { id } => {
                let substitution = self.get(ty);
                if type_equals(&substitution, ty) {
                    ty.clone()
                } else {
                    let resolved = self.try_resolve_type_cached(v, &substitution, cache)?;
                    self.insert_substitution(*id, resolved.clone());
                    resolved
                }
            }
            Type::Property { object_type, object_name, property_name } => {
                let resolved_obj = self.get(object_type);
                let object_type = self.try_resolve_type_cached(v, &resolved_obj, cache)?;
                Type::Property {
                    object_type: Box::new(object_type),
                    object_name: *object_name,
                    property_name: *property_name,
                }
            }
            Type::Function { shape_id, return_type, is_constructor } => {
                let resolved_ret = self.get(return_type);
                let return_type = self.try_resolve_type_cached(v, &resolved_ret, cache)?;
                Type::Function {
                    shape_id: *shape_id,
                    return_type: Box::new(return_type),
                    is_constructor: *is_constructor,
                }
            }
            Type::ObjectMethod | Type::Object { .. } | Type::Primitive | Type::Poly => {
                return Some(ty.clone());
            }
        };
        cache.insert(ty, resolved.clone());
        Some(resolved)
    }

    fn occurs_direct(v_id: TypeId, ty: &Type<'a>) -> bool {
        match ty {
            Type::Var { id } => *id == v_id,
            Type::Phi { operands } => operands.iter().any(|op| Self::occurs_direct(v_id, op)),
            Type::Function { return_type, .. } => Self::occurs_direct(v_id, return_type),
            _ => false,
        }
    }

    fn occurs_check(&self, v: &Type<'a>, ty: &Type<'a>) -> bool {
        if let Type::Var { id: v_id } = v
            && !self.rhs_vars.contains(v_id.index())
        {
            return Self::occurs_direct(*v_id, ty);
        }
        let mut current = ty;
        loop {
            if type_equals(v, current) {
                return true;
            }
            match current {
                Type::Var { id } => match self.get_substitution(*id) {
                    Some(substitution) => current = substitution,
                    None => return false,
                },
                Type::Phi { .. } | Type::Function { .. } => {
                    return self.occurs_check_cached(v, current, &mut TypeCache::default());
                }
                _ => return false,
            }
        }
    }

    fn occurs_check_cached(
        &self,
        v: &Type<'a>,
        ty: &Type<'a>,
        cache: &mut TypeCache<'a, bool>,
    ) -> bool {
        if type_equals(v, ty) {
            return true;
        }
        if let Some(occurs) = cache.get(ty) {
            return occurs;
        }
        let occurs = match ty {
            Type::Var { id } => self
                .get_substitution(*id)
                .is_some_and(|substitution| self.occurs_check_cached(v, substitution, cache)),
            Type::Phi { operands } => {
                operands.iter().any(|operand| self.occurs_check_cached(v, operand, cache))
            }
            Type::Function { return_type, .. } => {
                return self.occurs_check_cached(v, return_type, cache);
            }
            _ => return false,
        };
        cache.insert(ty, occurs);
        occurs
    }

    fn get(&self, ty: &Type<'a>) -> Type<'a> {
        let current = self.resolve_var(ty);
        match current {
            Type::Phi { .. } | Type::Function { .. } => {
                if let Some(cached) = self.ground_cache.borrow().get(current) {
                    return cached;
                }
                if self.finalized {
                    let mut cache = self.ground_cache.borrow_mut();
                    self.get_cached_finalized(current, &mut cache)
                } else {
                    let mut local_cache = TypeCache::default();
                    let (resolved, is_ground) = self.get_cached_ground(current, &mut local_cache);
                    if is_ground {
                        self.ground_cache.borrow_mut().insert(current, resolved.clone());
                    }
                    resolved
                }
            }
            _ => current.clone(),
        }
    }

    fn make_phi(&self, operands: Vec<Type<'a>>) -> Type<'a> {
        let Some(key) = operands.iter().map(OperandKey::new).collect::<Option<Box<[_]>>>() else {
            return Type::Phi { operands: operands.into() };
        };
        let operands =
            Arc::clone(self.phis.borrow_mut().entry(key).or_insert_with(|| operands.into()));
        Type::Phi { operands }
    }

    fn get_cached_ground(
        &self,
        ty: &Type<'a>,
        local_cache: &mut TypeCache<'a, (Type<'a>, bool)>,
    ) -> (Type<'a>, bool) {
        if let Some(resolved) = self.ground_cache.borrow().get(ty) {
            return (resolved, true);
        }
        if let Some(resolved) = local_cache.get(ty) {
            return resolved;
        }
        let (resolved, is_ground) = match ty {
            Type::Var { id } => match self.get_substitution(*id) {
                Some(substitution) => self.get_cached_ground(substitution, local_cache),
                None => return (ty.clone(), false),
            },
            Type::Phi { operands } => {
                let mut all_ground = true;
                let mut resolved_ops = Vec::with_capacity(operands.len());
                for operand in operands.iter() {
                    let (op_resolved, op_ground) = self.get_cached_ground(operand, local_cache);
                    all_ground &= op_ground;
                    resolved_ops.push(op_resolved);
                }
                (self.make_phi(resolved_ops), all_ground)
            }
            Type::Function { is_constructor, shape_id, return_type } => {
                let (ret, ret_ground) = self.get_cached_ground(return_type, local_cache);
                return (
                    Type::Function {
                        is_constructor: *is_constructor,
                        shape_id: *shape_id,
                        return_type: Box::new(ret),
                    },
                    ret_ground,
                );
            }
            _ => return (ty.clone(), true),
        };
        if is_ground {
            self.ground_cache.borrow_mut().insert(ty, resolved.clone());
        } else {
            local_cache.insert(ty, (resolved.clone(), false));
        }
        (resolved, is_ground)
    }

    fn get_cached_finalized(&self, ty: &Type<'a>, cache: &mut TypeCache<'a, Type<'a>>) -> Type<'a> {
        if let Some(resolved) = cache.get(ty) {
            return resolved;
        }
        let resolved = match ty {
            Type::Var { id } => match self.get_substitution(*id) {
                Some(substitution) => self.get_cached_finalized(substitution, cache),
                None => return ty.clone(),
            },
            Type::Phi { operands } => self.make_phi(
                operands.iter().map(|operand| self.get_cached_finalized(operand, cache)).collect(),
            ),
            Type::Function { is_constructor, shape_id, return_type } => {
                return Type::Function {
                    is_constructor: *is_constructor,
                    shape_id: *shape_id,
                    return_type: Box::new(self.get_cached_finalized(return_type, cache)),
                };
            }
            _ => return ty.clone(),
        };
        cache.insert(ty, resolved.clone());
        resolved
    }
}

type PhiInterner<'a> = FxHashMap<Box<[OperandKey<'a>]>, Arc<[Type<'a>]>>;

/// Identity of a phi operand for interning. Nested phis are identified by
/// their interned list. Function and property types are not interned.
#[derive(PartialEq, Eq, Hash)]
enum OperandKey<'a> {
    Var(TypeId),
    Phi(*const Type<'a>),
    Object(Option<Ident<'a>>),
    Primitive,
    Poly,
    ObjectMethod,
}

impl<'a> OperandKey<'a> {
    fn new(ty: &Type<'a>) -> Option<Self> {
        Some(match ty {
            Type::Var { id } => Self::Var(*id),
            Type::Phi { operands } => Self::Phi(operands.as_ptr()),
            Type::Object { shape_id } => Self::Object(*shape_id),
            Type::Primitive => Self::Primitive,
            Type::Poly => Self::Poly,
            Type::ObjectMethod => Self::ObjectMethod,
            Type::Function { .. } | Type::Property { .. } => return None,
        })
    }
}

/// Memoizes one walk of the substitution graph. Phis that share operands make
/// the graph a DAG, and walking it once per path is exponential. Results are
/// keyed by type variable and by shared `Phi` operand list; each list entry
/// keeps its list alive, so its address cannot be reused while the cache lives.
struct TypeCache<'a, T> {
    vars: FxHashMap<TypeId, T>,
    phis: FxHashMap<*const Type<'a>, (Arc<[Type<'a>]>, T)>,
}

impl<T> Default for TypeCache<'_, T> {
    fn default() -> Self {
        Self { vars: FxHashMap::default(), phis: FxHashMap::default() }
    }
}

impl<'a, T: Clone> TypeCache<'a, T> {
    fn get(&self, ty: &Type<'a>) -> Option<T> {
        match ty {
            Type::Var { id } => self.vars.get(id).cloned(),
            Type::Phi { operands } => {
                self.phis.get(&operands.as_ptr()).map(|(_, value)| value.clone())
            }
            _ => None,
        }
    }

    fn insert(&mut self, ty: &Type<'a>, value: T) {
        match ty {
            Type::Var { id } => {
                self.vars.insert(*id, value);
            }
            Type::Phi { operands } => {
                self.phis.insert(operands.as_ptr(), (Arc::clone(operands), value));
            }
            _ => {}
        }
    }
}

// =============================================================================
// Union types helper
// =============================================================================

fn try_union_types<'a>(ty1: &Type<'a>, ty2: &Type<'a>) -> Option<Type<'a>> {
    let (readonly_type, other_type) = if matches!(ty1, Type::Object { shape_id: Some(id) } if *id == BUILT_IN_MIXED_READONLY_ID)
    {
        (ty1, ty2)
    } else if matches!(ty2, Type::Object { shape_id: Some(id) } if *id == BUILT_IN_MIXED_READONLY_ID)
    {
        (ty2, ty1)
    } else {
        return None;
    };

    if matches!(other_type, Type::Primitive) {
        // Union(Primitive | MixedReadonly) = MixedReadonly
        return Some(readonly_type.clone());
    } else if matches!(other_type, Type::Object { shape_id: Some(id) } if *id == BUILT_IN_ARRAY_ID)
    {
        // Union(Array | MixedReadonly) = Array
        return Some(other_type.clone());
    }

    None
}
