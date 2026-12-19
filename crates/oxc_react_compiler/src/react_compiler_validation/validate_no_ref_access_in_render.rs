use rustc_hash::{FxHashMap, FxHashSet};

use oxc_diagnostics::{OxcDiagnostic, Severity};
use oxc_index::IndexSlice;
use smallvec::SmallVec;

use crate::diagnostics;
use crate::react_compiler_hir::environment::Environment;
use crate::react_compiler_hir::object_shape::HookKind;
use crate::react_compiler_hir::visitors::{
    each_instruction_value_operand as canonical_each_instruction_value_operand,
    each_pattern_operand, each_terminal_operand,
};
use crate::react_compiler_hir::{
    AliasingEffect, BlockId, FunctionId, HirFunction, Identifier, IdentifierId, InstructionValue,
    ParamPattern, Place, PrimitiveValue, Terminal, Type, TypeId, UnaryOperator, is_use_ref_type,
};
use oxc_ast::ast::LogicalOperator;
use oxc_span::Span;

// --- RefId ---

oxc_index::define_nonmax_u32_index_type! {
    struct RefId;
}

struct RefIdGen {
    next: u32,
}

impl RefIdGen {
    fn new() -> Self {
        Self { next: 0 }
    }

    fn next(&mut self) -> RefId {
        let id = self.next;
        self.next += 1;
        RefId::from_usize(id as usize)
    }
}

// --- RefAccessType / RefAccessRefType / RefFnType ---

/// Corresponds to TS `RefAccessType`.
///
/// PartialEq matches the TS `tyEqual` semantics: Ref ignores ref_id,
/// RefValue compares its access span but ignores ref origin and ref_id. This is critical for fixpoint
/// convergence — join creates fresh ref_ids, and comparing them would
/// prevent the environment from stabilizing.
#[derive(Debug, Clone)]
enum RefAccessType {
    None,
    Nullable,
    Guard { ref_id: RefId },
    Ref { ref_id: RefId },
    RefValue { span: Option<Span>, ref_span: Option<Span>, ref_id: Option<RefId> },
    Structure { value: Option<Box<RefAccessRefType>>, fn_type: Option<RefFnType> },
}

impl PartialEq for RefAccessType {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (RefAccessType::None, RefAccessType::None) => true,
            (RefAccessType::Nullable, RefAccessType::Nullable) => true,
            (RefAccessType::Guard { ref_id: a }, RefAccessType::Guard { ref_id: b }) => a == b,
            (RefAccessType::Ref { .. }, RefAccessType::Ref { .. }) => true,
            (RefAccessType::RefValue { span: a, .. }, RefAccessType::RefValue { span: b, .. }) => {
                a == b
            }
            (
                RefAccessType::Structure { value: a_val, fn_type: a_fn },
                RefAccessType::Structure { value: b_val, fn_type: b_fn },
            ) => a_val == b_val && a_fn == b_fn,
            _ => false,
        }
    }
}

/// Corresponds to TS `RefAccessRefType` — the subset of `RefAccessType` that can appear
/// inside `Structure.value` and be joined via `join_ref_access_ref_types`.
///
/// PartialEq mirrors RefAccessType: Ref ignores ref_id, while RefValue compares
/// its access span but ignores ref origin and ref_id.
#[derive(Debug, Clone)]
enum RefAccessRefType {
    Ref { ref_id: RefId },
    RefValue { span: Option<Span>, ref_span: Option<Span>, ref_id: Option<RefId> },
    Structure { value: Option<Box<RefAccessRefType>>, fn_type: Option<RefFnType> },
}

impl PartialEq for RefAccessRefType {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (RefAccessRefType::Ref { .. }, RefAccessRefType::Ref { .. }) => true,
            (
                RefAccessRefType::RefValue { span: a, .. },
                RefAccessRefType::RefValue { span: b, .. },
            ) => a == b,
            (
                RefAccessRefType::Structure { value: a_val, fn_type: a_fn },
                RefAccessRefType::Structure { value: b_val, fn_type: b_fn },
            ) => a_val == b_val && a_fn == b_fn,
            _ => false,
        }
    }
}

/// PartialEq matches the TS `tyEqual` semantics and ignores `ref_access_span`, which is only
/// diagnostic metadata. Comparing it would prevent the environment from stabilizing when joins
/// alternate between functions that access refs at different locations.
#[derive(Debug, Clone)]
struct RefFnType {
    read_ref_effect: bool,
    ref_access_span: Option<Span>,
    return_type: Box<RefAccessType>,
}

impl PartialEq for RefFnType {
    fn eq(&self, other: &Self) -> bool {
        self.read_ref_effect == other.read_ref_effect && self.return_type == other.return_type
    }
}

impl RefAccessType {
    // Unlike the TS implementation, ignore growth of ref-free structures for
    // convergence while retaining their nullable return types for ref guards.
    fn is_ref_free_structure(&self) -> bool {
        let Self::Structure { value, fn_type } = self else {
            return false;
        };
        let mut pending: SmallVec<[_; 4]> = smallvec::smallvec![(value, fn_type)];
        while let Some((value, fn_type)) = pending.pop() {
            if let Some(fn_type) = fn_type {
                if fn_type.read_ref_effect {
                    return false;
                }
                match &*fn_type.return_type {
                    Self::None | Self::Nullable => {}
                    Self::Structure { value, fn_type } => pending.push((value, fn_type)),
                    Self::Guard { .. } | Self::Ref { .. } | Self::RefValue { .. } => return false,
                }
            }
            match value.as_deref() {
                None => {}
                Some(RefAccessRefType::Structure { value, fn_type }) => {
                    pending.push((value, fn_type));
                }
                Some(RefAccessRefType::Ref { .. } | RefAccessRefType::RefValue { .. }) => {
                    return false;
                }
            }
        }
        true
    }

    /// Try to convert a `RefAccessType` to a `RefAccessRefType` (the Ref/RefValue/Structure subset).
    fn to_ref_type(&self) -> Option<RefAccessRefType> {
        match self {
            RefAccessType::Ref { ref_id } => Some(RefAccessRefType::Ref { ref_id: *ref_id }),
            RefAccessType::RefValue { span, ref_span, ref_id } => {
                Some(RefAccessRefType::RefValue {
                    span: *span,
                    ref_span: *ref_span,
                    ref_id: *ref_id,
                })
            }
            RefAccessType::Structure { value, fn_type } => {
                Some(RefAccessRefType::Structure { value: value.clone(), fn_type: fn_type.clone() })
            }
            _ => None,
        }
    }

    /// Convert a `RefAccessRefType` back to a `RefAccessType`.
    fn from_ref_type(ref_type: &RefAccessRefType) -> Self {
        match ref_type {
            RefAccessRefType::Ref { ref_id } => RefAccessType::Ref { ref_id: *ref_id },
            RefAccessRefType::RefValue { span, ref_span, ref_id } => {
                RefAccessType::RefValue { span: *span, ref_span: *ref_span, ref_id: *ref_id }
            }
            RefAccessRefType::Structure { value, fn_type } => {
                RefAccessType::Structure { value: value.clone(), fn_type: fn_type.clone() }
            }
        }
    }
}

// --- Join operations ---

fn join_ref_access_ref_types(
    a: &RefAccessRefType,
    b: &RefAccessRefType,
    id_gen: &mut RefIdGen,
) -> RefAccessRefType {
    match (a, b) {
        (
            RefAccessRefType::RefValue { ref_id: a_id, .. },
            RefAccessRefType::RefValue { ref_id: b_id, .. },
        ) => {
            if a_id == b_id {
                a.clone()
            } else {
                RefAccessRefType::RefValue { span: None, ref_span: None, ref_id: None }
            }
        }
        (RefAccessRefType::RefValue { .. }, _) => a.clone(),
        (_, RefAccessRefType::RefValue { .. }) => b.clone(),
        (RefAccessRefType::Ref { ref_id: a_id }, RefAccessRefType::Ref { ref_id: b_id }) => {
            if a_id == b_id { a.clone() } else { RefAccessRefType::Ref { ref_id: id_gen.next() } }
        }
        (RefAccessRefType::Ref { .. }, _) | (_, RefAccessRefType::Ref { .. }) => {
            RefAccessRefType::Ref { ref_id: id_gen.next() }
        }
        (
            RefAccessRefType::Structure { value: a_value, fn_type: a_fn },
            RefAccessRefType::Structure { value: b_value, fn_type: b_fn },
        ) => {
            let fn_type = match (a_fn, b_fn) {
                (None, other) | (other, None) => other.clone(),
                (Some(a_fn), Some(b_fn)) => Some(RefFnType {
                    read_ref_effect: a_fn.read_ref_effect || b_fn.read_ref_effect,
                    ref_access_span: a_fn.ref_access_span.or(b_fn.ref_access_span),
                    return_type: Box::new(join_ref_access_types(
                        &a_fn.return_type,
                        &b_fn.return_type,
                        id_gen,
                    )),
                }),
            };
            let value = match (a_value, b_value) {
                (None, other) | (other, None) => other.clone(),
                (Some(a_val), Some(b_val)) => {
                    Some(Box::new(join_ref_access_ref_types(a_val, b_val, id_gen)))
                }
            };
            RefAccessRefType::Structure { value, fn_type }
        }
    }
}

fn join_ref_access_types(
    a: &RefAccessType,
    b: &RefAccessType,
    id_gen: &mut RefIdGen,
) -> RefAccessType {
    match (a, b) {
        (RefAccessType::None, other) | (other, RefAccessType::None) => other.clone(),
        (RefAccessType::Guard { ref_id: a_id }, RefAccessType::Guard { ref_id: b_id }) => {
            if a_id == b_id { a.clone() } else { RefAccessType::None }
        }
        (RefAccessType::Guard { .. }, RefAccessType::Nullable)
        | (RefAccessType::Nullable, RefAccessType::Guard { .. }) => RefAccessType::None,
        (RefAccessType::Guard { .. }, other) | (other, RefAccessType::Guard { .. }) => {
            other.clone()
        }
        (RefAccessType::Nullable, other) | (other, RefAccessType::Nullable) => other.clone(),
        _ => match (a.to_ref_type(), b.to_ref_type()) {
            (Some(a_ref), Some(b_ref)) => {
                RefAccessType::from_ref_type(&join_ref_access_ref_types(&a_ref, &b_ref, id_gen))
            }
            (Some(r), None) | (None, Some(r)) => RefAccessType::from_ref_type(&r),
            _ => RefAccessType::None,
        },
    }
}

fn join_ref_access_types_many(types: &[RefAccessType], id_gen: &mut RefIdGen) -> RefAccessType {
    types.iter().fold(RefAccessType::None, |acc, t| join_ref_access_types(&acc, t, id_gen))
}

// --- Env ---

struct Env {
    changed: bool,
    data: FxHashMap<IdentifierId, RefAccessType>,
    temporaries: FxHashMap<IdentifierId, Place>,
    id_gen: RefIdGen,
}

impl Env {
    fn new() -> Self {
        Self {
            changed: false,
            data: FxHashMap::default(),
            temporaries: FxHashMap::default(),
            id_gen: RefIdGen::new(),
        }
    }

    fn define(&mut self, key: IdentifierId, value: Place) {
        self.temporaries.insert(key, value);
    }

    fn reset_changed(&mut self) {
        self.changed = false;
    }

    fn has_changed(&self) -> bool {
        self.changed
    }

    fn operand_id(&self, key: IdentifierId) -> IdentifierId {
        self.temporaries.get(&key).map(|p| p.identifier).unwrap_or(key)
    }

    fn get(&self, key: IdentifierId) -> Option<&RefAccessType> {
        self.data.get(&self.operand_id(key))
    }

    fn set(&mut self, key: IdentifierId, value: RefAccessType) {
        let operand_id = self.operand_id(key);
        let current = self.data.get(&operand_id);
        let widened_value = join_ref_access_types(
            &value,
            current.unwrap_or(&RefAccessType::None),
            &mut self.id_gen,
        );
        if current.is_none() && widened_value == RefAccessType::None {
            // No change needed
        } else if current != Some(&widened_value)
            && !(current.is_some_and(RefAccessType::is_ref_free_structure)
                && widened_value.is_ref_free_structure())
        {
            self.changed = true;
        }
        self.data.insert(operand_id, widened_value);
    }
}

// --- Helper functions ---

fn ref_type_of_type(
    id: IdentifierId,
    identifiers: &IndexSlice<IdentifierId, [Identifier]>,
    types: &IndexSlice<TypeId, [Type]>,
    id_gen: &mut RefIdGen,
) -> RefAccessType {
    let identifier = &identifiers[id];
    let ty = &types[identifier.type_];
    if crate::react_compiler_hir::is_ref_value_type(ty) {
        RefAccessType::RefValue { span: None, ref_span: None, ref_id: None }
    } else if is_use_ref_type(ty) {
        RefAccessType::Ref { ref_id: id_gen.next() }
    } else {
        RefAccessType::None
    }
}

fn is_ref_type(
    id: IdentifierId,
    identifiers: &IndexSlice<IdentifierId, [Identifier]>,
    types: &IndexSlice<TypeId, [Type]>,
) -> bool {
    let identifier = &identifiers[id];
    is_use_ref_type(&types[identifier.type_])
}

fn is_ref_value_type(
    id: IdentifierId,
    identifiers: &IndexSlice<IdentifierId, [Identifier]>,
    types: &IndexSlice<TypeId, [Type]>,
) -> bool {
    let identifier = &identifiers[id];
    crate::react_compiler_hir::is_ref_value_type(&types[identifier.type_])
}

fn destructure(ty: &RefAccessType) -> RefAccessType {
    match ty {
        RefAccessType::Structure { value: Some(inner), .. } => {
            destructure(&RefAccessType::from_ref_type(inner))
        }
        other => other.clone(),
    }
}

// --- Validation helpers ---

fn validate_no_direct_ref_value_access(
    errors: &mut Vec<OxcDiagnostic>,
    operand: &Place,
    env: &Env,
) {
    if let Some(ty) = env.get(operand.identifier) {
        let ty = destructure(ty);
        if let RefAccessType::RefValue { span, .. } = &ty {
            errors.push(diagnostics::ref_value_access(span.or(operand.span)));
        }
    }
}

fn validate_no_ref_value_access(errors: &mut Vec<OxcDiagnostic>, env: &Env, operand: &Place) {
    if let Some(ty) = env.get(operand.identifier) {
        let ty = destructure(ty);
        match &ty {
            RefAccessType::RefValue { span, .. } => {
                errors.push(diagnostics::ref_value_access(span.or(operand.span)));
            }
            RefAccessType::Structure { fn_type: Some(fn_type), .. } if fn_type.read_ref_effect => {
                errors.push(diagnostics::ref_value_access(operand.span));
            }
            _ => {}
        }
    }
}

fn validate_no_ref_passed_to_function(
    errors: &mut Vec<OxcDiagnostic>,
    env: &Env,
    operand: &Place,
    span: Option<Span>,
) {
    if let Some(ty) = env.get(operand.identifier) {
        let ty = destructure(ty);
        match &ty {
            RefAccessType::Ref { .. } | RefAccessType::RefValue { .. } => {
                let error_span = if let RefAccessType::RefValue { span: ref_span, .. } = &ty {
                    ref_span.or(span)
                } else {
                    span
                };
                errors.push(diagnostics::ref_passed_to_function(error_span));
            }
            RefAccessType::Structure { fn_type: Some(fn_type), .. } if fn_type.read_ref_effect => {
                errors.push(diagnostics::ref_passed_to_function(span));
            }
            _ => {}
        }
    }
}

fn validate_no_ref_update(
    errors: &mut Vec<OxcDiagnostic>,
    env: &Env,
    operand: &Place,
    span: Option<Span>,
) {
    if let Some(ty) = env.get(operand.identifier) {
        let ty = destructure(ty);
        match &ty {
            RefAccessType::Ref { .. } => {
                errors.push(diagnostics::ref_update(span, operand.span));
            }
            RefAccessType::RefValue { span: value_span, ref_span, .. } => {
                errors
                    .push(diagnostics::ref_update(value_span.or(span), ref_span.or(operand.span)));
            }
            _ => {}
        }
    }
}

fn guard_check(errors: &mut Vec<OxcDiagnostic>, operand: &Place, env: &Env) {
    if matches!(env.get(operand.identifier), Some(RefAccessType::Guard { .. })) {
        errors.push(diagnostics::ref_value_access(operand.span));
    }
}

/// `ref.current ??= init` (and the handwritten `ref.current ?? (ref.current = init)`)
/// lowers as a nullish `Logical` whose alternate stores the same ref. That is the
/// same lazy initialization the `if (ref.current == null)` guard already allows.
///
/// Returns the ref id when `block` is that logical's test block (the `Branch` on
/// the loaded `current`) and the alternate writes the same ref.
fn nullish_lazy_ref_init_ref_id(
    func: &HirFunction,
    coalesce_test_blocks: &FxHashSet<BlockId>,
    block_id: BlockId,
    terminal: &Terminal<'_>,
    ref_env: &Env,
) -> Option<RefId> {
    if !coalesce_test_blocks.contains(&block_id) {
        return None;
    }
    let Terminal::Branch { test, alternate, .. } = terminal else {
        return None;
    };
    let RefAccessType::RefValue { ref_id: Some(ref_id), .. } = ref_env.get(test.identifier)? else {
        return None;
    };
    let alternate_block = func.body.blocks.get(alternate)?;
    let stores_same_ref = alternate_block.instructions.iter().any(|&instr_id| {
        let instr = &func.instructions[instr_id.index()];
        let InstructionValue::PropertyStore { object, .. } = &instr.value else {
            return false;
        };
        matches!(
            ref_env.get(object.identifier),
            Some(RefAccessType::Ref { ref_id: store_ref }) if store_ref == ref_id
        )
    });
    if stores_same_ref { Some(*ref_id) } else { None }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct DiagnosticLabelKey<'a> {
    label: Option<&'a str>,
    span: Span,
    primary: bool,
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct DiagnosticKey<'a> {
    message: &'a str,
    labels: SmallVec<[DiagnosticLabelKey<'a>; 2]>,
    help: Option<&'a str>,
    note: Option<&'a str>,
    severity: u8,
    code_scope: Option<&'a str>,
    code_number: Option<&'a str>,
    url: Option<&'a str>,
}

impl<'a> From<&'a OxcDiagnostic> for DiagnosticKey<'a> {
    fn from(diagnostic: &'a OxcDiagnostic) -> Self {
        Self {
            message: &diagnostic.message,
            labels: diagnostic
                .labels
                .iter()
                .map(|label| DiagnosticLabelKey {
                    label: label.label(),
                    span: label.span(),
                    primary: label.primary(),
                })
                .collect(),
            help: diagnostic.help.as_deref(),
            note: diagnostic.note.as_deref(),
            severity: match diagnostic.severity {
                Severity::Advice => 0,
                Severity::Warning => 1,
                Severity::Error => 2,
            },
            code_scope: diagnostic.code.scope.as_deref(),
            code_number: diagnostic.code.number.as_deref(),
            url: diagnostic.url.as_deref(),
        }
    }
}

// --- Main entry point ---

pub fn validate_no_ref_access_in_render(func: &HirFunction, env: &mut Environment) {
    if !env
        .types
        .iter()
        .any(|ty| is_use_ref_type(ty) || crate::react_compiler_hir::is_ref_value_type(ty))
    {
        return;
    }
    let mut ref_env = Env::new();
    collect_temporaries_sidemap(func, &mut ref_env, &env.identifiers, &env.types);
    let mut errors: Vec<OxcDiagnostic> = Vec::new();
    validate_no_ref_access_in_render_impl(
        func,
        &env.identifiers,
        &env.types,
        &env.functions,
        &*env,
        &mut ref_env,
        &mut errors,
    );
    let mut seen = FxHashSet::default();
    let retain = errors
        .iter()
        .map(|diagnostic| seen.insert(DiagnosticKey::from(diagnostic)))
        .collect::<Vec<_>>();
    drop(seen);
    for (diagnostic, retain) in errors.into_iter().zip(retain) {
        if retain {
            env.record_diagnostic(diagnostic);
        }
    }
}

fn collect_temporaries_sidemap(
    func: &HirFunction,
    env: &mut Env,
    identifiers: &IndexSlice<IdentifierId, [Identifier]>,
    types: &IndexSlice<TypeId, [Type]>,
) {
    for (_, block) in &func.body.blocks {
        for &instr_id in &block.instructions {
            let instr = &func.instructions[instr_id.index()];
            match &instr.value {
                InstructionValue::LoadLocal { place, .. } => {
                    let temp = env.temporaries.get(&place.identifier).cloned().unwrap_or(*place);
                    env.define(instr.lvalue.identifier, temp);
                }
                InstructionValue::StoreLocal { lvalue, value, .. } => {
                    let temp = env.temporaries.get(&value.identifier).cloned().unwrap_or(*value);
                    env.define(instr.lvalue.identifier, temp);
                    env.define(lvalue.place.identifier, temp);
                }
                InstructionValue::PropertyLoad { object, property, .. } => {
                    if is_ref_type(object.identifier, identifiers, types)
                        && property.is_string("current")
                    {
                        continue;
                    }
                    // Unlike the TS implementation, do not alias a ref-typed property result to
                    // its receiver. The result of `props.inputRef` or `refs.setReference` is
                    // inferred as a ref when it flows into a JSX `ref` attribute, and aliasing
                    // would mark the whole receiver as that ref, so every other property read
                    // from it (`props.value`, `refs.setFloating`) would be reported as a ref
                    // value access. The result keeps its own ref type instead.
                    if is_ref_type(instr.lvalue.identifier, identifiers, types) {
                        continue;
                    }
                    let temp = env.temporaries.get(&object.identifier).cloned().unwrap_or(*object);
                    env.define(instr.lvalue.identifier, temp);
                }
                _ => {}
            }
        }
    }
}

fn validate_no_ref_access_in_render_impl(
    func: &HirFunction,
    identifiers: &IndexSlice<IdentifierId, [Identifier]>,
    types: &IndexSlice<TypeId, [Type]>,
    functions: &IndexSlice<FunctionId, [HirFunction]>,
    env: &Environment,
    ref_env: &mut Env,
    errors: &mut Vec<OxcDiagnostic>,
) -> RefAccessType {
    let mut return_values: Vec<RefAccessType> = Vec::new();

    // Process params
    for param in &func.params {
        let place = match param {
            ParamPattern::Place(p) => p,
            ParamPattern::Spread(s) => &s.place,
        };
        let ty = ref_type_of_type(place.identifier, identifiers, types, &mut ref_env.id_gen);
        ref_env.set(place.identifier, ty);
    }

    // Collect identifiers that are interpolated as JSX children
    let mut interpolated_as_jsx: FxHashSet<IdentifierId> = FxHashSet::default();
    for (_, block) in &func.body.blocks {
        for &instr_id in &block.instructions {
            let instr = &func.instructions[instr_id.index()];
            match &instr.value {
                InstructionValue::JsxExpression { children: Some(children), .. } => {
                    for child in children {
                        interpolated_as_jsx.insert(child.identifier);
                    }
                }
                InstructionValue::JsxFragment { children, .. } => {
                    for child in children {
                        interpolated_as_jsx.insert(child.identifier);
                    }
                }
                _ => {}
            }
        }
    }

    // Test blocks of `??` logicals. `ref.current ??= init` is one of these whose
    // alternate stores the ref; see [`nullish_lazy_ref_init_ref_id`].
    let coalesce_test_blocks: FxHashSet<BlockId> = func
        .body
        .blocks
        .values()
        .filter_map(|block| match &block.terminal {
            Terminal::Logical { operator: LogicalOperator::Coalesce, test, .. } => Some(*test),
            _ => None,
        })
        .collect();

    // Fixed-point iteration (up to 10 iterations)
    for iteration in 0..10 {
        if iteration > 0 && !ref_env.has_changed() {
            break;
        }
        ref_env.reset_changed();
        return_values.clear();
        let mut safe_blocks: Vec<(BlockId, RefId)> = Vec::new();

        for (_, block) in &func.body.blocks {
            safe_blocks.retain(|(block_id, _)| *block_id != block.id);

            // Process phis
            for phi in &block.phis {
                let phi_types: Vec<RefAccessType> = phi
                    .operands
                    .values()
                    .map(|operand| {
                        ref_env.get(operand.identifier).cloned().unwrap_or(RefAccessType::None)
                    })
                    .collect();
                let joined = join_ref_access_types_many(&phi_types, &mut ref_env.id_gen);
                ref_env.set(phi.place.identifier, joined);
            }

            // Process instructions
            for &instr_id in &block.instructions {
                let instr = &func.instructions[instr_id.index()];
                match &instr.value {
                    InstructionValue::JsxExpression { .. }
                    | InstructionValue::JsxFragment { .. } => {
                        for operand in &canonical_each_instruction_value_operand(&instr.value, env)
                        {
                            validate_no_direct_ref_value_access(errors, operand, ref_env);
                        }
                    }
                    InstructionValue::ComputedLoad { object, property, .. } => {
                        validate_no_direct_ref_value_access(errors, property, ref_env);
                        let obj_type = ref_env.get(object.identifier).cloned();
                        let lookup_type = match &obj_type {
                            Some(RefAccessType::Structure { value: Some(value), .. }) => {
                                Some(RefAccessType::from_ref_type(value))
                            }
                            Some(RefAccessType::Ref { ref_id }) => Some(RefAccessType::RefValue {
                                span: instr.span,
                                ref_span: object.span,
                                ref_id: Some(*ref_id),
                            }),
                            _ => None,
                        };
                        let val = lookup_type.unwrap_or_else(|| {
                            ref_type_of_type(
                                instr.lvalue.identifier,
                                identifiers,
                                types,
                                &mut ref_env.id_gen,
                            )
                        });
                        ref_env.set(instr.lvalue.identifier, val);
                    }
                    InstructionValue::PropertyLoad { object, .. } => {
                        let obj_type = ref_env.get(object.identifier).cloned();
                        let lookup_type = match &obj_type {
                            Some(RefAccessType::Structure { value: Some(value), .. }) => {
                                Some(RefAccessType::from_ref_type(value))
                            }
                            Some(RefAccessType::Ref { ref_id }) => Some(RefAccessType::RefValue {
                                span: instr.span,
                                ref_span: object.span,
                                ref_id: Some(*ref_id),
                            }),
                            _ => None,
                        };
                        let val = lookup_type.unwrap_or_else(|| {
                            ref_type_of_type(
                                instr.lvalue.identifier,
                                identifiers,
                                types,
                                &mut ref_env.id_gen,
                            )
                        });
                        ref_env.set(instr.lvalue.identifier, val);
                    }
                    InstructionValue::TypeCastExpression { value, .. } => {
                        let val = ref_env.get(value.identifier).cloned().unwrap_or_else(|| {
                            ref_type_of_type(
                                instr.lvalue.identifier,
                                identifiers,
                                types,
                                &mut ref_env.id_gen,
                            )
                        });
                        ref_env.set(instr.lvalue.identifier, val);
                    }
                    InstructionValue::LoadContext { place, .. }
                    | InstructionValue::LoadLocal { place, .. } => {
                        let val = ref_env.get(place.identifier).cloned().unwrap_or_else(|| {
                            ref_type_of_type(
                                instr.lvalue.identifier,
                                identifiers,
                                types,
                                &mut ref_env.id_gen,
                            )
                        });
                        ref_env.set(instr.lvalue.identifier, val);
                    }
                    InstructionValue::StoreContext { lvalue, value, .. }
                    | InstructionValue::StoreLocal { lvalue, value, .. } => {
                        let lv_val = ref_env.get(value.identifier).cloned().unwrap_or_else(|| {
                            ref_type_of_type(
                                lvalue.place.identifier,
                                identifiers,
                                types,
                                &mut ref_env.id_gen,
                            )
                        });
                        ref_env.set(lvalue.place.identifier, lv_val);
                        let instr_val =
                            ref_env.get(value.identifier).cloned().unwrap_or_else(|| {
                                ref_type_of_type(
                                    instr.lvalue.identifier,
                                    identifiers,
                                    types,
                                    &mut ref_env.id_gen,
                                )
                            });
                        ref_env.set(instr.lvalue.identifier, instr_val);
                    }
                    InstructionValue::Destructure { value, lvalue, .. } => {
                        let obj_type = ref_env.get(value.identifier).cloned();
                        let lookup_type = match &obj_type {
                            Some(RefAccessType::Structure { value: Some(value), .. }) => {
                                Some(RefAccessType::from_ref_type(value))
                            }
                            _ => None,
                        };
                        let val = lookup_type.clone().unwrap_or_else(|| {
                            ref_type_of_type(
                                instr.lvalue.identifier,
                                identifiers,
                                types,
                                &mut ref_env.id_gen,
                            )
                        });
                        ref_env.set(instr.lvalue.identifier, val);
                        for pattern_place in each_pattern_operand(&lvalue.pattern) {
                            let pat_val = lookup_type.clone().unwrap_or_else(|| {
                                ref_type_of_type(
                                    pattern_place.identifier,
                                    identifiers,
                                    types,
                                    &mut ref_env.id_gen,
                                )
                            });
                            ref_env.set(pattern_place.identifier, pat_val);
                        }
                    }
                    InstructionValue::ObjectMethod { lowered_func, .. }
                    | InstructionValue::FunctionExpression { lowered_func, .. } => {
                        let inner = &functions[lowered_func.func];
                        let mut inner_errors: Vec<OxcDiagnostic> = Vec::new();
                        let result = validate_no_ref_access_in_render_impl(
                            inner,
                            identifiers,
                            types,
                            functions,
                            env,
                            ref_env,
                            &mut inner_errors,
                        );
                        let (return_type, read_ref_effect, ref_access_span) =
                            if inner_errors.is_empty() {
                                (result, false, None)
                            } else {
                                let ref_access_span = inner_errors
                                    .iter()
                                    .flat_map(|diagnostic| &diagnostic.labels)
                                    .find(|label| label.primary())
                                    .or_else(|| {
                                        inner_errors
                                            .iter()
                                            .flat_map(|diagnostic| &diagnostic.labels)
                                            .next()
                                    })
                                    .map(oxc_diagnostics::LabeledSpan::span);
                                (RefAccessType::None, true, ref_access_span)
                            };
                        ref_env.set(
                            instr.lvalue.identifier,
                            RefAccessType::Structure {
                                value: None,
                                fn_type: Some(RefFnType {
                                    read_ref_effect,
                                    ref_access_span,
                                    return_type: Box::new(return_type),
                                }),
                            },
                        );
                    }
                    InstructionValue::MethodCall { property, .. }
                    | InstructionValue::CallExpression { callee: property, .. } => {
                        let callee = property;
                        let mut return_type = RefAccessType::None;
                        let fn_type = ref_env.get(callee.identifier).cloned();
                        let mut did_error = false;

                        if let Some(RefAccessType::Structure { fn_type: Some(fn_ty), .. }) =
                            &fn_type
                        {
                            return_type = *fn_ty.return_type.clone();
                            if fn_ty.read_ref_effect {
                                did_error = true;
                                errors.push(diagnostics::function_accesses_ref(
                                    callee.span,
                                    fn_ty.ref_access_span,
                                ));
                            }
                        }

                        /*
                         * If we already reported an error on this instruction, don't report
                         * duplicate errors
                         */
                        if !did_error {
                            let is_ref_lvalue =
                                is_ref_type(instr.lvalue.identifier, identifiers, types);
                            let callee_identifier = &identifiers[callee.identifier];
                            let callee_type = &types[callee_identifier.type_];
                            let hook_kind = env.get_hook_kind_for_type(callee_type).ok().flatten();

                            if is_ref_lvalue
                                || (hook_kind.is_some()
                                    && !matches!(hook_kind, Some(&HookKind::UseState))
                                    && !matches!(hook_kind, Some(&HookKind::UseReducer)))
                            {
                                for operand in
                                    &canonical_each_instruction_value_operand(&instr.value, env)
                                {
                                    /*
                                     * Allow passing refs or ref-accessing functions when:
                                     * 1. lvalue is a ref (mergeRefs pattern)
                                     * 2. calling hooks (independently validated)
                                     */
                                    validate_no_direct_ref_value_access(errors, operand, ref_env);
                                }
                            } else if interpolated_as_jsx.contains(&instr.lvalue.identifier) {
                                for operand in
                                    &canonical_each_instruction_value_operand(&instr.value, env)
                                {
                                    /*
                                     * Special case: the lvalue is passed as a jsx child
                                     */
                                    validate_no_ref_value_access(errors, ref_env, operand);
                                }
                            } else if hook_kind.is_none() {
                                if let Some(ref effects) = instr.effects {
                                    /*
                                     * For non-hook functions with known aliasing effects,
                                     * use the effects for actual call operands to determine
                                     * what validation to apply. Oxc effects may also contain
                                     * transitive captures that flow into a returned function;
                                     * those values were not passed to the call and are safe to
                                     * capture for later invocation.
                                     * Track visited id:kind pairs to avoid duplicate errors.
                                     */
                                    let operand_ids: FxHashSet<IdentifierId> =
                                        canonical_each_instruction_value_operand(&instr.value, env)
                                            .iter()
                                            .map(|place| ref_env.operand_id(place.identifier))
                                            .collect();
                                    let mut visited_effects: FxHashSet<(IdentifierId, u8)> =
                                        FxHashSet::default();
                                    for effect in effects {
                                        let (place, validation) = match effect {
                                            AliasingEffect::Freeze { value, .. } => {
                                                (Some(value), 1u8)
                                            }
                                            AliasingEffect::Mutate { value, .. }
                                            | AliasingEffect::MutateTransitive { value, .. }
                                            | AliasingEffect::MutateConditionally {
                                                value, ..
                                            }
                                            | AliasingEffect::MutateTransitiveConditionally {
                                                value,
                                                ..
                                            } => (Some(value), 2u8),
                                            AliasingEffect::Render { place, .. } => {
                                                (Some(place), 2u8)
                                            }
                                            AliasingEffect::Capture { from, .. }
                                            | AliasingEffect::Alias { from, .. }
                                            | AliasingEffect::MaybeAlias { from, .. }
                                            | AliasingEffect::Assign { from, .. }
                                            | AliasingEffect::CreateFrom { from, .. } => {
                                                (Some(from), 2u8)
                                            }
                                            AliasingEffect::ImmutableCapture { from, .. } => {
                                                /*
                                                 * ImmutableCapture: check whether the same
                                                 * operand also has a Freeze effect to
                                                 * distinguish known signatures from
                                                 * downgraded defaults.
                                                 */
                                                let is_frozen = effects.iter().any(|e| {
                                                    matches!(
                                                        e,
                                                        AliasingEffect::Freeze { value, .. }
                                                            if value.identifier == from.identifier
                                                    )
                                                });
                                                (Some(from), if is_frozen { 1u8 } else { 2u8 })
                                            }
                                            _ => (None, 0u8),
                                        };
                                        if let Some(place) = place
                                            && validation != 0
                                            && operand_ids
                                                .contains(&ref_env.operand_id(place.identifier))
                                            && visited_effects
                                                .insert((place.identifier, validation))
                                        {
                                            if validation == 1 {
                                                validate_no_direct_ref_value_access(
                                                    errors, place, ref_env,
                                                );
                                            } else {
                                                validate_no_ref_passed_to_function(
                                                    errors, ref_env, place, place.span,
                                                );
                                            }
                                        }
                                    }
                                } else {
                                    for operand in
                                        &canonical_each_instruction_value_operand(&instr.value, env)
                                    {
                                        validate_no_ref_passed_to_function(
                                            errors,
                                            ref_env,
                                            operand,
                                            operand.span,
                                        );
                                    }
                                }
                            } else {
                                for operand in
                                    &canonical_each_instruction_value_operand(&instr.value, env)
                                {
                                    validate_no_ref_passed_to_function(
                                        errors,
                                        ref_env,
                                        operand,
                                        operand.span,
                                    );
                                }
                            }
                        }
                        ref_env.set(instr.lvalue.identifier, return_type);
                    }
                    InstructionValue::ObjectExpression { .. }
                    | InstructionValue::ArrayExpression { .. } => {
                        let operands = canonical_each_instruction_value_operand(&instr.value, env);
                        let mut types_vec: Vec<RefAccessType> = Vec::new();
                        for operand in &operands {
                            validate_no_direct_ref_value_access(errors, operand, ref_env);
                            types_vec.push(
                                ref_env
                                    .get(operand.identifier)
                                    .cloned()
                                    .unwrap_or(RefAccessType::None),
                            );
                        }
                        let value = join_ref_access_types_many(&types_vec, &mut ref_env.id_gen);
                        match &value {
                            RefAccessType::None
                            | RefAccessType::Guard { .. }
                            | RefAccessType::Nullable => {
                                ref_env.set(instr.lvalue.identifier, RefAccessType::None);
                            }
                            _ => {
                                ref_env.set(
                                    instr.lvalue.identifier,
                                    RefAccessType::Structure {
                                        value: value.to_ref_type().map(Box::new),
                                        fn_type: None,
                                    },
                                );
                            }
                        }
                    }
                    InstructionValue::PropertyDelete { object, .. }
                    | InstructionValue::PropertyStore { object, .. }
                    | InstructionValue::ComputedDelete { object, .. }
                    | InstructionValue::ComputedStore { object, .. } => {
                        let target = ref_env.get(object.identifier).cloned();
                        let mut found_safe = false;
                        if matches!(&instr.value, InstructionValue::PropertyStore { .. })
                            && let Some(RefAccessType::Ref { ref_id }) = &target
                            && let Some(pos) = safe_blocks.iter().position(|(_, r)| r == ref_id)
                        {
                            safe_blocks.remove(pos);
                            found_safe = true;
                        }
                        if !found_safe {
                            validate_no_ref_update(errors, ref_env, object, instr.span);
                        }
                        match &instr.value {
                            InstructionValue::ComputedDelete { property, .. }
                            | InstructionValue::ComputedStore { property, .. } => {
                                validate_no_ref_value_access(errors, ref_env, property);
                            }
                            _ => {}
                        }
                        match &instr.value {
                            InstructionValue::ComputedStore { value, .. }
                            | InstructionValue::PropertyStore { value, .. } => {
                                validate_no_direct_ref_value_access(errors, value, ref_env);
                                let value_type = ref_env.get(value.identifier).cloned();
                                if let Some(RefAccessType::Structure { .. }) = &value_type {
                                    let mut object_type = value_type.unwrap();
                                    if let Some(t) = &target {
                                        object_type = join_ref_access_types(
                                            &object_type,
                                            t,
                                            &mut ref_env.id_gen,
                                        );
                                    }
                                    ref_env.set(object.identifier, object_type);
                                }
                            }
                            _ => {}
                        }
                    }
                    InstructionValue::StartMemoize { .. }
                    | InstructionValue::FinishMemoize { .. } => {}
                    InstructionValue::LoadGlobal { binding, .. } => {
                        if binding.name() == "undefined" {
                            ref_env.set(instr.lvalue.identifier, RefAccessType::Nullable);
                        }
                    }
                    InstructionValue::Primitive { value, .. } => {
                        if matches!(value, PrimitiveValue::Null | PrimitiveValue::Undefined) {
                            ref_env.set(instr.lvalue.identifier, RefAccessType::Nullable);
                        }
                    }
                    InstructionValue::UnaryExpression { operator, value, .. } => {
                        if *operator == UnaryOperator::Not {
                            if let Some(RefAccessType::RefValue { ref_id: Some(ref_id), .. }) =
                                ref_env.get(value.identifier).cloned().as_ref()
                            {
                                /*
                                 * Record an error suggesting the `if (ref.current == null)` pattern,
                                 * but also record the lvalue as a guard so that we don't emit a
                                 * second error for the write to the ref
                                 */
                                ref_env.set(
                                    instr.lvalue.identifier,
                                    RefAccessType::Guard { ref_id: *ref_id },
                                );
                                errors.push(diagnostics::ref_value_access(value.span));
                            } else {
                                validate_no_ref_value_access(errors, ref_env, value);
                            }
                        } else {
                            validate_no_ref_value_access(errors, ref_env, value);
                        }
                    }
                    InstructionValue::BinaryExpression { left, right, .. } => {
                        let left_type = ref_env.get(left.identifier).cloned();
                        let right_type = ref_env.get(right.identifier).cloned();
                        let mut nullish = false;
                        let mut found_ref_id: Option<RefId> = None;

                        if let Some(RefAccessType::RefValue { ref_id: Some(id), .. }) = &left_type {
                            found_ref_id = Some(*id);
                        } else if let Some(RefAccessType::RefValue { ref_id: Some(id), .. }) =
                            &right_type
                        {
                            found_ref_id = Some(*id);
                        }

                        if matches!(&left_type, Some(RefAccessType::Nullable))
                            || matches!(&right_type, Some(RefAccessType::Nullable))
                        {
                            nullish = true;
                        }

                        if let Some(ref_id) = found_ref_id {
                            if nullish {
                                ref_env
                                    .set(instr.lvalue.identifier, RefAccessType::Guard { ref_id });
                            } else {
                                validate_no_ref_value_access(errors, ref_env, left);
                                validate_no_ref_value_access(errors, ref_env, right);
                            }
                        } else {
                            validate_no_ref_value_access(errors, ref_env, left);
                            validate_no_ref_value_access(errors, ref_env, right);
                        }
                    }
                    _ => {
                        for operand in &canonical_each_instruction_value_operand(&instr.value, env)
                        {
                            validate_no_ref_value_access(errors, ref_env, operand);
                        }
                    }
                }

                // Guard values are derived from ref.current, so they can only be used
                // in if statement targets
                for operand in &canonical_each_instruction_value_operand(&instr.value, env) {
                    guard_check(errors, operand, ref_env);
                }

                if is_ref_type(instr.lvalue.identifier, identifiers, types)
                    && !matches!(
                        ref_env.get(instr.lvalue.identifier),
                        Some(RefAccessType::Ref { .. })
                    )
                {
                    let existing = ref_env
                        .get(instr.lvalue.identifier)
                        .cloned()
                        .unwrap_or(RefAccessType::None);
                    let new_ref = RefAccessType::Ref { ref_id: ref_env.id_gen.next() };
                    let joined = join_ref_access_types(&existing, &new_ref, &mut ref_env.id_gen);
                    ref_env.set(instr.lvalue.identifier, joined);
                }
                if is_ref_value_type(instr.lvalue.identifier, identifiers, types)
                    && !matches!(
                        ref_env.get(instr.lvalue.identifier),
                        Some(RefAccessType::RefValue { .. })
                    )
                {
                    let existing = ref_env
                        .get(instr.lvalue.identifier)
                        .cloned()
                        .unwrap_or(RefAccessType::None);
                    let joined = join_ref_access_types(
                        &existing,
                        &RefAccessType::RefValue { span: instr.span, ref_span: None, ref_id: None },
                        &mut ref_env.id_gen,
                    );
                    ref_env.set(instr.lvalue.identifier, joined);
                }
            }

            // Check if terminal is an `if` — push safe block for guard
            if let Terminal::If { test, fallthrough, .. } = &block.terminal
                && let Some(RefAccessType::Guard { ref_id }) = ref_env.get(test.identifier)
                && !safe_blocks.iter().any(|(_, r)| r == ref_id)
            {
                safe_blocks.push((*fallthrough, *ref_id));
            }

            // `ref.current ?? (ref.current = init)` / `ref.current ??= init`:
            // the branch test is the nullish check, not a render read, and the
            // alternate store is the lazy initialization. Extend the same
            // safe-block window the `if (ref.current == null)` guard uses.
            // Registered here (the test block) rather than on the `Logical`
            // terminal so the window starts after the shared fallthrough block,
            // which is reserved — and therefore visited — before this block.
            let lazy_ref_init = nullish_lazy_ref_init_ref_id(
                func,
                &coalesce_test_blocks,
                block.id,
                &block.terminal,
                ref_env,
            );
            if let (Some(ref_id), Terminal::Branch { fallthrough, .. }) =
                (lazy_ref_init, &block.terminal)
                && !safe_blocks.iter().any(|(_, r)| r == &ref_id)
            {
                safe_blocks.push((*fallthrough, ref_id));
            }

            // Process terminal operands
            for operand in &each_terminal_operand(&block.terminal) {
                if lazy_ref_init.is_some() && matches!(&block.terminal, Terminal::Branch { .. }) {
                    // Nullish test of a lazy ref initialization; not an access.
                    continue;
                }
                if !matches!(&block.terminal, Terminal::Return { .. }) {
                    validate_no_ref_value_access(errors, ref_env, operand);
                    if !matches!(&block.terminal, Terminal::If { .. }) {
                        guard_check(errors, operand, ref_env);
                    }
                } else {
                    // Allow functions containing refs to be returned, but not direct ref values
                    validate_no_direct_ref_value_access(errors, operand, ref_env);
                    guard_check(errors, operand, ref_env);
                    if let Some(ty) = ref_env.get(operand.identifier) {
                        return_values.push(ty.clone());
                    }
                }
            }
        }

        if !errors.is_empty() {
            return RefAccessType::None;
        }
    }

    if ref_env.has_changed() {
        errors.push(diagnostics::invariant_ref_type_environment_did_not_converge());
        return RefAccessType::None;
    }

    join_ref_access_types_many(&return_values, &mut ref_env.id_gen)
}
